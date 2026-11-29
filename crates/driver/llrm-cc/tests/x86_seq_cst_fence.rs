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
