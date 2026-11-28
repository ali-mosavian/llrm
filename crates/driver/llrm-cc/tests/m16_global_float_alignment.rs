//! m16: a static float array clang -O2 aligns 4 (its preferred alignment,
//! `tryEnforceAlignment`) was emitted word aligned, at -Os too: nbody_single
//! ran 180050 misaligned operands, 3 clocks each on the 486. Needs the m16
//! clang (`LLRM_CLANG_M16`).

#[path = "common/target_dir.rs"]
mod target_dir;

use std::path::Path;
use std::process::Command;

const ARRAY: &str = "static float pos[6];
void set(float v) { pos[0] = v; }
float sum(void) { float s = 0; int i; for (i = 0; i < 6; ++i) s += pos[i]; return s; }
";

#[test]
fn a_static_float_array_is_aligned_to_four_at_every_level() {
    if std::env::var_os("LLRM_CLANG_M16").is_none() {
        eprintln!("skipped: LLRM_CLANG_M16 names no i8086 clang");
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("m16galign-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("array.c"), ARRAY).unwrap();
    for level in ["-O2", "-Os"] {
        let listing = dir.join(format!("array{level}.s"));
        let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
            .env("LLRM_CC_TARGET", "x86_16-dos")
            .env(
                "LLRM_LLC",
                std::env::var_os("LLRM_LLC").unwrap_or_else(|| target_dir::of(&root).join("release/llrm-llc").into()),
            )
            .args([level, "-w", "-S", "-o"])
            .arg(&listing)
            .arg(dir.join("array.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
        let text = std::fs::read_to_string(&listing).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        let at = lines.iter().position(|line| line.starts_with("_pos label")).unwrap_or_else(|| panic!("{text}"));
        assert_eq!(lines[at - 1].trim(), "align 4", "{level}:\n{text}");
    }
}

const INDEXED: &str = "static float f[6];
static double d[6];
static float k[6] = {1, 2, 3, 4, 5, 6};
void put(int i, float v, double w) { f[i] = v; d[i] = w; k[i] = v; }
double get(int i) { return f[i] + d[i] + k[i]; }
";

/// Arrays reached only through an index were emitted at the 2 clang states
/// (`InferAlignment` raises a global only through a direct access), where the
/// pin's i386 backend emits them at its ABI alignment, 4 for float and double
/// (`getGVAlignment`: max(stated, ABI)): stft_single ran 5.89M misaligned
/// operands, +11% clocks against 8-aligned arrays. At -Os bytes decide: an
/// initialized array stays at the ABI's 2 (the raise added 9 bytes in
/// nbody_single -Os). An array of zeros, in `_BSS` where the image stores no
/// padding, takes its preferred alignment at every level: kept at 2 it cost
/// stft_single -Os 6.0M misaligned operands (+10.5% clocks) for no byte.
#[test]
fn an_indexed_array_is_emitted_at_the_pins_four_above_os_and_preferred_in_bss() {
    if std::env::var_os("LLRM_CLANG_M16").is_none() {
        eprintln!("skipped: LLRM_CLANG_M16 names no i8086 clang");
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("m16emitalign-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("indexed.c"), INDEXED).unwrap();
    for level in ["-O2", "-Os"] {
        let listing = dir.join(format!("indexed{level}.s"));
        let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
            .env("LLRM_CC_TARGET", "x86_16-dos")
            .env(
                "LLRM_LLC",
                std::env::var_os("LLRM_LLC").unwrap_or_else(|| target_dir::of(&root).join("release/llrm-llc").into()),
            )
            .args([level, "-w", "-S", "-o"])
            .arg(&listing)
            .arg(dir.join("indexed.c"))
            .output()
            .unwrap();
        assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
        let text = std::fs::read_to_string(&listing).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        let arrays = [
            ("_f label", "align 4", "align 4"),
            ("_d label", "align 8", "align 8"),
            ("_k label", "align 2", "align 4"),
        ];
        for (name, at_os, above) in arrays {
            let wanted = if level == "-Os" { at_os } else { above };
            let at = lines.iter().position(|line| line.starts_with(name)).unwrap_or_else(|| panic!("{text}"));
            assert_eq!(lines[at - 1].trim(), wanted, "{name} {level}:\n{text}");
        }
    }
}
