//! m16 -Os: a dword joined from a long's two words (`dx:ax`).
//!
//! The join was `shl eax, 16; shrd eax, edx, 16` (9 B) at every level. At -Os
//! it is `push dx; push ax; pop eax` (4 B; DEVIATE PACK-PUSH); -O2 keeps the
//! shifts.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

/// tests/run/c/word_pack_halves.c at `level`.
fn listing(level: &str) -> String {
    let dir = scratch::dir("m16pack");
    let out = dir.join("out.s");
    let source = tools::root().join("tests/run/c/word_pack_halves.c");
    let run = tools::cc("x86_16-dos")
        .env("LLRM_LLC", tools::llc())
        .args([level, "-S"])
        .arg(source)
        .arg("-o")
        .arg(&out)
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    std::fs::read_to_string(out).unwrap()
}

fn shifted_joins(listing: &str) -> usize {
    listing.lines().map(str::trim).filter(|line| line.starts_with("shrd e") && line.ends_with(", 16")).count()
}

#[test]
fn for_size_a_long_is_joined_through_the_stack() {
    if !tools::needs("x86_16-dos") {
        return;
    }
    let small = listing("-Os");
    let lines: Vec<&str> = small.lines().map(str::trim).collect();
    let pushed = lines
        .windows(3)
        .filter(|three| three[0] == "push dx" && three[1].starts_with("push ") && three[2].starts_with("pop e"))
        .count();
    assert_eq!((shifted_joins(&small), pushed), (0, 2), "{small}");
    assert_eq!(shifted_joins(&listing("-O2")), 2, "-O2 keeps the shifts");
}
