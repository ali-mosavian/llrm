//! The loops `LoopIdiom` makes a fill or a copy and those it keeps, each body
//! MIR text run by llrm-mir's interpreter before and after.

use llrm_analysis::testing::DOS;
use llrm_mir::passes::PassManager;
use llrm_mir::target::Machine;

use super::pass::{AfterDeletion, LoopIdiom};
use crate::testing::{Tuned, parsed, printed, results};

const MEMSET: &str = "declare void @llvm.memset.p0.i16(ptr, i8, i16, i1)\n\n";

/// `text` through the passes `LoopIdiom` runs behind, then through it.
fn idioms(
    module: &mut llrm_mir::module::Module,
    size: bool,
    machine: std::rc::Rc<dyn Machine>,
) -> String {
    let mut manager = PassManager::default();
    manager.add(crate::loopsimplify::LoopSimplify);
    manager.add(crate::lcssa::LoopClosedSSA);
    manager.add(crate::looprotate::LoopRotate { duplicate_headers: true, size: false, check_exit_count: false });
    manager.add(LoopIdiom { for_size: size, ..LoopIdiom::new() });
    manager.run_module(module, machine).unwrap();
    // Which value holds an address is not what these ask.
    unnamed(&printed(module))
}

/// `text` with each value's name off: `ptr %p` is `ptr %`.
fn unnamed(text: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for one in text.chars() {
        inside = one == '%' || inside && (one.is_alphanumeric() || "._-".contains(one));
        if one == '%' || !inside {
            out.push(one);
        }
    }
    out
}

/// `managed_fill_on` for `machine`: @f computes what it did on `inputs`.
fn managed_fill_by(
    target: &str,
    text: &str,
    inputs: &[&[i128]],
    machine: Tuned,
) -> String {
    let before = parsed(&format!("{target}{text}"));
    let mut module = before.clone();
    let after = idioms(&mut module, false, std::rc::Rc::new(machine));
    assert_eq!(results(&module, inputs), results(&before, inputs), "{after}");
    after
}

/// `text` on the datalayout `target` names.
fn managed_fill_on(
    target: &str,
    text: &str,
    inputs: &[&[i128]],
) -> String {
    managed_fill_by(target, text, inputs, Tuned::default())
}

fn managed_fill(
    text: &str,
    inputs: &[&[i128]],
) -> String {
    managed_fill_on(DOS, text, inputs)
}

/// The calls of a memory intrinsic in `text`.
fn made(text: &str) -> usize {
    text.lines().filter(|line| line.contains("call void @llvm.")).count()
}

/// `managed_fill`, and whether a call was made.
fn fill(
    text: &str,
    inputs: &[&[i128]],
) -> (String, bool) {
    let after = managed_fill(text, inputs);
    let changed = made(&after) > 0;
    (after, changed)
}

fn kept(
    text: &str,
    inputs: &[&[i128]],
) {
    let (after, changed) = fill(text, inputs);
    assert!(!changed, "{after}");
}

/// `i` from 0 while `i < bound`, the latch running `body` with `%p`
/// addressing `@buf`'s cells of `cell`; @f returns cell `%q` and `result`.
fn looped(
    cell: &str,
    bound: &str,
    body: &str,
    result: &str,
) -> String {
    let widened = if cell == "i16" { "or i16 %v, 0".to_owned() } else { format!("zext {cell} %v to i16") };
    format!(
        "@buf = global [64 x {cell}] zeroinitializer

{MEMSET}define i16 @f(i16 %n, i16 %q) {{
b0:
  br label %b1

b1:
  %i = phi i16 [ 0, %b0 ], [ %next, %b2 ]
  %c = icmp slt i16 %i, {bound}
  br i1 %c, label %b2, label %b3

b2:
{body}  %next = add i16 %i, 1
  br label %b1

b3:
  %e = phi i16 [ %i, %b1 ]
  %r = getelementptr [64 x {cell}], ptr @buf, i16 0, i16 %q
  %v = load {cell}, ptr %r
  %w = {widened}
  %x = add i16 %w, {result}
  ret i16 %x
}}
"
    )
}

const TRIPS: &[&[i128]] = &[&[0, 0], &[1, 0], &[1, 1], &[40, 39], &[40, 40], &[-5, 0]];

/// Bytes a symbolic count of trips stores are one memset behind the loop's own
/// test; the counter keeps its value after the loop.
#[test]
fn a_byte_loop_is_one_memset() {
    let body = "  %p = getelementptr [64 x i8], ptr @buf, i16 0, i16 %i\n  store i8 65, ptr %p\n";
    let (text, changed) = fill(&looped("i8", "%n", body, "%e"), TRIPS);
    assert!(changed);
    assert!(text.contains("  call void @llvm.memset.p0.i16(ptr align 1 @buf, i8 65, i16 %, i1 false)\n"), "{text}");
}

/// A `"no-builtins"` function has every library function off in the pin's TLI,
/// so no fill or copy loop becomes a call: x_radix's zero and copy loops were
/// 3 memsets and 3 memcpys where the pin keeps the loops.
#[test]
fn a_no_builtins_function_keeps_its_fill_loop() {
    let body = "  %p = getelementptr [64 x i8], ptr @buf, i16 0, i16 %i\n  store i8 65, ptr %p\n";
    let text = looped("i8", "%n", body, "%e").replacen(") {", ") \"no-builtins\" {", 1);
    assert!(text.contains("no-builtins"), "{text}");
    kept(&text, TRIPS);
}

/// A known positive count enters without a test; a word of one repeated
/// byte fills as bytes, twice the trips.
#[test]
fn a_counted_word_loop_is_one_memset_of_its_bytes() {
    for (value, byte) in [(0, 0), (0x4141, 65)] {
        let body =
            format!("  %p = getelementptr inbounds [64 x i16], ptr @buf, i16 0, i16 %i\n  store i16 {value}, ptr %p\n");
        let (text, changed) = fill(&looped("i16", "10", &body, "0"), &[&[0, 0], &[0, 9], &[0, 10]]);
        assert!(changed);
        assert!(
            text.contains(&format!("call void @llvm.memset.p0.i16(ptr align 2 @buf, i8 {byte}, i16 20, i1 false)")),
            "{text}"
        );
    }
}

/// A trip that fills four bytes, stepping four: one memset of them all.
#[test]
fn a_loop_of_memsets_is_one_memset() {
    let body = "  %j = mul i16 %i, 4\n  %p = getelementptr [64 x i8], ptr @buf, i16 0, i16 %j\n  call void @llvm.memset.p0.i16(ptr %p, i8 7, i16 4, i1 false)\n";
    let (text, changed) = fill(&looped("i8", "10", body, "%e"), &[&[0, 0], &[0, 39], &[0, 40]]);
    assert!(changed && text.contains("call void @llvm.memset.p0.i16(ptr @buf, i8 7, i16 40, i1 false)"), "{text}");
}

#[test]
fn a_fill_whose_stride_is_not_the_element_size_is_kept() {
    let body = "  %j = mul i16 %i, 2\n  %p = getelementptr [64 x i8], ptr @buf, i16 0, i16 %j\n  store i8 65, ptr %p\n";
    kept(&looped("i8", "20", body, "%e"), &[&[0, 0], &[0, 1], &[0, 2]]);
}

#[test]
fn a_loop_with_a_volatile_store_is_kept() {
    let body = "  %p = getelementptr [64 x i8], ptr @buf, i16 0, i16 %i\n  store volatile i8 65, ptr %p\n";
    kept(&looped("i8", "%n", body, "%e"), TRIPS);
}

/// `managed_fill` on a target whose library has `memset_pattern16`.
fn patterned(
    text: &str,
    inputs: &[&[i128]],
) -> String {
    managed_fill_by(DOS, text, inputs, Tuned { memset_pattern: true, ..Tuned::default() })
}

/// A target whose library lacks `memset_pattern16` (every one but Darwin, the
/// pin's `TLI->has`) kept a word fill a store loop for the vectorizer: the
/// pass turned it into `llvm.experimental.memset.pattern`, which arm64-linux
/// expands back to a scalar `strh` loop.
#[test]
fn a_word_fill_stays_a_store_loop_without_memset_pattern16() {
    let body = "  %p = getelementptr inbounds [64 x i16], ptr @buf, i16 0, i16 %i\n  store i16 4660, ptr %p\n";
    let text = looped("i16", "10", body, "0");
    let after = managed_fill(&text, &[&[0, 0], &[0, 9], &[0, 10]]);
    assert!(!after.contains("memset.pattern") && after.contains("store i16 4660"), "{after}");
}

/// m16 states no library with `memset_pattern16`, so #9570 kept every word fill
/// a store loop there: copy_idioms `palette` -O2 lost its `rep stosw` (a
/// `add si,2; jne` loop of 5 clk a word instead of 4). A target whose isel
/// fills a pattern itself forms it with no library.
#[test]
fn a_word_fill_forms_where_the_target_fills_a_pattern_itself() {
    let body = "  %p = getelementptr inbounds [64 x i16], ptr @buf, i16 0, i16 %i\n  store i16 4660, ptr %p\n";
    let text = looped("i16", "10", body, "0");
    let after =
        managed_fill_by(DOS, &text, &[&[0, 0], &[0, 9], &[0, 10]], Tuned { fills_pattern: true, ..Tuned::default() });
    assert!(after.contains("memset.pattern") && !after.contains("store i16 4660"), "{after}");
}

