//! At -Os the combiner takes no reassociation (a rebuild is two instructions
//! for two), and the allocator's luck with the old order cost
//! bytes: wide_shift_by_one x86-32 205 B, int64_division x86-64 267 B, where
//! the rebuilt chains give 200 and 255. The module is assembled again with the
//! rule lifted and the smaller kept (COMBINER-OS-TRIAL). Needs `LLRM_LLC`.

#[path = "common/tools.rs"]
mod tools;

use std::path::Path;
use std::process::Command;

/// The object of `tests/run/c/<program>.c` at -Os for `target`, made with `env`
/// set.
fn object(
    target: &str,
    program: &str,
    env: &[(&str, &str)],
) -> std::path::PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("os-combiner-trial-{target}-{program}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let object = dir.join("a.o");
    let run = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", target)
        .env("LLRM_LLC", tools::llc())
        .envs(env.iter().copied())
        .args(["-Os", "-w", "-c", "-o"])
        .arg(&object)
        .arg(root.join("tests/run/c").join(format!("{program}.c")))
        .output()
        .unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    object
}

/// The `.text` bytes of `tests/run/c/<program>.c` at -Os for `target`, as
/// `objdump -h` lists them.
fn text_bytes(
    target: &str,
    program: &str,
) -> u64 {
    let object = object(target, program, &[]);
    let heads = Command::new("objdump").arg("-h").arg(&object).output().unwrap();
    let heads = String::from_utf8_lossy(&heads.stdout).into_owned();
    let line = heads.lines().find(|line| line.split_whitespace().nth(1) == Some(".text")).expect("a .text section");
    u64::from_str_radix(line.split_whitespace().nth(2).unwrap(), 16).unwrap()
}

#[test]
fn a_chain_the_size_rule_left_is_rebuilt_where_the_object_is_smaller_on_x86_32() {
    let bytes = text_bytes("x86_32-linux", "wide_shift_by_one");
    assert!(bytes <= 200, "wide_shift_by_one -Os x86-32 .text is {bytes} B: the rebuilt chain gives 200");
}

#[test]
fn a_chain_the_size_rule_left_is_rebuilt_where_the_object_is_smaller_on_x86_64() {
    let bytes = text_bytes("x86_64-linux", "int64_division");
    assert!(bytes <= 255, "int64_division -Os x86-64 .text is {bytes} B: the rebuilt chain gives 255");
}

/// The second assembly takes the functions the lifted rule cannot change from
/// the first (`backend::reuse`; COMBINER-OS-TRIAL costs +0.5% of a QB build,
/// not +4.3%): the object is the one made with every function made again,
/// byte for byte.
#[test]
fn the_functions_taken_from_the_first_assembly_give_the_bytes_of_making_every_one_again() {
    for target in ["x86_32-linux", "x86_64-linux"] {
        for program in
            ["wide_shift_by_one", "int64_division", "call_keeps", "div8_os", "known_loads_walks", "int64_divmod_edges"]
        {
            let reused = std::fs::read(object(target, program, &[])).unwrap();
            let again = std::fs::read(object(target, program, &[("LLRM_NO_REUSE", "1")])).unwrap();
            assert!(reused == again, "{program} {target}: {} B reused, {} B made again", reused.len(), again.len());
        }
    }
}

/// Each function a trial's assembly takes is the one lowering it again gives
/// (`LLRM_MEMO_VERIFY`). The combiner's note that the module left a chain,
/// still set from the assembly before, was taken for the first function made
/// next: kept with the function, its lowering again differed, and QB's
/// `codegen.c`, `fold.c` and `expr.c` and these three panicked at -Os x86-64.
#[test]
fn a_taken_function_is_the_one_its_lowering_again_gives() {
    for program in ["call_area_below_saved", "call_area_shrink_wrapped", "tail_calls_edges"] {
        object("x86_64-linux", program, &[("LLRM_MEMO_VERIFY", "1")]);
    }
}
