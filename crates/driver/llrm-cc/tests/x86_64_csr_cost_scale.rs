//! PINLESS-X86-CSR-SCALE: x86-64 charges a callee-saved register's first use
//! 70% of its push and pop at -O1..-O3 (the pin: 30%), and 30% at -Os.
//! `cons_putc`, whose calls sit on cold arms, pushed three callee-saved
//! registers on every call at -O2 where gcc pushes none (QB cons_putc, 30.6
//! instructions per call, gcc 19.7). Needs `LLRM_LLC` and binutils.

#[path = "common/scratch.rs"]
mod scratch;
#[path = "common/tools.rs"]
mod tools;

use std::process::Command;

const SOURCE: &str = "
extern int chnl_wraps(int);
extern void cons_out(char *, int);
extern int cons_getc(char *);
typedef struct { char *p; unsigned char mode, col, row; int n; } Cons;
void cons_putc(Cons *co, int c) {
  if (co->mode & 0x80) { cons_out(co->p, c); return; }
  if (c != 13 && chnl_wraps(co->col)) { cons_putc(co, 13); cons_putc(co, 10); }
  co->col = c == 13 ? 0 : co->col + 1;
  if (c == 10) { if (cons_getc(co->p)) cons_out(co->p, 7); co->n++; }
  cons_out(co->p, c);
}
";

/// `push` instructions in `cons_putc` built at `level`.
fn pushes(level: &str) -> usize {
    let dir = scratch::dir(&format!("x86-64-csr-scale{level}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("cons.c"), SOURCE).unwrap();
    let mut cc = tools::cc("x86_64-linux");
    cc.env("LLRM_LLC", tools::llc());
    let built = cc
        .args([level, "-w", "-ffreestanding", "-c", "-o"])
        .arg(dir.join("a.o"))
        .arg(dir.join("cons.c"))
        .output()
        .unwrap();
    assert!(built.status.success(), "{}", String::from_utf8_lossy(&built.stderr));
    let dump = Command::new("objdump").args(["-d", "--no-show-raw-insn"]).arg(dir.join("a.o")).output().unwrap();
    let text = String::from_utf8_lossy(&dump.stdout).into_owned();
    let body =
        text.split("<cons_putc>:").nth(1).expect("cons_putc is in the object").split("\n\n").next().unwrap().to_owned();
    body.lines().filter(|line| line.contains("\tpush")).count()
}

/// Seen failing before the change: 3 pushes at -O2, the pin's 30%.
#[test]
fn a_call_on_a_cold_arm_pushes_one_callee_saved_register_at_o2() {
    assert!(pushes("-O2") <= 1, "cons_putc pushes {} callee-saved registers at -O2", pushes("-O2"));
}

#[test]
fn the_size_path_keeps_the_pins_scale() {
    assert_eq!(pushes("-Os"), 3);
}
