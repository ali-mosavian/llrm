//! A stack array is padded for its fill only to the unit the fill writes.
//! Padded to the widest integer it was a longer fill of the same unit: at z80
//! 104 `ldir` turns for 101, at x86-64 -Os 904 `stosd` for 903, and at x86-32
//! -Os 104 `stosb` for 101 where the array is aligned to a byte.

#[path = "common/libm_calls.rs"]
mod libm_calls;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

fn cleared(
    target: &str,
    level: &str,
    array: &str,
) -> Option<String> {
    let source = format!("void use(void *);\nint f(void) {{ {array} = {{0}}; use(a); return a[3]; }}\n");
    tools::needs(target).then(|| libm_calls::listing_of(target, &[level], &[], &source))
}

#[test]
fn a_z80_fill_of_101_bytes() {
    let Some(text) = cleared("z80-sdcc", "-O2", "char a[101]") else { return };
    assert!(text.contains("ldir") && text.contains("ld bc, #100"), "{text}");
}

#[test]
fn an_x86_64_fill_of_903_dwords_at_size() {
    let Some(text) = cleared("x86_64-linux", "-Os", "int a[903]") else { return };
    assert!(text.contains("rep stosd") && text.contains("cx, 903"), "{text}");
}

#[test]
fn an_x86_32_fill_of_bytes_at_size() {
    let Some(text) = cleared("x86_32-linux", "-Os", "char a[101]") else { return };
    assert!(text.contains("rep stosb") && text.contains("cx, 101"), "{text}");
}