/// m32 filled a 64x64 word nest by a loop (fill_nest -O2: 27,771 clk against
/// gcc's 24,667): its pattern fill was expanded before isel, so the fill was
/// never formed. A target whose tuning says isel fills patterns at speed forms
/// it with no library.
#[test]
fn a_word_fill_forms_where_the_tuning_fills_patterns_at_speed() {
    let body = "  %p = getelementptr inbounds [64 x i16], ptr @buf, i16 0, i16 %i\n  store i16 4660, ptr %p\n";
    let text = looped("i16", "10", body, "0");
    let after = managed_fill_by(
        DOS,
        &text,
        &[&[0, 0], &[0, 9], &[0, 10]],
        Tuned { fills_pattern_at_speed: true, ..Tuned::default() },
    );
    assert!(after.contains("memset.pattern") && !after.contains("store i16 4660"), "{after}");
}

/// A word whose bytes differ stayed a loop, `rep stosw` being isel's alone:
/// each of its trips cost a store. It is one pattern fill of the cells.
#[test]
fn a_word_of_two_bytes_is_one_pattern_fill() {
    let body = "  %p = getelementptr inbounds [64 x i16], ptr @buf, i16 0, i16 %i\n  store i16 4660, ptr %p\n";
    let text = looped("i16", "10", body, "0");
    assert!(text.contains("store i16 4660"), "premise: a loop of word stores");
    let after = patterned(&text, &[&[0, 0], &[0, 9], &[0, 10]]);
    assert!(
        after.contains(
            "call void @llvm.experimental.memset.pattern.p0.i16.i16(ptr align 2 @buf, i16 4660, i16 10, i1 false)"
        ),
        "{after}"
    );
}

/// A loop-invariant word that is no constant is a pattern too, counted in
/// cells: a count of `%n` is not doubled.
#[test]
fn an_invariant_word_is_one_pattern_fill() {
    let body = "  %p = getelementptr inbounds [64 x i16], ptr @buf, i16 0, i16 %i\n  store i16 %q, ptr %p\n";
    let after = managed_fill_by(
        DOS,
        &looped("i16", "%n", body, "%e"),
        &[&[0, 7], &[1, 7], &[40, 4660], &[-5, 3]],
        Tuned { fills_pattern: true, ..Tuned::default() },
    );
    assert!(
        after.contains(
            "call void @llvm.experimental.memset.pattern.p0.i16.i16(ptr align 2 @buf, i16 %, i16 %, i1 false)"
        ),
        "{after}"
    );
}

#[test]
fn a_value_the_loop_changes_is_kept() {
    let body =
        "  %p = getelementptr [64 x i8], ptr @buf, i16 0, i16 %i\n  %b = trunc i16 %i to i8\n  store i8 %b, ptr %p\n";
    kept(&looped("i8", "%n", body, "%e"), TRIPS);
}

/// Under the pass manager, fill declares the memset the module lacks, as
/// LLVM's `Intrinsic::getDeclaration` does.
#[test]
fn an_undeclared_memset_is_declared() {
    let body = "  %p = getelementptr [64 x i8], ptr @buf, i16 0, i16 %i\n  store i8 65, ptr %p\n";
    let before = parsed(&format!("{DOS}{}", looped("i8", "%n", body, "%e").replace(MEMSET, "")));
    let mut module = before.clone();
    let text = idioms(&mut module, false, std::rc::Rc::new(Tuned::default()));
    assert!(
        text.contains("declare void @llvm.memset.p0.i16(ptr")
            && text.contains("call void @llvm.memset.p0.i16(ptr align 1 @buf, i8 65"),
        "{text}"
    );
    assert_eq!(results(&module, TRIPS), results(&before, TRIPS));
}

/// A run-time count of words is a shifted length, as the pin makes it whether
/// or not the address is `inbounds` or the test signed.
#[test]
fn a_run_time_count_of_words_is_one_memset() {
    let body = |inbounds: &str| {
        format!("  %p = getelementptr {inbounds}[64 x i16], ptr @buf, i16 0, i16 %i\n  store i16 0, ptr %p\n")
    };
    let unsigned = |text: String| text.replace("icmp slt", "icmp ult");
    let trips: &[&[i128]] = &[&[0, 0], &[1, 0], &[1, 1], &[40, 39], &[40, 40]];
    for inbounds in ["", "inbounds "] {
        let (text, _) = fill(&unsigned(looped("i16", "%n", &body(inbounds), "%e")), trips);
        assert!(text.contains("call void @llvm.memset.p0.i16(ptr align 2 @buf, i8 0, i16 %, i1 false)"), "{text}");
    }
    assert!(fill(&looped("i16", "%n", &body(""), "%e"), TRIPS).1);
}

/// Nib's zeroed `i16[20, 20]` stored its rows again after the memset once
/// affine spelled the cell `gep (gep @buf, i * 40), j * 2`: the row base
/// was no address of the outer counter, so only rows filled, 200 stores.
#[test]
fn a_nest_addressed_off_its_row_base_is_one_memset() {
    let text = "@buf = global [400 x i16] zeroinitializer

MEMSETdefine i16 @f(i16 %n, i16 %q) {
b0:
  br label %b1

b1:
  %i = phi i16 [ 0, %b0 ], [ %i.next, %b5 ]
  %c = icmp slt i16 %i, 20
  br i1 %c, label %b2, label %b6

b2:
  %row = mul i16 %i, 40
  %base = getelementptr i8, ptr @buf, i16 %row
  br label %b3

b3:
  %j = phi i16 [ 0, %b2 ], [ %j.next, %b4 ]
  %d = icmp slt i16 %j, 20
  br i1 %d, label %b4, label %b5

b4:
  %o = mul i16 %j, 2
  %p = getelementptr i8, ptr %base, i16 %o
  store i16 0, ptr %p
  %j.next = add i16 %j, 1
  br label %b3

b5:
  %i.next = add i16 %i, 1
  br label %b1

b6:
  %r = getelementptr [400 x i16], ptr @buf, i16 0, i16 %q
  %v = load i16, ptr %r
  ret i16 %v
}
"
    .replace("MEMSET", MEMSET);
    let (after, _) = fill(&text, &[&[0, 0], &[0, 399]]);
    assert!(after.contains("call void @llvm.memset.p0.i16(ptr align 2 @buf, i8 0, i16 800, i1 false)"), "{after}");
}

/// A fill through a huge pointer is one fill in the pointer's space, with a
/// count of 32 bits: the intrinsic carries the address space, and isel splits
/// it at each 64K segment (`isel/huge.rs`). It was left a loop, ten
/// instructions to a byte. A byte is a memset. A word of two different bytes
/// would be a pattern, but its index is wider than space 0's, which the pattern
/// fill cannot count: it stays a loop (huge fillw, 4 rows, #6195).
#[test]
fn a_byte_fill_through_a_huge_pointer_is_one_fill_in_its_space_and_a_word_fill_stays_a_loop() {
    let text = "@big = addrspace(3) global [40000 x i16] zeroinitializer

define i16 @f(i32 %n) {
b0:
  br label %b1

b1:
  %i = phi i32 [ 0, %b0 ], [ %next, %b2 ]
  %c = icmp slt i32 %i, %n
  br i1 %c, label %b2, label %b3

b2:
  %p = getelementptr inbounds [40000 x i16], ptr addrspace(3) @big, i32 0, i32 %i
  store i16 4660, ptr addrspace(3) %p
  %next = add i32 %i, 1
  br label %b1

b3:
  ret i16 0
}
";
    assert!(text.contains("store i16 4660"), "premise: a loop of word stores");
    let after = patterned(text, &[&[0], &[1], &[300]]);
    assert!(!after.contains("memset.pattern"), "{after}");
    assert!(after.contains("store i16 4660"), "{after}");
    let bytes =
        text.replace("[40000 x i16]", "[40000 x i8]").replace("i16 4660", "i8 65").replace("store i16", "store i8");
    let after = managed_fill(&bytes, &[&[0], &[1], &[300]]);
    assert!(after.contains("call void @llvm.memset.p3.i32(ptr addrspace(3) "), "{after}");
}

/// Under -Os a one-store loop through a huge pointer stays a loop: the fill is
/// a routine laid down at the site, 94 bytes against the loop's dozen (fillw
/// -Os 86 -> 176 bytes against main).
#[test]
fn a_one_store_loop_through_a_huge_pointer_stays_a_loop_under_size() {
    let text = "@big = addrspace(3) global [40000 x i8] zeroinitializer

define i16 @f(i32 %n) {
b0:
  br label %b1

b1:
  %i = phi i32 [ 0, %b0 ], [ %next, %b2 ]
  %c = icmp slt i32 %i, %n
  br i1 %c, label %b2, label %b3

b2:
  %p = getelementptr inbounds [40000 x i8], ptr addrspace(3) @big, i32 0, i32 %i
  store i8 65, ptr addrspace(3) %p
  %next = add i32 %i, 1
  br label %b1

b3:
  ret i16 0
}
";
    let before = parsed(&format!("{DOS}{text}"));
    let on_dos = |size: bool| {
        let mut module = before.clone();
        idioms(&mut module, size, std::rc::Rc::new(llrm_x86_m16::Dos::default()))
    };
    let after = on_dos(true);
    assert!(!after.contains("llvm.memset"), "{after}");
    let speed = on_dos(false);
    assert!(speed.contains("call void @llvm.memset.p3.i32("), "premise: speed fills it\n{speed}");
}

