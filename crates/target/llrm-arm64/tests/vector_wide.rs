//! Vectors wider than a register (`<16 x i64>`, `<8 x i64>`) in loops were
//! refused ("vector with no register class"): a phi carried one register, the
//! type legalizer had no `SplitVecRes_ExtendOp`, `CONCAT_VECTORS` of more than
//! two operands or `EXTRACT_SUBVECTOR`, and `v2i64` multiply had no lowering.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Command;

const HEAD: &str = "target triple = \"aarch64-unknown-linux-gnu\"\n\
target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n";

fn assembly(body: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let (input, output) = (dir.path().join("t.ll"), dir.path().join("t.s"));
    std::fs::write(&input, format!("{HEAD}{body}")).unwrap();
    let said = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-S", "-O2", "-o"])
        .arg(&output)
        .arg(&input)
        .output()
        .unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    String::from_utf8(std::fs::read(&output).unwrap()).unwrap()
}

fn count(
    text: &str,
    mnemonic: &str,
    suffix: &str,
) -> usize {
    text.lines()
        .filter(|line| {
            line.trim().strip_prefix(mnemonic).is_some_and(|rest| rest.starts_with(' ') && rest.contains(suffix))
        })
        .count()
}

/// The lines of `mnemonic` (or its `2` form) whose destination has the
/// arrangement `suffix`.
fn count_dest(
    text: &str,
    mnemonic: &str,
    suffix: &str,
) -> usize {
    text.lines()
        .filter(|line| {
            let line = line.trim();
            let Some(rest) = line.strip_prefix(mnemonic) else { return false };
            let rest = rest.strip_prefix('2').unwrap_or(rest);
            rest.starts_with(' ') && rest.split(',').next().is_some_and(|dest| dest.ends_with(suffix))
        })
        .count()
}

/// The lines from the loop's label (the one a conditional branch goes back
/// to) to that branch.
fn loop_body(text: &str) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let (at, label) = lines
        .iter()
        .enumerate()
        .find_map(|(at, line)| {
            let mnemonic = line.split_whitespace().next()?;
            if !(mnemonic.starts_with("b.") || matches!(mnemonic, "cbz" | "cbnz" | "tbz" | "tbnz")) {
                return None;
            }
            let label = line.split_whitespace().last()?;
            lines[..at].iter().any(|before| *before == format!("{label}:")).then(|| (at, label.to_string()))
        })
        .expect("a backward branch");
    let start = lines.iter().position(|line| *line == format!("{label}:")).unwrap();
    lines[start..=at].join("\n")
}

/// An `<8 x i64>` accumulator was one register (a 512-bit `q`): the phi had no
/// breakdown into `v2i64` parts and the function was refused.
#[test]
fn a_wide_vector_phi_is_four_q_registers_in_the_loop() {
    let text = assembly(
        "define void @f(ptr %d, ptr %p) {\n\
         entry:\n\
         \x20 br label %l\n\
         l:\n\
         \x20 %i = phi i64 [ 0, %entry ], [ %i2, %l ]\n\
         \x20 %a = phi <8 x i64> [ zeroinitializer, %entry ], [ %a2, %l ]\n\
         \x20 %q = getelementptr inbounds <8 x i64>, ptr %p, i64 %i\n\
         \x20 %x = load <8 x i64>, ptr %q, align 16\n\
         \x20 %a2 = add <8 x i64> %a, %x\n\
         \x20 %i2 = add nuw i64 %i, 1\n\
         \x20 %c = icmp eq i64 %i2, 100\n\
         \x20 br i1 %c, label %x1, label %l\n\
         x1:\n\
         \x20 store <8 x i64> %a2, ptr %d, align 16\n\
         \x20 ret void\n}\n",
    );
    let body = loop_body(&text);
    assert_eq!(count(&body, "add", ".2d"), 4, "{text}");
    assert_eq!(count(&body, "mov", " v") + count(&body, "fmov", " d"), 0, "accumulator copied in the loop:\n{text}");
    assert!(!body.contains("[sp"), "accumulator spilled in the loop:\n{text}");
    assert_eq!(count(&text, "stp", " q"), 2, "{text}");
}

