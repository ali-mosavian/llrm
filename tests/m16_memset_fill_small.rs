//! A small constant memset of a local at real mode: tuned for size the bytes
//! decide (the fill is taken when it is smaller), at speed the bytes it saves
//! at the target's rate must pay for the clocks it adds.

mod common;

fn listing(
    flags: &[&str],
    length: u32,
) -> String {
    let scratch = tempfile::tempdir().unwrap();
    let directory = scratch.path();
    let source = format!("void use(char *);\nvoid f(void) {{ char b[{length}] = {{0}}; use(b); }}\n");
    std::fs::write(directory.join("a.c"), source).unwrap();
    let output =
        common::cc::llrm_c().current_dir(directory).args(flags).args(["-S", "-o", "a.s", "a.c"]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    std::fs::read_to_string(directory.join("a.s")).unwrap()
}

/// 14 bytes at -Os were stores, kept by a fitted 10_000 milliclocks/B rate
/// against the smaller fill. At 12 the two are the same size and the stores
/// take fewer clocks.
#[test]
fn test_a_clear_at_size_is_a_fill_where_that_is_smaller() {
    let (fill, stores) = (listing(&["-Os"], 14), listing(&["-Os"], 12));
    assert!(fill.contains("rep stosw"), "{fill}");
    assert!(!stores.contains("rep stos"), "{stores}");
}

/// At speed the fill's extra clocks outweigh its 2 bytes at 500 milliclocks/B.
#[test]
fn test_a_12_byte_clear_at_speed_stays_stores() {
    let text = listing(&["-O2"], 12);
    assert!(!text.contains("rep stos"), "{text}");
}
