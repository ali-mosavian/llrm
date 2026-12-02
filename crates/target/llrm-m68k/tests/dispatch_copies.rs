//! A computed-goto loop whose handlers share one store before the dispatch:
//! the pin ends with one `jmp` per handler and the entry's (`llc -O1
//! -mcpu=M68020` on this IR: 4, 7 and 13 for 3, 6 and 12 handlers). Branch
//! folding merged the copies of the dispatch back into one, since a block that
//! ends in a table jump had no successors for it: 2 `jmp` at 6 handlers.

use llrm_m68k::driver::{Level, assembly, cpu_of};

fn ir(handlers: usize) -> String {
    let ops = ["add", "xor", "sub", "or", "and", "add", "xor", "sub"];
    let labels: Vec<String> = (0..handlers).map(|i| format!("label %h{i}")).collect();
    let mut out = String::from(
        "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-f80:32-n8:16:32-a:0:16-S16\"\n",
    );
    out += &format!(
        "@tbl = internal constant [{} x ptr] [{}, ptr blockaddress(@run, %done)]\n",
        handlers + 1,
        (0..handlers).map(|i| format!("ptr blockaddress(@run, %h{i})")).collect::<Vec<_>>().join(", "),
    );
    out += "define i32 @run(ptr %code, i32 %n, ptr %p) {\nentry:\n  br label %dispatch\ndispatch:\n";
    out += &format!(
        "  %pc = phi ptr [ %code, %entry ]{}\n",
        (0..handlers).map(|i| format!(", [ %pc{i}, %h{i} ]")).collect::<String>()
    );
    out += &format!(
        "  %acc = phi i32 [ 0, %entry ]{}\n",
        (0..handlers).map(|i| format!(", [ %a{i}, %h{i} ]")).collect::<String>()
    );
    out += "  %op = load i8, ptr %pc, align 1\n  %idx = zext i8 %op to i32\n";
    out += &format!(
        "  %slot = getelementptr [{} x ptr], ptr @tbl, i32 0, i32 %idx\n  %dst = load ptr, ptr %slot, align 2\n",
        handlers + 1
    );
    out += &format!("  indirectbr ptr %dst, [{}, label %done]\n", labels.join(", "));
    for i in 0..handlers {
        out += &format!(
            "h{i}:\n  %pc{i} = getelementptr i8, ptr %pc, i32 {}\n  %v{i} = load i32, ptr %p, align 2\n  %a{i} = {} i32 %acc, %v{i}\n  store i32 %a{i}, ptr %p, align 2\n  br label %dispatch\n",
            i + 1,
            ops[i % 8],
        );
    }
    out + "done:\n  ret i32 %acc\n}\n"
}

#[test]
fn the_dispatch_is_copied_into_every_handler_and_stays_copied() {
    for (handlers, pin) in [(3, 4), (6, 7), (12, 13)] {
        let out = assembly(&ir(handlers), cpu_of("68020").unwrap(), Level::O2).expect("compiles");
        let jumps = out.lines().filter(|line| line.trim_start().starts_with("jmp")).count();
        assert_eq!(jumps, pin, "{handlers} handlers:\n{out}");
    }
}

/// Early tail duplication copied the dispatch's `lea` of the table into every
/// handler and `MachineCSE` kept them (a symbol's `lea` counted as cheap, so it
/// was shared only from an immediate predecessor): 4, 7 and 13 `lea`s at 3, 6
/// and 12 handlers, +208 clk on `tests/run/c/computed_goto.c` at 68000. The pin
/// merges them: 1 (`llc -O2 -mcpu=M68020` on this IR).
#[test]
fn the_tables_address_is_loaded_once_not_per_copy() {
    for cpu in ["68000", "68020"] {
        for handlers in [3, 6, 12] {
            let out = assembly(&ir(handlers), cpu_of(cpu).unwrap(), Level::O2).expect("compiles");
            let loads = out.lines().filter(|line| line.contains("lea") && line.contains("tbl")).count();
            assert_eq!(loads, 1, "{handlers} handlers at {cpu}:\n{out}");
        }
    }
}