/// A copy loop through huge pointers stays a loop under -Os as well (copyw
/// -Os 321 -> 470 bytes against main, the routine laid down at the site).
#[test]
fn a_copy_loop_through_huge_pointers_stays_a_loop_under_size() {
    let text = "@a = addrspace(3) global [40000 x i16] zeroinitializer
@b = addrspace(3) global [40000 x i16] zeroinitializer

define i16 @f() {
b0:
  br label %b1

b1:
  %i = phi i16 [ 0, %b0 ], [ %next, %b2 ]
  %c = icmp ult i16 %i, -25536
  br i1 %c, label %b2, label %b3

b2:
  %z = zext i16 %i to i32
  %o = shl nuw nsw i32 %z, 1
  %p = getelementptr inbounds nuw i8, ptr addrspace(3) @a, i32 %o
  %v = load i16, ptr addrspace(3) %p
  %q = getelementptr inbounds nuw i8, ptr addrspace(3) @b, i32 %o
  store i16 %v, ptr addrspace(3) %q
  %next = add nuw i16 %i, 1
  br label %b1

b3:
  ret i16 0
}
";
    let before = parsed(&format!("{DOS}{text}"));
    let on_dos = |size: bool| {
        let mut module = before.clone();
        idioms(&mut module, size, std::rc::Rc::new(llrm_x86_m16::Dos::default()))
    };
    let speed = on_dos(false);
    assert!(speed.contains("call void @llvm.memcpy.p3.p3.i32("), "premise: speed copies it\n{speed}");
    let after = on_dos(true);
    assert!(!after.contains("llvm.memcpy"), "{after}");
}

/// Two arrays of 64 words, each cell its own number, and @f(n, q): `body`
/// run for `i` from 0 below `n`, or, where `down`, from `n - 1` to 0; then
/// cell `q` of @a. Each cell is read back by some input, so a copy that
/// moves the wrong cells shows.
fn copying(
    body: &str,
    down: bool,
) -> String {
    let cells = |base: i32| (0..64).map(|at| format!("i16 {}", base + at)).collect::<Vec<_>>().join(", ");
    let (start, test, step) =
        if down { ("%last", "icmp sge i16 %i, 0", "-1") } else { ("0", "icmp slt i16 %i, %n", "1") };
    format!(
        "@a = global [64 x i16] [{}]
@b = global [64 x i16] [{}]

define i16 @f(i16 %n, i16 %q) {{
b0:
  %last = sub i16 %n, 1
  br label %b1

b1:
  %i = phi i16 [ {start}, %b0 ], [ %next, %b2 ]
  %c = {test}
  br i1 %c, label %b2, label %b3

b2:
{body}  %next = add i16 %i, {step}
  br label %b1

b3:
  %r = getelementptr [64 x i16], ptr @a, i16 0, i16 %q
  %out = load i16, ptr %r
  ret i16 %out
}}
",
        cells(100),
        cells(1000)
    )
}

const COPY_INPUTS: &[&[i128]] =
    &[&[0, 0], &[1, 0], &[1, 1], &[5, 3], &[30, 0], &[30, 10], &[30, 29], &[30, 30], &[30, 31]];

fn cells(
    from: &str,
    to: &str,
    shift: &str,
) -> String {
    format!(
        "  %j = add i16 %i, {shift}\n  %s = getelementptr inbounds [64 x i16], ptr {from}, i16 0, i16 %i\n  %v = load i16, ptr %s\n  %d = getelementptr inbounds [64 x i16], ptr {to}, i16 0, i16 %j\n  store i16 %v, ptr %d\n"
    )
}

/// Cells of one array read into another were loop trips: two objects are
/// apart, so one `llvm.memcpy`, its count the trips.
#[test]
fn a_copy_between_two_objects_is_one_memcpy() {
    let body = cells("@b", "@a", "0");
    let text = copying(&body, false);
    assert!(
        text.contains("load i16, ptr %s") && text.contains("store i16 %v, ptr %d"),
        "premise: a load and a store each trip"
    );
    let after = managed_fill(&text, COPY_INPUTS);
    assert!(after.contains("call void @llvm.memcpy.p0.p0.i16(ptr align 2 @a, ptr align 2 @b, i16 %"), "{after}");
}

/// A copy of an array onto itself, reading ahead of its writes (`a[i] =
/// a[i+1]`), makes each trip read what the loop has not yet touched: that is
/// `llvm.memmove` running up.
#[test]
fn an_overlapping_copy_that_reads_ahead_is_a_forward_memmove() {
    let body = "  %j = add i16 %i, 1\n  %s = getelementptr inbounds [64 x i16], ptr @a, i16 0, i16 %j\n  %v = load i16, ptr %s\n  %d = getelementptr inbounds [64 x i16], ptr @a, i16 0, i16 %i\n  store i16 %v, ptr %d\n";
    let text = copying(body, false);
    assert!(
        text.contains("load i16, ptr %s") && text.contains("store i16 %v, ptr %d"),
        "premise: a load and a store each trip"
    );
    let after = managed_fill(&text, COPY_INPUTS);
    assert!(
        after.contains("call void @llvm.memmove.p0.p0.i16(ptr align 2 @a, ptr align 2 %, i16 %")
            && after.contains("!llrm.forward"),
        "{after}"
    );
}

/// The same shifted up, from the end (`a[i+1] = a[i]`, `i` falling), is a
/// `llvm.memmove` running down.
#[test]
fn an_overlapping_copy_that_runs_down_is_a_backward_memmove() {
    let body = "  %j = add i16 %i, 1\n  %s = getelementptr inbounds [64 x i16], ptr @a, i16 0, i16 %i\n  %v = load i16, ptr %s\n  %d = getelementptr inbounds [64 x i16], ptr @a, i16 0, i16 %j\n  store i16 %v, ptr %d\n";
    let text = copying(body, true);
    assert!(
        text.contains("load i16, ptr %s") && text.contains("icmp sge"),
        "premise: a falling loop of loads and stores"
    );
    let after = managed_fill(&text, COPY_INPUTS);
    assert!(after.contains("call void @llvm.memmove.p0.p0.i16(") && after.contains("!llrm.backward"), "{after}");
}

/// Shifted up and rising (`a[i+1] = a[i]`), each trip reads what the one
/// before wrote: the first cell smeared across the rest. No copy does that.
#[test]
fn a_smearing_copy_is_kept() {
    let body = "  %j = add i16 %i, 1\n  %s = getelementptr inbounds [64 x i16], ptr @a, i16 0, i16 %i\n  %v = load i16, ptr %s\n  %d = getelementptr inbounds [64 x i16], ptr @a, i16 0, i16 %j\n  store i16 %v, ptr %d\n";
    let text = copying(body, false);
    assert!(text.contains("store i16 %v, ptr %d"), "premise: a store of the loaded cell");
    kept(&text, COPY_INPUTS);
}

/// A value the loop changes between the load and the store is no copy.
#[test]
fn a_transformed_copy_is_kept() {
    let body = "  %s = getelementptr inbounds [64 x i16], ptr @b, i16 0, i16 %i\n  %v = load i16, ptr %s\n  %w = add i16 %v, 1\n  %d = getelementptr inbounds [64 x i16], ptr @a, i16 0, i16 %i\n  store i16 %w, ptr %d\n";
    let text = copying(body, false);
    assert!(
        text.contains("load i16, ptr %s") && text.contains("store i16 %w"),
        "premise: a load and a store each trip"
    );
    kept(&text, COPY_INPUTS);
}

/// A second store each trip is another effect: not one copy.
#[test]
fn a_copy_that_also_stores_elsewhere_is_kept() {
    let body = format!(
        "{}  %e = getelementptr inbounds [64 x i16], ptr @b, i16 0, i16 %i\n  store i16 7, ptr %e\n",
        cells("@b", "@a", "0")
    );
    kept(&copying(&body, false), COPY_INPUTS);
}

const FLAT: &str = "target datalayout = \"e-p:32:32-i8:8-i16:16-i32:32-n8:16:32\"\n\n";

/// bench/scroll on -m32: a `short` counter, its cell addressed `2 * sext(i +
/// k)` off an i8 GEP. The loops were not made `memmove`: the counter's width
/// (16) is not the index's (32), and scroll ran 1196306 instructions against
/// gcc's 176970.
fn scroll(up: bool) -> String {
    let cells = (0..64).map(|at| format!("i16 {}", 100 + at)).collect::<Vec<_>>().join(", ");
    let (start, test, step, from, to) =
        if up { ("0", "icmp slt i16 %i, 20", "1", "%j", "%w") } else { ("19", "icmp sge i16 %i, 0", "-1", "%w", "%j") };
    format!(
        "@a = global [128 x i16] [{cells}, {cells}]

define i32 @f(i16 %n, i32 %q) {{
b0:
  br label %b1

b1:
  %i = phi i16 [ {start}, %b0 ], [ %next, %b2 ]
  %c = {test}
  br i1 %c, label %b2, label %b3

b2:
  %w = sext i16 %i to i32
  %j = add nsw i32 %w, 8
  %x = mul i32 {from}, 2
  %s = getelementptr inbounds i8, ptr @a, i32 %x
  %v = load i16, ptr %s
  %y = mul i32 {to}, 2
  %d = getelementptr inbounds i8, ptr @a, i32 %y
  store i16 %v, ptr %d
  %next = add nsw i16 %i, {step}
  br label %b1

b3:
  %r = getelementptr i16, ptr @a, i32 %q
  %out = load i16, ptr %r
  %z = sext i16 %out to i32
  ret i32 %z
}}
"
    )
}

