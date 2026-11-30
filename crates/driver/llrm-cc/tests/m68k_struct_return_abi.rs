//! The patched clang and the m68k description agree on which structs come back
//! in registers. They disagreed (clang: every struct through a buffer; gcc,
//! glibc and `calling.toml`: 1, 2, 4 and 8 bytes in d0:d1), so a struct clang
//! called by value went to a callee that read a hidden pointer. Needs
//! `LLRM_CLANG_M68K`.

use std::path::Path;
use std::process::Command;

use llrm_target::calling::Calling;

const DESCRIPTION: &str = include_str!("../../../target/llrm-m68k/src/machines/calling.toml");

#[test]
fn clang_returns_through_a_buffer_the_structs_calling_toml_leaves_out_of_registers() {
    let clang = std::env::var("LLRM_CLANG_M68K")
        .expect("LLRM_CLANG_M68K names the patched clang (toolchain/clangbuild.sh m68k)");
    let calling = Calling::parse(DESCRIPTION).expect("calling.toml parses");
    let in_registers = &calling
        .named("c")
        .expect("the c convention")
        .aggregate
        .as_ref()
        .expect("a struct convention")
        .in_register_bytes;
    let sizes: Vec<i64> = (1..=16).collect();
    let source: String = sizes
        .iter()
        .map(|n| {
            format!(
                "struct s{n} {{ char c[{n}]; }};\nstruct s{n} f{n}(void);\nint g{n}(void) {{ return f{n}().c[0]; }}\n"
            )
        })
        .collect();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("m68ksret-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("f.c"), source).unwrap();
    let run = Command::new(clang)
        .args(["--target=m68k-linux-gnu", "-O1", "-S", "-emit-llvm", "-o", "-"])
        .arg(dir.join("f.c"))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    let ir = String::from_utf8_lossy(&run.stdout);
    for n in sizes {
        let declaration = ir
            .lines()
            .find(|line| line.starts_with("declare") && line.contains(&format!("@f{n}(")))
            .expect("a declaration");
        let through_buffer = declaration.contains("sret");
        assert_eq!(through_buffer, !in_registers.contains(&n), "{n} bytes: clang says {declaration}");
    }
}