/// The loop of `be1_tf`, its reduction replaced by a store: two `<16 x i64>`
/// accumulators of zero-extended bytes are sixteen `v2i64` parts that `uaddw`
/// and `uaddw2` add into, none moved or spilled.
#[test]
fn two_wide_accumulators_of_extended_bytes_are_uaddw_chains() {
    let text = assembly(
        "define void @f(ptr %d, ptr %p) {\n\
         entry:\n\
         \x20 br label %l\n\
         l:\n\
         \x20 %i = phi i64 [ 0, %entry ], [ %i2, %l ]\n\
         \x20 %a = phi <16 x i64> [ zeroinitializer, %entry ], [ %a2, %l ]\n\
         \x20 %b = phi <16 x i64> [ zeroinitializer, %entry ], [ %b2, %l ]\n\
         \x20 %q = getelementptr inbounds i8, ptr %p, i64 %i\n\
         \x20 %q2 = getelementptr inbounds i8, ptr %q, i64 16\n\
         \x20 %x = load <16 x i8>, ptr %q, align 1\n\
         \x20 %y = load <16 x i8>, ptr %q2, align 1\n\
         \x20 %xz = zext <16 x i8> %x to <16 x i64>\n\
         \x20 %yz = zext <16 x i8> %y to <16 x i64>\n\
         \x20 %a2 = add <16 x i64> %a, %xz\n\
         \x20 %b2 = add <16 x i64> %b, %yz\n\
         \x20 %i2 = add nuw i64 %i, 32\n\
         \x20 %c = icmp eq i64 %i2, 4000\n\
         \x20 br i1 %c, label %x1, label %l\n\
         x1:\n\
         \x20 %s = add <16 x i64> %b2, %a2\n\
         \x20 store <16 x i64> %s, ptr %d, align 16\n\
         \x20 ret void\n}\n",
    );
    let body = loop_body(&text);
    assert_eq!(count_dest(&body, "uaddw", ".2d"), 16, "{text}");
    assert_eq!(count(&body, "mov", " v") + count(&body, "fmov", " d"), 0, "accumulator copied in the loop:\n{text}");
    assert!(!body.contains("[sp"), "accumulator spilled in the loop:\n{text}");
}

/// The loop of `be1_mulred`, its reduction replaced by a store: the product of
/// two sign-extended `<8 x i16>` is `smull`/`smull2` on the narrow operands
/// (`performVectorExtCombine`, `LowerMUL`), widened by `saddw`.
#[test]
fn a_wide_product_accumulator_is_smull_and_saddw() {
    let text = assembly(
        "define void @f(ptr %d, ptr %p, ptr %q) {\n\
         entry:\n\
         \x20 br label %l\n\
         l:\n\
         \x20 %i = phi i64 [ 0, %entry ], [ %i2, %l ]\n\
         \x20 %a = phi <8 x i64> [ zeroinitializer, %entry ], [ %a2, %l ]\n\
         \x20 %pp = getelementptr inbounds i16, ptr %p, i64 %i\n\
         \x20 %qq = getelementptr inbounds i16, ptr %q, i64 %i\n\
         \x20 %x = load <8 x i16>, ptr %pp, align 2\n\
         \x20 %y = load <8 x i16>, ptr %qq, align 2\n\
         \x20 %xs = sext <8 x i16> %x to <8 x i64>\n\
         \x20 %ys = sext <8 x i16> %y to <8 x i64>\n\
         \x20 %m = mul nsw <8 x i64> %xs, %ys\n\
         \x20 %a2 = add <8 x i64> %a, %m\n\
         \x20 %i2 = add nuw i64 %i, 8\n\
         \x20 %c = icmp eq i64 %i2, 800\n\
         \x20 br i1 %c, label %x1, label %l\n\
         x1:\n\
         \x20 store <8 x i64> %a2, ptr %d, align 16\n\
         \x20 ret void\n}\n",
    );
    let body = loop_body(&text);
    assert_eq!(count_dest(&body, "smull", ".4s"), 2, "{text}");
    assert_eq!(count_dest(&body, "saddw", ".2d"), 4, "{text}");
    assert!(!body.contains("[sp"), "accumulator spilled in the loop:\n{text}");
}