const SCROLL_INPUTS: &[&[i128]] = &[&[0, 0], &[1, 3], &[20, 0], &[20, 8], &[20, 27], &[30, 40], &[40, 70]];

/// `a[i] = a[i + 8]` on a 16-bit counter over 32-bit pointers is one forward
/// `llvm.memmove`.
#[test]
fn a_short_counter_scroll_up_is_one_memmove() {
    let after = managed_fill_on(FLAT, &scroll(true), SCROLL_INPUTS);
    assert!(after.contains("llvm.memmove") && after.contains("!llrm.forward"), "{after}");
}

/// `a[i + 8] = a[i]` with `i` falling is one backward `llvm.memmove`.
#[test]
fn a_short_counter_scroll_down_is_one_memmove() {
    let after = managed_fill_on(FLAT, &scroll(false), SCROLL_INPUTS);
    assert!(after.contains("llvm.memmove") && after.contains("!llrm.backward"), "{after}");
}

/// `looped`, rotated by `-ftree-ch`: the test copied before the loop and kept
/// at its latch, the loop entered through a block of its own. The exit takes
/// the counter after its last step.
fn guarded(
    cell: &str,
    bound: &str,
    body: &str,
) -> String {
    let widened = if cell == "i16" { "or i16 %v, 0".to_owned() } else { format!("zext {cell} %v to i16") };
    format!(
        "@buf = global [64 x {cell}] zeroinitializer

{MEMSET}define i16 @f(i16 %n, i16 %q) {{
b0:
  %go = icmp slt i16 0, {bound}
  br i1 %go, label %pre, label %b3

pre:
  br label %b1

b1:
  %i = phi i16 [ 0, %pre ], [ %next, %b1 ]
{body}  %next = add i16 %i, 1
  %c = icmp slt i16 %next, {bound}
  br i1 %c, label %b1, label %b3

b3:
  %e = phi i16 [ 0, %b0 ], [ %next, %b1 ]
  %r = getelementptr [64 x {cell}], ptr @buf, i16 0, i16 %q
  %v = load {cell}, ptr %r
  %w = {widened}
  %x = add i16 %w, %e
  ret i16 %x
}}
"
    )
}

/// A loop tested after its trips and entered behind its own test is one memset
/// too, as the loop the test was copied from was: the copied loop's fills were
/// lost (bench/sieve, -ftree-ch: 12,106 → 16,411 instructions).
#[test]
fn a_guarded_byte_loop_is_one_memset() {
    let body = "  %p = getelementptr [64 x i8], ptr @buf, i16 0, i16 %i\n  store i8 65, ptr %p\n";
    let (text, changed) = fill(&guarded("i8", "%n", body), TRIPS);
    assert!(changed, "{text}");
    assert!(text.contains("call void @llvm.memset.p0.i16(ptr align 1 @buf, i8 65, i16 %"), "{text}");
}

/// A loop of `trips` that stores `first` to `@s`'s first array and `second` to
/// its second, and @f returns cell `%q` of both and the first of the third.
fn two_fills(
    trips: i32,
    first: &str,
    second: &str,
    second_index: &str,
) -> String {
    format!(
        "%S = type {{ [32 x i16], [32 x i16], [32 x i16] }}
@s = global %S zeroinitializer

{MEMSET}define i16 @f(i16 %n, i16 %q) {{
b0:
  br label %b1

b1:
  %i = phi i16 [ 0, %b0 ], [ %next, %b2 ]
  %c = icmp slt i16 %i, {trips}
  br i1 %c, label %b2, label %b3

b2:
  %p = getelementptr inbounds nuw %S, ptr @s, i16 0, i32 0, i16 %i
  store i16 {first}, ptr %p
  %r = getelementptr inbounds nuw %S, ptr @s, i16 0, i32 1, i16 {second_index}
  store i16 {second}, ptr %r
  %next = add nuw nsw i16 %i, 1
  br label %b1

b3:
  %a = getelementptr %S, ptr @s, i16 0, i32 0, i16 %q
  %b = getelementptr %S, ptr @s, i16 0, i32 1, i16 %q
  %v = load i16, ptr %a
  %w = load i16, ptr %b
  %x = add i16 %v, %w
  ret i16 %x
}}
"
    )
}

const CELLS: &[&[i128]] = &[&[0, 0], &[0, 3], &[0, 6], &[0, 7]];

/// Two stores a trip, to arrays that cannot meet, are a memset each by the same
/// trips: lru's `lhead` and `ltail` (a 7-trip loop of two word stores, 42
/// clocks, in the init of a kernel whose gcc and clang spend 8).
#[test]
fn a_loop_of_two_fills_to_apart_bytes_is_a_memset_each() {
    let (text, changed) = fill(&two_fills(30, "-1", "-1", "%i"), CELLS);
    assert!(changed);
    assert!(text.matches("i8 -1, i16 60, i1 false)").count() == 2 && !text.contains("store"), "{text}");
}

/// Fills that may meet keep the loop: 33 trips over 32 cells run the first
/// array into the second's bytes. A word that is no repeated byte keeps its own
/// store, not its neighbour's.
#[test]
fn fills_that_may_meet_are_kept() {
    let (after, changed) = fill(&two_fills(33, "-1", "-1", "%i"), CELLS);
    assert!(!changed, "{after}");
    let (after, _) = fill(&two_fills(30, "-1", "%n", "%i"), CELLS);
    assert!(made(&after) == 1 && after.matches("store").count() == 1, "{after}");
}

/// Seven trips of two word stores are stores enough at -Os: the memsets are no
/// fewer bytes (bench: lru grew 78 bytes in 16-bit code where its loop was 20).
#[test]
fn a_short_loop_of_two_fills_is_kept_where_the_stores_are_no_smaller() {
    let mut module = parsed(&format!("{DOS}{}", two_fills(7, "-1", "0", "%i")));
    let after = idioms(&mut module, true, std::rc::Rc::new(llrm_x86_m16::Dos::default()));
    assert_eq!(made(&after), 0, "{after}");
}

/// lru's init: `lhead` and `ltail` are adjacent arrays of one struct, a loop of
/// `trips` stores `-1` to each.
fn adjacent_fills(trips: i32) -> String {
    format!(
        "%S = type {{ [{trips} x i16], [{trips} x i16] }}
@s = global %S zeroinitializer

{MEMSET}define i16 @f(i16 %n, i16 %q) {{
b0:
  br label %b1

b1:
  %i = phi i16 [ 0, %b0 ], [ %next, %b2 ]
  %c = icmp slt i16 %i, {trips}
  br i1 %c, label %b2, label %b3

b2:
  %p = getelementptr inbounds nuw %S, ptr @s, i16 0, i32 0, i16 %i
  store i16 -1, ptr %p
  %r = getelementptr inbounds nuw %S, ptr @s, i16 0, i32 1, i16 %i
  store i16 -1, ptr %r
  %next = add nuw nsw i16 %i, 1
  br label %b1

b3:
  %a = getelementptr %S, ptr @s, i16 0, i32 0, i16 %q
  %b = getelementptr %S, ptr @s, i16 0, i32 1, i16 %q
  %v = load i16, ptr %a
  %w = load i16, ptr %b
  %x = add i16 %v, %w
  ret i16 %x
}}
"
    )
}

/// lru's 7-trip loop of two word stores to adjacent arrays is a memset each,
/// as the pin makes it, and `Merge` one 28-byte `rep stosl` of the two. Kept as
/// two stores a trip it ran 150 clocks against gcc's 127.
#[test]
fn a_loop_of_two_adjacent_fills_is_one_memset_of_both() {
    let before = parsed(&format!("{DOS}{}", adjacent_fills(7)));
    let mut module = before.clone();
    let each = idioms(&mut module, false, std::rc::Rc::new(Tuned::default()));
    assert_eq!(made(&each), 2, "{each}");
    let after = crate::testing::managed(&mut module, crate::mergestores::Merge { size: false, widen: true });
    assert_eq!(made(&after), 1, "{after}");
    assert!(after.contains("i8 -1, i16 28, i1 false)") && !after.contains("store"), "{after}");
    assert_eq!(results(&module, CELLS), results(&before, CELLS), "{after}");
}

/// Streams with a gap between them are two memsets, not one over the gap.
#[test]
fn a_loop_of_two_fills_with_a_gap_is_not_one_memset() {
    let (text, changed) = fill(&two_fills(30, "-1", "-1", "%i"), CELLS);
    assert!(changed && text.matches("call void @llvm.memset").count() == 2, "{text}");
}

