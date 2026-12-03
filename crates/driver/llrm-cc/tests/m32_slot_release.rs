//! m32 one-slot frame release where callee-saved registers are restored. The
//! pin's `findDeadCallerSavedReg` answers 0 before a `pop`, so it emits `add
//! esp, 4`. -Os departs (DEVIATE SLOT-POP-OS): a `pop` of a dead
//! register is 2 B smaller (this file: 90 B, 92 with our `add`; the pin 88).
//! With nothing to restore the `ret` is next: `pop`.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::path::Path;

fn function(name: &str) -> Vec<String> {
    let dir = scratch::dir(&format!("m32slot-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let done = tools::cc("x86_32-linux")
        .env("LLRM_LLC", tools::llc())
        // The one-slot epilogue shapes pin the 4-aligned frame; the 16-aligned
        // default has its own (x86_32_sysv_aligned_calls).
        .args(["-Os", "-w", "-S", "-march=i486", "-mabi=sysv", "-mstack-alignment=4", "-o"])
        .arg(dir.join("d.s"))
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/c/m32_slot_release.c"))
        .output()
        .unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let asm = std::fs::read_to_string(dir.join("d.s")).unwrap();
    let start = asm.lines().position(|line| line.trim() == format!("{name} proc near")).expect("the function");
    asm.lines()
        .skip(start)
        .take_while(|line| line.trim() != format!("{name} endp"))
        .map(|line| line.trim().to_owned())
        .collect()
}

#[test]
fn test_a_slot_with_registers_to_restore_is_a_pop_at_os() {
    let body = function("slot_with_saved");
    let at = body.iter().position(|line| line == "pop esi").expect("esi is restored");
    assert_eq!(body[at - 1], "pop ecx", "the slot is not popped into a dead register:\n{}", body.join("\n"));
}

#[test]
fn test_a_slot_alone_is_popped_into_a_dead_register_at_the_ret() {
    let body = function("slot_alone");
    let at = body.iter().position(|line| line == "ret").expect("a return");
    assert_eq!(body[at - 1], "pop ecx", "the slot is popped at the ret:\n{}", body.join("\n"));
}
