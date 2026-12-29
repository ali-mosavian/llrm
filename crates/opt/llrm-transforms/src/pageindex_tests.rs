use llrm_mir::interpret::{Val, run};

/// A buffer of 600 bytes filled with its own index, copied `n` bytes to a
/// second, whose last byte copied is the answer. The copy steps two pointers;
/// the lengths below cross the page 0, 1 and 2 boundaries.
const TEXT: &str = "define i16 @f(i16 %n) {
entry:
  %a = alloca [600 x i8]
  %b = alloca [600 x i8]
  br label %fill
fill:
  %i = phi i16 [ 0, %entry ], [ %i2, %fill ]
  %p = getelementptr inbounds i8, ptr %a, i16 %i
  %v = trunc i16 %i to i8
  store i8 %v, ptr %p
  %i2 = add i16 %i, 1
  %c = icmp ult i16 %i2, 600
  br i1 %c, label %fill, label %copy
copy:
  %sp = phi ptr [ %a, %fill ], [ %sp2, %copy ]
  %dp = phi ptr [ %b, %fill ], [ %dp2, %copy ]
  %k = phi i16 [ %n, %fill ], [ %k2, %copy ]
  %x = load i8, ptr %sp
  store i8 %x, ptr %dp
  %sp2 = getelementptr inbounds i8, ptr %sp, i16 1
  %dp2 = getelementptr inbounds i8, ptr %dp, i16 1
  %k2 = sub i16 %k, 1
  %d = icmp ne i16 %k2, 0
  br i1 %d, label %copy, label %done
done:
  %last = getelementptr inbounds i8, ptr %dp, i16 0
  %y = load i8, ptr %last
  %w = zext i8 %y to i16
  %r = add i16 %w, %n
  ret i16 %r
}
";

fn answer(
    module: &llrm_mir::module::Module,
    n: u128,
) -> Val {
    run(module, "f", vec![Val::Int { bits: n, width: 16 }], 100_000).unwrap_or_else(|trap| panic!("{trap:?}"))
}

/// The copy runs as it did across the page boundaries: the index wraps at 256
/// and the bases move on by 256, so the last byte is the same for every length.
#[test]
fn the_walk_by_page_copies_what_the_pointer_walk_copies() {
    let before = llrm_mir::parse::module(TEXT).expect("parses");
    let mut after = before.clone();
    let changed = crate::pageindex::indexed(&mut after, 8).expect("rewrites");
    assert_eq!(changed, vec!["f".to_owned()]);
    assert_eq!(llrm_mir::verify::verify(&after), Vec::<String>::new(), "{}", llrm_mir::print::module(&after));
    let printed = llrm_mir::print::module(&after);
    assert!(printed.contains("phi i8"), "no byte index:\n{printed}");
    assert!(!printed.contains("%sp2"), "the pointer still steps:\n{printed}");
    for n in [1, 2, 255, 256, 257, 300, 511, 512, 513, 599] {
        assert_eq!(answer(&after, n), answer(&before, n), "length {n}");
    }
}

/// A pointer compared with another is read as a value, not only as an address:
/// the loop keeps it.
#[test]
fn a_pointer_that_is_compared_keeps_its_step() {
    let text = "define i8 @g(ptr %s, ptr %e) {
entry:
  br label %loop
loop:
  %p = phi ptr [ %s, %entry ], [ %q, %loop ]
  %x = load i8, ptr %p
  %q = getelementptr inbounds i8, ptr %p, i16 1
  %c = icmp ne ptr %q, %e
  br i1 %c, label %loop, label %done
done:
  ret i8 %x
}
";
    let mut module = llrm_mir::parse::module(text).expect("parses");
    assert_eq!(crate::pageindex::indexed(&mut module, 8).expect("runs"), Vec::<String>::new());
}