/// `zext <16 x i8> to <16 x i64>` was refused: it is two `ushll .8h`, four
/// `.4s` and eight `.2d` (`SplitVecRes_ExtendOp` doubles the lane a step at a
/// time).
#[test]
fn a_byte_vector_zero_extended_to_i64_is_a_chain_of_ushll() {
    let text = assembly(
        "define void @f(ptr %d, ptr %a) {\n\
         \x20 %x = load <16 x i8>, ptr %a, align 16\n\
         \x20 %z = zext <16 x i8> %x to <16 x i64>\n\
         \x20 store <16 x i64> %z, ptr %d, align 16\n\
         \x20 ret void\n}\n",
    );
    let shifts = |suffix| count_dest(&text, "ushll", suffix);
    assert_eq!((shifts(".8h"), shifts(".4s"), shifts(".2d")), (2, 4, 8), "{text}");
    assert_eq!(count(&text, "umov", " "), 0, "{text}");
}

/// `sext <8 x i16> to <8 x i64>`: two `sshll .4s` and four `.2d`.
#[test]
fn a_halfword_vector_sign_extended_to_i64_is_a_chain_of_sshll() {
    let text = assembly(
        "define void @f(ptr %d, ptr %a) {\n\
         \x20 %x = load <8 x i16>, ptr %a, align 16\n\
         \x20 %z = sext <8 x i16> %x to <8 x i64>\n\
         \x20 store <8 x i64> %z, ptr %d, align 16\n\
         \x20 ret void\n}\n",
    );
    let shifts = |suffix| count_dest(&text, "sshll", suffix);
    assert_eq!((shifts(".4s"), shifts(".2d")), (2, 4), "{text}");
}

/// `add <16 x i64>` was refused: eight `add .2d`.
#[test]
fn a_1024_bit_add_is_eight_registers() {
    let text = assembly(
        "define void @f(ptr %d, ptr %a, ptr %b) {\n\
         \x20 %x = load <16 x i64>, ptr %a, align 16\n\
         \x20 %y = load <16 x i64>, ptr %b, align 16\n\
         \x20 %z = add <16 x i64> %x, %y\n\
         \x20 store <16 x i64> %z, ptr %d, align 16\n\
         \x20 ret void\n}\n",
    );
    assert_eq!(count(&text, "add", ".2d"), 8, "{text}");
}

/// NEON has no 64-bit lane multiply: `mul <4 x i64>` of unextended operands is
/// four scalar multiplies (`madd`, `UnrollVectorOp`), joined by `ins`.
#[test]
fn a_vector_i64_multiply_is_scalar_multiplies() {
    let text = assembly(
        "define void @f(ptr %d, ptr %a, ptr %b) {\n\
         \x20 %x = load <4 x i64>, ptr %a, align 16\n\
         \x20 %y = load <4 x i64>, ptr %b, align 16\n\
         \x20 %z = mul <4 x i64> %x, %y\n\
         \x20 store <4 x i64> %z, ptr %d, align 16\n\
         \x20 ret void\n}\n",
    );
    assert_eq!(count(&text, "madd", " x"), 4, "{text}");
    assert_eq!(count(&text, "mul", ".2d"), 0, "{text}");
}

