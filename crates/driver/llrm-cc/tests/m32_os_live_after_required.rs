//! m32 -Os (FC-LIVE-AFTER): a digit loop `do { d = m % 10; m /= 10 } while (m)`
//! moved twice a trip, `mov eax, ecx` before the `div` and `mov ecx, eax`
//! after it. The tip made one (`mov ecx, eax`): m16 IFOUT +3 B in every BASIC
//! EXE when it became two.

#[path = "common/target_dir.rs"]
mod target_dir;

use std::path::Path;
use std::process::Command;

const SOURCE: &str = "extern volatile unsigned D;
unsigned digits(unsigned long m, char *out)
{
    char tmp[10];
    unsigned n = 0, d = D;
    do {
        tmp[n++] = '0' + m % d;
        m /= d;
    } while (m);
    while (n)
        *out++ = tmp[--n];
    return n;
}
";

fn listing() -> String {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("livefter-{}", std::process::id()));
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("d.c"), SOURCE).unwrap();
    let result = Command::new(env!("CARGO_BIN_EXE_llrm-cc-bin"))
        .env("LLRM_CC_TARGET", "x86_32-linux")
        .env(
            "LLRM_LLC",
            std::env::var_os("LLRM_LLC").unwrap_or_else(|| target_dir::of(&root).join("release/llrm-llc").into()),
        )
        .args(["-Os", "-w", "-S", "-march=i486", "-mabi=sysv", "-o"])
        .arg(dir.join("d.s"))
        .arg(dir.join("d.c"))
        .output()
        .unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    std::fs::read_to_string(dir.join("d.s")).unwrap()
}

/// The loop around the `div`: from its label to the jump back.
fn trip(listing: &str) -> Vec<&str> {
    let lines: Vec<&str> = listing.lines().map(str::trim).collect();
    let div = lines.iter().position(|line| line.starts_with("div")).expect("a div");
    let top = lines[..div].iter().rposition(|line| line.ends_with(':')).expect("a label");
    let back = div + lines[div..].iter().position(|line| line.starts_with('j')).expect("a jump");
    lines[top..=back].to_vec()
}

#[test]
fn test_m32_os_a_digit_loop_moves_once_a_trip() {
    let listing = listing();
    let moves = trip(&listing)
        .into_iter()
        .filter(|line| {
            line.strip_prefix("mov e")
                .is_some_and(|rest| rest.split_once(", e").is_some_and(|(_, from)| !from.contains('[')))
        })
        .count();
    assert_eq!(moves, 1, "{moves} register moves a trip, the tip made 1:\n{listing}");
}
