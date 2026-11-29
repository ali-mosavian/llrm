//! A seq_cst thread fence is the pin's `emitLockedStackOp`: `lock or dword
//! [sp + disp], 0`, `disp` -64 under x86-64's red zone, `[esp]` under `67h` at
//! m16. It was refused on every x86 target.

use std::path::Path;
use std::process::Command;

fn object(
    target: &str,
    level: &str,
) -> Vec<u8> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("seq-cst-{target}{level}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("f.c"),
        "#include <stdatomic.h>\nvoid f(void) { atomic_thread_fence(memory_order_seq_cst); }\n",
    )
    .unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", target)
        .args([level, "-w", "-c", "-o"])
        .arg(dir.join("f.o"))
        .arg(dir.join("f.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{target} {level}: {}", String::from_utf8_lossy(&run.stderr));
    std::fs::read(dir.join("f.o")).unwrap()
}

/// The pin's bytes (`llc -O2`, objdump) for each target.
#[test]
fn a_seq_cst_fence_is_the_pins_locked_or_of_the_stack_top() {
    for (target, pin) in [
        ("x86_16-dos", &[0x67, 0x66, 0xf0, 0x83, 0x0c, 0x24, 0x00][..]),
        ("x86_32-linux", &[0xf0, 0x83, 0x0c, 0x24, 0x00][..]),
        ("x86_64-linux", &[0xf0, 0x83, 0x4c, 0x24, 0xc0, 0x00][..]),
    ] {
        for level in ["-O0", "-O2"] {
            let code = object(target, level);
            assert!(code.windows(pin.len()).any(|at| at == pin), "{target} {level}: no {pin:02x?}");
        }
    }
}

/// The lines of procedure `name` in `text`.
fn procedure<'a>(
    text: &'a str,
    name: &str,
) -> Vec<&'a str> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let start = lines.iter().position(|line| line.starts_with(&format!("{name} proc"))).expect("the procedure");
    lines[start..].iter().take_while(|line| !line.ends_with("endp")).copied().collect()
}

/// No access moves across the fence: the read of `g` after it is a second
/// read, not the one before it, and a store stays on its side.
#[test]
fn no_load_or_store_crosses_a_seq_cst_fence() {
    let source = "#include <stdatomic.h>\nint g, h;\n\
                  int f(void) { int a = g; atomic_thread_fence(memory_order_seq_cst); return a + g; }\n\
                  void s(int x) { g = x; atomic_thread_fence(memory_order_seq_cst); h = x; }\n";
    for (target, prefix, width) in
        [("x86_16-dos", "_", "word"), ("x86_32-linux", "", "dword"), ("x86_64-linux", "", "dword")]
    {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("seq-cst-order-{target}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("o.c"), source).unwrap();
        let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
            .env("LLRM_CC_TARGET", target)
            .args(["-O2", "-w", "-S", "-o"])
            .arg(dir.join("o.s"))
            .arg(dir.join("o.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "{target}: {}", String::from_utf8_lossy(&run.stderr));
        let text = std::fs::read_to_string(dir.join("o.s")).unwrap();
        let (g, h) = (format!("{width} ptr {prefix}g"), format!("{width} ptr {prefix}h"));
        let at = |lines: &[&str], wanted: &dyn Fn(&str) -> bool| -> Vec<usize> {
            (0..lines.len()).filter(|&one| wanted(lines[one])).collect()
        };
        let f = procedure(&text, &format!("{prefix}f"));
        let fence = at(&f, &|line| line.starts_with("lock or"));
        let reads = at(&f, &|line| line.ends_with(&g));
        assert!(
            fence.len() == 1 && reads.len() == 2 && reads[0] < fence[0] && fence[0] < reads[1],
            "{target}:\n{text}"
        );
        let s = procedure(&text, &format!("{prefix}s"));
        let fence = at(&s, &|line| line.starts_with("lock or"));
        let to_g = at(&s, &|line| line.starts_with(&format!("mov {g},")));
        let to_h = at(&s, &|line| line.starts_with(&format!("mov {h},")));
        assert!(
            fence.len() == 1 && to_g.len() == 1 && to_h.len() == 1 && to_g[0] < fence[0] && fence[0] < to_h[0],
            "{target}:\n{text}"
        );
    }
}
