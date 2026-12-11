//! `LowerBUILD_VECTOR` packs a 64-bit constant vector into an `i64` immediate
//! when `expandMOVImm` makes it in at most two moves
//! (AArch64ISelLowering.cpp L17448, pin d1106deb71cc). QB alloc.c `allo_init`
//! loaded `<0x2400, 0x4000>` from a pool (`adrp`, `ldr`, 8 B of data: +4 B
//! over the pin's `mov`, `movk`, `fmov`).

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

/// The pin's llc (`llc -mtriple=aarch64`) makes `<2 x i32> <9216, 16384>` as
/// `mov x8, #9216`, `movk x8, #16384, lsl #32`, `fmov d0, x8`.
#[test]
fn a_two_move_64_bit_constant_vector_is_not_loaded_from_a_pool() {
    let text = assembly("define <2 x i32> @f() {\n  ret <2 x i32> <i32 9216, i32 16384>\n}\n");
    assert!(text.contains("fmov"), "{text}");
    assert!(!text.contains("adrp") && !text.contains("ldr"), "{text}");
}

/// Three moves are no cheaper than the load: the pool stays.
#[test]
fn a_constant_vector_that_takes_three_moves_stays_a_pool_load() {
    let text = assembly("define <4 x i16> @f() {\n  ret <4 x i16> <i16 4660, i16 22136, i16 -21829, i16 4660>\n}\n");
    assert!(text.contains("ldr"), "{text}");
}