/// A loop rotated to read the next byte before it tests (the shape of a
/// `strcmp`) reads the pointer's next value in the latch. The step moved after
/// that read left the pointer unconverted and the loop with its two steps; or
/// read the next byte through the old base after the index wrapped, and the
/// answer differed from the pointer walk's past the first page.
#[test]
fn a_loop_that_reads_the_next_byte_ahead_walks_by_page() {
    let text = "define i16 @f(i16 %n) {
entry:
  %a = alloca [600 x i8]
  %b = alloca [600 x i8]
  br label %fill
fill:
  %i = phi i16 [ 0, %entry ], [ %i2, %fill ]
  %p = getelementptr inbounds i8, ptr %a, i16 %i
  %v = trunc i16 %i to i8
  %o = or i8 %v, 1
  store i8 %o, ptr %p
  %i2 = add i16 %i, 1
  %c = icmp ult i16 %i2, 600
  br i1 %c, label %fill, label %start
start:
  %first = load i8, ptr %a
  br label %copy
copy:
  %sp = phi ptr [ %a, %start ], [ %sq, %copy ]
  %dp = phi ptr [ %b, %start ], [ %dq, %copy ]
  %k = phi i16 [ %n, %start ], [ %k2, %copy ]
  %cur = phi i8 [ %first, %start ], [ %nx, %copy ]
  store i8 %cur, ptr %dp
  %sq = getelementptr inbounds i8, ptr %sp, i16 1
  %nx = load i8, ptr %sq
  %dq = getelementptr inbounds i8, ptr %dp, i16 1
  %k2 = sub i16 %k, 1
  %d = icmp ne i16 %k2, 0
  br i1 %d, label %copy, label %done
done:
  %y = load i8, ptr %dp
  %w = zext i8 %y to i16
  %z = zext i8 %nx to i16
  %r = add i16 %w, %z
  ret i16 %r
}
";
    let before = llrm_mir::parse::module(text).expect("parses");
    let mut after = before.clone();
    let changed = crate::pageindex::indexed(&mut after, 8).expect("rewrites");
    assert_eq!(changed, vec!["f".to_owned()]);
    let printed = llrm_mir::print::module(&after);
    assert_eq!(llrm_mir::verify::verify(&after), Vec::<String>::new(), "{printed}");
    assert!(!printed.contains("%sq ="), "the pointer still steps:\n{printed}");
    for n in [1, 2, 255, 256, 257, 300, 511, 512, 513, 598] {
        assert_eq!(answer(&after, n), answer(&before, n), "length {n}");
    }
}

/// The index is as wide as the target says (`Machine::index_register_bits`),
/// not a byte: a 4-bit index wraps every 16 bytes and the bases move by 16.
/// With a byte hard-coded the pass made an `i8` index whatever the target
/// asked.
#[test]
fn the_page_is_as_wide_as_the_targets_index() {
    let before = llrm_mir::parse::module(TEXT).expect("parses");
    let mut after = before.clone();
    assert_eq!(crate::pageindex::indexed(&mut after, 4).expect("rewrites"), vec!["f".to_owned()]);
    let printed = llrm_mir::print::module(&after);
    assert_eq!(llrm_mir::verify::verify(&after), Vec::<String>::new(), "{printed}");
    assert!(printed.contains("phi i4"), "no 4-bit index:\n{printed}");
    for n in [1, 15, 16, 17, 31, 32, 33, 100] {
        assert_eq!(answer(&after, n), answer(&before, n), "length {n}");
    }
}

/// A pointer read after the loop as its next value (the loop-closed phi of a
/// rotated copy) kept both walks stepping: lz4's literal copy at -O2 ran
/// 44 clocks a byte on the 6502 with two 16-bit pointer steps. The pointers
/// now walk by page and the loop-closed value is one step on from the index.
#[test]
fn a_pointer_read_past_the_loop_walks_by_page() {
    let text = "define i16 @f(i16 %n) {
entry:
  %a = alloca [600 x i8]
  %b = alloca [600 x i8]
  br label %copy
copy:
  %sp = phi ptr [ %a, %entry ], [ %sq, %copy ]
  %dp = phi ptr [ %b, %entry ], [ %dq, %copy ]
  %k = phi i16 [ %n, %entry ], [ %k2, %copy ]
  %x = load i8, ptr %sp
  store i8 %x, ptr %dp
  %sq = getelementptr inbounds i8, ptr %sp, i16 1
  %dq = getelementptr inbounds i8, ptr %dp, i16 1
  %k2 = sub i16 %k, 1
  %d = icmp ne i16 %k2, 0
  br i1 %d, label %copy, label %done
done:
  %se = phi ptr [ %sq, %copy ]
  %de = phi ptr [ %dq, %copy ]
  %si = ptrtoint ptr %se to i16
  %di = ptrtoint ptr %de to i16
  %ai = ptrtoint ptr %a to i16
  %bi = ptrtoint ptr %b to i16
  %s = sub i16 %si, %ai
  %d2 = sub i16 %di, %bi
  %r = mul i16 %s, 1000
  %t = add i16 %r, %d2
  ret i16 %t
}
";
    let before = llrm_mir::parse::module(text).expect("parses");
    let mut after = before.clone();
    let changed = crate::pageindex::indexed(&mut after, 8).expect("rewrites");
    let printed = llrm_mir::print::module(&after);
    assert_eq!(changed, vec!["f".to_owned()], "{printed}");
    assert_eq!(llrm_mir::verify::verify(&after), Vec::<String>::new(), "{printed}");
    assert!(!printed.contains("%sq ="), "the source pointer still steps:\n{printed}");
    assert!(!printed.contains("%dq ="), "the destination pointer still steps:\n{printed}");
    for n in [1, 2, 255, 256, 257, 300, 511, 512, 513, 599] {
        assert_eq!(answer(&after, n), answer(&before, n), "length {n}");
    }
}