/// A `v2i64` multiply of two sign-extended `<2 x i32>` is one `smull .2d`.
#[test]
fn a_product_of_extended_words_is_smull() {
    let text = assembly(
        "define void @f(ptr %d, ptr %a, ptr %b) {\n\
         \x20 %x = load <2 x i32>, ptr %a, align 8\n\
         \x20 %y = load <2 x i32>, ptr %b, align 8\n\
         \x20 %xs = sext <2 x i32> %x to <2 x i64>\n\
         \x20 %ys = sext <2 x i32> %y to <2 x i64>\n\
         \x20 %z = mul <2 x i64> %xs, %ys\n\
         \x20 store <2 x i64> %z, ptr %d, align 16\n\
         \x20 ret void\n}\n",
    );
    assert_eq!(count_dest(&text, "smull", ".2d"), 1, "{text}");
    assert_eq!(count(&text, "madd", " x"), 0, "{text}");
}

/// A `v2i64` multiply by a splat of `2^n + 1` is a shift and an add
/// (`convertMulToShlAdd`).
#[test]
fn a_vector_i64_multiply_by_33_is_shift_and_add() {
    let text = assembly(
        "define void @f(ptr %d, ptr %a) {\n\
         \x20 %x = load <2 x i64>, ptr %a, align 16\n\
         \x20 %z = mul <2 x i64> %x, <i64 33, i64 33>\n\
         \x20 store <2 x i64> %z, ptr %d, align 16\n\
         \x20 ret void\n}\n",
    );
    assert_eq!(count(&text, "shl", ".2d"), 1, "{text}");
    assert_eq!(count(&text, "add", ".2d"), 1, "{text}");
    assert_eq!(count(&text, "madd", " x"), 0, "{text}");
}

/// The pin's `llc`, where it is built.
fn pin(body: &str) -> Option<String> {
    let home = std::env::var("HOME").unwrap_or_default();
    let build = std::env::var("LLVM_BUILD").unwrap_or_else(|_| format!("{home}/scratch/llvm-build-aarch64"));
    let llc = PathBuf::from(build).join("bin/llc");
    if !llc.exists() {
        eprintln!("skipped the pin comparison: no {}", llc.display());
        return None;
    }
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("t.ll");
    std::fs::write(&input, format!("{HEAD}{body}")).unwrap();
    let said =
        Command::new(llc).args(["-mtriple=aarch64-unknown-linux-gnu", "-O2", "-o", "-"]).arg(&input).output().unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    Some(String::from_utf8(said.stdout).unwrap())
}

/// The instructions of a listing, by mnemonic.
fn mnemonics(text: &str) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for line in text.lines() {
        let Some(name) = line.split_whitespace().next() else { continue };
        if name.starts_with('.') || name.starts_with("//") || name.ends_with(':') {
            continue;
        }
        *counts.entry(name.to_owned()).or_insert(0) += 1;
    }
    counts
}

