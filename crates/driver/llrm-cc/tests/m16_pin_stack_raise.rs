//! At m16 the alloca raise to a type's preferred alignment stops at the
//! datalayout's stack alignment (`S16`, `kept_stack_align = 2`), as the pin's
//! `tryEnforceAlignment` does. Needs the pinned clang (`LLRM_PIN_CLANG`) and
//! the Open Watcom headers (`{ow}`, tools/ow-fetch.sh).

#[path = "common/target_dir.rs"]
mod target_dir;

use std::path::Path;
use std::process::Command;

fn has(
    code: &[u8],
    pattern: &[u8],
) -> bool {
    code.windows(pattern.len()).any(|window| window == pattern)
}

/// The m16 clang gives a packed local `align 1`. The pin's backend datalayout
/// names no `S`, so it raised the local to 4 and zeroed it with
/// `mov cx, 8; rep stosw`; with `S16` the raise stops at 2 bytes of stack
/// alignment, the local stays at 1 and `mov cx, 16; rep stosb` zeroes it. The
/// test was pinned to the unbounded raise and failed from #8570 on.
#[test]
fn a_packed_local_is_not_raised_past_the_stack_alignment() {
    if std::env::var_os("LLRM_PIN_CLANG").is_none() || !llrm_cc::ow_present() {
        eprintln!("skipped: LLRM_PIN_CLANG is not set or the Open Watcom tree is missing (tools/ow-fetch.sh)");
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("m16raise-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("d.c"),
        "typedef struct { float x, y, z; } Vec3;\n\
         typedef struct { Vec3 norm; float dist; } Plane;\n\
         extern void use(Plane *);\n\
         void f(void)\n\
         {\n\
             Plane planes[2];\n\
             planes[0].norm.x = 1.0f; planes[0].norm.y = 0.0f; planes[0].norm.z = 0.0f; planes[0].dist = 0.0f;\n\
             planes[1].norm.x = 0.0f; planes[1].norm.y = 1.0f; planes[1].norm.z = 0.0f; planes[1].dist = 0.0f;\n\
             use(planes);\n\
         }\n",
    )
    .unwrap();
    let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", "x86_16-wat")
        .env(
            "LLRM_LLC",
            std::env::var_os("LLRM_LLC").unwrap_or_else(|| target_dir::of(&root).join("release/llrm-llc").into()),
        )
        .args(["-Os", "-w", "-c", "-march=i386", "-o"])
        .arg(dir.join("d.o"))
        .arg(dir.join("d.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let code = std::fs::read(dir.join("d.o")).unwrap();
    assert!(has(&code, &[0xf3, 0xaa]), "no `rep stosb`");
    assert!(!has(&code, &[0xf3, 0xab]), "a `rep stosw` zeroes the local: the raise passed the stack alignment");
}
