//! A broken hint is recolored after the allocation (`tryHintsRecoloring`).

mod common;

/// A loop that calls out: the range live across `call _get` took a register
/// other than its hint's, after an eviction freed the hint's. Recolored, no
/// copy of it is made in the loop; not, `mov ebx, eax` and `mov eax, ebx` both
/// ran around the call every trip (2 register copies). bench/bintree showed
/// this until REC-11 (#11308) inlined its recursion, which left no loop round
/// `call _walk`; matmul until its full unroll was capped (bf74ea331c).
#[test]
fn test_a_broken_hint_is_recolored_once_the_register_is_free() {
    let source = "extern void put(int);\nextern int get(int);\nint f(int *a, int n, int k)\n{\n    int i, acc = 0;\n    \
                  for (i = 0; i < n; i++) { int v = get(a[i]); acc += v * k; a[i] = acc; put(acc + i); }\n    \
                  return acc;\n}\n";
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("a.c"), source).unwrap();
    let output = common::cc::llrm_c()
        .current_dir(scratch.path())
        .args(["-m32", "-mabi=sysv", "-march=i486", "-O2", "--isel=dag", "-S", "-o", "a.s", "a.c"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let asm = std::fs::read_to_string(scratch.path().join("a.s")).unwrap();
    let lines: Vec<&str> = asm.lines().collect();
    let is_copy = |line: &str| {
        line.trim()
            .strip_prefix("mov ")
            .is_some_and(
                |rest| {
                    let mut parts = rest.split(", ");
                    let register = |part: Option<&str>| part.is_some_and(|p| p.len() == 3 && p.starts_with('e'));
                    register(parts.next()) && register(parts.next())
                },
            )
    };
    // The loop around the call: from its label to the jump back to it.
    let (head, back) = (0..lines.len())
        .find_map(|back| {
            let target = lines[back].trim().strip_prefix('j').and_then(|jump| jump.split_whitespace().nth(1))?;
            let head = lines.iter().position(|line| line.trim() == format!("{target}:"))?;
            (head < back && lines[head..back].iter().any(|line| line.contains("call _get"))).then_some((head, back))
        })
        .expect("a loop that calls _get");
    let copies = lines[head..=back].iter().filter(|line| is_copy(line)).count();
    assert!(copies == 0, "{copies} register copies in the loop: {}", lines[head..=back].join("\n"));
}
