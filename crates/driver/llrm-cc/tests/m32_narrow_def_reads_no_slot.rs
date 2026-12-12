//! m32 -O2 (C6): a byte def that starts a spilled 32-bit value reloaded its
//! slot first. known_loads_walks's `f` read `dword ptr [esp]` before anything
//! wrote it (`mov eax, [esp]; mov al, [esp+56]; mov [esp], eax`, 3 bytes and
//! a load per entry). The pin reloads before a sub-register def only when the
//! def reads the register (InlineSpiller `RI.Reads`).

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

#[test]
fn test_m32_a_slot_is_not_read_before_its_first_write() {
    let dir = scratch::dir("narrow-def-slot");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let source = tools::root().join("tests/run/c/known_loads_walks.c");
    let done = tools::cc("x86_32-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-w", "-S", "-o"])
        .arg(dir.join("k.s"))
        .arg(&source)
        .output()
        .unwrap();
    assert!(done.status.success(), "{}", String::from_utf8_lossy(&done.stderr));
    let asm = std::fs::read_to_string(dir.join("k.s")).unwrap();
    let f: Vec<&str> =
        asm.lines().skip_while(|line| !line.starts_with("f proc")).take_while(|line| !line.starts_with("f endp")).collect();
    let slot = "dword ptr [esp]";
    let first_write = f.iter().position(|line| line.trim_start().starts_with("mov ") && line.contains(&format!("{slot}, ")));
    // premise: `f` spills a value to the slot at [esp]
    let first_write = first_write.unwrap_or_else(|| panic!("f writes no {slot}:\n{}", f.join("\n")));
    let read_before = f[..first_write].iter().find(|line| line.ends_with(slot));
    assert!(read_before.is_none(), "f reads {slot} before writing it ({read_before:?}):\n{}", f.join("\n"));
}