/// A loop of `undef` byte stores is a memset of `undef`, not poison
/// (`isBytewiseValue` answers `UndefValue`). A guard: it also passes with
/// `byte_operand` giving poison, so the arm is reached another way.
#[test]
fn a_loop_of_undef_bytes_is_a_memset_of_undef() {
    let body = "  %p = getelementptr [64 x i8], ptr @buf, i16 0, i16 %i\n  store i8 undef, ptr %p\n";
    let (text, changed) = fill(&looped("i8", "%n", body, "%e"), TRIPS);
    assert!(changed);
    assert!(text.contains("call void @llvm.memset.p0.i16(ptr align 1 @buf, i8 undef, i16 %, i1 false)"), "{text}");
}

/// `buf[i + 7] = buf[i]` for `i` falling from `n - 1` (idiom_edges.c's
/// `bytes_down`), the cells `body` addresses. Seven bytes apart and read
/// before they are written: a backward `llvm.memmove`. The alias query's
/// answer for two accesses off one index (apart: a constant 7 > the cell) is
/// about one trip; across trips the ranges overlap, and a `memcpy` copies them
/// forward through each other.
fn bytes_down(
    body: &str,
    start: &str,
) -> String {
    format!(
        "@buf = global [140 x i8] zeroinitializer

{MEMSET}define i16 @f(i16 %n, i16 %q) {{
b0:
  %s = sub i16 %n, 1
  br label %b1

b1:
  %i = phi i16 [ {start}, %b0 ], [ %next, %b2 ]
  %c = icmp sge i16 %i, 0
  br i1 %c, label %b2, label %b3

b2:
{body}  %next = sub i16 %i, 1
  br label %b1

b3:
  %r = getelementptr i8, ptr @buf, i16 %q
  %v = load i8, ptr %r
  %w = zext i8 %v to i16
  ret i16 %w
}}
"
    )
}

#[test]
fn a_falling_byte_copy_seven_apart_is_never_a_memcpy_whatever_its_addresses_look_like() {
    const INPUTS: &[&[i128]] = &[&[0, 0], &[1, 7], &[17, 20], &[17, 3], &[30, 29]];
    for body in [
        "  %p = getelementptr i8, ptr @buf, i16 %i\n  %x = load i8, ptr %p\n  %j = add i16 %i, 7\n  %d = getelementptr i8, ptr @buf, i16 %j\n  store i8 %x, ptr %d\n",
        "  %p = getelementptr i8, ptr @buf, i16 %i\n  %x = load i8, ptr %p\n  %k = getelementptr i8, ptr @buf, i16 %i\n  %d = getelementptr i8, ptr %k, i16 7\n  store i8 %x, ptr %d\n",
    ] {
        // A count only the call knows, and a constant one.
        for start in ["%s", "16"] {
            let after = managed_fill(&bytes_down(body, start), INPUTS);
            assert!(!after.contains("llvm.memcpy"), "{start}\n{after}");
            assert!(!after.contains("llvm.memmove") || after.contains("!llrm.backward"), "{start}\n{after}");
        }
    }
}

/// `screen[i + 80] = screen[i]` for `i` falling from `n - 1` (bench/scroll's
/// scroll back down) on words.
fn words_down(
    body: &str,
    start: &str,
) -> String {
    format!(
        "@buf = global [2000 x i16] zeroinitializer

{MEMSET}define i16 @f(i16 %n, i16 %q) {{
b0:
  %s = sub i16 %n, 1
  br label %b1

b1:
  %i = phi i16 [ {start}, %b0 ], [ %next, %b2 ]
  %c = icmp sge i16 %i, 0
  br i1 %c, label %b2, label %b3

b2:
{body}  %next = sub i16 %i, 1
  br label %b1

b3:
  %r = getelementptr i16, ptr @buf, i16 %q
  %v = load i16, ptr %r
  ret i16 %v
}}
"
    )
}

#[test]
fn a_falling_word_copy_eighty_cells_up_is_never_a_memcpy_whatever_its_addresses_look_like() {
    const INPUTS: &[&[i128]] = &[&[0, 0], &[1, 80], &[100, 150], &[100, 3], &[1920, 1999]];
    for body in [
        "  %p = getelementptr i16, ptr @buf, i16 %i\n  %x = load i16, ptr %p\n  %j = add i16 %i, 80\n  %d = getelementptr i16, ptr @buf, i16 %j\n  store i16 %x, ptr %d\n",
        "  %p = getelementptr i16, ptr @buf, i16 %i\n  %x = load i16, ptr %p\n  %k = getelementptr i16, ptr @buf, i16 %i\n  %d = getelementptr i8, ptr %k, i16 160\n  store i16 %x, ptr %d\n",
    ] {
        for start in ["%s", "1919"] {
            let after = managed_fill(&words_down(body, start), INPUTS);
            assert!(!after.contains("llvm.memcpy"), "{start}\n{after}");
            assert!(!after.contains("llvm.memmove") || after.contains("!llrm.backward"), "{start}\n{after}");
        }
    }
}

/// A word fill made by this module carries the stores' alignment (the ABI one
/// where a store states none) on the memset's destination: without it the
/// backend filled by bytes (`rep stosb` of 202, particle nib -O2, +2424 clocks
/// over `rep stosw`).
#[test]
fn a_word_fill_keeps_the_alignment_of_its_stores() {
    let text = "@z = global [101 x i16] zeroinitializer

define void @f() {
b0:
  br label %b1

b1:
  %i = phi i16 [ 0, %b0 ], [ %next, %b1 ]
  %p = getelementptr [101 x i16], ptr @z, i16 0, i16 %i
  store i16 0, ptr %p
  %next = add nuw nsw i16 %i, 1
  %done = icmp eq i16 %next, 101
  br i1 %done, label %b2, label %b1

b2:
  ret void
}
";
    let after = managed_fill(text, &[&[]]);
    assert!(after.contains("llvm.memset"), "{after}");
    assert!(after.contains("@llvm.memset.p0.i16(ptr align 2 "), "{after}");
}

const TWO_BYTE_ARRAYS: &str = "@a = global [8 x i8] zeroinitializer
@b = global [8 x i8] zeroinitializer

define void @f() {
b0:
  br label %b1

b1:
  %i = phi i32 [ 0, %b0 ], [ %next, %b1 ]
  %p = getelementptr [8 x i8], ptr @a, i32 0, i32 %i
  store i8 0, ptr %p
  %q = getelementptr [8 x i8], ptr @b, i32 0, i32 %i
  store i8 7, ptr %q
  %next = add nuw nsw i32 %i, 1
  %done = icmp eq i32 %next, 8
  br i1 %done, label %b2, label %b1

b2:
  ret void
}
";

/// lru -Os at m32 (no segment setup, no clock price) took the pin's memsets
/// the loop was smaller than: five inline fills, +38 B over keeping the loop
/// (815 against 777). A fill is taken when its stores are fewer bytes than the
/// loop.
#[test]
fn a_fill_stored_inline_is_taken_only_when_its_stores_are_fewer_bytes_than_the_loop() {
    let sized = |store_immediate: i64| {
        let costs = crate::profit::OperationCosts {
            fill: 12,
            store: 6,
            store_immediate,
            add: 4,
            branch: 2,
            ..Default::default()
        };
        let machine = crate::testing::Tuned { sizes: costs, ..Default::default() };
        let mut module = parsed(&format!("target datalayout = \"e-p:32:32-i64:32-n8:16:32\"\n{TWO_BYTE_ARRAYS}"));
        let mut pass = LoopIdiom::new();
        pass.for_size = true;
        idioms(&mut module, pass.for_size, std::rc::Rc::new(machine))
    };
    let (cheap, dear) = (sized(1), sized(10));
    assert!(cheap.contains("call void @llvm.memset"), "stores under the loop's bytes: the memsets\n{cheap}");
    assert!(!dear.contains("call void @llvm.memset"), "stores over the loop's bytes: the loop\n{dear}");
}

const SMALL_INIT_LOOP: &str = "@a = global [3 x i16] zeroinitializer
@b = global [3 x i16] zeroinitializer
@c = global [3 x i16] zeroinitializer
@d = global [3 x i32] zeroinitializer

define void @f() {
b0:
  br label %b1

b1:
  %i = phi i16 [ 0, %b0 ], [ %next, %b1 ]
  %pa = getelementptr [3 x i16], ptr @a, i16 0, i16 %i
  store i16 0, ptr %pa
  %pb = getelementptr [3 x i16], ptr @b, i16 0, i16 %i
  store i16 -1, ptr %pb
  %pc = getelementptr [3 x i16], ptr @c, i16 0, i16 %i
  store i16 -1, ptr %pc
  %pd = getelementptr [3 x i32], ptr @d, i16 0, i16 %i
  store i32 0, ptr %pd
  %next = add nuw nsw i16 %i, 1
  %done = icmp eq i16 %next, 3
  br i1 %done, label %b2, label %b1

b2:
  ret void
}
";

/// lru's init loops (three trips of four stores to four small objects) stayed
/// loops at m16 -O2: the model priced each fill as `rep stos` (17 clocks and 4
/// a dword), 128 against the loop's 54, while the backend stores a fill of up
/// to `MaxStoresPerMemset` stores inline, as main did (+24 clocks, +19
/// instructions, +5 memory operands over main on lru c).
#[test]
fn a_small_fill_the_backend_stores_inline_is_priced_as_those_stores() {
    let mut module = parsed(&format!("{DOS}{SMALL_INIT_LOOP}"));
    let machine = std::rc::Rc::new(llrm_x86_m16::Dos::default());
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(LoopIdiom::new());
    manager.run_module(&mut module, machine).unwrap();
    let after = printed(&module);
    assert!(after.matches("call void @llvm.memset").count() == 4, "{after}");
}

