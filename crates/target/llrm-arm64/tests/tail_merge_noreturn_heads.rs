//! Two arms that end in the noreturn `failw`, one passing 60 and one 58,
//! merge their common tail. The arm that was split kept its place in the list
//! of blocks that end in a call that never returns, so placement took the
//! head for a block with no way out and moved it past the tail without a
//! branch: the code for code 60 ran off the end of the function. 39 QB
//! programs went wrong at arm64 -O1 (a `SIGSEGV` on an error path).

use std::process::Command;

fn asm(level: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let (input, output) = (dir.path().join("t.ll"), dir.path().join("t.s"));
    std::fs::write(&input, include_str!("data/tail_merge_noreturn_heads.ll")).unwrap();
    let said = Command::new(env!("CARGO_BIN_EXE_llrm-arm64-llc"))
        .args(["-S", level, "-o"])
        .arg(&output)
        .arg(&input)
        .output()
        .unwrap();
    assert!(said.status.success(), "{}", String::from_utf8_lossy(&said.stderr));
    std::fs::read_to_string(&output).unwrap()
}

/// Whether running from the instruction that loads `code` reaches `bl failw`,
/// following unconditional branches and falling through otherwise.
fn reaches_the_call(
    asm: &str,
    code: u32,
) -> bool {
    let lines: Vec<&str> = asm
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('.') || line.starts_with(".L"))
        .collect();
    let label_at = |label: &str| lines.iter().position(|line| line.strip_suffix(':') == Some(label));
    let Some(mut at) =
        lines.iter().position(|line| line.starts_with("movz w1, #") && line.contains(&format!("#{code},")))
    else {
        panic!("premise: no load of {code}:\n{asm}");
    };
    for _ in 0..lines.len() {
        let Some(line) = lines.get(at) else { return false };
        if line.starts_with("bl failw") {
            return true;
        }
        if let Some(target) = line.strip_prefix("b ") {
            match label_at(target.trim()) {
                Some(next) => at = next,
                None => return false,
            }
            continue;
        }
        if line.starts_with("ret") {
            return false;
        }
        at += 1;
    }
    false
}

#[test]
fn a_merged_arm_still_reaches_the_shared_call() {
    for level in ["-O1", "-O2", "-Os"] {
        let code = asm(level);
        assert!(reaches_the_call(&code, 60), "{level}: the code-60 arm runs off the function:\n{code}");
        assert!(reaches_the_call(&code, 58), "{level}: the code-58 arm runs off the function:\n{code}");
    }
}
