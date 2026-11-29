//! Each target's `tests/cc/abi/<name>.c` compiles: its `_Static_assert`s state
//! the sizes and layouts clang is told. A row whose tools are missing is
//! skipped, by name.

#[path = "common/tools.rs"]
mod tools;

#[path = "common/target_dir.rs"]
mod target_dir;

use std::path::Path;

fn compile(
    target: &str,
    file: &str,
) -> Result<(), String> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let out = tools::cc(target)
        .env("LLRM_LLC", target_dir::of(&root).join("release/llrm-llc"))
        .arg("-fsyntax-only")
        .arg(root.join("tests/cc/abi").join(file))
        .output()
        .unwrap();
    if out.status.success() { Ok(()) } else { Err(String::from_utf8_lossy(&out.stderr).into_owned()) }
}

#[test]
fn every_target_compiles_the_sizes_and_layouts_it_states() {
    for (target, file) in [
        ("x86_64-linux", "x86_64_linux.c"),
        ("arm64-linux", "arm64_linux.c"),
        ("arm64-glibc", "arm64_glibc.c"),
        ("x86_32-linux", "x86_32_linux.c"),
        ("x86_32-dos", "x86_32_dos.c"),
        ("x86_32-wat", "x86_32_wat.c"),
        ("x86_32-wat", "x86_32_wat_records.c"),
        ("x86_16-dos", "x86_16.c"),
        ("x86_16-bcc", "x86_16_bcc.c"),
        ("x86_16-wat", "x86_16_wat.c"),
    ] {
        if !tools::needs(target) {
            continue;
        }
        compile(target, file).unwrap_or_else(|error| panic!("{target} {file}: {error}"));
    }
}

/// Every module's code went to one `0_TEXT` segment (the IR file was named by
/// its number), so QCport's link failed with "size of segment 0_TEXT exceeds
/// 64k"; and a defined global was not public.
#[test]
fn m16_objects_name_their_code_segment_after_the_source_and_export_globals() {
    if !tools::needs("x86_16-dos") {
        return;
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let listing_path = std::env::temp_dir().join(format!("llrm-cc-segments-{}.s", std::process::id()));
    let listing = tools::cc("x86_16-dos")
        .env("LLRM_LLC", target_dir::of(&root).join("release/llrm-llc"))
        .args(["-S", "-O1", "-o"])
        .arg(&listing_path)
        .arg(root.join("tests/cc/segments/first.c"))
        .output()
        .unwrap();
    let text = std::fs::read_to_string(&listing_path).unwrap_or_default();
    let _ = std::fs::remove_file(&listing_path);
    assert!(
        text.contains("FIRST_TEXT") || text.contains("first_TEXT"),
        "{text}{}",
        String::from_utf8_lossy(&listing.stderr)
    );
    assert!(text.contains("public _tbl"), "{text}");
}