/// The same copy entered through a guard: the exit block has two ways in, so
/// the loop-closed phi has two arms and only the latch's is the loop's pointer.
#[test]
fn a_pointer_read_past_a_guarded_loop_walks_by_page() {
    let text = "define i16 @f(i16 %n) {
entry:
  %a = alloca [600 x i8]
  %b = alloca [600 x i8]
  %z = icmp eq i16 %n, 0
  br i1 %z, label %done, label %copy
copy:
  %sp = phi ptr [ %a, %entry ], [ %sq, %copy ]
  %dp = phi ptr [ %b, %entry ], [ %dq, %copy ]
  %k = phi i16 [ %n, %entry ], [ %k2, %copy ]
  %x = load i8, ptr %sp
  store i8 %x, ptr %dp
  %sq = getelementptr inbounds i8, ptr %sp, i16 1
  %dq = getelementptr inbounds i8, ptr %dp, i16 1
  %k2 = sub i16 %k, 1
  %d = icmp ne i16 %k2, 0
  br i1 %d, label %copy, label %done
done:
  %se = phi ptr [ %a, %entry ], [ %sq, %copy ]
  %de = phi ptr [ %b, %entry ], [ %dq, %copy ]
  %si = ptrtoint ptr %se to i16
  %di = ptrtoint ptr %de to i16
  %ai = ptrtoint ptr %a to i16
  %bi = ptrtoint ptr %b to i16
  %s = sub i16 %si, %ai
  %d2 = sub i16 %di, %bi
  %r = mul i16 %s, 1000
  %t = add i16 %r, %d2
  ret i16 %t
}
";
    let before = llrm_mir::parse::module(text).expect("parses");
    let mut after = before.clone();
    let changed = crate::pageindex::indexed(&mut after, 8).expect("rewrites");
    let printed = llrm_mir::print::module(&after);
    assert_eq!(changed, vec!["f".to_owned()], "{printed}");
    assert_eq!(llrm_mir::verify::verify(&after), Vec::<String>::new(), "{printed}");
    assert!(!printed.contains("%sq ="), "the source pointer still steps:\n{printed}");
    for n in [0, 1, 2, 255, 256, 257, 300, 511, 512, 513, 599] {
        assert_eq!(answer(&after, n), answer(&before, n), "length {n}");
    }
}

