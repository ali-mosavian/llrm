//! m16 -Os: with the fixed-register copies made before the coalescer,
//! `far_move` (three words and two far pointers live over a loop) took a
//! frame four bytes larger than the tip's `enter 10, 0` and 2 B of code in
//! every BASIC EXE that links it.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = "typedef unsigned short u16;
typedef u16 __far *FarWords;
FarWords far_words(u16 seg) { return (FarWords)((unsigned long)seg << 16); }
void far_move(u16 from, u16 to, u16 paras)
{
    int up = to > from;
    while (paras) {
        u16 chunk = paras < 4096 ? paras : 4096;
        u16 left = chunk * 8;
        u16 offset = up ? paras - chunk : 0;
        FarWords source = far_words(from + offset);
        FarWords target = far_words(to + offset);
        if (up) { source += left; target += left; while (left--) *--target = *--source; }
        else { while (left--) *target++ = *source++; }
        paras -= chunk;
        if (!up) { from += chunk; to += chunk; }
    }
}
";

#[test]
fn test_x86_16_os_far_move_keeps_its_frame_within_ten_bytes() {
    if !tools::needs("x86_16-dos") {
        return;
    }
    let dir = scratch::dir("far-move");
    std::fs::write(dir.join("f.c"), SOURCE).unwrap();
    let run = tools::cc("x86_16-dos")
        .args(["-Os", "-w", "-S", "-o"])
        .arg(dir.join("f.s"))
        .arg(dir.join("f.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(dir.join("f.s")).unwrap();
    let enter = text
        .lines()
        .map(str::trim)
        .skip_while(|line| !line.starts_with("_far_move proc"))
        .find(|line| line.starts_with("enter"))
        .expect("far_move has a frame");
    let bytes: u16 = enter
        .strip_prefix("enter ")
        .and_then(|rest| rest.split(',').next())
        .and_then(|n| n.trim().parse().ok())
        .expect("enter N, 0");
    assert!(bytes <= 10, "a frame larger than the tip's 10 bytes:\n{text}");
}
