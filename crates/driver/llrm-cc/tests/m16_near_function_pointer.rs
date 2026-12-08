//! `near` on a pointer to function, as Borland C++ 3.1 reads it. Needs the
//! i8086 clang (`LLRM_CLANG_M16`).

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/target_dir.rs"]
mod target_dir;
#[path = "common/tools.rs"]
mod tools;

use std::process::Command;

const TABLE: &str = r#"
typedef void (near *Take)(int *);
struct Valued { char name[8]; short count; Take take; };

static void near seven(int *p) { *p = 7; }
static void near nine(int *p) { *p = 9; }
static const struct Valued far table[] = {{"a", 1, seven}, {"b", 1, nine}};

int size(void) { return sizeof(struct Valued); }
void run(int *p, unsigned k) { table[k].take(p); }
"#;

/// The clang fork kept `near` on a function and dropped it on a pointer to one:
/// the table held 4-byte pointers called `call dword ptr` into a `proc near`,
/// whose `ret` left the caller's segment on the stack. QCport's `-ticks` was
/// never read and the game ran forever, at every level.
#[test]
fn a_near_function_pointer_is_two_bytes_and_called_near() {
    if !tools::needs("x86_16-dos") {
        return;
    }
    let dir = scratch::dir("llrm-cc-near-fnptr");
    let (source, out) = (dir.join("table.c"), dir.join("table.s"));
    std::fs::write(&source, TABLE).unwrap();
    for level in ["-O1", "-O2", "-Os"] {
        let mut cc: Command = tools::cc("x86_16-dos");
        let run = cc.env("LLRM_LLC", tools::llc()).args(["-S", level, "-o"]).arg(&out).arg(&source).output().unwrap();
        assert!(run.status.success(), "{level}: {}", String::from_utf8_lossy(&run.stderr));
        let listing = std::fs::read_to_string(&out).unwrap();
        assert!(listing.contains("proc near"), "{level}:\n{listing}");
        // The table holds offsets, and no call through it takes a segment.
        assert!(listing.contains("dw _seven") && !listing.contains("dd _seven"), "{level}:\n{listing}");
        assert!(!listing.contains("call dword ptr"), "{level}:\n{listing}");
        assert!(listing.contains("mov ax, 12\n"), "{level} sizeof:\n{listing}");
    }
}