const ZEROED_NEST: &str = "@a = global [8 x [8 x i16]] zeroinitializer
define void @f() {
b0:
  br label %o
o:
  %i = phi i16 [ 0, %b0 ], [ %in, %ol ]
  br label %j
j:
  %jj = phi i16 [ 0, %o ], [ %jn, %j ]
  %p = getelementptr [8 x [8 x i16]], ptr @a, i16 0, i16 %i, i16 %jj
  store i16 0, ptr %p
  %jn = add nuw nsw i16 %jj, 1
  %jd = icmp eq i16 %jn, 8
  br i1 %jd, label %ol, label %j
ol:
  %in = add nuw nsw i16 %i, 1
  %id = icmp eq i16 %in, 8
  br i1 %id, label %b2, label %o
b2:
  ret void
}
";

/// The same nest whose inner loop also sums, and the sum is returned.
const LIVE_NEST: &str = "@a = global [8 x [8 x i16]] zeroinitializer
define i16 @f() {
b0:
  br label %o
o:
  %i = phi i16 [ 0, %b0 ], [ %in, %ol ]
  %s0 = phi i16 [ 0, %b0 ], [ %s1, %ol ]
  br label %j
j:
  %jj = phi i16 [ 0, %o ], [ %jn, %j ]
  %s = phi i16 [ %s0, %o ], [ %sn, %j ]
  %p = getelementptr [8 x [8 x i16]], ptr @a, i16 0, i16 %i, i16 %jj
  store i16 0, ptr %p
  %sn = add i16 %s, 1
  %jn = add nuw nsw i16 %jj, 1
  %jd = icmp eq i16 %jn, 8
  br i1 %jd, label %ol, label %j
ol:
  %s1 = phi i16 [ %sn, %j ]
  %in = add nuw nsw i16 %i, 1
  %id = icmp eq i16 %in, 8
  br i1 %id, label %b2, label %o
b2:
  %r = phi i16 [ %s1, %ol ]
  ret i16 %r
}
";

fn through_the_loop_passes(text: &str) -> String {
    let mut module = parsed(&format!("{DOS}{text}"));
    let machine = std::rc::Rc::new(llrm_x86_m16::Dos::default());
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(LoopIdiom::new());
    manager.add(AfterDeletion { deletion: crate::loopdeletion::LoopDeletion, idiom: LoopIdiom::new() });
    manager.run_module(&mut module, machine).unwrap();
    printed(&module)
}

/// matmul nib -O2: the zero loops of an 8 by 8 array were eight memsets of a
/// row in a loop (+135 clocks, +52 instructions, +73 memory operands over one
/// memset of the array). The pin's loop pass manager deletes the inner loop the
/// idiom made dead before it visits the parent, which then holds a memset in a
/// loop and promotes it (`processLoopMemSet`). At speed on the 486 the nest's
/// row is inline dword stores against `rep stosd`'s 4 a dword: 144 clocks for
/// the nest and 145 for the array, 36 bytes fewer, which pays at 1 clock = 2 B.
/// Not measured on matmul nib -O2 since the loop passes see the intrinsic they
/// declared (#6534): the nest is one memset.
#[test]
fn a_nest_of_zero_stores_is_one_memset_once_the_inner_loop_is_deleted() {
    let after = through_the_loop_passes(ZEROED_NEST);
    assert!(after.contains("i8 0, i16 128"), "{after}");
}

/// A loop left on its first iteration loses its backedge, and the idiom pass
/// finds nothing after it: the slot reported what the idiom pass did, no
/// change. The manager checks the report.
#[test]
fn a_backedge_broken_before_an_idle_idiom_run_is_reported_as_a_change() {
    let after = through_the_loop_passes(
        "@g = global i16 0

define i16 @f(i16 %x) {
b0:
  br label %loop

loop:
  %i = phi i16 [ 0, %b0 ], [ %next, %latch ]
  store volatile i16 %x, ptr @g
  %c = icmp eq i16 %i, 0
  br i1 %c, label %out, label %latch

latch:
  %next = add i16 %i, 1
  br label %loop

out:
  ret i16 %x
}
",
    );
    assert!(after.contains("unreachable"), "premise: the latch no longer jumps back:\n{after}");
}

/// An inner loop that computes something the function returns is not dead: it
/// stays, and so does the outer loop.
#[test]
fn a_nest_whose_inner_loop_is_live_stays_a_nest() {
    let after = through_the_loop_passes(LIVE_NEST);
    assert!(after.contains("phi"), "{after}");
    assert!(!after.contains("ret i16 poison"), "{after}");
}

/// lru at m32 -O1: a fill of fewer bytes and more clocks than its loop (-32 B
/// for +21 clocks) was taken. A target that prices its fills and has no rate
/// keeps the loop unless neither bytes nor clocks grow.
#[test]
fn a_priced_fill_with_no_rate_is_taken_only_if_neither_metric_grows() {
    let after = |fill_clocks: i64, sized: bool| {
        let clocks = crate::profit::OperationCosts {
            fill: fill_clocks,
            fill_cell: 0,
            store: 1,
            store_immediate: 1,
            add: 1,
            branch: 3,
            ..Default::default()
        };
        let bytes = crate::profit::OperationCosts {
            fill: 8,
            fill_cell: 0,
            store: 6,
            store_immediate: 6,
            add: 4,
            branch: 2,
            ..Default::default()
        };
        let machine = crate::testing::Tuned {
            costs: clocks,
            sizes: bytes,
            price_fills: true,
            rep_fills: true,
            ..Default::default()
        };
        let mut module = parsed(&format!("target datalayout = \"e-p:32:32-i64:32-n8:16:32\"\n{TWO_BYTE_ARRAYS}"));
        let mut pass = LoopIdiom::new();
        pass.for_size = sized;
        idioms(&mut module, pass.for_size, std::rc::Rc::new(machine)).matches("call void @llvm.memset").count()
    };
    assert_eq!(after(30, false), 0, "the fills take more clocks than the loop: the loop stays");
    assert_eq!(after(2, false), 2, "fewer bytes and fewer clocks: both are fills");
}

/// A nest whose inner loop became a memset is one memset, as the pin makes it,
/// on a target that weighs its fills too: priced against 64 stored rows, m32
/// fill_nest -O2 kept a loop of dword stores for a `memset` of 4096 (+177 B).
#[test]
fn a_nest_of_one_fill_is_one_memset_however_dear() {
    let clocks = crate::profit::OperationCosts { fill: 200, store: 1, store_immediate: 1, ..Default::default() };
    let machine = crate::testing::Tuned { costs: clocks, price_fills: true, ..Default::default() };
    let mut module = parsed(&format!("{DOS}{ZEROED_NEST}"));
    let mut manager = llrm_mir::passes::PassManager::default();
    manager.add(LoopIdiom::new());
    manager.add(AfterDeletion { deletion: crate::loopdeletion::LoopDeletion, idiom: LoopIdiom::new() });
    manager.run_module(&mut module, std::rc::Rc::new(machine)).unwrap();
    let after = printed(&module);
    assert!(after.contains("i8 0, i16 128"), "{after}");
}

/// matmul nib -O2: the row-zeroing nest priced its trip at two branches (a
/// conditional and the jump back) where the code has one `jne`, so its loop
/// looked 40 clocks dearer than it ran and a `rep stosd` of 145 clocks replaced
/// a 96-clock loop (+289 clocks for -47 bytes). A jump to the next block is
/// free in a trip.
#[test]
fn a_loop_trip_is_priced_at_its_conditional_branch_only() {
    let jumped = TWO_BYTE_ARRAYS
        .replace("  %next = add", "  br label %step\n\nstep:\n  %next = add")
        .replace("%next, %b1", "%next, %step");
    let fills = |fill: i64| {
        let clocks = crate::profit::OperationCosts {
            fill,
            fill_cell: 0,
            store: 1,
            store_immediate: 1,
            add: 1,
            branch: 3,
            ..Default::default()
        };
        let machine = Tuned { costs: clocks, price_fills: true, rep_fills: true, ..Tuned::default() };
        let sizes = crate::profit::OperationCosts { fill: 1, store: 2, store_immediate: 2, ..Default::default() };
        made(&idioms(&mut parsed(&format!("{DOS}{jumped}")), false, std::rc::Rc::new(Tuned { sizes, ..machine })))
    };
    // The loop is 8 trips of 6 clocks: the branch 3, the step 1, two stores.
    assert_eq!(fills(24), 2, "two fills of the loop's 48 clocks are taken");
    assert_eq!(fills(25), 0, "two of 50 are not");
}

