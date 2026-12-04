//! arm64 -O1 inlines to a bar of 160 and walks the inliner a second time
//! (DEVIATE INLINE-BAR-O1-ARM64, INL-O1-TRIAL-ARM64): at the pin's 225 and one
//! walk QB's -O1 objects were 20,948 B larger and 13 bench programs ran 1.6%
//! more instructions.

#[path = "common/code_bytes.rs"]
mod code_bytes;
#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

fn text_at_o1(name: &str) -> u64 {
    let object = scratch::dir(&format!("a64-inline-o1-{name}")).join("a.o");
    let run = tools::cc("arm64-linux")
        .args(["-O1", "-w", "-c", "-o"])
        .arg(&object)
        .arg(tools::root().join("tests/run/c").join(name))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    code_bytes::code_bytes(&object) as u64
}

#[test]
fn a_callee_over_the_o1_bar_stays_a_call() {
    let text = text_at_o1("div8_os.c");
    assert!(text <= 500, ".text is {text} B; 788 at the pin's bar of 225, 412 at 160");
}

#[test]
fn the_second_walk_inlines_what_the_first_one_left() {
    let text = text_at_o1("shrink_wrapped_frame.c");
    assert!(text <= 250, ".text is {text} B; 268 with one walk, 236 with two");
}