/// `strlen` returns its walking pointer less its start. The page walk rebuilt
/// the pointer to subtract, so the 6502 priced it 46 B against the plain walk's
/// 37 and put the pointer walk back. The distance is the page count and the
/// index; a distance from another pointer is still subtracted.
#[test]
fn a_walks_distance_is_its_page_count_and_index() {
    let text = "define i16 @f(i16 %n) {
entry:
  %a = alloca [600 x i8]
  br label %fill
fill:
  %i = phi i16 [ 0, %entry ], [ %i2, %fill ]
  %p = getelementptr inbounds i8, ptr %a, i16 %i
  %m = icmp ne i16 %i, %n
  %v = zext i1 %m to i8
  store i8 %v, ptr %p
  %i2 = add i16 %i, 1
  %c = icmp ult i16 %i2, 600
  br i1 %c, label %fill, label %ready
ready:
  %s = getelementptr inbounds i8, ptr %a, i16 7
  br label %scan
scan:
  %q = phi ptr [ %s, %ready ], [ %q2, %scan ]
  %x = load i8, ptr %q
  %q2 = getelementptr inbounds i8, ptr %q, i16 1
  %z = icmp eq i8 %x, 0
  br i1 %z, label %done, label %scan
done:
  %qi = ptrtoint ptr %q to i16
  %si = ptrtoint ptr %s to i16
  %d = sub i16 %qi, %si
  ret i16 %d
}
";
    let before = llrm_mir::parse::module(text).expect("parses");
    let mut after = before.clone();
    crate::pageindex::indexed(&mut after, 8).expect("rewrites");
    let printed = llrm_mir::print::module(&after);
    assert_eq!(llrm_mir::verify::verify(&after), Vec::<String>::new(), "{printed}");
    assert!(!printed.contains("ptrtoint"), "the pointer is rebuilt to subtract:\n{printed}");
    for n in [7, 8, 262, 263, 264, 519, 520, 599] {
        assert_eq!(answer(&after, n), answer(&before, n), "end {n}");
    }
    let other = text.replace("%si = ptrtoint ptr %s to i16", "%si = ptrtoint ptr %a to i16");
    let before = llrm_mir::parse::module(&other).expect("parses");
    let mut after = before.clone();
    crate::pageindex::indexed(&mut after, 8).expect("rewrites");
    for n in [7, 263, 520] {
        assert_eq!(answer(&after, n), answer(&before, n), "from the buffer, end {n}");
    }
}

/// The wrap block runs once per page, not once per trip: the pass says so on
/// its branch (`!prof`), and a price that weighs a block by its loop alone
/// priced lz4's page-walked copy slower than the pointer walk it replaced.
#[test]
fn the_wrap_branch_says_the_bump_runs_once_per_page() {
    let mut module = llrm_mir::parse::module(TEXT).expect("parses");
    crate::pageindex::indexed(&mut module, 8).expect("rewrites");
    let printed = llrm_mir::print::module(&module);
    assert!(printed.contains("!prof"), "no weights on the wrap:\n{printed}");
    assert!(printed.contains("i32 1, i32 255"), "not one in 256:\n{printed}");
    let mut module = llrm_mir::parse::module(TEXT).expect("parses");
    crate::pageindex::indexed(&mut module, 4).expect("rewrites");
    assert!(llrm_mir::print::module(&module).contains("i32 1, i32 15"), "not one in 16");
}

/// The current pointer read after the loop by a phi with other ways in (a scan
/// that returns where it stopped, or the start when it never ran) kept its step
/// for the same reason: the loop-closed arm names a value the pass rewrote.
#[test]
fn the_current_pointer_read_by_a_guarded_exit_phi_walks_by_page() {
    let text = "define i16 @f(i16 %n) {
entry:
  %a = alloca [600 x i8]
  %z = icmp eq i16 %n, 0
  br i1 %z, label %done, label %scan
scan:
  %p = phi ptr [ %a, %entry ], [ %q, %scan ]
  %k = phi i16 [ %n, %entry ], [ %k2, %scan ]
  store i8 7, ptr %p
  %q = getelementptr inbounds i8, ptr %p, i16 1
  %k2 = sub i16 %k, 1
  %d = icmp ne i16 %k2, 0
  br i1 %d, label %scan, label %done
done:
  %e = phi ptr [ %a, %entry ], [ %p, %scan ]
  %ei = ptrtoint ptr %e to i16
  %ai = ptrtoint ptr %a to i16
  %r = sub i16 %ei, %ai
  ret i16 %r
}
";
    let before = llrm_mir::parse::module(text).expect("parses");
    let mut after = before.clone();
    let changed = crate::pageindex::indexed(&mut after, 8).expect("rewrites");
    let printed = llrm_mir::print::module(&after);
    assert_eq!(changed, vec!["f".to_owned()], "{printed}");
    assert_eq!(llrm_mir::verify::verify(&after), Vec::<String>::new(), "{printed}");
    assert!(!printed.contains("%q ="), "the pointer still steps:\n{printed}");
    for n in [0, 1, 2, 255, 256, 257, 300, 511, 512, 513, 599] {
        assert_eq!(answer(&after, n), answer(&before, n), "length {n}");
    }
}

