//! A reload that tail merging joins into the block that reads it stayed a
//! separate load: the peephole that fuses a load into its one reader ran before
//! the block passes. recmany at m32 -Os ended `mov ecx, [esp+8]; add eax, ecx`
//! where `add eax, [esp+8]` does it (grep -Os: `mov ax, [bp-6]; ...; cmp ax,
//! di` a byte). Needs `LLRM_PIN_CLANG`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

const SOURCE: &str = "static long mix(long a, long b, long c, long d, long e, int n) {\n    if (n == 0) return a + b + c + d + e;\n    return mix(b + 1, c + a % 5, d ^ b, e + c % 3, a + d % 7, n - 1);\n}\nlong f(int n) { return mix(1, 2, 3, 4, 5, n); }\n";

#[test]
fn a_reload_read_once_after_tail_merging_is_the_readers_memory_operand() {
    if !tools::needs("x86_32-linux") {
        return;
    }
    let dir = scratch::dir("mergedreload");
    std::fs::write(dir.join("m.c"), SOURCE).unwrap();
    let run =
        tools::cc("x86_32-linux").args(["-Os", "-S", "-o"]).arg(dir.join("m.s")).arg(dir.join("m.c")).output().unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let text = std::fs::read_to_string(dir.join("m.s")).unwrap();
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    for pair in lines.windows(2) {
        let Some((reg, cell)) = pair[0].strip_prefix("mov ").and_then(|rest| rest.split_once(", ")) else { continue };
        assert!(
            !(cell.contains("[esp") && pair[1] == format!("add eax, {reg}")),
            "a reload feeds one add:\n{}\n{}\n{text}",
            pair[0],
            pair[1]
        );
    }
}