/// A loop of a known count that zeroes one array and numbers another.
fn mixed_loop() -> String {
    format!(
        "@zero = global [64 x i16] zeroinitializer
@seq = global [64 x i16] zeroinitializer

{MEMSET}define i16 @f(i16 %q) {{
b0:
  br label %b1

b1:
  %i = phi i16 [ 0, %b0 ], [ %next, %b2 ]
  %c = icmp slt i16 %i, 6
  br i1 %c, label %b2, label %b3

b2:
  %p = getelementptr inbounds [64 x i16], ptr @zero, i16 0, i16 %i
  store i16 0, ptr %p
  %s = getelementptr inbounds [64 x i16], ptr @seq, i16 0, i16 %i
  store i16 %i, ptr %s
  %next = add i16 %i, 1
  br label %b1

b3:
  %r = getelementptr [64 x i16], ptr @seq, i16 0, i16 %q
  %v = load i16, ptr %r
  %z = getelementptr [64 x i16], ptr @zero, i16 0, i16 %q
  %w = load i16, ptr %z
  %x = add i16 %v, %w
  ret i16 %x
}}
"
    )
}

/// The same loop reading the cells it zeroes.
fn reading_loop() -> String {
    format!(
        "@zero = global [64 x i16] zeroinitializer

{MEMSET}define i16 @f(i16 %q) {{
b0:
  br label %b1

b1:
  %i = phi i16 [ 0, %b0 ], [ %next, %b2 ]
  %a = phi i16 [ 0, %b0 ], [ %b, %b2 ]
  %c = icmp slt i16 %i, 6
  br i1 %c, label %b2, label %b3

b2:
  %p = getelementptr inbounds [64 x i16], ptr @zero, i16 0, i16 %i
  store i16 0, ptr %p
  %t = getelementptr inbounds [64 x i16], ptr @zero, i16 0, i16 %q
  %l = load i16, ptr %t
  %b = add i16 %a, %l
  %next = add i16 %i, 1
  br label %b1

b3:
  ret i16 %a
}}
"
    )
}

/// `fill`, on a machine whose constant memset is stores of `memset_store`
/// bytes; 0: the string instruction.
fn fill_priced(
    memset_store: i64,
    text: &str,
    inputs: &[&[i128]],
) -> (String, bool) {
    let clocks = crate::profit::OperationCosts {
        store: 1,
        store_immediate: 1,
        fill: 10,
        fill_cell: 1,
        memset_store,
        ..Default::default()
    };
    let after =
        managed_fill_by(DOS, text, inputs, Tuned { costs: clocks, rep_fills: memset_store == 0, ..Default::default() });
    let changed = made(&after) > 0;
    (after, changed)
}

/// Where the loop stays rolled, a memset replaces one store: x86-16 nbody_fixed
/// -O2 took two `rep stosd` setups for two stores and grew 7 bytes.
#[test]
fn a_fill_that_would_not_shrink_the_loop_that_stays_is_kept() {
    let (after, changed) = fill_priced(0, &mixed_loop(), &[&[0], &[3], &[5], &[9]]);
    assert!(!changed && !after.contains("call void @llvm.memset"), "{after}");
}

/// Where a few trips are unrolled and a memset is wide stores, it replaces
/// them all.
#[test]
fn a_fill_of_a_target_that_unrolls_its_trips_is_a_memset_ahead_of_the_loop() {
    let (after, changed) = fill_priced(16, &mixed_loop(), &[&[0], &[3], &[5], &[9]]);
    assert!(
        changed && after.contains("call void @llvm.memset.p0.i16(ptr align 2 @zero, i8 0, i16 12, i1 false)"),
        "{after}"
    );
}

/// The fill and the other access share an object: hoisting the memset would
/// change what the loop's load reads.
#[test]
fn a_fill_in_a_loop_that_reads_its_object_is_kept() {
    let (after, changed) = fill_priced(16, &reading_loop(), &[&[0], &[3], &[5]]);
    assert!(!changed, "{after}");
}

/// A fill beside a computed store leaves the loop, so it pays by its own cells
/// against the stores it takes from the trips: 60 of them buy a string
/// instruction, 6 do not. At -Os a loop and a fill are never fewer bytes.
#[test]
fn a_fill_beside_a_computed_store_pays_by_its_trips() {
    let text = |trips: i32| mixed_loop().replace("icmp slt i16 %i, 6", &format!("icmp slt i16 %i, {trips}"));
    let filled = |trips: i32| made(&fill_priced(0, &text(trips), &[&[0], &[5], &[59], &[63]]).0);
    assert_eq!((filled(60), filled(6)), (1, 0));
    let mut module = parsed(&format!("{DOS}{}", text(60)));
    assert_eq!(made(&idioms(&mut module, true, std::rc::Rc::new(llrm_x86_m16::Dos::default()))), 0);
}

/// Without a trip count a target that does not weigh its fills makes one, as
/// the pin does: the zeros of `a[i] = 0; b[i] = i;` over `n` cells were priced
/// at ten and stayed in the loop at x86-64 -O2. Where bytes are weighed (m16)
/// they decide, and the loop that stays and a fill are more.
#[test]
fn a_fill_of_unknown_length_beside_a_computed_store_is_made() {
    let text = mixed_loop().replace("icmp slt i16 %i, 6", "icmp slt i16 %i, %q");
    let (after, _) = fill_priced(0, &text, &[&[0], &[3], &[9], &[60]]);
    assert_eq!(made(&after), 1, "{after}");
    let mut module = parsed(&format!("{DOS}{text}"));
    assert_eq!(made(&idioms(&mut module, false, std::rc::Rc::new(llrm_x86_m16::Dos::default()))), 0);
}

/// A loop that zeroes `length` bytes a trip by a memset, clears one array and
/// numbers another.
fn mixed_rows(length: &str) -> String {
    let body = format!(
        "  %at = mul i16 %i, {length}
  %p = getelementptr inbounds i8, ptr @rows, i16 %at
  call void @llvm.memset.p0.i16(ptr %p, i8 0, i16 {length}, i1 false)
  %s = getelementptr inbounds [8 x i16], ptr @seq, i16 0, i16 %i
  store i16 %i, ptr %s
  %z = getelementptr inbounds [8 x i16], ptr @flags, i16 0, i16 %i
  store i16 0, ptr %z
"
    );
    let globals = "@rows = global [64 x i8] zeroinitializer\n".to_owned()
        + "@seq = global [8 x i16] zeroinitializer\n@flags = global [8 x i16] zeroinitializer\n";
    format!("{globals}{}", looped("i16", "6", &body, "0"))
}

/// The memsets of a loop, one a trip of a length only the run knows, were
/// priced at one byte each and kept in a loop that also stores what it
/// computes.
#[test]
fn a_promoted_memset_of_unknown_length_is_not_priced() {
    let clocks = crate::profit::OperationCosts { fill: 100, store: 1, store_immediate: 1, ..Default::default() };
    let machine = Tuned { costs: clocks, rep_fills: true, ..Tuned::default() };
    let after = idioms(&mut parsed(&format!("{DOS}{}", mixed_rows("%n"))), false, std::rc::Rc::new(machine));
    assert!(after.contains("call void @llvm.memset.p0.i16(ptr @rows, i8 0"), "one memset of six rows\n{after}");
}

/// A memset the loop makes, moved out of it, adds no bytes, whatever else the
/// loop stores: under -Os it was kept beside a computed store.
#[test]
fn a_promoted_memset_beside_a_computed_store_is_made_under_size() {
    let after =
        idioms(&mut parsed(&format!("{DOS}{}", mixed_rows("8"))), true, std::rc::Rc::new(llrm_x86_m16::Dos::default()));
    assert!(
        after.contains("call void @llvm.memset.p0.i16(ptr @rows, i8 0, i16 48, i1 false)"),
        "one memset of six rows\n{after}"
    );
}

/// A loop that is only a fill is one at m16 -Os whatever its trips: its body
/// goes, and the counter with it. Refused by its price, 5 of 244 programs grew.
#[test]
fn a_loop_that_is_only_a_fill_is_one_under_size() {
    for (bound, value) in ["3", "40", "%n"].into_iter().flat_map(|bound| [(bound, 0), (bound, 7)]) {
        let body =
            format!("  %p = getelementptr inbounds [64 x i16], ptr @buf, i16 0, i16 %i\n  store i16 {value}, ptr %p\n");
        let mut module = parsed(&format!("{DOS}{}", looped("i16", bound, &body, "0")));
        let after = idioms(&mut module, true, std::rc::Rc::new(llrm_x86_m16::Dos::default()));
        assert_eq!(made(&after), 1, "{bound} trips of {value}\n{after}");
    }
}

/// The word fill isel makes itself at speed is one at -Os too: left a loop, m32
/// scroll -Os kept a blanked row that a later copy overwrites (+32 B).
#[test]
fn a_pattern_isel_fills_at_speed_is_filled_under_size() {
    let body = "  %p = getelementptr inbounds [64 x i16], ptr @buf, i16 0, i16 %i\n  store i16 1824, ptr %p\n";
    let mut module = parsed(&format!("{DOS}{}", looped("i16", "40", body, "0")));
    let after = idioms(&mut module, true, std::rc::Rc::new(Tuned { fills_pattern_at_speed: true, ..Tuned::default() }));
    assert!(after.contains("call void @llvm.experimental.memset.pattern"), "{after}");
}

/// A string copy is as many bytes whatever it copies: counted by the cell, z80
/// -Os kept six copy loops of a run-time length (idioms.c +202 B).
#[test]
fn a_string_copys_bytes_do_not_grow_with_its_length() {
    let text = format!("{DOS}{}", copying(&cells("@b", "@a", "0"), false));
    // z80's table: one unit an operation, a cell too.
    assert_eq!(made(&idioms(&mut parsed(&text), true, std::rc::Rc::new(Tuned::default()))), 1);
}

