//! A copy of a constant count is the bare `ldir`. The guarded form tested a
//! count that cannot be zero: `struct_of_bytes_field` -O2 ran 1,248 T against
//! SDCC's 1,228, 15 T of it `ld a, b; or a, c; jr z` before a 12-byte `ldir`.

use llrm_z80::compile::text;
use llrm_z80::driver::{Level, Request};

const DATALAYOUT: &str = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8";

fn copy(count: &str) -> String {
    format!(
        "target datalayout = \"{DATALAYOUT}\"\n\
         declare void @llvm.memcpy.p0.p0.i16(ptr noalias nocapture writeonly, ptr noalias nocapture readonly, i16, i1 immarg)\n\
         define void @cp(ptr %d, ptr %s, i16 %n) {{\n  call void @llvm.memcpy.p0.p0.i16(ptr align 1 %d, ptr align 1 %s, i16 {count}, i1 false)\n  ret void\n}}\n"
    )
}

#[test]
fn a_constant_count_copy_has_no_zero_test() {
    for level in [Level::O1, Level::O2, Level::O3] {
        let body = text(&copy("12"), "cp", 0, &Request::new(level)).expect("compiles");
        assert!(body.contains("ldir"), "{level:?}:\n{body}");
        assert!(!body.contains("or a, c"), "{level:?} tests a count of 12:\n{body}");
    }
}

#[test]
fn a_variable_count_copy_keeps_its_zero_test() {
    let body = text(&copy("%n"), "cp", 0, &Request::new(Level::O2)).expect("compiles");
    assert!(body.contains("or a, c") && body.contains("ldir"), "{body}");
}
