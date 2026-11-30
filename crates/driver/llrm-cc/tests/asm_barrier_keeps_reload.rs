//! `asm volatile("" ::: "memory")` is a compiler barrier: a global stored
//! before it is read again after it. The driver deleted the empty asm from the
//! IR before the optimizer ran, so x86_16, m68k, z80, 6502 and wasm returned
//! the stored argument without the reload; x86_32 and x86_64 kept it as a call
//! to an undefined `llrm.ia32.asm..-.-.-.m` that failed to link, and arm64
//! needed an assembler for a block of no instructions.

#[path = "common/tools.rs"]
mod tools;

use std::path::{Path, PathBuf};
use std::process::Command;

const SOURCE: &str = "int g;\nint f(int x) { g = x; __asm__ volatile(\"\" ::: \"memory\"); return g; }\n";

fn compile(
    target: &str,
    stop: &str,
    out: &str,
) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("asm-barrier-{target}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("b.c"), SOURCE).unwrap();
    let run = tools::cc(target)
        .env_remove("LLRM_A64_CLANG")
        .args(["-O2", "-w", stop, "-o"])
        .arg(dir.join(out))
        .arg(dir.join("b.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{target} {stop}: {}", String::from_utf8_lossy(&run.stderr));
    dir.join(out)
}

/// The lines of `text` after the store to `g` hold a load from `g`.
fn assert_reloads(
    target: &str,
    text: &str,
    store: impl Fn(&str) -> bool,
    load: impl Fn(&str) -> bool,
) {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let at = lines.iter().position(|line| store(line)).unwrap_or_else(|| panic!("{target}: no store to g:\n{text}"));
    assert!(lines[at + 1..].iter().any(|line| load(line)), "{target}: g is not read after the barrier:\n{text}");
}

/// The barrier keeps the reload in the assembly, and `-c` builds an object.
fn keeps_reload(
    target: &str,
    store: impl Fn(&str) -> bool,
    load: impl Fn(&str) -> bool,
) {
    let text = std::fs::read_to_string(compile(target, "-S", "b.s")).unwrap();
    assert_reloads(target, &text, store, load);
    compile(target, "-c", "b.o");
}

#[test]
fn x86_16_reads_g_again_after_the_barrier() {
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
fn x86_32_reads_g_again_after_the_barrier() {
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
fn x86_64_reads_g_again_after_the_barrier() {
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
fn arm64_reads_g_again_after_the_barrier() {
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
fn m68k_reads_g_again_after_the_barrier() {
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
fn z80_reads_g_again_after_the_barrier() {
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
fn mos6502_reads_g_again_after_the_barrier() {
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
fn wasm_reads_g_again_after_the_barrier() {
    if !tools::needs("wasm32") {
        return;
    }
    let object = compile("wasm32", "-c", "b.o");
    let dump = Command::new("wasm-objdump").arg("-d").arg(&object).output().expect("this test needs wasm-objdump");
    let text = String::from_utf8_lossy(&dump.stdout);
    assert_reloads("wasm32", &text, |line| line.contains("| i32.store "), |line| line.contains("| i32.load "));
}
