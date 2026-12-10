//! `mul` + `add`/`sub` stayed two instructions: matmul `-O2` ran 2330
//! instructions for the pin's 1793 (`MachineCombiner` makes `madd`/`msub`).

use std::process::Command;

const HEADER: &str = "target triple = \"arm64-apple-macosx\"\n\
target datalayout = \"e-m:o-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-n32:64-S128-Fn32\"\n";

fn asm(
    level: &str,
    body: &str,
) -> String {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("t.ll");
    std::fs::write(&input, format!("{HEADER}{body}")).unwrap();
    let output = dir.path().join("t.s");
    let said = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-S", level, "-o"])
        .arg(&output)
        .arg(&input)
        .output()
        .unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    std::fs::read_to_string(&output).unwrap()
}

fn function(
    ty: &str,
    expr: &str,
) -> String {
    format!("define {ty} @f({ty} %a, {ty} %b, {ty} %c) {{\n{expr}  ret {ty} %r\n}}\n")
}

#[test]
fn a_product_added_to_a_register_is_a_madd() {
    for (ty, reg) in [("i32", "w"), ("i64", "x")] {
        let text = asm("-O2", &function(ty, &format!("  %m = mul {ty} %a, %b\n  %r = add {ty} %m, %c\n")));
        assert!(text.contains(&format!(", {reg}2\n")) && text.contains("madd"), "{text}");
        assert!(!text.contains("zr\n"), "{text}");
    }
}

#[test]
fn a_register_less_a_product_is_an_msub() {
    let text = asm("-O2", &function("i32", "  %m = mul i32 %a, %b\n  %r = sub i32 %c, %m\n"));
    assert!(text.contains("msub w0, "), "{text}");
}

#[test]
fn a_product_less_a_register_negates_the_register_for_a_madd() {
    let text = asm("-O2", &function("i64", "  %m = mul i64 %a, %b\n  %r = sub i64 %m, %c\n"));
    assert!(text.contains("madd"), "{text}");
    assert!(text.contains("neg") || text.contains("sub x"), "{text}");
    assert!(!text.contains("zr\n"), "{text}");
}

#[test]
fn a_product_plus_a_small_constant_is_a_madd_with_the_constant_in_a_register() {
    let text =
        asm("-O2", "define i64 @f(i64 %a, i64 %b) {\n  %m = mul i64 %a, %b\n  %r = sub i64 %m, 128\n  ret i64 %r\n}\n");
    assert!(text.contains("madd"), "{text}");
    assert!(!text.contains("zr\n"), "{text}");
}

#[test]
fn a_product_read_twice_stays_a_mul() {
    let text = asm("-O2", &function("i32", "  %m = mul i32 %a, %b\n  %s = add i32 %m, %c\n  %r = xor i32 %s, %m\n"));
    assert!(text.contains("wzr"), "{text}");
}

/// A64-MATMUL-O2-CLEARMASK: a widening multiply by a vector of 0 and 1 lanes
/// became `and x, mask` in our DAG (the clear mask of the pin's `visitMUL`),
/// which left no `mul` of halves for `smlal`: matmul -O2 ran 934 instructions
/// above an empty main against 875 with the fix, an `and` for each lost
/// `smlal`.
#[test]
fn a_widening_multiply_by_zero_and_one_lanes_is_still_a_smlal() {
    let body = |lanes: &str| {
        format!(
            "define void @f(ptr %acc, ptr %ap) {{\n\
             \x20 %p1 = getelementptr i16, ptr %ap, i64 1\n\
             \x20 %v0 = load i16, ptr %ap\n\
             \x20 %v1 = load i16, ptr %p1\n\
             \x20 %e0 = sext i16 %v0 to i64\n\
             \x20 %e1 = sext i16 %v1 to i64\n\
             \x20 %i = insertelement <2 x i64> poison, i64 %e0, i32 0\n\
             \x20 %x = insertelement <2 x i64> %i, i64 %e1, i32 1\n\
             \x20 %y = mul <2 x i64> %x, {lanes}\n\
             \x20 %c = load <2 x i64>, ptr %acc\n\
             \x20 %s = add <2 x i64> %c, %y\n\
             \x20 store <2 x i64> %s, ptr %acc\n\
             \x20 ret void\n}}\n"
        )
    };
    let control = asm("-O2", &body("<i64 2, i64 1>"));
    assert!(control.contains("smlal"), "{control}");
    let text = asm("-O2", &body("<i64 1, i64 0>"));
    assert!(text.contains("smlal"), "{text}");
    assert!(!text.contains("and v"), "{text}");
}

/// Two chains over the same four terms: the combiner rebuilds each around
/// `x1 + x2`, and no CSE followed it, so the sum was made twice (matmul `-O3`,
/// +8 instructions in its loop). Seven `add`s, as the pin's:
/// `llc -O2` (d1106deb71cc) on this function prints 7.
#[test]
fn a_sum_two_reassociations_make_is_made_once() {
    let mut body = String::from("define void @f(ptr %m, ptr %n, ptr %p, ptr %q, ptr %r) {\n");
    for term in 0..4 {
        body.push_str(&format!("  %x{term} = load volatile i64, ptr %r\n"));
    }
    for (chain, from, to) in [("a", "m", "p"), ("b", "n", "q")] {
        body.push_str(&format!("  %{chain} = load ptr, ptr %{from}\n"));
        let mut last = chain.to_owned();
        for term in 0..4 {
            body.push_str(&format!("  %{chain}{term} = getelementptr i8, ptr %{last}, i64 %x{term}\n"));
            last = format!("{chain}{term}");
        }
        body.push_str(&format!("  store volatile ptr %{last}, ptr %{to}\n"));
    }
    body.push_str("  ret void\n}\n");
    let text = asm("-O2", &body);
    assert_eq!(text.lines().filter(|line| line.trim_start().starts_with("add ")).count(), 7, "{text}");
}
