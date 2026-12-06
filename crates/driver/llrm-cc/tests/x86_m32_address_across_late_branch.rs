//! m32 `oper_f_cmp` (QB, +2 instructions a function over the pin): the select
//! of an `abs` is made a branch after `cgpaddr` ran, so the `s + 8` the entry
//! loads through was read by a store in a later block and held in a register
//! (`lea esi, [ecx+8]`, one more callee-saved register). The pin's
//! `CodeGenPrepare` sees no branch there and isel folds `[eax+8]` into the
//! store.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

#[test]
fn test_m32_a_store_through_an_address_across_a_late_branch_folds_it() {
    let dir = scratch::dir("late-branch-address");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("d.c"),
        "typedef struct { unsigned char *ip; int pad; int *sp; } S;
void f(S *s) {
  int *sp = s->sp;
  int a = sp[0], b = sp[2];
  int x = a & 0x7fffffff; if (a < 0) x = -x;
  int y = b & 0x7fffffff; if (b < 0) y = -y;
  unsigned char m = x == y ? 2 : x > y ? 1 : 4;
  unsigned char v = *s->ip++;
  sp[2] = -((m & v) != 0);
  s->sp = sp + 2;
}
",
    )
    .unwrap();
    let result = tools::cc("x86_32-linux")
        .env("LLRM_LLC", tools::llc())
        .args(["-O2", "-w", "-S", "-march=i486", "-o"])
        .arg(dir.join("d.s"))
        .arg(dir.join("d.c"))
        .output()
        .unwrap();
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    let asm = std::fs::read_to_string(dir.join("d.s")).unwrap();
    let held: Vec<&str> = asm.lines().filter(|line| line.contains("lea") && line.contains("+8]")).collect();
    assert!(held.is_empty(), "the address is held in a register: {held:?}\n{asm}");
}