/// A counted loop that walks by page ends on its index and a page count: the
/// 16-bit counter is gone and every length, across the page boundaries, ends
/// the loop on the trip it did before.
#[test]
fn a_counted_walk_ends_on_the_index_and_a_page_count() {
    let before = llrm_mir::parse::module(TEXT).expect("parses");
    let mut after = before.clone();
    let changed = crate::pageindex::indexed_counting(&mut after, 8).expect("rewrites");
    let printed = llrm_mir::print::module(&after);
    assert_eq!(changed, vec!["f".to_owned()], "{printed}");
    assert_eq!(llrm_mir::verify::verify(&after), Vec::<String>::new(), "{printed}");
    assert!(!printed.contains("%k = phi"), "the counter still steps:\n{printed}");
    for n in [1, 2, 255, 256, 257, 300, 511, 512, 513, 599] {
        assert_eq!(answer(&after, n), answer(&before, n), "length {n}");
    }
}

/// `strncmp`'s exit: another condition joined to the counter's test by a
/// `select`. The buffer holds no zero byte (`%w`), or one at 300 (`%sv`).
const OR_TEXT: &str = "define i16 @f(i16 %n) {
entry:
  %a = alloca [600 x i8]
  br label %fill
fill:
  %i = phi i16 [ 0, %entry ], [ %i2, %fill ]
  %p = getelementptr inbounds i8, ptr %a, i16 %i
  %v = trunc i16 %i to i8
  %w = or i8 %v, 1
  %at = icmp eq i16 %i, 300
  %sv = select i1 %at, i8 0, i8 %w
  store i8 NEEDLE_FILL, ptr %p
  %i2 = add i16 %i, 1
  %c = icmp ult i16 %i2, 600
  br i1 %c, label %fill, label %scan
scan:
  %z = icmp eq i16 %n, 0
  br i1 %z, label %done0, label %head
head:
  %k = phi i16 [ %n, %scan ], [ %k2, %head ]
  %q = phi ptr [ %a, %scan ], [ %q2, %head ]
  %x = load i8, ptr %q
  %big = icmp eq i8 %x, 0
  %q2 = getelementptr inbounds nuw i8, ptr %q, i16 1
  %k2 = add i16 %k, -1
  %last = icmp eq i16 %k2, 0
  %stop = select i1 %big, i1 true, i1 %last
  br i1 %stop, label %done, label %head
done:
  %y = phi i8 [ %x, %head ]
  %e = zext i8 %y to i16
  %r = add i16 %e, %n
  ret i16 %r
done0:
  ret i16 0
}
";

/// The lengths below end the loop on the counter (the buffer holds no zero
/// byte) at, before and after the page boundaries.
#[test]
fn a_counter_joined_to_another_exit_ends_on_the_index_and_a_page_count() {
    let text = OR_TEXT.replace("NEEDLE_FILL", "%w");
    let before = llrm_mir::parse::module(&text).expect("parses");
    let mut after = before.clone();
    let changed = crate::pageindex::indexed_counting(&mut after, 8).expect("rewrites");
    let printed = llrm_mir::print::module(&after);
    assert_eq!(changed, vec!["f".to_owned()], "{printed}");
    assert_eq!(llrm_mir::verify::verify(&after), Vec::<String>::new(), "{printed}");
    assert!(!printed.contains("%k = phi"), "the counter still steps:\n{printed}");
    for n in [1, 2, 255, 256, 257, 300, 511, 512, 513, 599] {
        assert_eq!(answer(&after, n), answer(&before, n), "length {n}");
    }
}

/// The other exit still leaves first: byte 300 is a zero, so a longer length
/// ends there, a page past the first boundary.
#[test]
fn the_other_exit_of_a_counted_walk_still_leaves_first() {
    let text = OR_TEXT.replace("NEEDLE_FILL", "%sv");
    let before = llrm_mir::parse::module(&text).expect("parses");
    let mut after = before.clone();
    let changed = crate::pageindex::indexed_counting(&mut after, 8).expect("rewrites");
    assert_eq!(changed, vec!["f".to_owned()], "{}", llrm_mir::print::module(&after));
    for n in [1, 255, 256, 257, 300, 301, 302, 599] {
        assert_eq!(answer(&after, n), answer(&before, n), "length {n}");
    }
}

/// `n` bytes of a 600-byte buffer copied from the last to the first, as
/// `memmove` does where the ranges overlap, and a checksum of the copy that no
/// two orders or pages of it share. `COPY` steps `%sp` and `%dp` down.
const DOWN_TEXT: &str = "define i16 @f(i16 %n) {
entry:
  %a = alloca [600 x i8]
  %b = alloca [600 x i8]
  br label %fill
