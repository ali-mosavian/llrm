//! `llvm.aarch64.neon.{ld,st}{2,3,4}` was refused by the selector ("intrinsic
//! call llvm.aarch64.neon.st3.v16i8.p0"), so no interleaved access could be
//! planned. Each is one instruction over the fixed run, with the vectors
//! produced in the run's registers: no `mov` around it.

fn asm(ir: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let (input, output) = (dir.path().join("t.ll"), dir.path().join("t.s"));
    std::fs::write(&input, ir).unwrap();
    let said = std::process::Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-S", "-O2", "-o"])
        .arg(&output)
        .arg(&input)
        .output()
        .unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    std::fs::read_to_string(&output).unwrap()
}

const HEAD: &str = "target datalayout = \"e-m:e-p270:32:32-p271:32:32-p272:64:64-i8:8:32-i16:16:32-i64:64-i128:128-n32:64-S128-Fn32\"\n\
                    target triple = \"aarch64-unknown-linux-gnu\"\n";

#[test]
fn a_structure_store_is_one_instruction_over_loaded_vectors() {
    for n in 2..=4usize {
        let ty = "<16 x i8>";
        let args = vec![ty; n].join(", ");
        let mut ir = format!(
            "{HEAD}declare void @llvm.aarch64.neon.st{n}.v16i8.p0({args}, ptr)\ndefine void @f(ptr %p, ptr %q) {{\n"
        );
        for k in 0..n {
            ir += &format!("  %a{k} = getelementptr i8, ptr %q, i64 {}\n  %v{k} = load {ty}, ptr %a{k}\n", 16 * k);
        }
        let list: Vec<String> = (0..n).map(|k| format!("{ty} %v{k}")).collect();
        ir += &format!("  call void @llvm.aarch64.neon.st{n}.v16i8.p0({}, ptr %p)\n  ret void\n}}\n", list.join(", "));
        let text = asm(&ir);
        assert!(text.contains(&format!("st{n} {{")), "st{n}:\n{text}");
        assert!(!text.contains("mov"), "st{n} copies its vectors:\n{text}");
    }
}

#[test]
fn a_structure_load_is_one_instruction_read_in_place() {
    for n in 2..=4usize {
        let ty = "<16 x i8>";
        let members = vec![ty; n].join(", ");
        let result = format!("{{ {members} }}");
        let mut ir = format!(
            "{HEAD}declare {result} @llvm.aarch64.neon.ld{n}.v16i8.p0(ptr)\ndefine void @f(ptr %p, ptr %q) {{\n  %r = call {result} @llvm.aarch64.neon.ld{n}.v16i8.p0(ptr %p)\n"
        );
        for k in 0..n {
            ir += &format!("  %x{k} = extractvalue {result} %r, {k}\n");
        }
        let mut sum = "%x0".to_owned();
        for k in 1..n {
            ir += &format!("  %s{k} = add {ty} {sum}, %x{k}\n");
            sum = format!("%s{k}");
        }
        ir += &format!("  store {ty} {sum}, ptr %q\n  ret void\n}}\n");
        let text = asm(&ir);
        assert!(text.contains(&format!("ld{n} {{")), "ld{n}:\n{text}");
        assert!(!text.contains("mov"), "ld{n} copies its vectors:\n{text}");
    }
}

/// `l[3*x] = a[x]; l[3*x+1] = b[x]; l[3*x+2] = c[x]` (jpeg_fixed `convert`'s
/// stores): the stride-3 byte stores were "not consecutive", so the loop stayed
/// scalar, 41 instructions a pixel against the pin's 14 (+14.9% on jpeg_fixed
/// -O2). It is one `st3` of three byte vectors now.
#[test]
fn a_stride_three_byte_store_loop_is_vectorized_with_st3() {
    let text = asm(include_str!("data/stride_three_store.ll"));
    assert!(text.contains("st3 {"), "scalar loop:\n{text}");
}