/// `be1_tf` as the vectorizer writes it: the `<16 x i64>` accumulators are
/// reduced after the loop. `llvm.vector.reduce.add.v16i64` is split down to
/// `v2i64` and ends in `addp`; the loop is the same sixteen `uaddw`/`uaddw2`
/// as with a store. The pin widens the bytes with `tbl` (a CodeGenPrepare hook
/// not translated), so only the instructions around the widening are compared.
#[test]
fn the_reduced_wide_byte_loop_is_uaddw_chains_and_an_addp() {
    let body = "define i64 @tf(ptr %p) {\n\
         entry:\n\
         \x20 br label %l\n\
         l:\n\
         \x20 %i = phi i64 [ 0, %entry ], [ %i2, %l ]\n\
         \x20 %a = phi <16 x i64> [ zeroinitializer, %entry ], [ %a2, %l ]\n\
         \x20 %b = phi <16 x i64> [ zeroinitializer, %entry ], [ %b2, %l ]\n\
         \x20 %q = getelementptr inbounds i8, ptr %p, i64 %i\n\
         \x20 %q2 = getelementptr inbounds i8, ptr %q, i64 16\n\
         \x20 %x = load <16 x i8>, ptr %q, align 1\n\
         \x20 %y = load <16 x i8>, ptr %q2, align 1\n\
         \x20 %xz = zext <16 x i8> %x to <16 x i64>\n\
         \x20 %yz = zext <16 x i8> %y to <16 x i64>\n\
         \x20 %a2 = add <16 x i64> %a, %xz\n\
         \x20 %b2 = add <16 x i64> %b, %yz\n\
         \x20 %i2 = add nuw i64 %i, 32\n\
         \x20 %c = icmp eq i64 %i2, 4000\n\
         \x20 br i1 %c, label %x1, label %l\n\
         x1:\n\
         \x20 %s = add <16 x i64> %b2, %a2\n\
         \x20 %r = tail call i64 @llvm.vector.reduce.add.v16i64(<16 x i64> %s)\n\
         \x20 ret i64 %r\n}\n\
         declare i64 @llvm.vector.reduce.add.v16i64(<16 x i64>)\n";
    let text = assembly(body);
    let looped = loop_body(&text);
    assert_eq!(count_dest(&looped, "uaddw", ".2d"), 16, "{text}");
    assert_eq!(count(&looped, "mov", " v") + count(&looped, "fmov", " d"), 0, "copied in the loop:\n{text}");
    assert!(!looped.contains("[sp"), "spilled in the loop:\n{text}");
    if let Some(pinned) = pin(body) {
        let (ours, theirs) = (mnemonics(&text), mnemonics(&pinned));
        for name in ["uaddw", "uaddw2", "addp", "subs", "b.ne"] {
            assert_eq!(ours.get(name), theirs.get(name), "{name}\nours:\n{text}\npin:\n{pinned}");
        }
    }
}

/// `be1_mulred`: `<8 x i64>` sum of products of sign-extended halfwords,
/// reduced after the loop. The same instructions, as many of each, as the pin.
#[test]
fn the_reduced_wide_product_loop_matches_the_pin() {
    let body = "define i64 @mulred(ptr %p, ptr %q) {\n\
         entry:\n\
         \x20 br label %l\n\
         l:\n\
         \x20 %i = phi i64 [ 0, %entry ], [ %i2, %l ]\n\
         \x20 %a = phi <8 x i64> [ zeroinitializer, %entry ], [ %a2, %l ]\n\
         \x20 %pp = getelementptr inbounds i16, ptr %p, i64 %i\n\
         \x20 %qq = getelementptr inbounds i16, ptr %q, i64 %i\n\
         \x20 %x = load <8 x i16>, ptr %pp, align 2\n\
         \x20 %y = load <8 x i16>, ptr %qq, align 2\n\
         \x20 %xs = sext <8 x i16> %x to <8 x i64>\n\
         \x20 %ys = sext <8 x i16> %y to <8 x i64>\n\
         \x20 %m = mul nsw <8 x i64> %xs, %ys\n\
         \x20 %a2 = add <8 x i64> %a, %m\n\
         \x20 %i2 = add nuw i64 %i, 8\n\
         \x20 %c = icmp eq i64 %i2, 800\n\
         \x20 br i1 %c, label %x1, label %l\n\
         x1:\n\
         \x20 %r = tail call i64 @llvm.vector.reduce.add.v8i64(<8 x i64> %a2)\n\
         \x20 ret i64 %r\n}\n\
         declare i64 @llvm.vector.reduce.add.v8i64(<8 x i64>)\n";
    let text = assembly(body);
    let looped = loop_body(&text);
    assert_eq!(count_dest(&looped, "smull", ".4s"), 2, "{text}");
    assert_eq!(count_dest(&looped, "saddw", ".2d"), 4, "{text}");
    assert!(!looped.contains("[sp"), "spilled in the loop:\n{text}");
    if let Some(pinned) = pin(body) {
        // The widening, the accumulation and the reduction are the pin's, in
        // its order. Not compared: the zero accumulators (the pin remakes each
        // with `movi`, we copy one) and the counter's `adds` against its
        // `add`+`cmp`, neither of which is a wide-vector matter.
        let wide = |listing: &str| -> Vec<String> {
            let lines: Vec<&str> = listing.lines().collect();
            let first = lines.iter().position(|line| line.contains("ldr")).unwrap();
            lines[first..]
                .iter()
                .filter_map(|line| line.split_whitespace().next())
                .filter(|name| ["ldr", "smull", "smull2", "saddw", "saddw2", "add", "addp", "fmov"].contains(name))
                .map(str::to_owned)
                .collect()
        };
        let (ours, theirs) = (wide(&text), wide(&pinned));
        // Their `add x8` counter is the one extra `add`.
        let without_counter = |names: Vec<String>| {
            let mut names = names;
            if let Some(at) = names.iter().position(|name| name == "add") {
                names.remove(at);
            }
            names
        };
        assert_eq!(ours, without_counter(theirs), "ours:\n{text}\npin:\n{pinned}");
    }
}