fill:
  %i = phi i16 [ 0, %entry ], [ %i2, %fill ]
  %p = getelementptr inbounds i8, ptr %a, i16 %i
  %hi = lshr i16 %i, 8
  %mix = add i16 %i, %hi
  %v = trunc i16 %mix to i8
  store i8 %v, ptr %p
  %i2 = add i16 %i, 1
  %c = icmp ult i16 %i2, 600
  br i1 %c, label %fill, label %start
start:
  %se = getelementptr inbounds i8, ptr %a, i16 SOURCE
  %de = getelementptr inbounds i8, ptr %b, i16 %n
  br label %copy
copy:
  %sp = phi ptr [ %se, %start ], [ %sq, %copy ]
  %dp = phi ptr [ %de, %start ], [ %dq, %copy ]
  %k = phi i16 [ %n, %start ], [ %k2, %copy ]
  %k2 = add i16 %k, -1
COPY
  %d = icmp eq i16 %k2, 0
  br i1 %d, label %sum, label %copy
sum:
  %j = phi i16 [ 0, %copy ], [ %j2, %sum ]
  %r = phi i16 [ 0, %copy ], [ %r2, %sum ]
  %q = getelementptr inbounds i8, ptr %b, i16 %j
  %y = load i8, ptr %q
  %w = zext i8 %y to i16
  %r3 = mul i16 %r, 3
  %r2 = add i16 %r3, %w
  %j2 = add i16 %j, 1
  %e = icmp ult i16 %j2, %n
  br i1 %e, label %sum, label %done
done:
  ret i16 %r2
}
";

/// `*--dp = *--sp`.
const STEP_THEN_COPY: &str = "  %sq = getelementptr inbounds i8, ptr %sp, i16 -1
  %x = load i8, ptr %sq
  %dq = getelementptr inbounds i8, ptr %dp, i16 -1
  store i8 %x, ptr %dq";

/// `*--dp = *sp--`: one pointer read before its step, one after.
const COPY_THEN_STEP: &str = "  %x = load i8, ptr %sp
  %sq = getelementptr inbounds i8, ptr %sp, i16 -1
  %dq = getelementptr inbounds i8, ptr %dp, i16 -1
  store i8 %x, ptr %dq";

/// `*--dp = sp[0] + sp[-1]`: a pointer read on both sides of its step.
const COPY_ROUND_THE_STEP: &str = "  %x0 = load i8, ptr %sp
  %sq = getelementptr inbounds i8, ptr %sp, i16 -1
  %x1 = load i8, ptr %sq
  %x = add i8 %x0, %x1
  %dq = getelementptr inbounds i8, ptr %dp, i16 -1
  store i8 %x, ptr %dq";

/// `module` after `pass`, checked: every function it holds still answers as it
/// did for lengths on each side of the page boundaries, and `gone` is not in
/// it.
fn walked(
    text: &str,
    pass: fn(&mut llrm_mir::module::Module, u32) -> Result<Vec<String>, String>,
    gone: &[&str],
) -> String {
    let before = llrm_mir::parse::module(text).expect("parses");
    let mut after = before.clone();
    let changed = pass(&mut after, 8).expect("rewrites");
    let printed = llrm_mir::print::module(&after);
    assert_eq!(changed, vec!["f".to_owned()], "{printed}");
    assert_eq!(llrm_mir::verify::verify(&after), Vec::<String>::new(), "{printed}");
    for one in gone {
        assert!(!printed.contains(one), "`{one}` is still there:\n{printed}");
    }
    for n in [1, 2, 255, 256, 257, 300, 511, 512, 513, 599] {
        assert_eq!(answer(&after, n), answer(&before, n), "length {n}:\n{printed}");
    }
    printed
}

/// `k_memmove`'s copy from the last byte kept both pointers and a word counter
/// and stepped all three on every byte, 52 clocks a byte where the copy up took
/// 23: only a pointer that stepped up was a walk.
#[test]
fn a_walk_down_copies_what_the_pointer_walk_copies() {
    for copy in [STEP_THEN_COPY, COPY_THEN_STEP, COPY_ROUND_THE_STEP] {
        for source in ["%n", "599"] {
            let text = DOWN_TEXT.replace("COPY", copy).replace("SOURCE", source);
            walked(&text, crate::pageindex::indexed, &["%sp = phi", "%dp = phi"]);
        }
    }
}

