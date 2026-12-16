//! m16 -Os: a loop clearing bytes through a far pointer stayed a loop, one
//! `mov byte ptr es:[...], 0` a trip (16384 trips for a 16 KB page), where the
//! same loop through a near pointer is one `rep stosb`. A word pattern stayed a
//! loop too.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = "void clear(unsigned char __far *bytes)
{
    int i;
    for (i = 0; i < 16384; i++) bytes[i] = 0;
}
void pattern(unsigned short __far *words)
{
    int i;
    for (i = 0; i < 1000; i++) words[i] = 0x1234;
}
";

#[test]
fn far_fills_are_string_stores_with_their_selector_in_es() {
    if !tools::needs("x86_16-dos") {
        return;
    }
    let dir = scratch::dir("far-fill");
    std::fs::write(dir.join("f.c"), SOURCE).unwrap();
    let run = tools::cc("x86_16-dos")
        .args(["-Os", "-w", "-S", "-o"])
        .arg(dir.join("f.s"))
        .arg(dir.join("f.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(dir.join("f.s")).unwrap();
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    for store in ["rep stosb", "rep stosw"] {
        assert_eq!(lines.iter().filter(|line| **line == store).count(), 1, "{store}:\n{text}");
    }
    assert_eq!(lines.iter().filter(|line| line.starts_with("mov es,")).count(), 2, "{text}");
    assert!(!lines.iter().any(|line| line.contains("ptr es:")), "a store loop:\n{text}");
}
