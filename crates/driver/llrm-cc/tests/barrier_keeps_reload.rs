//! A compiler barrier keeps a global stored before it from being forwarded to
//! a read after it: `asm volatile("" ::: "memory")`, `atomic_signal_fence`
//! (`fence syncscope("singlethread")`) and an acquire `atomic_thread_fence`.
//! The driver deleted the empty asm before the optimizer ran (x86_16, m68k,
//! z80, 6502 and wasm returned the stored argument; x86_32 and x86_64 called
//! an undefined `llrm.ia32.asm..-.-.-.m`). The signal fence was refused on x86
//! and m68k, erased on wasm and by the combiner on z80 and 6502 (`memory::of`
//! gave an atomic no effect); an acquire fence was erased on x86.

#[path = "common/tools.rs"]
mod tools;

use std::path::{Path, PathBuf};
use std::process::Command;

/// Each barrier, by name, as the statement between the store and the read.
const BARRIERS: [(&str, &str); 3] = [
    ("asm", "__asm__ volatile(\"\" ::: \"memory\");"),
    ("signal", "atomic_signal_fence(memory_order_seq_cst);"),
    ("acquire", "atomic_thread_fence(memory_order_acquire);"),
];
const LEVELS: [&str; 2] = ["-O0", "-O2"];

fn compile(
    target: &str,
    barrier: (&str, &str),
    level: &str,
    stop: &[&str],
    out: &str,
) -> PathBuf {
    let (name, statement) = barrier;
    let dir =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("barrier-{target}-{name}{level}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let source = format!("#include <stdatomic.h>\nint g;\nint f(int x) {{ g = x; {statement} return g; }}\n");
    std::fs::write(dir.join("b.c"), source).unwrap();
    let run = tools::cc(target)
        .env_remove("LLRM_A64_CLANG")
        .args([level, "-w"])
        .args(stop)
        .arg("-o")
        .arg(dir.join(out))
        .arg(dir.join("b.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{target} {name} {level} {stop:?}: {}", String::from_utf8_lossy(&run.stderr));
    dir.join(out)
}

/// The lines of `text` after the store to `g` hold a load from `g`.
fn assert_reloads(
    target: &str,
    text: &str,
    store: &impl Fn(&str) -> bool,
    load: &impl Fn(&str) -> bool,
) {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let at = lines.iter().position(|line| store(line)).unwrap_or_else(|| panic!("{target}: no store to g:\n{text}"));
    assert!(lines[at + 1..].iter().any(|line| load(line)), "{target}: g is not read after the barrier:\n{text}");
}

/// Every barrier at every level keeps the reload in the assembly, and `-c`
/// builds an object.
fn keeps_reload(
    target: &str,
    store: impl Fn(&str) -> bool,
    load: impl Fn(&str) -> bool,
) {
    for barrier in BARRIERS {
        for level in LEVELS {
            let text = std::fs::read_to_string(compile(target, barrier, level, &["-S"], "b.s")).unwrap();
            assert_reloads(&format!("{target} {} {level}", barrier.0), &text, &store, &load);
            compile(target, barrier, level, &["-c"], "b.o");
        }
    }
}

#[test]
fn x86_16_reads_g_again_after_each_barrier() {
    if !tools::needs("x86_16-dos") {
        return;
    }
    keeps_reload(
        "x86_16-dos",
        |line| line.starts_with("mov word ptr _g,"),
        |line| line.starts_with("mov ") && line.ends_with(", word ptr _g"),
    );
}

#[test]
fn x86_32_reads_g_again_after_each_barrier() {
    if !tools::needs("x86_32-linux") {
        return;
    }
    keeps_reload(
        "x86_32-linux",
        |line| line.starts_with("mov dword ptr g,"),
        |line| line.starts_with("mov e") && line.ends_with(", dword ptr g"),
    );
}

#[test]
fn x86_64_reads_g_again_after_each_barrier() {
    if !tools::needs("x86_64-linux") {
        return;
    }
    keeps_reload(
        "x86_64-linux",
        |line| line.starts_with("mov dword ptr g,"),
        |line| line.starts_with("mov e") && line.ends_with(", dword ptr g"),
    );
}

#[test]
fn arm64_reads_g_again_after_each_barrier() {
    if !tools::needs("arm64-linux") {
        return;
    }
    keeps_reload(
        "arm64-linux",
        |line| line.starts_with("str ") && line.contains("g@PAGEOFF"),
        |line| line.starts_with("ldr ") && line.contains("g@PAGEOFF"),
    );
}

#[test]
fn m68k_reads_g_again_after_each_barrier() {
    if !tools::needs("m68k-68000") {
        return;
    }
    // `move.l x, (%a0)` after `lea (g,%pc), %a0`; the reload names `g` or `%a0`
    // as its source.
    keeps_reload(
        "m68k-68000",
        |line| line.starts_with("move.l") && line.ends_with("(%a0)"),
        |line| line.starts_with("move.l") && (line.contains("(g,%pc), %d") || line.contains("(%a0), %d")),
    );
}

#[test]
fn z80_reads_g_again_after_each_barrier() {
    if !tools::needs("z80-sdcc") {
        return;
    }
    keeps_reload(
        "z80-sdcc",
        |line| line.starts_with("ld (_g),"),
        |line| line.starts_with("ld ") && line.ends_with(", (_g)"),
    );
}

#[test]
fn mos6502_reads_g_again_after_each_barrier() {
    if !tools::needs("6502-sim65") {
        return;
    }
    keeps_reload(
        "6502-sim65",
        |line| line == "sta g",
        |line| line == "lda g" || line == "ldx g" || line == "lda g+1" || line == "ldx g+1",
    );
}

/// wasm's `-S` is the object too: its code is read with `wasm-objdump`.
#[test]
fn wasm_reads_g_again_after_each_barrier() {
    if !tools::needs("wasm32") {
        return;
    }
    for barrier in BARRIERS {
        for level in LEVELS {
            let object = compile("wasm32", barrier, level, &["-c"], "b.o");
            let dump =
                Command::new("wasm-objdump").arg("-d").arg(&object).output().expect("this test needs wasm-objdump");
            let text = String::from_utf8_lossy(&dump.stdout);
            let what = format!("wasm32 {} {level}", barrier.0);
            assert_reloads(&what, &text, &|line: &str| line.contains("| i32.store "), &|line: &str| {
                line.contains("| i32.load ")
            });
        }
    }
}

/// The premise: clang puts each fence between the store and the read
/// (`atomic_signal_fence` is `fence syncscope("singlethread") seq_cst`).
#[test]
fn the_ir_holds_each_fence_between_the_store_and_the_read() {
    if !tools::needs("x86_32-linux") {
        return;
    }
    for (barrier, fence) in [(BARRIERS[1], "fence syncscope(\"singlethread\") seq_cst"), (BARRIERS[2], "fence acquire")]
    {
        let ir =
            std::fs::read_to_string(compile("x86_32-linux", barrier, "-O2", &["-S", "-emit-llvm"], "b.ll")).unwrap();
        let store = ir.find("store i32").expect("a store");
        let at = ir.find(fence).unwrap_or_else(|| panic!("no `{fence}`:\n{ir}"));
        let load = ir.find("load i32").expect("a load");
        assert!(store < at && at < load, "{ir}");
    }
}