/// The word counter goes too, as it does for a walk up: the index is 0 on the
/// last trip, and only a trip that wraps it looks at the pages left.
#[test]
fn a_counted_walk_down_ends_where_its_index_wraps() {
    for copy in [STEP_THEN_COPY, COPY_THEN_STEP] {
        for source in ["%n", "599"] {
            let text = DOWN_TEXT.replace("COPY", copy).replace("SOURCE", source);
            walked(&text, crate::pageindex::indexed_counting, &["%sp = phi", "%dp = phi", "%k = phi"]);
        }
    }
}

/// A pointer that starts the count's bytes past another walks from that one's
/// page: its start is not made to be taken apart again.
#[test]
fn a_walk_down_from_its_own_count_starts_at_a_page() {
    let text = DOWN_TEXT.replace("COPY", STEP_THEN_COPY).replace("SOURCE", "%n");
    walked(&text, crate::pageindex::indexed_counting, &["%se = ", "%de = ", "sub i16"]);
}

/// A walk down by more than a byte borrows where the index falls short of the
/// step, not only at 0.
#[test]
fn a_walk_down_by_three_moves_its_base_where_the_index_borrows() {
    let text = "define i16 @f(i16 %n) {
entry:
  %a = alloca [1800 x i8]
  br label %fill
fill:
  %i = phi i16 [ 0, %entry ], [ %i2, %fill ]
  %p = getelementptr inbounds i8, ptr %a, i16 %i
  %hi = lshr i16 %i, 8
  %mix = add i16 %i, %hi
  %v = trunc i16 %mix to i8
  store i8 %v, ptr %p
  %i2 = add i16 %i, 1
  %c = icmp ult i16 %i2, 1800
  br i1 %c, label %fill, label %start
start:
  %e = getelementptr inbounds i8, ptr %a, i16 1799
  br label %scan
scan:
  %q = phi ptr [ %e, %start ], [ %q2, %scan ]
  %k = phi i16 [ %n, %start ], [ %k2, %scan ]
  %r = phi i16 [ 0, %start ], [ %r2, %scan ]
  %x = load i8, ptr %q
  %w = zext i8 %x to i16
  %r3 = mul i16 %r, 3
  %r2 = add i16 %r3, %w
  %q2 = getelementptr inbounds i8, ptr %q, i16 -3
  %k2 = add i16 %k, -1
  %d = icmp eq i16 %k2, 0
  br i1 %d, label %done, label %scan
done:
  ret i16 %r2
}
";
    walked(text, crate::pageindex::indexed, &["%q = phi"]);
}

/// `memrchr`: the byte found leaves a counted walk down first, and the pointer
/// past the loop is the one that found it.
#[test]
fn the_other_exit_of_a_counted_walk_down_still_leaves_first() {
    let text = "define i16 @f(i16 %n) {
entry:
  %a = alloca [600 x i8]
  br label %fill
fill:
  %i = phi i16 [ 0, %entry ], [ %i2, %fill ]
  %p = getelementptr inbounds i8, ptr %a, i16 %i
  %at = icmp eq i16 %i, 40
  %v = select i1 %at, i8 0, i8 1
  store i8 %v, ptr %p
  %i2 = add i16 %i, 1
  %c = icmp ult i16 %i2, 600
  br i1 %c, label %fill, label %start
start:
  %e = getelementptr inbounds i8, ptr %a, i16 599
  br label %scan
scan:
  %q = phi ptr [ %e, %start ], [ %q2, %scan ]
  %k = phi i16 [ %n, %start ], [ %k2, %scan ]
  %x = load i8, ptr %q
  %hit = icmp eq i8 %x, 0
  %q2 = getelementptr inbounds i8, ptr %q, i16 -1
  %k2 = add i16 %k, -1
  %last = icmp eq i16 %k2, 0
  %stop = select i1 %hit, i1 true, i1 %last
  br i1 %stop, label %done, label %scan
done:
  %y = phi ptr [ %q, %scan ]
  %to = ptrtoint ptr %y to i16
  %from = ptrtoint ptr %a to i16
  %r = sub i16 %to, %from
  ret i16 %r
}
";
    walked(text, crate::pageindex::indexed_counting, &["%q = phi", "%k = phi"]);
}