/// A copy of a run-time length is `rep movs` with its count and odd bytes at
/// m16, more bytes than the loop: at -Os it stays one there. A target that does
/// not weigh strings takes it, as the pin does. At speed the length may be any:
/// priced at ten trips, copy_idioms.c -O2 ran a word a trip.
#[test]
fn a_copy_of_unknown_length_is_priced_only_under_size_where_the_target_weighs_strings() {
    let copied = |down: bool, size: bool, machine: std::rc::Rc<dyn Machine>| {
        let text = format!("{DOS}{}", copying(&cells("@b", "@a", "0"), down));
        made(&idioms(&mut parsed(&text), size, machine))
    };
    let kinds = [(false, false), (true, false), (false, true)];
    assert_eq!(kinds.map(|(down, size)| copied(down, size, std::rc::Rc::new(llrm_x86_m16::Dos::default()))), [1, 1, 0]);
    assert_eq!(kinds.map(|(down, _)| copied(down, false, std::rc::Rc::new(Tuned::default()))), [1, 1, 1]);
    // Beside a fill it is priced: two string instructions are 45 bytes for the
    // loop's 20 (copy_idioms.c `two_stores`).
    let body = "  %e = getelementptr inbounds [64 x i16], ptr @c, i16 0, i16 %i\n  store i16 0, ptr %e\n";
    let text = format!("@c = global [64 x i16] zeroinitializer\n{}", copying(&(cells("@b", "@a", "0") + body), false));
    let mut module = parsed(&format!("{DOS}{text}"));
    assert_eq!(made(&idioms(&mut module, false, std::rc::Rc::new(llrm_x86_m16::Dos::default()))), 0);
}

/// A word fill of a run-time length was priced at ten trips and stayed a loop
/// at m16 -O2 (pattern_fill.bas: 609 instructions for 100 words, 12 as the
/// fill). One of a known length is priced.
#[test]
fn a_word_fill_of_unknown_length_is_taken_at_speed_however_dear() {
    let filled = |bound: &str| {
        let body = "  %p = getelementptr inbounds [64 x i16], ptr @buf, i16 0, i16 %i\n  store i16 4660, ptr %p\n";
        let clocks = crate::profit::OperationCosts { fill: 1000, store: 1, store_immediate: 1, ..Default::default() };
        let machine = Tuned { costs: clocks, price_fills: true, fills_pattern_at_speed: true, ..Tuned::default() };
        let mut module = parsed(&format!("{DOS}{}", looped("i16", bound, body, "0")));
        idioms(&mut module, false, std::rc::Rc::new(machine)).contains("call void @llvm.experimental.memset.pattern")
    };
    assert_eq!((filled("%n"), filled("4")), (true, false));
}

/// Each store was judged alone, its own width taken for all of them: the dword
/// array of a loop that zeroes three word arrays too stayed a loop at m16 -O2.
#[test]
fn the_fills_of_a_loop_are_taken_together() {
    let store = |name: &str, ty: &str| {
        format!(
            "  %p{name} = getelementptr inbounds [3 x {ty}], ptr @{name}, i16 0, i16 %i\n  store {ty} 0, ptr %p{name}\n"
        )
    };
    let body = store("c", "i32") + &store("a", "i16") + &store("b", "i16") + &store("d", "i16");
    let arrays = ["a", "b", "d"].map(|name| format!("@{name} = global [3 x i16] zeroinitializer\n")).concat();
    let text = format!("@c = global [3 x i32] zeroinitializer\n{arrays}{}", looped("i16", "3", &body, "0"));
    let clocks = crate::profit::OperationCosts {
        fill: 100,
        store: 1,
        store_immediate: 1,
        add: 1,
        branch: 4,
        memset_store: 4,
        ..Default::default()
    };
    let machine = Tuned { costs: clocks.clone(), sizes: clocks, price_fills: true, ..Tuned::default() };
    let after = idioms(&mut parsed(&format!("{DOS}{text}")), false, std::rc::Rc::new(machine));
    assert_eq!(made(&after), 4, "{after}");
}

/// On a target that does not weigh its fills, a zero fill made unasked took the
/// loop's short pattern fill with it: 100 clocks for a three-trip loop of 24.
#[test]
fn a_pattern_beside_a_fill_made_unasked_is_still_priced() {
    let store = |name: &str, value: i64| {
        format!(
            "  %p{name} = getelementptr inbounds [3 x i32], ptr @{name}, i16 0, i16 %i\n  store i32 {value}, ptr %p{name}\n"
        )
    };
    let arrays = ["a", "b"].map(|name| format!("@{name} = global [3 x i32] zeroinitializer\n")).concat();
    let after = |body: String| {
        let clocks = crate::profit::OperationCosts {
            fill: 100,
            store: 1,
            store_immediate: 1,
            add: 1,
            branch: 4,
            ..Default::default()
        };
        let machine = Tuned { costs: clocks, fills_pattern_at_speed: true, ..Tuned::default() };
        let text = format!("{DOS}{arrays}{}", looped("i16", "3", &body, "0"));
        let after = idioms(&mut parsed(&text), false, std::rc::Rc::new(machine));
        (after.contains("call void @llvm.memset."), after.contains("call void @llvm.experimental.memset.pattern"))
    };
    let (zero, pattern) = (store("a", 0), store("b", 305419896));
    assert_eq!(after(zero.clone() + &pattern), (true, false));
    assert_eq!(after(pattern + &zero), (true, false));
}

/// The pass asked BasicAA alone, which cannot tell an argument from a private
/// global whose address is never taken (`GlobalsAA` can): two such copies of a
/// known length stayed loops at x86-64 -Os, 20 bytes over the pin's copies.
#[test]
fn a_copy_from_an_argument_to_a_private_global_is_one_memcpy() {
    use llrm_analysis::manager::GlobalsModRefAnalysis;
    let copied = |linkage: &str| {
        let text = format!(
            "{DOS}@g = {linkage} [64 x i8] zeroinitializer

define void @f(ptr %p) {{
b0:
  br label %b1

b1:
  %i = phi i16 [ 0, %b0 ], [ %next, %b1 ]
  %s = getelementptr inbounds i8, ptr %p, i16 %i
  %v = load i8, ptr %s
  %d = getelementptr inbounds [64 x i8], ptr @g, i16 0, i16 %i
  store i8 %v, ptr %d
  %next = add nuw nsw i16 %i, 1
  %c = icmp ult i16 %next, 64
  br i1 %c, label %b1, label %b2

b2:
  ret void
}}
"
        );
        let mut module = parsed(&text);
        let mut manager = PassManager::default();
        manager.require_cached::<GlobalsModRefAnalysis>();
        manager.compute::<GlobalsModRefAnalysis>();
        manager.add(crate::loopsimplify::LoopSimplify);
        manager.add(crate::lcssa::LoopClosedSSA);
        manager.add(crate::looprotate::LoopRotate { duplicate_headers: true, size: false, check_exit_count: false });
        manager.add(LoopIdiom::new());
        manager.run_module(&mut module, std::rc::Rc::new(Tuned::default())).unwrap();
        printed(&module).contains("call void @llvm.memcpy")
    };
    assert_eq!((copied("internal global"), copied("global")), (true, false));
}

/// A loop's copy is made ahead of its fill: after it, the shared length held
/// the register the copy's source needs, and at x86-32 -Os memory_expansion.c
/// saved one register more in 15 functions (+60 B).
#[test]
fn the_copy_of_a_loop_is_made_ahead_of_its_fill() {
    let body = "  %e = getelementptr inbounds [64 x i16], ptr @c, i16 0, i16 %i\n  store i16 0, ptr %e\n";
    let text = format!(
        "{DOS}@c = global [64 x i16] zeroinitializer\n{}",
        copying(&(cells("@b", "@a", "0") + body), false)
    );
    for size in [false, true] {
        let after = idioms(&mut parsed(&text), size, std::rc::Rc::new(Tuned::default()));
        let at = |callee: &str| after.find(&format!("call void @llvm.{callee}.")).expect("made");
        assert!(at("memcpy") < at("memset"), "{after}");
    }
}

/// arm64 did not state its library's `memcpy`, so at -O2 a copy of 64 bytes was
/// priced as an inline string against its loop, and stayed one: 44 bytes for
/// the 28 of the copy.
#[test]
fn a_short_copy_on_arm64_is_one_memcpy() {
    let text = "define void @f(ptr noalias %d, ptr noalias %s) {
b0:
  br label %b1

b1:
  %i = phi i64 [ 0, %b0 ], [ %next, %b1 ]
  %from = getelementptr inbounds i16, ptr %s, i64 %i
  %v = load i16, ptr %from
  %to = getelementptr inbounds i16, ptr %d, i64 %i
  store i16 %v, ptr %to
  %next = add nuw nsw i64 %i, 1
  %c = icmp ult i64 %next, 32
  br i1 %c, label %b1, label %b2

b2:
  ret void
}
";
    let machine = llrm_arm64::machine::Arm64Machine { platform: llrm_arm64::machine::Platform::Linux };
    let after = idioms(&mut parsed(text), false, std::rc::Rc::new(machine));
    assert!(after.contains("call void @llvm.memcpy"), "{after}");
}