/// The sum of two sign-extended `<4 x i16>` (tile's O2 row sum) failed with
/// "SADDLv4i16_v4i32 has no arm64 instruction yet": it is one `saddl`.
#[test]
fn a_sum_of_two_extended_vectors_is_saddl() {
    let text = assembly(
        "define void @f(ptr %d, ptr %p, ptr %q) {\n\
         entry:\n\
         \x20 %x = load <4 x i16>, ptr %p, align 8\n\
         \x20 %y = load <4 x i16>, ptr %q, align 8\n\
         \x20 %xs = sext <4 x i16> %x to <4 x i32>\n\
         \x20 %ys = sext <4 x i16> %y to <4 x i32>\n\
         \x20 %s = add nsw <4 x i32> %xs, %ys\n\
         \x20 store <4 x i32> %s, ptr %d, align 16\n\
         \x20 ret void\n}\n",
    );
    assert_eq!(count_dest(&text, "saddl", ".4s"), 1, "{text}");
}

/// The pin's `-O3` row sum of bench `tile` (forty sign-extended halfwords as
/// `<32 x i16>` and `<8 x i16>` loads, the tail added into the low lanes of
/// the wide sum, one `reduce.add.v32i64`) was refused: "vector with no
/// register class" (`v32i64` was no type) and "a shufflevector that changes
/// the lane count" (`visitShuffleVector`'s concat and extract). It is `saddl`
/// pairs and one `addp`, nothing spilled, as the pin's.
#[test]
fn the_pins_tile_row_sum_is_saddl_pairs_and_one_addp() {
    let text = assembly(
        "define i64 @f(ptr %p, ptr %q) {\n\
         \x20 %v = load <32 x i16>, ptr %p, align 2\n\
         \x20 %w = load <8 x i16>, ptr %q, align 2\n\
         \x20 %s = sext <32 x i16> %v to <32 x i64>\n\
         \x20 %t = sext <8 x i16> %w to <8 x i64>\n\
         \x20 %lo = shufflevector <32 x i64> %s, <32 x i64> poison, <8 x i32> <i32 0, i32 1, i32 2, i32 3, i32 4, i32 5, i32 6, i32 7>\n\
         \x20 %a = add nsw <8 x i64> %lo, %t\n\
         \x20 %wide = shufflevector <8 x i64> %a, <8 x i64> poison, <32 x i32> <i32 0, i32 1, i32 2, i32 3, i32 4, i32 5, i32 6, i32 7, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison, i32 poison>\n\
         \x20 %m = shufflevector <32 x i64> %wide, <32 x i64> %s, <32 x i32> <i32 0, i32 1, i32 2, i32 3, i32 4, i32 5, i32 6, i32 7, i32 40, i32 41, i32 42, i32 43, i32 44, i32 45, i32 46, i32 47, i32 48, i32 49, i32 50, i32 51, i32 52, i32 53, i32 54, i32 55, i32 56, i32 57, i32 58, i32 59, i32 60, i32 61, i32 62, i32 63>\n\
         \x20 %r = call i64 @llvm.vector.reduce.add.v32i64(<32 x i64> %m)\n\
         \x20 ret i64 %r\n}\n\
         declare i64 @llvm.vector.reduce.add.v32i64(<32 x i64>)\n",
    );
    assert!(count_dest(&text, "saddl", ".2d") + count_dest(&text, "saddl2", ".2d") >= 8, "{text}");
    assert_eq!(count(&text, "addp", ".2d"), 1, "{text}");
    assert!(!text.contains("[sp"), "spilled:\n{text}");
}

/// A `shufflevector` whose mask is not as long as its inputs: the low half
/// of a vector (`EXTRACT_SUBVECTOR`), a vector widened with undefined lanes,
/// two vectors joined (`CONCAT_VECTORS`) and a gather that is none of them.
#[test]
fn a_shuffle_of_another_length_than_its_inputs_is_selected() {
    let text = assembly(
        "define void @f(ptr %p, ptr %q, ptr %d, ptr %e) {\n\
         \x20 %x = load <8 x i32>, ptr %p, align 16\n\
         \x20 %y = load <8 x i32>, ptr %q, align 16\n\
         \x20 %hi = shufflevector <8 x i32> %x, <8 x i32> poison, <4 x i32> <i32 4, i32 5, i32 6, i32 7>\n\
         \x20 %gather = shufflevector <8 x i32> %x, <8 x i32> %y, <4 x i32> <i32 0, i32 13, i32 2, i32 9>\n\
         \x20 %cat = shufflevector <4 x i32> %hi, <4 x i32> %gather, <8 x i32> <i32 0, i32 1, i32 2, i32 3, i32 4, i32 5, i32 6, i32 7>\n\
         \x20 %wide = shufflevector <4 x i32> %hi, <4 x i32> poison, <8 x i32> <i32 0, i32 1, i32 2, i32 3, i32 poison, i32 poison, i32 poison, i32 poison>\n\
         \x20 store <8 x i32> %cat, ptr %d, align 16\n\
         \x20 store <8 x i32> %wide, ptr %e, align 16\n\
         \x20 ret void\n}\n",
    );
    // `%cat` is `stp q`. `%wide` has four undefined lanes, so it is the
    // re-interleave mask <0, 1, 2, 3> of four 2-lane parts: one `st4`, as the
    // pin does (`llc -O2 -mtriple=aarch64-unknown-linux-gnu` of this module,
    // pin d1106deb71cc: `stp q1, q0, [x2]`, `st4 { v1.2s, v2.2s, v3.2s,
    // v4.2s }, [x3]`). Only the stores are asserted: the lane pieces differ
    // from the pin's (`ldr`/`ins`/`umov`/`fmov` here, `ldp`/`ext`/`dup`
    // there: S3-EXT, S3-INS rows), as they did before the `st4`.
    assert_eq!(text.matches("stp q").count(), 1, "{text}");
    assert_eq!(text.matches("st4 {").count(), 1, "{text}");
    assert!(!text.contains("[sp"), "{text}");
}

/// A reduction's accumulator inserted into a zero vector, then summed with
/// extended lanes (tile's O2 row sum): the parts that are zero add nothing, so
/// they are `sshll2`, not `saddw2` onto a `movi` zero (8 instrs more per row).
#[test]
fn an_add_of_a_zero_part_is_the_other_part() {
    let text = assembly(
        "define void @f(ptr %p, ptr %d, i64 %a) {\n\
         \x20 %x = load <4 x i32>, ptr %p, align 16\n\
         \x20 %s = sext <4 x i32> %x to <4 x i64>\n\
         \x20 %v = insertelement <4 x i64> zeroinitializer, i64 %a, i64 0\n\
         \x20 %r = add <4 x i64> %v, %s\n\
         \x20 store <4 x i64> %r, ptr %d, align 16\n\
         \x20 ret void\n}\n",
    );
    assert_eq!(count(&text, "saddw2", ".2d"), 0, "{text}");
    assert_eq!(count(&text, "movi", ".2d"), 0, "{text}");
}
