//! IR to sdasz80 text through allocation and expansion.

use llrm_z80::compile::{allocated, lines, machine_function, text};
use llrm_z80::driver::{Level, Request};

const DATALAYOUT: &str = "e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8";

fn compiled(
    body: &str,
    name: &str,
) -> String {
    let ir = format!("target datalayout = \"{DATALAYOUT}\"\n{body}");
    text(&ir, name, 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"))
}

/// -O2 without the full unroll, for the tests that need crc16's spills.
fn unrolled_off() -> Request {
    Request { passes: vec!["-fno-unroll-loops".into()], ..Request::new(Level::O2) }
}

#[test]
fn dump() {
    for (name, ir) in [
        ("zero", "define i8 @zero() {\n  ret i8 0\n}"),
        ("add8", "define i8 @add8(i8 %a, i8 %b) {\n  %r = add i8 %a, %b\n  ret i8 %r\n}"),
        ("add16", "define i16 @add16(i16 %a, i16 %b) {\n  %r = add i16 %a, %b\n  ret i16 %r\n}"),
        (
            "max8",
            "define i8 @max8(i8 %a, i8 %b) {\n  %c = icmp ugt i8 %a, %b\n  %r = select i1 %c, i8 %a, i8 %b\n  ret i8 %r\n}",
        ),
    ] {
        let request = Request::new(Level::O2);
        let text_ir = format!("target datalayout = \"{DATALAYOUT}\"\n{ir}");
        match machine_function(&text_ir, name, &request) {
            Ok(f) => {
                for b in &f.blocks {
                    eprintln!("{name} block {}: phis {:?}", b.id, b.phis);
                    for i in &b.insts {
                        eprintln!("   {:?} {:?}", i.kind, i.operands);
                    }
                }
            }
            Err(why) => eprintln!("{name}: machine function: {why}"),
        }
        if let Ok((f, a, _)) = allocated(&text_ir, name, &request) {
            for b in &f.blocks {
                eprintln!("{name} allocated block {}:", b.id);
                for i in &b.insts {
                    eprintln!("   {:?} {:?}", i.kind, i.operands);
                }
            }
            eprintln!("assignment {:?}", a.0.iter().map(|r| llrm_z80::REGISTER_INFO.name(*r)).collect::<Vec<_>>());
        }
        eprintln!(
            "{name}:\n{}",
            match text(&text_ir, name, 0, &request) {
                Ok(t) => t,
                Err(why) => format!("ERR {why}"),
            }
        );
        let _ = compiled;
    }
}

/// `ld b, c` was dropped as an identity because `b` and `c` share the root
/// `bc`; a select then returned the wrong byte.
#[test]
fn a_copy_between_the_two_bytes_of_a_pair_is_kept() {
    use llrm_spike_mf::regalloc::Assignment;
    use llrm_z80::compile::remove_identity_copies;
    use llrm_z80::mfunc::{Block, Inst, MFunction, Operand, Reg};
    use llrm_z80::regalloc::Class;
    let mut function = MFunction::new("f");
    function.classes = vec![Class::Gr8, Class::Gr8];
    let copy = Inst::copy(Reg::Virt(1), Reg::Virt(0));
    function.blocks.push(Block { id: 0, insts: vec![copy], phis: Vec::new() });
    remove_identity_copies(&mut function, &Assignment(vec![llrm_z80::reg::C, llrm_z80::reg::B]));
    assert_eq!(function.blocks[0].insts.len(), 1);
    remove_identity_copies(&mut function, &Assignment(vec![llrm_z80::reg::C, llrm_z80::reg::C]));
    assert!(function.blocks[0].insts.is_empty());
    let _ = Operand::Imm(0);
}

/// A byte taken from a pair was copied to a spare register first
/// (`ld d, c` / `ld (hl), d` / `cp a, d`): three bytes and 12 T-states a loop
/// that read `c` directly.
#[test]
fn a_byte_of_a_pair_is_read_in_place() {
    let ir = include_str!("kernels/ir/fill.ll");
    let out = text(ir, "fill", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    // the byte is stored and compared from the register it lives in, `c`
    // or, with the induction variable in `b`, `b`
    assert!(out.contains("ld (hl), ") && out.contains("cp a, "), "{out}");
    assert!(!out.contains("ld d, c") && !out.contains("ld d, b"), "{out}");
}

/// The loaded byte went to a spare pair and the running sum to `hl`, so the
/// sum was spilled to the frame every iteration: 48 bytes and 2519 T-states for
/// a loop that fits 21 bytes with no frame access.
#[test]
fn a_value_made_for_a_fixed_register_is_made_there() {
    let ir = include_str!("kernels/ir/sum16.ll");
    let out = text(ir, "sum16", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(!out.contains("(ix)"), "{out}");
}

/// Both halves of `x << 1 ^ 0x1021` were computed before the test of the top
/// bit, kept in `bc`, and copied to the frame: crc16 took 122 bytes and 21373
/// T-states where the xor belongs on the one path that needs it.
#[test]
fn a_value_only_one_side_of_a_select_needs_is_made_on_that_side() {
    let ir = include_str!("kernels/ir/crc16.ll");
    let out = text(ir, "crc16", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    let (test, xor) = (
        out.find("jr nc, ").expect("branches on the top bit (the shift's carry)"),
        out.find("xor a, #33").expect("xors the low byte"),
    );
    assert!(test < xor, "{out}");
}

/// The arguments a function keeps in its frame were stored with `ld -1(ix), a`
/// / `ld -4(ix), l` / `ld -3(ix), h` after a pair of `push af` (crc16): 9 B
/// more than the prologue's `push af` / `push hl`. Hand-built, so the
/// allocation of the kernel does not decide it.
#[test]
fn the_prologue_pushes_the_arguments_a_function_keeps_in_its_frame() {
    use llrm_spike_mf::regalloc::Assignment;
    use llrm_z80::expand::{Line, finish, reads};
    use llrm_z80::mfunc::{Block, Inst, Kind, MFunction, Operand, Reg};
    use llrm_z80::regalloc::Class;
    let mut function = MFunction::new("f");
    function.classes = vec![Class::Gr16, Class::Gr8, Class::Gr8];
    let insts = vec![
        Inst::new(Kind::Op("SPILL16"), vec![Operand::Frame(0), Operand::Use(Reg::Virt(0))]),
        Inst::new(Kind::Op("SPILL8"), vec![Operand::Frame(1), Operand::Use(Reg::Virt(1))]),
        Inst::new(Kind::Op("RELOAD8"), vec![Operand::Def(Reg::Virt(2)), Operand::Frame(1)]),
        Inst::new(Kind::Op("RET"), vec![]),
    ];
    function.blocks.push(Block { id: 0, insts, phis: Vec::new() });
    let assignment = Assignment(vec![llrm_z80::reg::HL, llrm_z80::reg::A, llrm_z80::reg::B]);
    let lines =
        finish(&function, &assignment, 0, &[(0, 2), (1, 1)], reads(&function)).unwrap_or_else(|why| panic!("{why}"));
    let insts: Vec<&str> = lines
        .iter()
        .filter_map(|line| match line {
            Line::Inst(text) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert!(insts.windows(2).any(|pair| pair == ["push af", "push hl"]), "{insts:?}");
    assert!(!insts.iter().any(|line| line.starts_with("ld -") && line.contains("(ix), ")), "{insts:?}");
}

/// crc16 (loops not unrolled, which would free the registers it spilled)
/// reloaded its pointer from the slot at SP with `ld c, -3(ix)` / `ld b,
/// -2(ix)`, 6 B and 38 T-states on each of its trips; `pop bc` / `push bc` is 2
/// B and 21.
#[test]
fn the_slot_at_sp_is_reloaded_by_pop_and_push() {
    let ir = include_str!("kernels/ir/crc16.ll");
    let out = text(ir, "crc16", 0, &unrolled_off()).unwrap_or_else(|why| panic!("{why}"));
    let lines: Vec<&str> = out.lines().map(str::trim).collect();
    assert!(lines.windows(2).any(|pair| pair == ["pop bc", "push bc"]), "{out}");
}

/// A spilled byte (crc16, loops not unrolled) was reloaded into a register
/// just to be compared
/// (`ld c, -1(ix)` / `cp a, c`): a byte more and 4 T-states than `cp a,
/// -1(ix)`.
#[test]
fn a_reloaded_operand_is_read_from_the_frame() {
    let ir = include_str!("kernels/ir/crc16.ll");
    let out = text(ir, "crc16", 0, &unrolled_off()).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.lines().any(|line| line.trim().starts_with("cp a, ") && line.ends_with("(ix)")), "{out}");
}

/// A spilled byte stepped by one was reloaded, stepped and stored back
/// (`ld b, -1(ix)` / `inc b` / `ld -1(ix), b`): 7 bytes and 42 T-states for
/// `inc -1(ix)`'s 3 and 23.
#[test]
fn a_reloaded_byte_stepped_and_spilled_back_is_stepped_in_the_frame() {
    use llrm_spike_mf::regalloc::Assignment;
    use llrm_z80::expand::{Line, finish, reads};
    use llrm_z80::mfunc::{Block, Inst, Kind, MFunction, Operand, Reg};
    use llrm_z80::regalloc::Class;
    let mut function = MFunction::new("f");
    function.classes = vec![Class::Gr8, Class::Gr8];
    let (loaded, stepped) = (Reg::Virt(0), Reg::Virt(1));
    let insts = vec![
        Inst::new(Kind::Op("RELOAD8"), vec![Operand::Def(loaded), Operand::Frame(0)]),
        Inst::new(Kind::Op("INC8"), vec![Operand::Def(stepped), Operand::Use(loaded)]),
        Inst::new(Kind::Op("SPILL8"), vec![Operand::Frame(0), Operand::Use(stepped)]),
        Inst::new(Kind::Op("RET"), vec![]),
    ];
    function.blocks.push(Block { id: 0, insts, phis: Vec::new() });
    let assignment = Assignment(vec![llrm_z80::reg::B, llrm_z80::reg::B]);
    let lines = finish(&function, &assignment, 0, &[(0, 1)], reads(&function)).unwrap_or_else(|why| panic!("{why}"));
    let insts: Vec<&str> = lines
        .iter()
        .filter_map(|line| match line {
            Line::Inst(text) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert!(insts.iter().any(|text| text.starts_with("inc ") && text.ends_with("(ix)")), "{insts:?}");
    assert!(!insts.iter().any(|text| text.starts_with("ld b")), "{insts:?}");
}

/// A spilled word stepped when the carry says so (`add hl, bc; jr nc, 1$; inc
/// de`) was reloaded, stepped and stored back (`ld e, -8(ix)` / `ld d, -7(ix)`
/// / `inc de` / two stores: 15 B, 88 T, div_constants_short's carry steps); the
/// carry runs through the frame cell (`inc -8(ix)` / `jr nz` / `inc -7(ix)`: 10
/// B).
#[test]
fn a_reloaded_word_stepped_on_a_carry_and_spilled_back_is_stepped_in_the_frame() {
    use llrm_spike_mf::regalloc::Assignment;
    use llrm_z80::expand::{Line, finish, reads};
    use llrm_z80::mfunc::{Block, Inst, Kind, MFunction, Operand, Reg};
    use llrm_z80::regalloc::Class;
    let mut function = MFunction::new("f");
    function.classes = vec![Class::Gr16, Class::Gr16];
    let (loaded, stepped) = (Reg::Virt(0), Reg::Virt(1));
    let insts = vec![
        Inst::new(Kind::Op("RELOAD16"), vec![Operand::Def(loaded), Operand::Frame(0)]),
        Inst::new(Kind::Op("INC16c"), vec![Operand::Def(stepped), Operand::Use(loaded), Operand::Imm(3)]),
        Inst::new(Kind::Op("SPILL16"), vec![Operand::Frame(0), Operand::Use(stepped)]),
        Inst::new(Kind::Op("RET"), vec![]),
    ];
    function.blocks.push(Block { id: 0, insts, phis: Vec::new() });
    let assignment = Assignment(vec![llrm_z80::reg::DE, llrm_z80::reg::DE]);
    let lines = finish(&function, &assignment, 0, &[(0, 2)], reads(&function)).unwrap_or_else(|why| panic!("{why}"));
    let insts: Vec<&str> = lines
        .iter()
        .filter_map(|line| match line {
            Line::Inst(text) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(insts.iter().filter(|text| text.starts_with("inc ") && text.ends_with("(ix)")).count(), 2, "{insts:?}");
    assert!(!insts.iter().any(|text| text.starts_with("ld e") || text.starts_with("ld d")), "{insts:?}");
}

/// The divisor 10 was kept in `de` across the call, so it was spilled to the
/// frame and loaded back for the compare (`ld -3(ix), e` / `ld c, -3(ix)`); a
/// constant is loaded again where it is wanted.
#[test]
fn a_constant_is_loaded_again_rather_than_spilled() {
    let ir = include_str!("kernels/ir/digits.ll");
    let out = text(ir, "digits", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(!out.contains("ld -3(ix)") && !out.contains("ld -2(ix)"), "{out}");
}

/// A word compared with a constant loaded the constant into a pair first
/// (`ld bc, #10` / `sub a, c` / `sbc a, b`): the bytes of the constant are
/// operands (`sub a, #10` / `sbc a, #0`).
#[test]
fn a_word_compared_with_a_constant_takes_its_bytes_as_operands() {
    let ir = include_str!("kernels/ir/digits.ll");
    let out = text(ir, "digits", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("sub a, #10") && out.contains("sbc a, #0"), "{out}");
}

/// `x ^ (b << 8)` moved the byte to the high half over a zero and xored both
/// halves (`ld h, l` / `ld l, #0` / `ld a, l` / `xor a, e`): the Pat for it
/// was dropped by tblgen without a word because its nested results were
/// untyped. The low byte is left alone and the high one xored.
#[test]
fn a_xor_with_a_byte_in_the_high_half_changes_only_the_high_half() {
    let ir = include_str!("kernels/ir/crc16.ll");
    let out = text(ir, "crc16", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(!out.contains("ld l, #0") && !out.contains("xor a, e"), "{out}");
}

/// Two selects on one compare with a `sub` between them: the second `jr c`
/// read the carry of that `sub`, not of the compare, so gcd returned 4 where
/// the answer is 6. Whichever way it is avoided (the `sub` moved clear, the
/// compare made again), the last flag writer before a `jr` is a `cp`.
#[test]
fn a_flag_reader_after_a_clobber_reads_the_flags_of_its_compare() {
    let ir = "define i8 @f(i8 %a, i8 %b) {\n  %c = icmp ugt i8 %a, %b\n  %x = select i1 %c, i8 %b, i8 0\n  %d = sub i8 %a, %x\n  %y = select i1 %c, i8 0, i8 %a\n  %e = sub i8 %b, %y\n  %r = xor i8 %d, %e\n  ret i8 %r\n}";
    let out = compiled(ir, "f");
    let writes_flags = |line: &str| {
        let op = line.trim().split_whitespace().next().unwrap_or("");
        matches!(
            op,
            "cp" | "sub" | "sbc" | "add" | "adc" | "inc" | "dec" | "and" | "or" | "xor" | "neg"
        )
    };
    let body: Vec<&str> = out.lines().collect();
    let mut readers = 0;
    for (at, line) in body.iter().enumerate().filter(|(_, line)| line.trim().starts_with("jr ")) {
        if line.trim().starts_with("jr L") {
            continue;
        }
        readers += 1;
        let writer = body[..at].iter().rev().find(|line| writes_flags(line)).expect("a flag writer");
        assert!(writer.trim().starts_with("cp"), "{writer} feeds {line}\n{out}");
    }
    assert!(readers >= 1, "{out}");
}

/// A byte loaded into `a` and stored through a pair other than `hl` went
/// through `hl` anyway (`ld a, (bc)` / `ex de, hl` / `ld (hl), a`): the check
/// for a value made in `a` read the pointer operand.
#[test]
fn a_byte_in_a_is_stored_through_any_pair() {
    let ir = "target datalayout = \"e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8\"\n\
        define void @cp(ptr %a, ptr %b, ptr %c) {\n  %v = load i8, ptr %c\n  store i8 %v, ptr %b\n  %w = load i8, ptr %a\n  store i8 %w, ptr %c\n  ret void\n}\n";
    let out = text(ir, "cp", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("ld (de), a") && out.contains("ld (bc), a") && !out.contains("ex de, hl"), "{out}");
}

/// `find` made `ld hl, #buf` on every trip of its loop: 415 T-states against
/// SDCC's 387. Made once before the loop it is 365.
#[test]
fn a_constant_added_in_a_loop_is_made_before_the_loop() {
    let ir = include_str!("kernels/ir/find.ll");
    let out = text(ir, "find", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    let (made, looped) = (out.find("#_buf").expect("loads the address"), out.find("L0_1:").expect("has the loop"));
    assert!(made < looped && out.matches("#_buf").count() == 1, "{out}");
}

/// A byte loaded through `hl` and then compared or added was loaded into a
/// register first (`ld a, (hl)` / `cp a, c`): `find` was 18 B and `sum_arr` 18
/// B. `cp a, (hl)` and `add a, (hl)` read the memory themselves.
#[test]
fn a_byte_read_by_an_alu_op_is_read_from_memory() {
    let find = text(include_str!("kernels/ir/find.ll"), "find", 0, &Request::new(Level::O2)).expect("compiles");
    assert!(find.contains("cp a, (hl)") && !find.contains("ld a, (hl)"), "{find}");
    let sum = text(include_str!("kernels/ir/sum_arr.ll"), "sum_arr", 0, &Request::new(Level::O2)).expect("compiles");
    assert!(sum.contains("add a, (hl)"), "{sum}");
}

/// A loaded byte that is widened went to a byte register and was copied to the
/// pair's low half (`ld d, (hl)` / `ld e, d` / `ld d, #0`): scmp took a byte
/// and 4 T-states more per widened load. (A word minus the widened byte: with
/// the byte on both sides it is `SUBZX8`.)
#[test]
fn a_widened_load_goes_to_the_pairs_low_half() {
    let out = compiled(
        "define i16 @w(ptr %p, i16 %x) {\n  %v = load i8, ptr %p\n  %z = zext i8 %v to i16\n  %r = sub i16 %x, %z\n  ret i16 %r\n}",
        "w",
    );
    let direct = ["ld c, (hl)\n\tld b, #0", "ld e, (hl)\n\tld d, #0"].iter().any(|pair| out.contains(pair));
    assert!(direct && !out.contains("ld c, b") && !out.contains("ld e, d"), "{out}");
}

/// `gcd`'s guard and latch both compare `cp a, l`; tail merging did not cross
/// from the guard into the loop at -Oz, so the test was emitted twice (14
/// instructions, 17 B); the pin merges across loops before placement: 13, 16 B.
#[test]
fn a_guard_and_a_latch_with_the_same_test_share_it_where_bytes_come_first() {
    let out = text(include_str!("kernels/ir/gcd.ll"), "gcd", 0, &Request::new(Level::Oz)).expect("compiles");
    let instructions = out.lines().filter(|line| line.starts_with('\t') && !line.starts_with("\t.")).count();
    assert_eq!(instructions, 13, "{out}");
}

/// The merge leaves the loop's test at the bottom behind one entry jump (12 T
/// per call): -3 B for xs8 at -O2 (25 B, 524 T against 28 B, 507 T), a trade
/// speed does not make.
#[test]
fn a_loop_is_not_entered_by_a_jump_to_a_merged_test_at_o2() {
    let out = text(include_str!("kernels/ir/xs8.ll"), "xs8", 0, &Request::new(Level::O2)).expect("compiles");
    let first = out.lines().map(str::trim).find(|line| !line.starts_with('.') && !line.ends_with(':'));
    assert!(first.is_some_and(|line| !line.starts_with("jr ")), "{out}");
}

/// `fib`'s loop counted `a` down with `dec a`, added with `add hl, bc` and then
/// tested `a` again with `or a, a` before `ret z`: `add hl, rr` leaves the zero
/// flag, so `dec a`'s still stood (23 B, 685 T, 112 instructions; 22, 637, 100
/// without the test).
#[test]
fn a_zero_flag_stands_through_a_16_bit_add() {
    let out = text(include_str!("kernels/ir/fib.ll"), "fib", 0, &Request::new(Level::O2)).expect("compiles");
    // the counter is stepped before or after the add; either way the flag
    // stands for `ret z`
    assert!(out.contains("ret z") && !out.contains("add hl, bc\n\tor a, a"), "{out}");
    assert_eq!(out.matches("or a, a").count(), 1, "only the entry test: {out}");
}

/// The adds of a use after the loop were rated every trip, so LSR kept the
/// loop as written and `lz4` -Oz grew a second pointer's setup: 168
/// instructions against 159 with the adds rated as run once.
#[test]
fn an_add_after_the_loop_is_rated_once_not_every_trip() {
    let out = text(include_str!("kernels/ir/lz4.ll"), "lz4", 0, &Request::new(Level::Oz)).expect("compiles");
    let instructions = out.lines().filter(|line| line.starts_with('\t') && !line.starts_with("\t.")).count();
    assert!(instructions <= 160, "{instructions} instructions\n{out}");
}

/// `sum4`'s rotated loop was `dec b; inc hl; jr nz`: the pointer step sat
/// between the decrement and the branch, so no `djnz` formed (12 B, 172 T, 22
/// instructions at -O2; 11 B, 160 T, 18 with it). sum4 is unrolled at -O2 now;
/// sum_arr has the same loop.
#[test]
fn a_decrement_behind_a_pointer_step_is_a_djnz() {
    let out = text(include_str!("kernels/ir/sum_arr.ll"), "sum_arr", 0, &Request::new(Level::O2)).expect("compiles");
    assert!(out.contains("djnz") && !out.contains("dec b"), "{out}");
}

/// `digits` kept its counter across the divide call in a frame slot (`ld
/// -1(ix), b` / `ld b, -1(ix)`) with 13 bytes of frame setup and teardown: 89 B
/// at -Oz against SDCC's 76. As `push bc` / `pop bc` it needs no frame.
#[test]
fn a_spill_slot_that_is_a_stack_is_push_and_pop() {
    let out = text(include_str!("kernels/ir/digits.ll"), "digits", 0, &Request::new(Level::Oz)).expect("compiles");
    assert!(
        out.contains("push bc") && out.contains("pop bc") && !out.contains("(ix)") && !out.contains("push ix"),
        "{out}"
    );
}

/// With `has_cmov` left true, gcd's `if (a > b) a -= b; else b -= a;` was
/// turned into a select before the branch and came out 30 B / 462 T at -O2
/// (SDCC 21 B / 295 T). A select is a branch on the Z80: 22 B / 285 T.
#[test]
fn a_select_is_a_branch_and_gcd_is_the_branch_loop() {
    let ir = include_str!("kernels/ir/gcd.ll");
    let out = text(ir, "gcd", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    let instructions = out.lines().filter(|l| l.starts_with('\t') && !l.trim_start().starts_with('.')).count();
    assert!(instructions <= 19, "{instructions} instructions\n{out}");
}

/// `slen`'s pointer loop is `strlen` (LoopIdiomRecognize, once the compile
/// states the routine) and the runtime's `cpir` routine, expanded at its sole
/// call, replaces it: a counter loop was 10 B / 482 T-states, this is 12 B /
/// 340 against SDCC's 13 / 437.
#[test]
fn a_loop_over_a_string_is_the_runtimes_strlen() {
    let out = text(include_str!("kernels/ir/slen.ll"), "slen", 0, &Request::new(Level::O2))
        .unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("jp __strlen") && !out.contains("jr"), "{out}");
}

/// A pair copy moved both halves: crc16's `bit 7, h` on a copy of `de` came
/// with `ld l, e` for a `l` nothing reads, a byte and 4 T-states on each of 8
/// trips. A half that is dead after the copy is not moved (`PhysLiveness`).
#[test]
fn a_pair_copy_moves_only_the_halves_that_are_read() {
    let ir = include_str!("kernels/ir/crc16.ll");
    let out = text(ir, "crc16", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(!out.contains("ld l, e") && !out.contains("bit 7, h"), "{out}");
}

/// crc16: the pointer and the length fit in `hl` and `a` through the loops,
/// but the allocator gave a short-lived byte to `h`, evicted the pointer and
/// spilled both to the frame: 77 B against SDCC's 59. Spill-free needs no
/// frame access. Waits for greedy's eviction order (greedy-anyisa, 11-08).
#[test]
#[ignore = "Z80-SLOT-READ-PEEK until 2026-11-30: the loop pointer is a push/pop slot read by peek each trip"]
fn a_function_whose_values_fit_in_registers_makes_no_frame_access() {
    let out = text(include_str!("kernels/ir/crc16.ll"), "crc16", 0, &Request::new(Level::Oz))
        .unwrap_or_else(|why| panic!("{why}"));
    assert!(!out.contains("(ix)"), "{out}");
}

/// The same function once the inner loop is unrolled: LSR sees the outer loop
/// as innermost, reduces `data[i]` to a pointer and the code has no frame
/// access. Bytes come first (ruling 11-14), so -O2 no longer unrolls it (+67 B)
/// and the loop pointer is a frame slot again (row Z80-SLOT-READ-PEEK).
#[test]
#[ignore = "Z80-SLOT-READ-PEEK until 2026-11-30: -O2 keeps the inner loop (bytes first), the pointer is a push/pop slot"]
fn crc16_with_its_inner_loop_unrolled_makes_no_frame_access() {
    let out = text(include_str!("kernels/ir/crc16.ll"), "crc16", 0, &Request::new(Level::O2))
        .unwrap_or_else(|why| panic!("{why}"));
    assert!(!out.contains("(ix)"), "{out}");
}

/// bsearch8: the base pointer and a bound spill (`ld l, -2(ix)`, `ld -3(ix),
/// d`) in a loop with registers to spare: 68 B / 790 T against SDCC's 56 / 702.
#[test]
#[ignore = "Z80-SLOT-READ-PEEK until 2026-11-30: the base pointer is a push/pop slot read by peek each trip"]
fn a_search_loop_keeps_its_base_pointer_in_a_register() {
    let out = text(include_str!("kernels/ir/bsearch8.ll"), "bsearch8", 0, &Request::new(Level::O2))
        .unwrap_or_else(|why| panic!("{why}"));
    assert!(!out.contains("(ix)"), "{out}");
}

/// scmp: two pointers read through `(hl)` are copied into `hl` on every trip
/// (`ld l, e; ld h, d`, `ld l, c; ld h, b`): 41 B / 218 T against SDCC's
/// 24 / 147. A pointer that is only ever read through `(hl)` lives in `hl`.
#[test]
fn a_pointer_read_through_hl_in_a_loop_is_not_copied_into_hl_each_trip() {
    let out = text(include_str!("kernels/ir/scmp.ll"), "scmp", 0, &Request::new(Level::O2))
        .unwrap_or_else(|why| panic!("{why}"));
    let start = out.find("L0_2:").expect("the loop label");
    let end = out[start..].find("nz, L0_2").expect("the back edge") + start;
    assert!(!out[start..end].contains("ld l,"), "{out}");
}

/// scmp copied `bc` into `hl` (`ld l, c; ld h, b`) on every trip only to
/// `ld a, (hl)`: 2 B and 8 T-states a trip that `ld a, (bc)` does not take. A
/// pointer copied into `hl` just to load into or store from `a`, with `hl`
/// dead after, is read through its own pair.
#[test]
fn a_pointer_copied_into_hl_only_to_load_a_is_read_through_its_own_pair() {
    let out = text(include_str!("kernels/ir/scmp.ll"), "scmp", 0, &Request::new(Level::O2))
        .unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("ld a, (bc)"), "{out}");
}

/// The carry out of a wide add is `select(sum == b, carry_in, sum < b)`: one
/// 16-bit compare read for its zero flag and its carry. It was a borrow chain
/// (`sub a, e; sbc a, d`), whose zero flag is that of the high byte alone, and
/// the byte made from the carry used `dec`, which sets it again: an `i64` add
/// returned 0 in the high word where 4 was right. Both flags are the compare's.
#[test]
fn a_compare_read_for_equal_and_for_below_sets_both_flags_of_the_word() {
    let ir = "define i8 @f(i16 %s, i16 %b, i8 %cin) {\n\
              \x20 %e = icmp eq i16 %s, %b\n  %u = icmp ult i16 %s, %b\n  %z = zext i1 %u to i8\n\
              \x20 %r = select i1 %e, i8 %cin, i8 %z\n  ret i8 %r\n}\n";
    let out = compiled(ir, "f");
    assert!(out.matches("cp a, ").count() == 2 && !out.contains("sbc a,"), "{out}");
}

/// `reverse` at -Oz compared `a` with the counter without ever loading `a`
/// from it: the byte of the counter pair was given `a` itself, its copy into
/// `a` was dropped as the identity, and the pass that reads a byte from its
/// pair's half saw no use of the byte and deleted the `LO` that made it. The
/// compare read `a` implicitly. The loop exited at once and returned 3, not 6.
#[test]
fn a_byte_made_in_a_register_that_a_later_instruction_reads_is_still_made() {
    use llrm_spike_mf::Assignment;
    use llrm_z80::mfunc::{Block, Inst, Kind, MFunction, Operand, Reg};
    use llrm_z80::{reg, regalloc::Class};
    let mut function = MFunction::new("f");
    function.classes = vec![Class::Gr16, Class::Gr8];
    function
        .blocks
        .push(
            Block {
                id: 0,
                insts: vec![
                    Inst::new(Kind::Op("LD16ri"), vec![Operand::Def(Reg::Virt(0)), Operand::Imm(0)]),
                    Inst::new(Kind::Op("LO"), vec![Operand::Def(Reg::Virt(1)), Operand::Use(Reg::Virt(0))]),
                    Inst::new(
                        Kind::Op("CP8r"),
                        vec![
                            Operand::Def(Reg::Phys(reg::FLAGS)),
                            Operand::Use(Reg::Phys(reg::A)),
                            Operand::Use(Reg::Phys(reg::B)),
                        ],
                    ),
                ],
                phis: Vec::new(),
            },
        );
    // v0 in hl, its low byte given a
    let assignment = Assignment(vec![reg::HL, reg::A]);
    llrm_z80::compile::use_lanes_in_place(&mut function, &assignment);
    assert!(function.blocks[0].insts.iter().any(|inst| inst.kind == Kind::Op("LO")), "{:?}", function.blocks[0].insts);
}

/// A copy back into the register another copy read from stayed: gcd's argument
/// went `ld b, a` / `ld a, b` before its compare, one instruction more than
/// the entry copy joined into `a`. `ld a, c` after `ld b, a` is no copy back:
/// `b` and `c` are lanes of one pair, not one register.
#[test]
fn a_copy_back_into_the_register_just_copied_from_is_dropped_between_bytes_only() {
    use llrm_spike_mf::Assignment;
    use llrm_z80::mfunc::{Block, Inst, Kind, MFunction, Operand, Reg};
    use llrm_z80::{reg, regalloc::Class};
    let copy =
        |to: u32, from: u32| Inst::new(Kind::Copy, vec![Operand::Def(Reg::Virt(to)), Operand::Use(Reg::Virt(from))]);
    let mut function = MFunction::new("f");
    function.classes = vec![Class::Gr8; 3];
    function.blocks.push(Block { id: 0, insts: vec![copy(1, 0), copy(0, 1), copy(0, 2)], phis: Vec::new() });
    // v0 a, v1 b, v2 c: the second copy is a copy back, the third is not
    let assignment = Assignment(vec![reg::A, reg::B, reg::C]);
    llrm_z80::compile::remove_copies_back(&mut function, &assignment);
    assert_eq!(function.blocks[0].insts.len(), 2, "{:?}", function.blocks[0].insts);
}

/// fletcher -Oz never finished compiling: two copies that touch neither
/// register each other's, with nothing between them and the branch, took turns
/// moving to the end of the block for ever. Run on a thread, so a hang fails.
#[test]
fn copies_ahead_of_a_branch_with_nothing_between_do_not_trade_places_for_ever() {
    use llrm_spike_mf::Assignment;
    use llrm_z80::mfunc::{Block, Inst, Kind, MFunction, Operand, Reg};
    use llrm_z80::{reg, regalloc::Class};
    let copy =
        |to: u32, from: u32| Inst::new(Kind::Copy, vec![Operand::Def(Reg::Virt(to)), Operand::Use(Reg::Virt(from))]);
    let jump = Inst { terminator: true, barrier: true, ..Inst::new(Kind::Op("JP"), vec![Operand::Block(0)]) };
    let mut function = MFunction::new("f");
    function.classes = vec![Class::Gr8; 4];
    function.blocks.push(Block { id: 0, insts: vec![copy(1, 0), copy(3, 2), jump], phis: Vec::new() });
    let assignment = Assignment(vec![reg::A, reg::B, reg::C, reg::D]);
    let (done, finished) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        llrm_z80::compile::sink_copies_to_the_branch(&mut function, &assignment);
        let _ = done.send(());
    });
    assert!(
        finished.recv_timeout(std::time::Duration::from_secs(20)).is_ok(),
        "sink_copies_to_the_branch did not return"
    );
}

/// xs8's `x << 3` was `sla a` x3 (2 B / 8 T a bit) and its `x >> 5` `srl a` x5:
/// 35 B / 737 T against SDCC's 26 B / 546 T. A byte shifted left in `a` is
/// `add a, a`; a logical right shift by two or more, with the flags dead, is
/// `rlca`/`rrca` the short way round and an `and` of the surviving bits.
#[test]
fn a_byte_shifted_in_a_is_doublings_and_a_rotate_with_a_mask() {
    let ir = include_str!("kernels/ir/xs8.ll");
    let out = text(ir, "xs8", 0, &Request::new(Level::Oz)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.matches("add a, a").count() >= 4 && out.matches("rlca").count() == 3, "{out}");
    assert!(out.contains("and a, #7") && !out.contains("sla a") && !out.contains("srl a"), "{out}");
}

/// minmax's `lo`, merged by a branch, was copied in ahead of the compare that
/// decides the branch, so it lived beside the value it replaces and needed a
/// register of its own: both extremes spilled to the frame, 66 B / 2675 T
/// against SDCC's 56 B / 2351 T. Sunk below the compare, `lo` and `hi` stay in
/// registers.
#[test]
fn a_merged_value_is_not_copied_in_ahead_of_the_compare_that_decides_it() {
    let ir = include_str!("kernels/ir/minmax.ll");
    for level in [Level::O2, Level::Oz] {
        let out = text(ir, "minmax", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{why}"));
        assert!(!out.contains("(ix)"), "{level:?}\n{out}");
    }
}

/// fletcher -Oz made its zero in the loop (`ld e, #0; ld c, e`, 11 T a trip)
/// where the other allocation of the argument copies keeps it in a register
/// of its own: 1811 T against 1706. The cheaper by the loop's weighted clocks
/// stays.
#[test]
fn the_allocation_of_a_loop_with_the_cheaper_weighted_clocks_is_kept() {
    let ir = include_str!("kernels/ir/fletcher.ll");
    let out = text(ir, "fletcher", 0, &Request::new(Level::Oz)).unwrap_or_else(|why| panic!("{why}"));
    let (zero, head) = (out.find("ld e, #0"), out.find("L0_1:"));
    assert!(zero.is_some() && zero < head, "{out}");
}

/// popcount -Oz copied its loop value into `a` at the loop head and again at
/// the head of the body the head alone enters: `ld a, c` twice, 1 B and 4 T a
/// trip. A block two blocks enter starts with nothing known.
#[test]
fn a_copy_repeated_in_the_only_block_that_follows_is_dropped() {
    use llrm_spike_mf::Assignment;
    use llrm_z80::mfunc::{Block, Inst, Kind, MFunction, Operand, Reg};
    use llrm_z80::{reg, regalloc::Class};
    let copy = || Inst::new(Kind::Copy, vec![Operand::Def(Reg::Virt(0)), Operand::Use(Reg::Virt(1))]);
    let jump =
        |to: u32| Inst { terminator: true, barrier: true, ..Inst::new(Kind::Op("JP"), vec![Operand::Block(to)]) };
    let mut function = MFunction::new("f");
    function.classes = vec![Class::Gr8; 2];
    let block = |id, insts| Block { id, insts, phis: Vec::new() };
    // 0 enters 1, which has no other entrance; 1 and 2 enter 3
    function.blocks.push(block(0, vec![copy(), jump(1)]));
    function.blocks.push(block(1, vec![copy(), jump(3)]));
    function.blocks.push(block(2, vec![copy(), jump(3)]));
    function.blocks.push(block(3, vec![copy(), jump(3)]));
    let assignment = Assignment(vec![reg::A, reg::C]);
    llrm_z80::compile::remove_copies_back(&mut function, &assignment);
    let copies: Vec<usize> =
        function.blocks.iter().map(|b| b.insts.iter().filter(|i| i.kind == Kind::Copy).count()).collect();
    assert_eq!(copies, [1, 0, 1, 1], "{:?}", function.blocks);
}

/// sum_arr kept `ld b, a` ahead of `or a, a`. The `ld a, #0` both successors
/// begin with could not be hoisted past a compare that reads `a`, so the
/// function lost its `ret z`: 16 B, not 14. A copy the compare reads stays.
#[test]
fn a_copy_nothing_after_it_touches_moves_down_to_the_branch() {
    use llrm_spike_mf::Assignment;
    use llrm_z80::mfunc::{Block, Inst, Kind, MFunction, Operand, Reg};
    use llrm_z80::{reg, regalloc::Class};
    let copy =
        |to: u32, from: u32| Inst::new(Kind::Copy, vec![Operand::Def(Reg::Virt(to)), Operand::Use(Reg::Virt(from))]);
    let compare = |of: u32| Inst {
        sets_flags: true,
        ..Inst::new(
            Kind::Op("CP8i"),
            vec![Operand::Def(Reg::Phys(reg::FLAGS)), Operand::Use(Reg::Virt(of)), Operand::Imm(0)],
        )
    };
    let branch = Inst {
        terminator: true,
        reads_flags: true,
        ..Inst::new(Kind::Op("JPNZ"), vec![Operand::Block(0), Operand::Use(Reg::Phys(reg::FLAGS))])
    };
    let mut function = MFunction::new("f");
    function.classes = vec![Class::Gr8; 3];
    // v0 a, v1 b, v2 c: `ld b, a` can follow the compare of a; `ld c, b` cannot
    // follow the compare of c
    function.blocks.push(Block { id: 0, insts: vec![copy(1, 0), compare(0), branch.clone()], phis: Vec::new() });
    function.blocks.push(Block { id: 1, insts: vec![copy(2, 1), compare(2), branch.clone()], phis: Vec::new() });
    let assignment = Assignment(vec![reg::A, reg::B, reg::C]);
    llrm_z80::compile::tidy_copies(&mut function, &assignment);
    // v3 is a again: the copy back into a is dropped first, then the copy ahead
    // of it follows the compare
    let mut back = MFunction::new("g");
    back.classes = vec![Class::Gr8; 4];
    back.blocks.push(Block { id: 0, insts: vec![copy(1, 0), copy(3, 1), compare(3), branch], phis: Vec::new() });
    llrm_z80::compile::tidy_copies(&mut back, &Assignment(vec![reg::A, reg::B, reg::C, reg::A]));
    function.blocks.extend(back.blocks);
    let kinds: Vec<Vec<Kind>> =
        function.blocks.iter().map(|b| b.insts.iter().map(|inst| inst.kind).collect()).collect();
    let (cp, jp) = (Kind::Op("CP8i"), Kind::Op("JPNZ"));
    assert_eq!(kinds, [vec![cp, Kind::Copy, jp], vec![Kind::Copy, cp, jp], vec![cp, Kind::Copy, jp]]);
}

/// `icmp ult i64 %a, 4294967297` leaves a word compare whose flags nothing
/// reads (the next compare sets them again). It was refused, "CP16 read by
/// None", which refused every 64-bit divide by a constant in the C corpus.
#[test]
fn a_word_compare_nothing_reads_is_not_emitted() {
    let ir = "target datalayout = \"e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8\"\n\
              @g = external global i64\n\
              define i1 @f() {\n  %a = load i64, ptr @g\n  %c = icmp ult i64 %a, 4294967297\n  ret i1 %c\n}\n";
    let out = text(ir, "f", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("ret"), "{out}");
}

/// `c ^= p[i] << 8` changes the high byte of a pair and keeps the low one. The
/// high byte's copy had been given `l`, the half the low byte is kept in, so
/// the low byte was never read in place: `ld c, l` ... `ld l, c` stayed, two
/// instructions of crc16's outer loop. Once the high byte is read in place the
/// low byte can be too.
#[test]
fn a_pair_with_its_high_byte_replaced_keeps_its_low_byte_where_it_is() {
    use llrm_spike_mf::Assignment;
    use llrm_z80::mfunc::{Block, Inst, Kind, MFunction, Operand, Reg};
    use llrm_z80::{reg, regalloc::Class};
    let mut function = MFunction::new("f");
    function.classes = vec![Class::Gr16, Class::Gr8, Class::Gr8, Class::Gr16];
    let reg_of = Reg::Virt;
    function.blocks.push(Block {
        id: 0,
        insts: vec![
            Inst::new(Kind::Op("LO"), vec![Operand::Def(reg_of(1)), Operand::Use(reg_of(0))]),
            Inst::new(Kind::Op("HI"), vec![Operand::Def(reg_of(2)), Operand::Use(reg_of(0))]),
            Inst {
                sets_flags: true,
                ..Inst::new(
                    Kind::Op("XOR8r"),
                    vec![Operand::Def(Reg::Phys(reg::A)), Operand::Use(Reg::Phys(reg::A)), Operand::Use(reg_of(2))],
                )
            },
            Inst::new(
                Kind::Op("PACK"),
                vec![Operand::Def(reg_of(3)), Operand::Use(reg_of(1)), Operand::Use(Reg::Phys(reg::A))],
            ),
        ],
        phis: Vec::new(),
    });
    // v0 and v3 are hl; the low byte v1 got c, the high byte v2 got l
    let assignment = Assignment(vec![reg::HL, reg::C, reg::L, reg::HL]);
    llrm_z80::compile::use_lanes_in_place(&mut function, &assignment);
    let kinds: Vec<_> = function.blocks[0].insts.iter().map(|inst| inst.kind).collect();
    assert_eq!(kinds, [Kind::Op("XOR8r"), Kind::Op("PACK")], "{kinds:?}");
}

/// `*a - *b` of two bytes widened to int went `ld l, a; ld h, #0; ld c, d;
/// ld b, #0; or a, a; sbc hl, bc; ex de, hl`: 11 B and 45 T for what is a byte
/// subtraction and its borrow (`sub a, d; ld e, a; sbc a, a; ld d, a`). scmp
/// lost to SDCC on bytes, clocks and instructions with it.
#[test]
fn the_difference_of_two_zero_extended_bytes_is_a_byte_subtraction_and_its_borrow() {
    let ir = "target datalayout = \"e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8\"\n\
              define i16 @f(i8 %a, i8 %b) {\n  %x = zext i8 %a to i16\n  %y = zext i8 %b to i16\n  %d = sub i16 %x, %y\n  ret i16 %d\n}\n";
    let out = text(ir, "f", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("sbc a, a") && !out.contains("sbc hl"), "{out}");
}

/// `c & 0x8000 ? .. : ..` beside `c << 1` tested the sign of a copy of the high
/// byte after the shift (`ld h, d` ... `bit 7, h`): the carry of the shift has
/// that bit. 3 B and 12 T on each of crc16's 8 trips. A test of some other
/// value stays.
#[test]
fn the_sign_tested_beside_a_shift_left_is_the_shifts_carry() {
    use llrm_z80::mfunc::{Block, Inst, Kind, MFunction, Operand, Reg};
    use llrm_z80::reg;
    let copy =
        |to: u32, from: u32| Inst::new(Kind::Copy, vec![Operand::Def(Reg::Virt(to)), Operand::Use(Reg::Virt(from))]);
    let shift = |v: u32| Inst {
        sets_flags: true,
        ..Inst::new(Kind::Op("SHL16"), vec![Operand::Def(Reg::Virt(v)), Operand::Use(Reg::Virt(v)), Operand::Imm(1)])
    };
    let bit = |of: u32| Inst {
        sets_flags: true,
        ..Inst::new(Kind::Op("BIT7_16"), vec![Operand::Def(Reg::Phys(reg::FLAGS)), Operand::Use(Reg::Virt(of))])
    };
    let branch = Inst {
        terminator: true,
        reads_flags: true,
        ..Inst::new(Kind::Op("JPNZ"), vec![Operand::Block(0), Operand::Use(Reg::Phys(reg::FLAGS))])
    };
    let kinds = |function: &MFunction| -> Vec<Kind> { function.blocks[0].insts.iter().map(|inst| inst.kind).collect() };
    let build = |tested: u32| {
        let mut function = MFunction::new("f");
        function.classes = vec![llrm_z80::regalloc::Class::Gr16; 3];
        function
            .blocks
            .push(
                Block {
                    id: 0,
                    insts: vec![copy(1, 0), shift(1), copy(2, 1), bit(tested), branch.clone()],
                    phis: Vec::new(),
                },
            );
        function
    };
    let mut same = build(0);
    llrm_z80::compile::use_the_shift_carry(&mut same);
    assert_eq!(kinds(&same), [Kind::Copy, Kind::Op("SHL16"), Kind::Copy, Kind::Op("JPC")], "{:?}", kinds(&same));
    let mut other = build(2);
    llrm_z80::compile::use_the_shift_carry(&mut other);
    assert_eq!(kinds(&other), [Kind::Copy, Kind::Op("SHL16"), Kind::Copy, Kind::Op("BIT7_16"), Kind::Op("JPNZ")]);
}

/// sum_arr -Oz kept `ld a, b` at the head of a loop, where the entry
/// has just made it: it ran on every trip and once more at the exit, +4 T.
/// Moved into the back edge, the only entrance without it, it runs once a trip.
/// A join with two entrances lacking it keeps it (the code would grow).
#[test]
fn a_join_s_copy_moves_into_the_one_entrance_that_lacks_it() {
    use llrm_spike_mf::Assignment;
    use llrm_z80::mfunc::{Block, Inst, Kind, MFunction, Operand, Reg};
    use llrm_z80::{reg, regalloc::Class};
    let copy =
        |to: u32, from: u32| Inst::new(Kind::Copy, vec![Operand::Def(Reg::Virt(to)), Operand::Use(Reg::Virt(from))]);
    let jump =
        |to: u32| Inst { terminator: true, barrier: true, ..Inst::new(Kind::Op("JP"), vec![Operand::Block(to)]) };
    let write = || {
        Inst::new(
            Kind::Op("ADD8i"),
            vec![Operand::Def(Reg::Phys(reg::A)), Operand::Use(Reg::Phys(reg::A)), Operand::Imm(1)],
        )
    };
    let leave = Inst {
        terminator: true,
        reads_flags: true,
        ..Inst::new(Kind::Op("JPZ"), vec![Operand::Block(3), Operand::Use(Reg::Phys(reg::FLAGS))])
    };
    let block = |id, insts| Block { id, insts, phis: Vec::new() };
    let build = |back: Vec<Inst>| {
        let mut function = MFunction::new("f");
        function.classes = vec![Class::Gr8; 2];
        function.blocks.push(block(0, vec![copy(1, 0)]));
        function.blocks.push(block(1, vec![copy(0, 1), write(), leave.clone()]));
        function.blocks.push(block(2, back));
        function
            .blocks
            .push(block(3, vec![Inst { terminator: true, barrier: true, ..Inst::new(Kind::Op("RET"), vec![]) }]));
        function
    };
    // v0 a, v1 b
    let assignment = Assignment(vec![reg::A, reg::B]);
    let mut function = build(vec![write(), jump(1)]);
    llrm_z80::compile::place_copies_where_needed(&mut function, &assignment);
    let counts: Vec<usize> =
        function.blocks.iter().map(|b| b.insts.iter().filter(|i| i.kind == Kind::Copy).count()).collect();
    assert_eq!(counts, [1, 0, 1, 0], "{:?}", function.blocks);
    // a second block also enters the head without the copy: it stays
    let mut two = build(vec![write(), jump(1)]);
    two.blocks.push(block(4, vec![write(), jump(1)]));
    llrm_z80::compile::place_copies_where_needed(&mut two, &assignment);
    let counts: Vec<usize> =
        two.blocks.iter().map(|b| b.insts.iter().filter(|i| i.kind == Kind::Copy).count()).collect();
    assert_eq!(counts, [1, 1, 0, 0, 0], "{:?}", two.blocks);
}

/// gcd's `ld a, b` after the diamond's join ran on both sides, though one
/// side (`ld b, a`) had just made it: the other side ends with the copy, and
/// the join starts without it. The block that falls into the join and ends in
/// nothing that reads either register takes it.
#[test]
fn a_diamonds_join_copy_moves_into_the_side_that_lacks_it() {
    use llrm_spike_mf::Assignment;
    use llrm_z80::mfunc::{Block, Inst, Kind, MFunction, Operand, Reg};
    use llrm_z80::{reg, regalloc::Class};
    let copy =
        |to: u32, from: u32| Inst::new(Kind::Copy, vec![Operand::Def(Reg::Virt(to)), Operand::Use(Reg::Virt(from))]);
    let jump =
        |to: u32| Inst { terminator: true, barrier: true, ..Inst::new(Kind::Op("JP"), vec![Operand::Block(to)]) };
    let write = Inst::new(
        Kind::Op("ADD8i"),
        vec![Operand::Def(Reg::Phys(reg::A)), Operand::Use(Reg::Phys(reg::A)), Operand::Imm(1)],
    );
    let branch = Inst {
        terminator: true,
        reads_flags: true,
        ..Inst::new(Kind::Op("JPNC"), vec![Operand::Block(2), Operand::Use(Reg::Phys(reg::FLAGS))])
    };
    let block = |id, insts| Block { id, insts, phis: Vec::new() };
    let mut function = MFunction::new("f");
    function.classes = vec![Class::Gr8; 2];
    function.blocks.push(block(0, vec![branch]));
    function.blocks.push(block(1, vec![copy(1, 0), jump(3)]));
    function.blocks.push(block(2, vec![write]));
    function
        .blocks
        .push(
            block(
                3,
                vec![copy(0, 1), Inst { terminator: true, barrier: true, ..Inst::new(Kind::Op("RET"), vec![]) }],
            ),
        );
    // v0 a, v1 b
    let assignment = Assignment(vec![reg::A, reg::B]);
    llrm_z80::compile::place_copies_where_needed(&mut function, &assignment);
    let counts: Vec<usize> =
        function.blocks.iter().map(|b| b.insts.iter().filter(|i| i.kind == Kind::Copy).count()).collect();
    assert_eq!(counts, [0, 1, 1, 0], "{:?}", function.blocks);
}

/// A `long long` compared and returned held its four argument registers for
/// the whole of its range, and the allocator found no room to split it:
/// "greedy could not allocate", the function refused. It is allocated again
/// with the argument copies left unjoined.
#[test]
fn a_long_long_in_the_argument_registers_is_allocated() {
    let out = compiled(
        "define i64 @f(i64 %a) {\n  %c = icmp ult i64 %a, 4294967297\n  %z = zext i1 %c to i64\n  ret i64 %z\n}",
        "f",
    );
    assert!(out.contains("ret"), "{out}");
}

/// digits moved the quotient from `de` to `hl` for the next trip with
/// `ld l, e` / `ld h, d` at the end of a block: the copy's source was dead (the
/// loop head loads `de` first), but the block ended before anything said so.
/// `ex de, hl` is one byte for two.
#[test]
fn a_pair_copy_at_a_blocks_end_is_an_exchange_when_the_source_is_dead_past_it() {
    let ir = include_str!("kernels/ir/digits.ll");
    let out = text(ir, "digits", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("ex de, hl") && !out.contains("ld l, e"), "{out}");
}

/// `&str[6]` of an external global was `ld hl, #_str` / `ld bc, #6` / `add hl,
/// bc`: the offset folds into the symbol only for a symbol that is `dso_local`,
/// and clang's IR for a static program leaves the flag off an `extern` array
/// the program only declares. Addressing is absolute here, so every symbol
/// folds: `ld de, #_str+6`. The scmp driver paid 4 instructions for it.
#[test]
fn a_constant_offset_from_an_external_global_is_folded_into_the_symbol() {
    let out = compiled(
        "@str = external global i8\ndefine ptr @f() {\n  %p = getelementptr i8, ptr @str, i16 6\n  ret ptr %p\n}",
        "f",
    );
    assert!(out.contains("#_str+6") && !out.contains("add hl"), "{out}");
}

/// At -Oz slen was the 10 B loop: 482 T against best SDCC's 437 T and 58
/// instructions (65). The pin forms the `strlen` call at every level: 12 B,
/// 340 T, 25 instructions, ahead of SDCC on all three.
#[test]
fn a_string_loop_is_the_runtime_strlen_at_every_level() {
    let ir = include_str!("kernels/ir/slen.ll");
    for level in [Level::O2, Level::Os, Level::Oz] {
        let out = text(ir, "slen", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{why}"));
        assert!(out.contains("_strlen"), "{level:?}\n{out}");
    }
}

/// A branch to a block that is only a `ret` prints as `ret z`; the block was
/// printed anyway, a dead `ret` behind the live one: gcd -O2 was 20 B with
/// two, 19 B with one.
#[test]
fn a_return_block_only_conditional_returns_reach_is_not_printed() {
    let ir = include_str!("kernels/ir/gcd.ll");
    let out = text(ir, "gcd", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    let rets = out.lines().filter(|line| line.trim() == "ret").count();
    assert_eq!(rets, 1, "{out}");
    assert!(out.contains("ret z"), "{out}");
}

/// lz4's `tmp == 255` was widened to a word compare of the zero-extended load
/// (`ExtendSetCCUses`, as the pin does where a word compare costs the same as a
/// byte one): `ld a, l; sub a, #255; jr nz; ld a, h; sub a, #0`, and the extra
/// pressure spilled more. The compare stays on the byte: `cp a, #255`.
#[test]
fn a_byte_compared_with_a_constant_is_not_widened_to_a_word_compare() {
    let ir = include_str!("kernels/ir/lz4.ll");
    let out = text(ir, "lz4", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("cp a, #255") && !out.contains("sub a, #255"), "{out}");
}

/// fletcher -O2 made its zero in the loop (`ld e, #0` then `ld c, e`, every
/// trip) once the plain allocation was chosen over the hoisted one by static
/// size alone: 35 B / 1456 T became 35 B / 1561 T. The two are chosen by the
/// loop's weighted clocks.
#[test]
fn a_zero_a_loop_needs_is_made_before_the_loop_when_that_is_faster() {
    let ir = include_str!("kernels/ir/fletcher.ll");
    let out = text(ir, "fletcher", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    let body = out.split("L0_2:").nth(1).and_then(|rest| rest.split("L0_12:").next()).expect("the loop");
    assert!(!body.contains("#0"), "{out}");
}

/// minmax -Oz loaded a byte into `a` that its max compare also reads from a
/// register, so the byte was copied out of `a` again and the pointer lost its
/// pair: spilled and reloaded by `pop de; push de` every trip, 60 B / 2938 T
/// became 64 B / 3557 T. A byte a non-copy reads as a register is not loaded
/// through `a`.
#[test]
fn a_byte_also_read_as_a_register_is_not_loaded_through_a() {
    let ir = include_str!("kernels/ir/minmax.ll");
    let out = text(ir, "minmax", 0, &Request::new(Level::Oz)).unwrap_or_else(|why| panic!("{why}"));
    assert!(!out.contains("pop de") && out.contains("ld d, (hl)"), "{out}");
}

/// A byte wanted in `a` and in a register of its own was loaded through `hl`
/// by a fixed rule, which lz4c -O2 paid for in pressure on `hl`: 443 B against
/// 428 B when it is loaded through its pair. Both are allocated and the
/// cheaper by weighted clocks stays.
#[test]
fn a_byte_wanted_in_a_and_in_a_register_is_loaded_the_cheaper_way() {
    let ir = include_str!("kernels/ir/lz4c.ll");
    let out = lines(ir, "lz4c", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    let (bytes, _) = llrm_z80::expand::price(&out);
    assert!(bytes <= 435, "{bytes} B");
}

/// `h * 33` (InstCombine folds `(h << 5) + h` into it) was a `__mulhi3` call:
/// hash16 89 B / 6644 T against SDCC's 40 B / 1686 T. A constant `2^n +- 1` is
/// shifts and an add, as the pin's `decomposeMulByConstant` makes it.
#[test]
fn a_multiply_by_a_constant_one_off_a_power_of_two_is_shifts_and_an_add() {
    let ir = "target datalayout = \"e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8\"\n\
              define i16 @f(i16 %x) {\n  %r = mul i16 %x, 33\n  ret i16 %r\n}\n";
    let out = text(ir, "f", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(!out.contains("mulhi3"), "{out}");
}

/// A word shifted left by a constant in `hl` was `sla l; rl h` a bit (4 B / 16
/// T) where `add hl, hl` is 1 B / 11 T; hash16's `<< 5` paid 10 instructions.
#[test]
fn a_word_shifted_left_in_hl_is_doublings() {
    let ir = include_str!("kernels/ir/hash16.ll");
    let out = text(ir, "hash16", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.matches("add hl, hl").count() >= 5 && !out.contains("rl h"), "{out}");
}

/// A word returned in `de` and stored to a global went through `hl`:
/// `ex de, hl; ld (_r), hl`, two instructions where `ld (_r), de` is one of
/// the same 4 B / 20 T. Every add16-shaped row paid an instruction for it.
#[test]
fn a_word_in_de_is_stored_to_a_global_without_moving_it() {
    let ir = "target datalayout = \"e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8\"\n\
              @r = external global i16\n\
              declare i16 @g()\n\
              define void @f() {\n  %v = call i16 @g()\n  store volatile i16 %v, ptr @r\n  ret void\n}\n";
    let out = text(ir, "f", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("ld (_r), de") && !out.contains("ex de, hl"), "{out}");
}

/// The carry out of a 32-bit add is a compare used as a value (`SETCC8` after
/// `CP16`). It was refused with "CP16 read by SETCC8": the compare did not know
/// the byte reader and nothing expanded it. 30 functions of the C corpus beyond
/// the 23 rows hit it.
#[test]
fn a_comparison_used_as_a_value_is_a_byte_that_is_one_or_zero() {
    let ir = include_str!("kernels/ir/carry32.ll");
    let out = text(ir, "carry32", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    // the carry fusion has since turned the compare and its byte into `adc hl,
    // rr`, or `jr nc` over `inc rr` for a word that adds nothing else
    assert!((out.contains("adc hl, ") || out.contains("jr nc")) && !out.contains("SETCC8"), "{out}");
}

/// A call with more arguments than registers was refused: "stack arguments are
/// not expanded yet". 8 functions of the C corpus beyond the 23 rows hit it.
/// The caller reserves the area, stores through IX and pops it after the call;
/// a call that the return follows leaves it to the `ld sp, ix` of the return.
#[test]
fn a_call_with_stack_arguments_reserves_and_frees_the_area() {
    let ir = include_str!("kernels/ir/stackargs.ll");
    let out = text(ir, "stackargs", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("push bc") && (out.contains("(ix), ") || out.contains("(iy), ")), "{out}");
    assert!(out.contains("pop bc") || out.contains("ld sp, ix") || out.contains("pop iy"), "{out}");
}

/// A frame object out of the byte displacement of IX was refused: "frame object
/// N is -306 from ix, out of the byte displacement". 7 functions of the C
/// corpus beyond the 23 rows hit it. IY, when nothing holds it, is the base.
#[test]
fn a_frame_object_out_of_ixs_reach_is_addressed_through_iy() {
    let ir = include_str!("kernels/ir/bigframe.ll");
    let out = text(ir, "bigframe", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("(iy)") && out.contains("add iy, sp"), "{out}");
}

/// A call through a pointer was refused: `CannotSelect(Target(CALL))`, nothing
/// selects a call whose callee is a register. 4 functions of the C corpus
/// beyond the 23 rows hit it. The address goes in iy and the call is the
/// runtime's `jp (iy)`, as SDCC's `___sdcc_call_iy`.
#[test]
fn a_call_through_a_pointer_puts_the_address_in_iy() {
    let ir = include_str!("kernels/ir/indirect.ll");
    let out = text(ir, "indirect", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("pop iy") && out.contains("call __call_iy"), "{out}");
}

/// A word compared with zero for equality took a `sub a, #0` ladder: 6
/// instructions and two branches for `dec hl; jr nz`. The two bytes or-ed set Z
/// when both are zero: `ld a, h; or a, l`.
#[test]
fn a_word_tested_for_zero_is_its_two_bytes_or_ed() {
    let ir = "target datalayout = \"e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8\"\n\
              @r = external global i8\n\
              define void @count16(i16 %n) {\nentry:\n  br label %loop\nloop:\n  %i = phi i16 [ %n, %entry ], [ %i1, %loop ]\n  store volatile i8 1, ptr @r\n  %i1 = add i16 %i, -1\n  %c = icmp eq i16 %i1, 0\n  br i1 %c, label %done, label %loop\ndone:\n  ret void\n}\n";
    let out = text(ir, "count16", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("or a, ") && !out.contains("sub a, #0"), "{out}");
}

/// A `freeze` is selected to a machine `COPY`, which the emitter had no arm
/// for: "a machine node with no name: 20". 2 functions of the C corpus beyond
/// the 23 rows hit it.
#[test]
fn a_freeze_is_a_copy() {
    let ir = "target datalayout = \"e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8\"\n\
              define i16 @f(i16 %x, i8 %b) {\n  %c = icmp eq i8 %b, 0\n  %n = sub nsw i16 0, %x\n  %s = select i1 %c, i16 %x, i16 %n\n  %f = freeze i16 %s\n  %d = sdiv i16 %f, 3\n  %m = mul i16 %d, 3\n  %r = sub i16 %f, %m\n  ret i16 %r\n}\n";
    text(ir, "f", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
}

/// A load of an `i1` was refused (`CannotSelect`): the bit is a byte in
/// memory, 0 or 1.
#[test]
fn a_bit_is_loaded_as_a_byte() {
    let text = compiled(
        "@flag = global i1 false\ndefine i8 @f() {\n  %v = load i1, ptr @flag\n  %w = zext i1 %v to i8\n  ret i8 %w\n}",
        "f",
    );
    assert!(text.contains("ld a, (_flag)"), "{text}");
}

/// The store of an `i1` writes the byte 0 or 1.
#[test]
fn a_bit_is_stored_as_a_byte_of_zero_or_one() {
    let text = compiled(
        "@flag = global i1 false\ndefine void @f(i8 %x) {\n  %c = icmp ne i8 %x, 0\n  store i1 %c, ptr @flag\n  ret void\n}",
        "f",
    );
    assert!(text.contains("(_flag)"), "{text}");
}

/// `huffman_decode`'s `static int bad` is an `i1` global that a branch, a
/// `select` and a `zext` all read. Selected as it was, the `select` became a
/// conditional move on a compare of its own result: a cycle in the DAG that
/// `calc_sethi_ullman` walked until the memory ran out (no end in 5 minutes).
#[test]
fn a_loaded_bit_read_by_a_branch_a_select_and_a_zext_compiles() {
    let text = compiled(
        "@bad = global i1 false\ndefine i8 @f(i8 %x) {\n  %v = load i1, ptr @bad\n  br i1 %v, label %t, label %e\nt:\n  ret i8 7\ne:\n  %s = select i1 %v, i8 %x, i8 1\n  %z = zext i1 %v to i8\n  %r = add i8 %s, %z\n  ret i8 %r\n}",
        "f",
    );
    assert!(text.contains("#_bad"), "{text}");
}

/// A result with no row in the convention (`i64`, eight bytes) panicked in
/// `result_registers` ("calling.toml has a result row"): 7 programs of
/// tests/run/c killed the compiler. It is written through the pointer the
/// caller passes in `hl`.
#[test]
fn a_result_the_convention_has_no_registers_for_is_written_through_a_pointer() {
    let out = compiled("define i64 @f() {\n  ret i64 5\n}", "f");
    assert!(out.contains("ld (hl), e"), "{out}");
}

/// `abi::z80()` parsed calling.toml on every call lowering: 12% of a debug
/// compile of tests/run/c/memory_expansion.c. The convention is parsed once.
#[test]
fn the_z80_convention_is_parsed_once() {
    assert!(std::ptr::eq(llrm_z80::abi::z80(), llrm_z80::abi::z80()));
}

/// A call with a stack argument from a frame of 200 bytes was refused ("a
/// stack argument -142 from ix"; `div_constants_long`): the argument area
/// is 142 bytes below IX, past the byte displacement. It is addressed from IY
/// (byte arguments: words are pushed).
#[test]
fn a_stack_argument_beyond_the_ix_displacement_is_stored_through_iy() {
    let text = compiled(
        "declare void @use(ptr)\ndeclare i32 @g(i32, i32, i8, i8, i8)\ndefine i32 @f(i32 %a, i32 %b) {\n  %buf = alloca [200 x i8]\n  call void @use(ptr %buf)\n  %r = call i32 @g(i32 %a, i32 %b, i8 1, i8 2, i8 3)\n  ret i32 %r\n}",
        "f",
    );
    assert!(text.contains("add iy, sp") && text.contains("(iy)"), "{text}");
}

/// `w >> 8` of a spilled word reloaded both bytes and then overwrote the low
/// one (`ld e, -8(ix)` / `ld d, -7(ix)` / `ld e, d` / `ld d, #0`): 3 B and 19 T
/// a site, 11 sites in div_constants_short. The byte is now moved or reloaded
/// alone; the word is spilled by `push`/`pop` (f: 105 B with slots, 84 B).
#[test]
fn a_spilled_word_shifted_right_by_a_byte_reloads_one_byte() {
    let ir = include_str!("kernels/ir/reload_high_lane.ll");
    let out = text(ir, "f", 0, &Request::new(Level::Os)).unwrap_or_else(|why| panic!("{why}"));
    let lines: Vec<&str> = out.lines().map(str::trim).collect();
    let dead = lines
        .windows(4)
        .any(|w| w[0].starts_with("ld e, -") && w[1].starts_with("ld d, -") && w[2] == "ld e, d" && w[3] == "ld d, #0");
    assert!(!dead, "{out}");
    let byte = lines.windows(2).any(|w| (w[0].starts_with("ld e, -") || w[0] == "ld e, d") && w[1] == "ld d, #0");
    assert!(byte, "{out}");
}

/// `w >> 29` of a spilled long reloaded the whole high word (`ld e, -8(ix)` /
/// `ld d, -7(ix)`), then `ld e, d` threw the low byte away: 3 B and 19 T a
/// site, in every `shape == k ? w >> n` of div_constants. A shift of 8 or more
/// reads one byte.
#[test]
fn a_spilled_word_shifted_right_by_more_than_a_byte_reloads_one_byte() {
    let ir = include_str!("kernels/ir/reload_high_lane_far.ll");
    let out = text(ir, "g", 0, &Request::new(Level::Os)).unwrap_or_else(|why| panic!("{why}"));
    let lines: Vec<&str> = out.lines().map(str::trim).collect();
    let dead = lines
        .windows(4)
        .any(|w| w[0].starts_with("ld e, -") && w[1].starts_with("ld d, -") && w[2] == "ld e, d" && w[3] == "ld d, #0");
    assert!(!dead, "{out}");
    // The byte is reloaded alone, or copied where the word's high half is still
    // in `d`.
    assert!(
        lines
            .windows(3)
            .any(|w| (w[0].starts_with("ld e, -") || w[0] == "ld e, d") && w[1] == "ld d, #0" && w[2] == "srl e"),
        "{out}"
    );
}

/// A byte or word rotated (`llvm.fshl` of one value twice) was refused at -O2,
/// `CannotSelect(Rotl)`: neither type had an action for the rotates, and the
/// legalizer did not expand them. Both widths and both directions compile, to
/// shifts and an `or`.
#[test]
fn a_byte_or_word_rotate_compiles_to_shifts() {
    let ir = include_str!("kernels/ir/rotate_small.ll");
    for name in ["rotl8", "rotr16", "rotr16_by_nine"] {
        let out = text(ir, name, 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{name}: {why}"));
        assert!(out.contains("or a, "), "{name}: {out}");
    }
}

/// A bit loaded and branched on at once (`while (!bad)`, `bad` a flag the
/// program only sets to 1) was a byte made into a 0 or 1 by a diamond of jumps,
/// then tested again: 14 instructions where `and a, (hl)` already sets the
/// flag.
#[test]
fn a_loaded_bit_is_branched_on_without_a_diamond() {
    let ir = include_str!("kernels/ir/bit_load_branch.ll");
    let out = text(ir, "g", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(!out.contains("xor a, a"), "{out}");
    assert!(out.contains("and a, (hl)"), "{out}");
}

/// A long compared with a constant was the xor of each half with it, the halves
/// or-ed, each step written back to a pair: 8 instructions for `a == 0`, 17 for
/// `a == K`. The bytes' differences accumulate in the accumulator.
#[test]
fn a_long_equality_with_a_constant_accumulates_its_bytes_in_a() {
    let ir = include_str!("kernels/ir/wide_equality.ll");
    let function = |name: &str| {
        let out = text(ir, name, 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{name}: {why}"));
        out.lines().map(|line| line.trim().to_owned()).collect::<Vec<_>>()
    };
    let writes_back = |lines: &[String]| {
        lines.iter().filter(|line| line.len() == 7 && line.starts_with("ld ") && line.ends_with(", a")).count()
    };
    let zero = function("zero");
    assert!(
        zero.windows(4).any(|w| w[0].starts_with("ld a, ") && w[1..].iter().all(|l| l.starts_with("or a, "))),
        "{zero:#?}"
    );
    let constant = function("eqk");
    assert!(writes_back(&constant) <= 3, "{constant:#?}");
}

/// A volatile long's low bits replaced (`and` then `or` of the low byte) wrote
/// the byte back twice: `and a, #248; ld e, a; or a, #5; ld e, a`. The first
/// write is never read.
#[test]
fn a_masked_then_set_byte_is_written_back_once() {
    let ir = include_str!("kernels/ir/volatile_field_store.ll");
    for level in [Level::O2, Level::Os] {
        let out = text(ir, "store_low_bits", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{why}"));
        let lines: Vec<&str> = out.lines().map(str::trim).collect();
        let written_back =
            lines.iter().filter(|line| line.len() == 7 && line.starts_with("ld ") && line.ends_with(", a")).count();
        assert_eq!(written_back, 1, "{level:?}: {lines:#?}");
    }
}

/// A loop that fills an array is a `memset.pattern` the pin prices at 4 and
/// this target expands into a loop of 30 to 60 bytes: an external `fill` was
/// inlined into its caller at -Os (pattern_fill, +82 B) while its own copy
/// stayed.
#[test]
fn a_fill_loop_stays_a_call_at_size() {
    let ir = include_str!("kernels/ir/fill_loop_callee.ll");
    let out = text(ir, "caller", 0, &Request::new(Level::Os)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("_fill") && !out.contains("ld (hl)"), "{out}");
}

/// A long returned with a signed range (`range(i32 -128, 128)`) had its high
/// word made again from the low word's sign (`add a, a; sbc a, a; ...`, seven
/// instructions a caller) though the call had returned it.
#[test]
fn a_call_result_with_a_signed_range_keeps_the_returned_high_word() {
    let ir = include_str!("kernels/ir/call_result_in_range.ll");
    for level in [Level::O2, Level::Os] {
        let out = text(ir, "caller", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{why}"));
        assert!(!out.contains("sbc a, a"), "{level:?}: {out}");
    }
}

/// `memory_expansion` at -Os was refused ("a conditional return in a function
/// with a frame"): `return_conditionally` turned `jp cc` over a bare `ret` into
/// `ret cc` without asking for a frame, and a `ret cc` skips the epilogue. The
/// function (two 700-byte arrays) keeps the jump.
#[test]
fn an_early_return_in_a_function_with_a_frame_compiles() {
    let ir = include_str!("kernels/ir/conditional_return_with_frame.ll");
    for level in [Level::O2, Level::Os] {
        let out = text(ir, "lc1", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{level:?}: {why}"));
        assert!(out.contains("pop ix"), "{level:?}: {out}");
    }
}

/// A float argument or result killed the compiler ("legal parts: Type(F32)",
/// 8 programs of tests/run/c); it is softened to an integer now (#6578), so
/// passing one through is register moves and a return, no routine.
#[test]
fn a_float_argument_passes_as_two_words() {
    let ir = format!("target datalayout = \"{DATALAYOUT}\"\ndefine float @f(float %x) {{\n  ret float %x\n}}");
    let asm = text(&ir, "f", 0, &Request::new(Level::O2)).expect("a float compiles");
    assert!(asm.trim_end().ends_with("ret") && !asm.contains("call") && !asm.contains("jp "), "{asm}");
}

/// A flag writer scheduled between a compare and its branch overwrites the
/// flags the branch reads (gcd returned 4 where the answer is 6). The emitter
/// makes the compare again before the branch. Fed the split order directly,
/// whatever the scheduler would do.
#[test]
fn a_compare_is_made_again_when_a_flag_writer_sits_between_it_and_its_branch() {
    use llrm_codegen::backend::selectiondag::SDValue;
    use llrm_codegen::backend::selectiondag::isd::ISD;
    use llrm_z80::dagisel::generated::ids::opcode as instr;
    use llrm_z80::driver::selections;
    use llrm_z80::mfunc::{Kind, emit};

    let ir = include_str!("kernels/ir/find.ll");
    let (_, selection) =
        selections(ir, &Request::new(Level::O2)).expect("selects").into_iter().find(|(one, _)| one == "find").unwrap();
    let mut selection = selection.expect("selected");
    let compares = |selection: &llrm_z80::dagisel::function::Selection| {
        let function = emit("find", selection).expect("emitted");
        function.blocks.iter().flat_map(|block| &block.insts).filter(|inst| inst.kind == Kind::Op("CP8m")).count()
    };
    assert_eq!(compares(&selection), 1, "premise: scheduled apart, the compare is made once");

    let block = selection
        .blocks
        .iter_mut()
        .find(|block| {
            block
                .units
                .iter()
                .any(
                    |unit| matches!(
                        block.dag.node(SDValue { node: unit.nodes[0], res: 0 }).opcode,
                        ISD::Machine(op) if op == u32::from(instr::CP8m)
                    ),
                )
        })
        .expect("the block with the compare");
    let at = |block: &llrm_z80::dagisel::function::Selected, wanted: u16| {
        block
            .units
            .iter()
            .position(
                |unit| matches!(
                    block.dag.node(SDValue { node: unit.nodes[0], res: 0 }).opcode,
                    ISD::Machine(op) if op == u32::from(wanted)
                ),
            )
    };
    // the increment and the copy of its result, after the compare
    let (cp, inc) = (at(block, instr::CP8m).unwrap(), at(block, instr::INC8).unwrap());
    assert!(inc < cp, "premise: the increment is scheduled before the compare");
    let moved: Vec<_> = block.units.drain(inc..=inc + 1).collect();
    let cp = cp - 2;
    for (at, unit) in moved.into_iter().enumerate() {
        block.units.insert(cp + 1 + at, unit);
    }
    assert_eq!(compares(&selection), 2, "the compare is made again after the increment");
}

/// Neither the `Source` nor the `ILP` scheduler wins every function (DEVIATE
/// Z80S1): `ILP` makes xs8 -O2 two bytes smaller, and spills minmax -Oz to the
/// frame (53 B against 29). The cheaper is kept.
#[test]
fn a_function_is_scheduled_by_whichever_of_source_and_ilp_makes_it_cheaper() {
    use llrm_z80::compile::lines;
    use llrm_z80::expand::price;
    let cost = |ir: &str, name: &str, level| {
        price(&lines(ir, name, 0, &Request::new(level)).unwrap_or_else(|why| panic!("{why}")))
    };
    let xs8 = cost(include_str!("kernels/ir/xs8.ll"), "xs8", Level::O2);
    let minmax = cost(include_str!("kernels/ir/minmax.ll"), "minmax", Level::Oz);
    assert!(xs8.0 <= 26, "xs8 -O2 is {} B, Source alone gives 28", xs8.0);
    assert!(minmax.0 <= 29, "minmax -Oz is {} B, ILP alone gives 53", minmax.0);
}

/// A frame object out of ix's reach is addressed through `ld iy, #n; add iy,
/// sp`, and the sum sets the carry: a reload between a compare and its `jp c`
/// changed what the branch saw (divshift's `smod(-c, -d)` returned garbage once
/// its frame passed 128 bytes). The flags are kept across the sum, and the
/// stack pointer's two bytes of `push af` are in its offset. Hand-built, in the
/// order the source gives: compare, reload, branch.
#[test]
fn a_far_frame_access_between_a_compare_and_its_branch_keeps_the_carry() {
    use llrm_spike_mf::regalloc::Assignment;
    use llrm_z80::expand::{Line, finish, reads};
    use llrm_z80::mfunc::{Block, Inst, Kind, MFunction, Operand, Reg};
    use llrm_z80::regalloc::Class;
    let mut function = MFunction::new("f");
    function.classes = vec![Class::Gr8, Class::Gr8, Class::Gr8];
    let compare = Inst {
        sets_flags: true,
        ..Inst::new(
            Kind::Op("CP8r"),
            vec![Operand::Def(Reg::Phys(llrm_z80::reg::FLAGS)), Operand::Use(Reg::Virt(0)), Operand::Use(Reg::Virt(1))],
        )
    };
    let reload = Inst::new(Kind::Op("RELOAD8"), vec![Operand::Def(Reg::Virt(2)), Operand::Frame(100)]);
    let branch = Inst {
        reads_flags: true,
        terminator: true,
        ..Inst::new(Kind::Op("JPC"), vec![Operand::Block(1), Operand::Use(Reg::Phys(llrm_z80::reg::FLAGS))])
    };
    function.blocks.push(Block { id: 0, insts: vec![compare, reload, branch], phis: Vec::new() });
    // the reloaded byte is returned: a reload nothing reads is not emitted
    function
        .blocks
        .push(
            Block {
                id: 1,
                insts: vec![Inst::new(Kind::Op("RET"), vec![Operand::Use(Reg::Virt(2))])],
                phis: Vec::new(),
            },
        );
    let assignment = Assignment(vec![llrm_z80::reg::A, llrm_z80::reg::B, llrm_z80::reg::C]);
    // object 100 sits below 100 words of other objects: out of ix's reach
    let slots: Vec<(i32, usize)> = (0..101).map(|at| (at, 2)).collect();
    let lines = finish(&function, &assignment, 0, &slots, reads(&function)).unwrap_or_else(|why| panic!("{why}"));
    let insts: Vec<&str> = lines
        .iter()
        .filter_map(|line| match line {
            Line::Inst(text) => Some(text.as_str()),
            _ => None,
        })
        .collect();
    let cp = insts.iter().position(|text| *text == "cp a, b").expect("the compare");
    let sum = cp
        + insts[cp..]
            .iter()
            .position(|text| *text == "add iy, sp")
            .unwrap_or_else(|| panic!("premise: via iy {insts:?}"));
    assert_eq!(insts[sum - 2], "push af", "{insts:?}");
    assert_eq!(insts[sum + 1], "pop af", "{insts:?}");
    assert!(insts[sum - 1].starts_with("ld iy, #"), "{insts:?}");
}

/// `br i1 %c, label %r, label %r` (left by -O0 and by x_switch's mid-end)
/// made a `jp c` and a `jp` to one `ret` block: the block was copied into
/// the predecessor in place of the `jp` and deleted, leaving the `jp c`
/// without a target, and the compiler panicked in tail merging.
#[test]
fn a_conditional_branch_to_the_same_return_block_as_the_jump_keeps_that_block() {
    let ir = format!(
        "target datalayout = \"{DATALAYOUT}\"\ndefine i16 @f(i16 %x) {{\n  %c = icmp sgt i16 %x, 0\n  br i1 %c, label %r, label %r\nr:\n  ret i16 0\n}}"
    );
    let out = text(&ir, "f", 0, &Request::new(Level::O0)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("ret"), "{out}");
}

/// A word that joins a byte and a constant (`*a`, or 0 where the string
/// ended) was not known to have a zero high byte, so strcmp's `*a - *b` was a
/// 16-bit `sbc hl, de` with both bytes widened by hand: scmp -O2 took 36 B and
/// 183 clocks. The difference is `sub a, b` and the borrow as the high byte.
#[test]
fn a_difference_of_a_phi_of_bytes_and_a_byte_is_a_byte_subtract_with_the_borrow() {
    let out = text(include_str!("kernels/ir/scmp.ll"), "scmp", 0, &Request::new(Level::O2)).expect("compiles");
    assert!(out.contains("sbc a, a") && !out.contains("sbc hl, de"), "{out}");
}

/// switch.ll's two functions took 8 full allocations each (the return block
/// copied or kept, constants hoisted or not, the argument copies joined or
/// not): 16 greedy runs, 51% of a 1.3 G-instruction compile. The choice of a
/// byte loaded through `a` with the argument copies unjoined won on no kernel
/// cell and none of the 105 corpus files, and was dropped. A form of a function
/// (scheduler, return block copied or kept, carry form) is allocated at most 8
/// times: 6, and 2 for the second copy order of a loop's argument copies
/// (Z80-ALLOC-EXPLORE). Copied and kept differ on most functions since #9853
/// (tail-duplicated returns), and kept wins 2-11 B on 14 of 128 programs at
/// -O2: both are built.
#[test]
fn a_form_of_a_function_is_allocated_at_most_eight_times() {
    let ir = include_str!("kernels/ir/lz4.ll");
    llrm_z80::compile::take_allocations();
    llrm_z80::compile::take_forms_built();
    text(ir, "lz4", 0, &Request::new(Level::O2)).expect("compiles");
    let (runs, forms) = (llrm_z80::compile::take_allocations(), llrm_z80::compile::take_forms_built());
    assert!(runs <= 8 * forms, "lz4 -O2 was allocated {runs} times for {forms} forms");
}

/// A function whose allocations folded no spilled read was allocated once more
/// with every fold refused (`NO_FOLD`), and came out the same: 12 of 28
/// allocations of switch_jump_table -O2, a third of its compile. The retry is
/// run only where an allocation of the function folded a read.
#[test]
fn a_function_with_no_folded_read_is_not_allocated_again_unfolded() {
    let ir = include_str!("kernels/ir/reload_high_lane_far.ll");
    llrm_z80::compile::take_no_fold_trials();
    text(ir, "g", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    let trials = llrm_z80::compile::take_no_fold_trials();
    assert_eq!(trials, 0, "{trials} allocations with the folds refused");
}

/// A block of many calls with stack arguments was rebuilt whole for each call
/// frame (`push_arguments`): the pushes of straight-line code with 400 calls
/// took a quarter of its compile, 99.2G instructions for 400 calls against
/// 11.0G for 100 (9x for 4x). Each frame rewrites its own span: the
/// instructions gone over grow with the calls.
#[test]
fn a_block_of_many_calls_is_not_rebuilt_whole_for_each_frame() {
    let calls = |count: usize| {
        let mut ir = format!("target datalayout = \"{DATALAYOUT}\"\ndeclare void @f(i16, i16, i16, i16, i16, i16)\n");
        ir.push_str("define void @g(i16 %a) {\n");
        for _ in 0..count {
            ir.push_str("  call void @f(i16 %a, i16 1, i16 2, i16 3, i16 4, i16 5)\n");
        }
        ir.push_str("  ret void\n}\n");
        llrm_z80::expand::take_push_span();
        text(&ir, "g", 0, &Request::new(Level::Os)).expect("compiles");
        llrm_z80::expand::take_push_span()
    };
    let (few, many) = (calls(20), calls(80));
    assert!(few > 0 && many < few * 6, "{few} instructions gone over for 20 calls, {many} for 80");
}

/// Branch folding found a block's predecessors by looking at every instruction
/// of every block, 3.1% of fixed_point -O2. Only the terminators at a block's
/// end can name a block: the instructions looked at do not grow with the block
/// length.
#[test]
fn finding_predecessors_does_not_read_the_whole_function() {
    let diamonds = |adds: usize| {
        let mut ir = format!(
            "target datalayout = \"{DATALAYOUT}\"\ndeclare i16 @h(i16)\ndefine i16 @g(i16 %a, i16 %c) {{\n  br label %j0\n"
        );
        let mut input = "%a".to_string();
        for d in 0..16 {
            ir.push_str(&format!(
                "j{d}:\n  %t{d} = icmp eq i16 {input}, %c\n  br i1 %t{d}, label %l{d}, label %r{d}\n"
            ));
            let mut out = Vec::new();
            for side in ["l", "r"] {
                ir.push_str(&format!("{side}{d}:\n"));
                let mut v = input.clone();
                for step in 0..adds {
                    ir.push_str(&format!("  %{side}{d}_{step} = call i16 @h(i16 {v})\n"));
                    v = format!("%{side}{d}_{step}");
                }
                let offset = usize::from(side == "r") * 100 + d;
                ir.push_str(&format!("  %{side}{d}_add = add i16 {v}, {offset}\n"));
                v = format!("%{side}{d}_add");
                ir.push_str(&format!("  %{side}{d}_call = call i16 @h(i16 {v})\n  br label %e{d}\n"));
                out.push(format!("%{side}{d}_call"));
            }
            ir.push_str(&format!(
                "e{d}:\n  %o{d} = phi i16 [ {}, %l{d} ], [ {}, %r{d} ]\n  br label %j{}\n",
                out[0],
                out[1],
                d + 1
            ));
            input = format!("%o{d}");
        }
        ir.push_str(&format!("j16:\n  ret i16 {input}\n}}\n"));
        llrm_spike_mf::fold::take_scanned();
        text(&ir, "g", 0, &Request::new(Level::O2)).expect("compiles");
        llrm_spike_mf::fold::take_scanned()
    };
    let (short, long) = (diamonds(2), diamonds(24));
    assert!(short > 0 && long < short * 2, "{short} instructions looked at with 2 calls in each arm, {long} with 24");
}

/// At -O1 a self-recursive callee was still recursive when the inliner priced
/// it (the pin's -O1 function pipeline has no TailCallElim before it), so it
/// stayed a call in the loop that used it: idiv_loop_os -O1 was 301 B where -Os
/// gave 257 B. Bytes first at every level: the recursion is a loop before the
/// inliner looks.
#[test]
fn a_self_recursive_callee_is_inlined_at_o1_as_at_os() {
    let ir = format!(
        "target datalayout = \"{DATALAYOUT}\"
define internal i16 @gcd(i16 %a, i16 %b) {{
  %z = icmp eq i16 %b, 0
  br i1 %z, label %done, label %rec
rec:
  %m = srem i16 %a, %b
  %r = call i16 @gcd(i16 %b, i16 %m)
  ret i16 %r
done:
  ret i16 %a
}}
define i16 @total(i16 %n) {{
entry:
  br label %loop
loop:
  %i = phi i16 [ 1, %entry ], [ %next, %loop ]
  %sum = phi i16 [ 0, %entry ], [ %more, %loop ]
  %x = mul i16 %i, 7
  %y = add i16 %x, 3
  %p = mul i16 %i, 5
  %q = add i16 %p, 2
  %g1 = call i16 @gcd(i16 %y, i16 %q)
  %w = add i16 %i, 90
  %g2 = call i16 @gcd(i16 %w, i16 360)
  %both = add i16 %g1, %g2
  %more = add i16 %sum, %both
  %next = add i16 %i, 1
  %done = icmp eq i16 %i, %n
  br i1 %done, label %out, label %loop
out:
  ret i16 %more
}}
"
    );
    let asm = text(&ir, "total", 0, &Request::new(Level::O1)).expect("compiles");
    assert!(
        !asm.contains("call\t_gcd") && !asm.contains("call _gcd"),
        "the recursive callee is still a call at -O1:\n{asm}"
    );
}

/// A callee whose loop bound the call's constant fixes was exempt from the byte
/// rate, as a copy that unrolls and folds. Only an innermost loop is copied out
/// whole: `total(300)` holds two gcd loops of unknown trip count inside the
/// counted one, so the inlined copy kept `total` beside it (idiv_loop_os -O2:
/// 385 B, -Os 257 B).
#[test]
fn a_counted_outer_loop_over_inner_loops_does_not_earn_a_copy_at_o2() {
    let ir = format!(
        "target datalayout = \"{DATALAYOUT}\"
define i32 @total(i16 %n) {{
entry:
  %skip = icmp slt i16 %n, 1
  br i1 %skip, label %out, label %outer
outer:
  %i = phi i16 [ 1, %entry ], [ %i1, %latch ]
  %sum = phi i32 [ 0, %entry ], [ %sum1, %latch ]
  %a = mul i16 %i, 7
  %b = add i16 %a, 3
  %c = mul i16 %i, 5
  %d = add i16 %c, 2
  br label %first
first:
  %p = phi i16 [ %q, %first ], [ %d, %outer ]
  %o = phi i16 [ %p, %first ], [ %b, %outer ]
  %q = srem i16 %o, %p
  %z = icmp eq i16 %q, 0
  br i1 %z, label %second.in, label %first
second.in:
  %w = add i16 %i, 90
  br label %second
second:
  %t = phi i16 [ %u, %second ], [ 360, %second.in ]
  %s = phi i16 [ %t, %second ], [ %w, %second.in ]
  %u = srem i16 %s, %t
  %y = icmp eq i16 %u, 0
  br i1 %y, label %latch, label %second
latch:
  %both = add i16 %t, %p
  %wide = sext i16 %both to i32
  %sum1 = add i32 %sum, %wide
  %i1 = add i16 %i, 1
  %last = icmp eq i16 %i, %n
  br i1 %last, label %out, label %outer
out:
  %result = phi i32 [ 0, %entry ], [ %sum1, %latch ]
  ret i32 %result
}}
define i16 @main() {{
  %t = call i32 @total(i16 300)
  %r = trunc i32 %t to i16
  ret i16 %r
}}
"
    );
    let asm = text(&ir, "main", 1, &Request::new(Level::O2)).expect("compiles");
    assert!(asm.contains("call _total"), "the counted outer loop was copied into main beside `total`:\n{asm}");
}

/// The same allocation was priced again (finished into text and priced)
/// wherever a candidate came out as one already seen: `settle` prices up to six
/// stack choices of one function, most of them alike, and each pricing is a
/// `finish` (a quarter of switch_jump_table -O2). One pricing for each distinct
/// allocation.
#[test]
fn an_allocation_is_priced_once_however_often_it_is_asked_for() {
    llrm_z80::compile::take_pricings();
    text(include_str!("kernels/ir/lz4.ll"), "lz4", 0, &Request::new(Level::O2)).expect("compiles");
    let (asked, run) = llrm_z80::compile::take_pricings();
    assert!(asked > 20 && run * 3 < asked * 2, "{run} pricings run for {asked} asked");
}

fn many(
    count: usize,
    constant: u32,
) -> String {
    let mut ir = format!("target datalayout = \"{DATALAYOUT}\"\n");
    for i in 0..count {
        ir.push_str(&format!(
            "define i16 @f{i}(i16 %a) {{\n  %r = add i16 %a, {}\n  ret i16 %r\n}}\n",
            constant + i as u32
        ));
    }
    ir
}

/// Every function of a module ran the whole mid-end and the selection of every
/// function again, twice (the return block copied and kept): a module of N
/// functions cost N squared (switch.ll 1.29 G instructions, 4.75x the x86
/// reference). The module is selected once however many functions it has.
#[test]
fn a_module_is_run_through_the_mid_end_once_however_many_functions_it_has() {
    for count in [3, 30] {
        let ir = many(count, 1);
        llrm_z80::compile::take_selection_runs();
        for i in 0..count {
            text(&ir, &format!("f{i}"), i, &Request::new(Level::O2)).expect("compiles");
        }
        assert_eq!(llrm_z80::compile::take_selection_runs(), 1, "{count} functions");
    }
}

/// The held module's text was compared with the module's, whole, each time a
/// function was built (four times a function): O(module text) per function,
/// the +6% per function left from 150 to 1200 functions. A prepared module is
/// not compared at all, and `text` compares once per function.
#[test]
fn the_text_of_a_module_is_not_compared_once_per_function_built() {
    for count in [10, 40] {
        let ir = many(count, 1);
        let request = Request::new(Level::O2);
        let prepared = llrm_z80::compile::prepare(&ir, &request).expect("prepares");
        // `prepare` looks the module up once; building the functions from it
        // must not compare again
        llrm_z80::compile::take_text_compares();
        for (number, name) in prepared.names().enumerate() {
            llrm_z80::compile::text_in(&prepared, name, number, &request).expect("compiles");
        }
        assert_eq!(llrm_z80::compile::take_text_compares(), 0, "{count} prepared functions");
        for i in 0..count {
            text(&ir, &format!("f{i}"), i, &request).expect("compiles");
        }
        assert_eq!(llrm_z80::compile::take_text_compares(), count, "{count} functions through `text`");
    }
}

/// With `-g` every function parsed the module's text again for its source
/// file and start line: O(module) per function. A prepared module is parsed
/// once.
#[test]
fn a_module_is_parsed_for_its_sources_once_however_many_functions_it_has() {
    for count in [10, 40] {
        let ir = many(count, 1);
        let request = Request { debug: true, ..Request::new(Level::O2) };
        llrm_z80::driver::take_source_parses();
        let prepared = llrm_z80::compile::prepare(&ir, &request).expect("prepares");
        for (number, name) in prepared.names().enumerate() {
            llrm_z80::compile::text_in(&prepared, name, number, &request).expect("compiles");
        }
        assert_eq!(llrm_z80::driver::take_source_parses(), 1, "{count} functions");
    }
}

/// The module kept for the next function is the module asked for: two modules
/// that name a function alike, compiled one after the other, give their own
/// code.
#[test]
fn two_modules_compiled_in_turn_do_not_share_the_cache() {
    let (one, other) = (many(2, 1000), many(2, 2000));
    let first = text(&one, "f0", 0, &Request::new(Level::O2)).expect("compiles");
    let second = text(&other, "f0", 0, &Request::new(Level::O2)).expect("compiles");
    assert!(first.contains("#1000") && second.contains("#2000"), "{first}\n{second}");
    let again = text(&one, "f0", 0, &Request::new(Level::O2)).expect("compiles");
    assert_eq!(first, again);
}

/// gcd -O2 ended its subtract arm with `jr` (12 T taken, always taken): 275
/// clocks against gcc's `jp` at 274. Where speed comes first an always-taken
/// jump stays a `jp`; at -Oz it is a `jr`, a byte less.
#[test]
fn an_always_taken_jump_is_jp_when_speed_comes_first_and_jr_when_size_does() {
    let ir = include_str!("kernels/ir/gcd.ll");
    let fast = text(ir, "gcd", 0, &Request::new(Level::O2)).expect("compiles");
    let small = text(ir, "gcd", 0, &Request::new(Level::Oz)).expect("compiles");
    let unconditional = |asm: &str, op: &str| asm.lines().any(|line| line.trim_start().starts_with(&format!("{op} L")));
    assert!(unconditional(&fast, "jp") && !unconditional(&fast, "jr"), "{fast}");
    assert!(unconditional(&small, "jr") && !unconditional(&small, "jp"), "{small}");
}

/// An always-taken jump outside every loop ran once: scmp -O2's empty-string
/// exit was a `jp` for 1 B and no clocks saved on any input. Only a jump inside
/// a loop stays a `jp` where speed comes first.
#[test]
fn a_jump_outside_every_loop_is_jr_even_when_speed_comes_first() {
    let out = text(include_str!("kernels/ir/scmp.ll"), "scmp", 0, &Request::new(Level::O2)).expect("compiles");
    assert!(!out.lines().any(|line| line.trim_start().starts_with("jp ")), "{out}");
}

/// Bytes come first on the z80 (ruling 11-14): a loop is copied out only where
/// that is no larger. sum4's four-trip `djnz` loop is 6 B, four copies 8 B (104
/// T against 160 T): it stays a loop at -O2, as at -Oz. The test took the
/// speed-first unroll for the rule and failed once the trial kept the smaller
/// module.
#[test]
fn a_four_trip_loop_stays_a_loop_where_copying_it_out_is_larger() {
    let ir = include_str!("kernels/ir/sum4.ll");
    let fast = text(ir, "sum4", 0, &Request::new(Level::O2)).expect("compiles");
    let small = text(ir, "sum4", 0, &Request::new(Level::Oz)).expect("compiles");
    assert!(fast.contains("djnz") && small.contains("djnz"), "{fast}\n{small}");
}

/// lz4's match copy kept the source as `dst + offset` (a base add, `pop bc;
/// push bc; add hl,bc`) and its pointers in ix slots: 102905 clocks at -O2,
/// gcc's end-pointer loop 35781. Both copies, the literals and the match, are
/// byte loops of registers. They were an `ldir` each (DEVIATE Z80-LDIR-LOOP,
/// retired 2026-12-15): 6 B larger than the loops, z80 is bytes-first at every
/// level, so they stay loops (18786 T as `ldir`, 37979 T as loops).
#[test]
fn the_literal_and_match_copies_stay_byte_loops() {
    let out = text(include_str!("kernels/ir/lz4.ll"), "lz4", 0, &Request::new(Level::O2)).expect("compiles");
    assert_eq!(out.matches("\tldir").count(), 0, "{out}");
}

/// reverse -Oz kept `p + i` and `p + j` as base adds to spare a register, and
/// spilled the rest to the frame: 105 B and 1900 T against SDCC's 68 B and
/// 1270 T. Base adds are rated before registers; 68 B, 1222 T.
#[test]
fn reverse_at_oz_does_not_live_in_the_frame() {
    let out = text(include_str!("kernels/ir/reverse.ll"), "reverse", 0, &Request::new(Level::Oz)).expect("compiles");
    let frame = out.lines().filter(|line| line.contains("(ix)")).count();
    assert!(frame <= 10, "{frame} frame accesses\n{out}");
}

/// crc16's inner loop of eight trips costs 7135 T for 12 bytes against gcc's
/// 5134; copying it out is +67 B, -2490 T (past 1 B = 3 T). Bytes come first on
/// the z80 (ruling 11-14), so it stays a loop at -O2 and -Oz alike.
#[test]
fn an_eight_trip_loop_stays_a_loop_where_copying_it_out_is_larger() {
    let ir = include_str!("kernels/ir/crc16.ll");
    let fast = text(ir, "crc16", 0, &Request::new(Level::O2)).expect("compiles");
    let small = text(ir, "crc16", 0, &Request::new(Level::Oz)).expect("compiles");
    assert!(fast.contains("dec h") && small.contains("dec h"), "{fast}\n{small}");
}

const MEMCPY: &str = "declare void @llvm.memcpy.p0.p0.i16(ptr, ptr, i16, i1)\n\
    define void @mc(ptr %d, ptr %s, i16 %n) {\n  call void @llvm.memcpy.p0.p0.i16(ptr %d, ptr %s, i16 %n, i1 false)\n  ret void\n}";

/// A `memcpy` of a length known only at run time called `__memcpy`: the call, a
/// push, a swap, the same test of the count, the same `ldir`, a pop and a
/// return, about 60 T more than the copy. Where speed comes first it is the
/// test and `ldir` inline; tuned for size it stays the call, 4 B less.
#[test]
fn a_memcpy_of_unknown_length_is_an_ldir_behind_a_test_of_the_count_where_speed_comes_first() {
    let ir = format!("target datalayout = \"{DATALAYOUT}\"\n{MEMCPY}");
    let fast = text(&ir, "mc", 0, &Request::new(Level::O2)).expect("compiles");
    let small = text(&ir, "mc", 0, &Request::new(Level::Oz)).expect("compiles");
    assert!(fast.contains("or a, c\n\tjr z, ") && fast.contains("ldir") && !fast.contains("__memcpy"), "{fast}");
    assert!(small.contains("__memcpy") && !small.contains("ldir"), "{small}");
}

/// `ldir` copies forward, so a `memmove` with the destination above the source
/// would overwrite its own source: the runtime's routine picks the direction,
/// and the inline form is only for `memcpy`.
#[test]
fn a_memmove_is_still_a_call() {
    let ir = format!(
        "target datalayout = \"{DATALAYOUT}\"\ndeclare void @llvm.memmove.p0.p0.i16(ptr, ptr, i16, i1)\n\
         define void @mm(ptr %d, ptr %s, i16 %n) {{\n  call void @llvm.memmove.p0.p0.i16(ptr %d, ptr %s, i16 %n, i1 false)\n  ret void\n}}"
    );
    let out = text(&ir, "mm", 0, &Request::new(Level::O2)).expect("compiles");
    assert!(out.contains("__memmove") && !out.contains("ldir"), "{out}");
}

/// The last block of `asm` that holds `add a, (hl)` and the loop's count step.
fn checksum_loop(asm: &str) -> String {
    asm.split("\nL0_")
        .filter(|block| block.contains("add a, (hl)") && block.contains("dec bc"))
        .last()
        .unwrap_or_else(|| panic!("no checksum loop in\n{asm}"))
        .to_owned()
}

/// A loop over `c[0..n]` after a loop that used up the registers: the pointer
/// was copied into `hl` for `add a,(hl)` and stepped after it, so it overlapped
/// `hl`'s range and could not be `hl`; the pointer, the count and both sums
/// were in the frame, five `(ix)` accesses a trip against none.
#[test]
fn a_pointer_read_through_hl_and_stepped_after_stays_in_hl() {
    let out = compiled(
        "define i16 @rs1(ptr %a, ptr %b, ptr %c, i16 %n) {\n  %z = icmp eq i16 %n, 0\n  br i1 %z, label %out, label %l1\n\
         l1:\n  %i = phi i16 [ 0, %0 ], [ %i1, %l1 ]\n  %pa = getelementptr inbounds nuw i8, ptr %a, i16 %i\n  \
         %pb = getelementptr inbounds nuw i8, ptr %b, i16 %i\n  %pc = getelementptr inbounds nuw i8, ptr %c, i16 %i\n  \
         %x = load i8, ptr %pa\n  %y = load i8, ptr %pb\n  %s = add i8 %x, %y\n  store i8 %s, ptr %pc\n  \
         %i1 = add nuw i16 %i, 1\n  %c1 = icmp ult i16 %i1, %n\n  br i1 %c1, label %l1, label %l2\n\
         l2:\n  %j = phi i16 [ 0, %l1 ], [ %j1, %l2 ]\n  %u = phi i8 [ 0, %l1 ], [ %u1, %l2 ]\n  \
         %v = phi i8 [ 0, %l1 ], [ %v1, %l2 ]\n  %pj = getelementptr inbounds nuw i8, ptr %c, i16 %j\n  \
         %w = load i8, ptr %pj\n  %u1 = add i8 %u, %w\n  %v1 = add i8 %v, %u1\n  %j1 = add nuw i16 %j, 1\n  \
         %c2 = icmp ult i16 %j1, %n\n  br i1 %c2, label %l2, label %done\n\
         done:\n  %hi = zext i8 %v1 to i16\n  %sh = shl i16 %hi, 8\n  %lo = zext i8 %u1 to i16\n  %r = or i16 %sh, %lo\n  \
         ret i16 %r\nout:\n  ret i16 0\n}",
        "rs1",
    );
    let body = checksum_loop(&out);
    assert!(!body.contains("(ix)") && !body.contains("ld l, c"), "{out}");
}

/// lz4c's checksum loop over `out[i]` kept `out + i` as a base add with the
/// bound and `out` read from the frame every trip, 150 T a byte against gcc's
/// 106: the exit count `umax(1, n) - 1` cost 6 against a budget of 4 basic
/// instructions. lz4c -O2 111095 T against gcc's 103309; 102805 stepping a
/// pointer and counting down in `bc`, which still loaded and stored the
/// pointer's slot every trip; 54659 with the pointer in `hl` across the back
/// edge.
#[test]
fn lz4cs_checksum_loop_steps_a_pointer_in_hl_and_counts_down() {
    let out = text(include_str!("kernels/ir/lz4c.ll"), "lz4c", 0, &Request::new(Level::O2)).expect("compiles");
    let body = checksum_loop(&out);
    assert!(!body.contains("add hl, bc") && !body.contains("(ix)"), "{out}");
}

/// scmp's exit merged `zext c` and `0` into a pair and subtracted its low
/// byte: `ld c, a` / `ld b, #0` made a high byte nothing read, and `ld bc, #0`
/// another, 33 B and 165 T against SDCC's 24 B and 147 T. The pair is a byte.
#[test]
fn a_pair_only_its_low_byte_is_read_from_is_a_byte() {
    let out = text(include_str!("kernels/ir/scmp.ll"), "scmp", 0, &Request::new(Level::O2)).expect("compiles");
    assert!(!out.contains("ld b, #0") && !out.contains("ld bc, #0"), "{out}");
}

/// A size build copied a callee bigger than its call into every caller: the
/// pin's `OptSizeThreshold` allows growth, and `step`'s six word updates are
/// 36 B where the call is 3. `step` is called from three places and stays one
/// body at -Os; at -O2 the pin's threshold alone decides.
#[test]
fn a_size_build_does_not_copy_a_callee_bigger_than_its_call() {
    let globals: String = (0..6).map(|i| format!("@g{i} = global i16 0\n")).collect();
    let updates: String = (0..6)
        .map(|i| {
            format!("  %v{i} = load i16, ptr @g{i}\n  %w{i} = add i16 %v{i}, {}\n  store i16 %w{i}, ptr @g{i}\n", 7 + i)
        })
        .collect();
    let ir = format!(
        "target datalayout = \"{DATALAYOUT}\"\n{globals}define void @step() {{\n{updates}  ret void\n}}\n\
         define void @one() {{\n  call void @step()\n  ret void\n}}\n\
         define void @two() {{\n  call void @step()\n  call void @step()\n  ret void\n}}"
    );
    let calls: usize = ["one", "two"]
        .iter()
        .map(|name| {
            let out = text(&ir, name, 0, &Request::new(Level::Os)).unwrap_or_else(|why| panic!("{why}"));
            out.matches("_step").count()
        })
        .sum();
    assert_eq!(calls, 3, "step was copied into its callers");
}

/// A callee with a frame pays its entry and exit at every call: `push ix`,
/// `ld ix`, `add ix,sp`, the stack adjustment and their undoing, 12 to 20 B,
/// which an inline removes. Priced as the bare call, -Os kept `bench` (two
/// calls, a 140 B frame) a call: stack_arrays_copy was 155 B, 122 B inlined.
#[test]
fn a_size_build_inlines_a_callee_whose_frame_costs_more_than_its_body() {
    let ir = include_str!("kernels/ir/stack_arrays_copy.ll");
    let out = text(ir, "main", 0, &Request::new(Level::Os)).unwrap_or_else(|why| panic!("{why}"));
    assert!(!out.contains("_bench"), "{out}");
}

/// A callee's frame is built once, and an inlined copy builds it in the caller:
/// credited per site, as if every copy shed one, -Os inlined `dirty` (a 96 B
/// frame, two sites) into a `main` with no frame of its own and
/// long_double_constant_store grew from 64 B to 72 B. `dirty` stays a call.
#[test]
fn a_size_build_keeps_a_callee_whose_frame_would_move_into_a_frameless_caller() {
    let ir = include_str!("kernels/ir/long_double_constant_store.ll");
    let out = text(ir, "main", 0, &Request::new(Level::Os)).unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(out.matches("call _dirty").count(), 2, "{out}");
}

/// A counted byte copy kept its count in a word: `ld de, #200` and `dec de;
/// ld a, d; or a, e` a trip, with the pointer stepped beside it. HardwareLoops
/// counts the trips in a byte (`ld b, #200`, today `ld h, #200`: the register
/// is the allocator's) and the word is gone: rep_count was 9% fewer clocks,
/// mul_constants 12% fewer bytes. The loop closes on `dec h; jr nz` (3 B and 14
/// T a trip fewer than the `ret z; push hl; jp` it had).
#[test]
fn a_counted_loop_counts_its_trips_in_a_byte() {
    let ir = format!(
        "target datalayout = \"{DATALAYOUT}\"\n@a = global [200 x i8] zeroinitializer\n\
         @b = global [200 x i8] zeroinitializer\n\
         define void @copy() {{\nentry:\n  br label %loop\nloop:\n\
         \x20 %i = phi i16 [ 0, %entry ], [ %i.next, %loop ]\n\
         \x20 %p = getelementptr i8, ptr @a, i16 %i\n  %v = load i8, ptr %p\n  %w = add i8 %v, 1\n\
         \x20 %q = getelementptr i8, ptr @b, i16 %i\n  store i8 %w, ptr %q\n\
         \x20 %i.next = add nuw i16 %i, 1\n  %c = icmp ne i16 %i.next, 200\n\
         \x20 br i1 %c, label %loop, label %exit\nexit:\n  ret void\n}}"
    );
    let out = text(&ir, "copy", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.lines().any(|line| matches!(line.trim(), "ld b, #200" | "ld h, #200")), "{out}");
    assert!(!out.contains("ld de, #200") && !out.contains("or a, e"), "the word count is tested no more: {out}");
}

/// A function tuned for size called the long long divide made for speed: the
/// routine is 179 B more to link (data_int64 and int64_division, -Os). It
/// calls the size routine where the module's clocks are another loop's (the
/// size routine is 99k T a divide: `size_divide.rs` has it called in a module
/// where the divide is the clocks); any other function the speed one.
#[test]
fn a_function_tuned_for_size_calls_the_small_long_long_divide() {
    let body = |attr: &str| {
        format!(
            "@a = global [200 x i8] zeroinitializer
define void @g() {attr} {{
entry:
  br label %outer
outer:
  %j = phi i16 [ 0, %entry ], [ %j.next, %inner.end ]
  br label %inner
inner:
  %i = phi i16 [ 0, %outer ], [ %i.next, %inner ]
  %p = getelementptr i8, ptr @a, i16 %i
  %v = load i8, ptr %p
  %w = add i8 %v, 1
  store i8 %w, ptr %p
  %i.next = add nuw i16 %i, 1
  %c = icmp ne i16 %i.next, 200
  br i1 %c, label %inner, label %inner.end
inner.end:
  %j.next = add nuw i16 %j, 1
  %d = icmp ne i16 %j.next, 200
  br i1 %d, label %outer, label %exit
exit:
  ret void
}}
define i64 @f(i64 %a, i64 %b) {attr} {{\n  %q = udiv i64 %a, %b\n  %r = srem i64 %a, %b\n  %s = add i64 %q, %r\n  ret i64 %s\n}}"
        )
    };
    for attr in ["optsize", "minsize"] {
        let out = compiled(&body(attr), "f");
        assert!(out.contains("call __s_udivdi3") && out.contains("call __s_moddi3"), "{attr}: {out}");
    }
    let out = compiled(&body(""), "f");
    assert!(out.contains("call __udivdi3") && !out.contains("_s\n"), "{out}");
}

/// A function tuned for size called the long divide made for speed: 391 B to
/// link where the register-only routine is 76 (div_constants_ulong, -Os: +278 B
/// against SDCC). It calls the size routine, for the signed and the unsigned
/// divide and remainder; any other function the speed one.
#[test]
fn a_function_tuned_for_size_calls_the_small_long_divide() {
    let body = |attr: &str, ops: [&str; 2]| {
        format!(
            "define i32 @f(i32 %a, i32 %b) {attr} {{\n  %q = {} i32 %a, %b\n  %r = {} i32 %b, %a\n  %s = add i32 %q, %r\n  ret i32 %s\n}}",
            ops[0], ops[1]
        )
    };
    for (ops, small, fast) in [
        (["udiv", "urem"], ["call __s_udivsi3", "call __s_umodsi3"], ["call __udivsi3", "call __umodsi3"]),
        (["sdiv", "srem"], ["call __s_divsi3", "call __s_modsi3"], ["call __divsi3", "call __modsi3"]),
    ] {
        for attr in ["optsize", "minsize"] {
            let out = compiled(&body(attr, ops), "f");
            assert!(small.iter().all(|call| out.contains(call)), "{attr} {ops:?}: {out}");
        }
        let out = compiled(&body("", ops), "f");
        assert!(fast.iter().all(|call| out.contains(call)) && !out.contains("__s_"), "{ops:?}: {out}");
    }
}

/// A long divided and taken the remainder of by the same operands was two calls
/// (`x / d` and `x % d` of div_constants: two 388 B-routine runs of the same
/// loop). They are one call to the routine that stores the remainder through an
/// address (the pin's `useDivRem`); a divide alone, or a remainder of other
/// operands, keeps its own call.
#[test]
fn a_long_divide_and_remainder_of_the_same_operands_are_one_call() {
    let body = |attr: &str, ops: [&str; 2]| {
        format!(
            "define i32 @f(i32 %a, i32 %b) {attr} {{\n  %q = {} i32 %a, %b\n  %r = {} i32 %a, %b\n  %s = add i32 %q, %r\n  ret i32 %s\n}}",
            ops[0], ops[1]
        )
    };
    for (ops, fast, small, others) in [
        (["udiv", "urem"], "call __udivremsi4", "call __s_udivremsi4", ["__udivsi3", "__umodsi3"]),
        (["sdiv", "srem"], "call __divremsi4", "call __s_divremsi4", ["__divsi3", "__modsi3"]),
    ] {
        for (attr, call) in [("", fast), ("optsize", small)] {
            let out = compiled(&body(attr, ops), "f");
            assert_eq!(out.matches("call").count(), 1, "{ops:?} {attr}: {out}");
            assert!(out.contains(call), "{ops:?} {attr}: {out}");
        }
        let alone =
            compiled(&format!("define i32 @f(i32 %a, i32 %b) {{\n  %q = {} i32 %a, %b\n  ret i32 %q\n}}", ops[0]), "f");
        assert!(alone.contains(&format!("call {}", others[0])) && !alone.contains("rem"), "{ops:?} alone: {alone}");
    }
}

/// A long long divided and taken the remainder of by the same operands was a
/// divide call and a 64-bit multiply-back (`x - (x / d) * d`: 16 `__mulsi3` and
/// 8 `__umulhisi3` call sites in int64_divmod_edges, O1 +85 B against SDCC).
/// They are one call; a divide alone, or a remainder of other operands, keeps
/// its own.
#[test]
fn a_long_long_divide_and_remainder_of_the_same_operands_are_one_call() {
    let body = |attr: &str, ops: [&str; 2]| {
        format!(
            "define i64 @f(i64 %a, i64 %b) {attr} {{\n  %q = {} i64 %a, %b\n  %r = {} i64 %a, %b\n  %s = add i64 %q, %r\n  ret i64 %s\n}}",
            ops[0], ops[1]
        )
    };
    for (ops, pair, other) in [(["udiv", "urem"], "divmddi4", "__udivdi3"), (["sdiv", "srem"], "divmddi4", "__divdi3")]
    {
        // the routine's family (speed or size) is the module price's: a long
        // long divide is priced by relative regret
        for (attr, level) in [("", Level::O2), ("optsize", Level::Os), ("", Level::O1)] {
            let ir = format!("target datalayout = \"{DATALAYOUT}\"\n{}", body(attr, ops));
            let out = text(&ir, "f", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{why}"));
            assert_eq!(out.matches("call").count(), 1, "{ops:?} {attr} {level:?}: {out}");
            assert!(out.contains(pair), "{ops:?} {attr} {level:?}: {out}");
            assert!(!out.contains("__mulsi3") && !out.contains("__umulhisi3"), "{ops:?} {attr} {level:?}: {out}");
        }
        let alone =
            compiled(&format!("define i64 @f(i64 %a, i64 %b) {{\n  %q = {} i64 %a, %b\n  ret i64 %q\n}}", ops[0]), "f");
        assert!(alone.contains(&format!("call {other}")) && !alone.contains("rem"), "{ops:?} alone: {alone}");
    }
}

/// A word divided and taken the remainder of by the same operands was a divide,
/// a multiply and a subtract (`x % d` as `x - (x / d) * d`: `__udivhi3`,
/// `__mulhi3`, 14 B a site more than the remainder call). They are one call;
/// the routine leaves the quotient in `de` and the remainder in `hl`.
#[test]
fn a_word_divide_and_remainder_of_the_same_operands_are_one_call() {
    for (ops, call) in [(["udiv", "urem"], "call __udivhi3"), (["sdiv", "srem"], "call __divremhi4")] {
        for attr in ["", "optsize"] {
            let ir = format!(
                "define i16 @f(i16 %a, i16 %b) {attr} {{\n  %q = {} i16 %a, %b\n  %r = {} i16 %a, %b\n  %s = add i16 %q, %r\n  ret i16 %s\n}}",
                ops[0], ops[1]
            );
            let out = compiled(&ir, "f");
            assert_eq!(out.matches("call").count(), 1, "{ops:?} {attr}: {out}");
            assert!(out.contains(call) && !out.contains("__mulhi3"), "{ops:?} {attr}: {out}");
        }
    }
}

/// The pair a divide routine leaves (quotient in `de`, remainder in `hl`) is
/// the registers of a long result, so its low word, the first part, is the one
/// in `hl`. The lowering took the quotient as the first part: with a long
/// result low in `hl`, div_constants_short returned 17761 where 0 was expected.
#[test]
fn a_word_divide_and_remainder_call_hands_back_the_quotient_from_de() {
    for (op, rem, call) in [("udiv", "urem", "call __udivhi3"), ("sdiv", "srem", "call __divremhi4")] {
        let ir = format!(
            "@g = global i16 0\ndefine i16 @f(i16 %a, i16 %b) {{\n  %q = {op} i16 %a, %b\n  %r = {rem} i16 %a, %b\n  store i16 %r, ptr @g\n  ret i16 %q\n}}"
        );
        let out = compiled(&ir, "f");
        let after = out.split(call).nth(1).unwrap_or_else(|| panic!("{call}: {out}"));
        assert!(
            !after.contains("ex de, hl") && !after.contains("ld e, l"),
            "{op}: the quotient moved out of de: {out}"
        );
    }
}

/// A long multiplied by a constant was split into its halves, each half
/// shifted and subtracted, in a function tuned for size: `x * 31` was 99 B and
/// `x * 1000` 185 B, where a call is 14 (div_constants_short, mul_constants,
/// -Os). A function calls `__mulsi3`, tuned for size or not (the halves
/// cost more bytes and more T-states: phi_slot_unknown_arm -O1).
#[test]
fn a_function_tuned_for_size_calls_the_long_multiply() {
    let body = |attr: &str| {
        format!(
            "define i32 @f(i32 %a, i32 %b, i32 %c) {attr} {{\n  %r = mul i32 %a, %b\n  %s = mul i32 %r, %c\n  ret i32 %s\n}}"
        )
    };
    let out = compiled(&body("optsize"), "f");
    assert!(out.contains("call __mulsi3"), "{out}");
    let out = compiled(&body(""), "f");
    assert!(out.contains("call __mulsi3"), "{out}");
}

/// The routine is 57 B: one small multiply in a module called it at -Os and
/// the program grew (copy_runs +10 B, switch_jump_table +31 B). A module
/// needs two long multiplies for the call.
#[test]
fn one_long_multiply_in_a_module_stays_inline_at_size() {
    let ir = "define i32 @f(i32 %a) optsize {\n  %r = mul i32 %a, 31\n  ret i32 %r\n}";
    let out = compiled(ir, "f");
    assert!(!out.contains("__mulsi3"), "{out}");
}

/// A long shifted by a constant was unrolled in a function tuned for size:
/// `x << 5` 60 B, `x >> 13` 49 B, where the shift routine is a 14 B loop
/// (-Os). The bytes still shifted times the bits beyond whole bytes are the
/// cost: 5 and 13 take the routine; whole bytes, one or two bits and the last
/// byte (29, 31) stay unrolled, as a 64-bit shift's halves did (data_int64
/// +199 B when 29 and 31 called). Not tuned for size, the call is taken where
/// the module is smaller for it (bytes first at every level, 2026-11-14
/// ruling).
#[test]
fn a_function_tuned_for_size_shifts_a_long_by_a_constant_in_the_routine() {
    let shifted = |op: &str, count: u32, attr: &str| {
        compiled(&format!("define i32 @f(i32 %a) {attr} {{\n  %r = {op} i32 %a, {count}\n  ret i32 %r\n}}"), "f")
    };
    for (op, routine) in [("shl", "__ashlsi3"), ("lshr", "__lshrsi3"), ("ashr", "__ashrsi3")] {
        for count in [5, 13] {
            assert!(shifted(op, count, "optsize").contains(routine), "{op} {count}");
        }
        for count in [1, 2, 8, 16, 29, 31] {
            assert!(!shifted(op, count, "optsize").contains("__"), "{op} {count} stays unrolled");
        }
        assert!(shifted(op, 5, "").contains(routine), "{op} 5 not tuned for size");
    }
}

/// A long compared with another was two word compares joined by a select: each
/// made a 0/1 byte, the high words' equality picked one (`lcmp` 53 B at -Os,
/// SDCC 27). The words are one chain of `sub`, `sbc`, `sbc`, `sbc` instead, the
/// order read from the carry; a signed order corrects the sign for overflow.
#[test]
fn a_long_order_is_one_borrow_chain() {
    let order = |cc: &str| {
        compiled(
            &format!(
                "define i16 @f(i32 %x, i32 %y) optsize {{\n  %c = icmp {cc} i32 %x, %y\n  %r = zext i1 %c to i16\n  ret i16 %r\n}}"
            ),
            "f",
        )
    };
    for cc in ["ult", "uge", "slt", "sge", "ugt", "ule", "sgt", "sle"] {
        let text = order(cc);
        assert_eq!(text.matches("sbc a,").count(), 3, "{cc}:\n{text}");
        assert!(!text.contains("jr nz"), "{cc} still joins the words by equality:\n{text}");
        assert_eq!(text.contains("jp po"), cc.starts_with('s'), "{cc}:\n{text}");
    }
}

/// The borrow of a 64-bit subtract's low long is the order chain of its words,
/// and the compare of the low word is shared with the subtract's own borrow:
/// the sharing kept the word subtract from becoming `sub hl` / `sbc hl`, and
/// int64_division grew 8 B over the select form. The subtract keeps its fused
/// words (at most 135 instructions; 145 with the compare gone from the fusion).
#[test]
fn a_long_subtract_borrow_shared_with_the_order_chain_still_fuses() {
    let text = compiled("define i64 @f(i64 %a, i64 %b) optsize {\n  %r = sub i64 %a, %b\n  ret i64 %r\n}", "f");
    let instructions =
        text.lines().filter(|line| line.starts_with('\t') && !line.trim_start().starts_with('.')).count();
    assert!(instructions <= 135, "{instructions} instructions:\n{text}");
}

/// `line` passed the address of its local to `kernel` and ended in `jp
/// _kernel` with the frame already popped: `kernel` ran over the local it was
/// handed (frame_address_stack_args -Oz printed 13599, not 13346).
#[test]
fn a_call_given_the_address_of_a_local_is_not_a_tail_jump() {
    let out = compiled(
        "declare void @use(ptr)\ndefine void @f() {\n  %a = alloca [4 x i8]\n  call void @use(ptr %a)\n  ret void\n}",
        "f",
    );
    assert!(out.contains("call _use") && !out.contains("jp _use"), "{out}");
}

/// The same call without a local to reach is still a tail jump.
#[test]
fn a_call_with_no_local_to_reach_is_a_tail_jump() {
    let out =
        compiled("declare void @use(i16)\ndefine void @f(i16 %x) {\n  call void @use(i16 %x)\n  ret void\n}", "f");
    assert!(out.contains("jp _use"), "{out}");
}

/// `x + 1` and `x - 1` on a long rebuilt the low word's carry by a compare, a
/// `ld h, #1` / `jr` / `dec h` byte and an add: 19 B and 20 B. The carry is a
/// zero test of the low word and the high word steps behind a `jr` (12 B).
#[test]
fn a_long_step_of_one_is_a_zero_test_and_a_conditional_step() {
    let ir = "define i32 @inc(i32 %x) {\n  %r = add i32 %x, 1\n  ret i32 %r\n}\n\
              define i32 @dec(i32 %x) {\n  %r = add i32 %x, -1\n  ret i32 %r\n}";
    let ir = format!("target datalayout = \"{DATALAYOUT}\"\n{ir}");
    for (name, step) in [("inc", "inc"), ("dec", "dec")] {
        let out = text(&ir, name, 0, &Request::new(Level::Os)).unwrap_or_else(|why| panic!("{why}"));
        let instructions = out.lines().filter(|l| l.starts_with('\t') && !l.trim_start().starts_with('.')).count();
        assert!(out.contains("jr nz") && !out.contains("sbc") && !out.contains("sub a"), "{name}\n{out}");
        assert!(out.contains(&format!("\t{step} ")) && instructions <= 12, "{name}: {instructions}\n{out}");
    }
}

/// (-Os calls the size routine `__s_divsi3`, #7527.)
/// The divisor's high word of a long divide went on the stack as `push bc`
/// (a reserved slot) and two stores into it from `ix`: 10 B for the word, and
/// 60 B in each `div_constants_long` function. It is `ld rr, #0; push rr`.
#[test]
fn the_stack_word_of_a_long_divide_is_pushed_not_stored() {
    let ir = "define i32 @q(i32 %x) {\n  %r = sdiv i32 %x, 3\n  ret i32 %r\n}";
    let ir = format!("target datalayout = \"{DATALAYOUT}\"\n{ir}");
    let out = text(&ir, "q", 0, &Request::new(Level::Os)).unwrap_or_else(|why| panic!("{why}"));
    let lines: Vec<&str> = out.lines().map(str::trim).collect();
    let call =
        lines.iter().position(|l| l.contains("call __s_divsi3")).unwrap_or_else(|| panic!("no divide call\n{out}"));
    let push = lines[..call].iter().rposition(|l| l.starts_with("push")).unwrap_or_else(|| panic!("no push\n{out}"));
    let pair = lines[push].trim_start_matches("push ");
    assert_eq!(lines[push - 1], format!("ld {pair}, #0"), "{out}");
    assert!(
        !lines[push..call].iter().any(|l| l.starts_with("ld -") && l.contains("(ix)")),
        "stored into the slot\n{out}"
    );
}

/// The product of two zero-extended words was a full `__mulsi3` at -Os (15 B,
/// 32 steps). In a function tuned for size it is one call of `__umulhisi3`,
/// the 16 x 16 -> 32 routine; at -O2 the partial products stay.
#[test]
fn the_product_of_two_extended_words_is_one_widening_multiply() {
    let ir = "define i32 @product(i16 %a, i16 %b) {\n  %x = zext i16 %a to i32\n  %y = zext i16 %b to i32\n  %r = mul i32 %x, %y\n  ret i32 %r\n}";
    let ir = format!("target datalayout = \"{DATALAYOUT}\"\n{ir}");
    for level in [Level::Os, Level::Oz] {
        let out = text(&ir, "product", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{why}"));
        let instructions = out.lines().filter(|l| l.starts_with('\t') && !l.trim_start().starts_with('.')).count();
        assert!(out.contains("__umulhisi3") && !out.contains("__mulsi3") && !out.contains("__mulhi3"), "{out}");
        assert!(instructions <= 8, "{instructions}\n{out}");
    }
}

/// The shift routines of the z80 (`__ashlsi3` and the others) read their count
/// from `a`, one byte; the pin makes a library shift's amount the C `int`, so
/// the shared legalizer's default would hand them a word in `bc` and every
/// shift of a long by a constant would be wrong. z80 keeps the byte until its
/// helpers take a word (`with_narrow_library_shift`).
#[test]
fn a_long_shift_routine_takes_its_count_in_a_as_a_byte() {
    let shifted = compiled("define i32 @f(i32 %a) optsize {\n  %r = shl i32 %a, 5\n  ret i32 %r\n}", "f");
    assert!(shifted.contains("ld a, #5"), "{shifted}");
    assert!(!shifted.contains("ld bc, #5") && !shifted.contains("ld hl, #5"), "{shifted}");
}

/// Positive control for the stack-slot refusal counter: `x` is spilled before
/// `y` and reloaded first, so its slot is not on top. The counter reading
/// "nothing refused" here would be the instrument being wrong, not the
/// allocator (the reasons are measured on div_constants_short).
#[test]
fn a_slot_reloaded_under_another_is_refused_and_named() {
    let ir = include_str!("kernels/ir/stack_slots_crossed.ll");
    llrm_z80::compile::take_stack_refusals();
    let out = text(ir, "f", 0, &Request::new(Level::Os)).unwrap_or_else(|why| panic!("{why}"));
    let refused = llrm_z80::compile::take_stack_refusals();
    assert!(refused.iter().any(|(_, why)| *why == llrm_z80::compile::StackRefusal::LoadNotOnTop), "{refused:?}\n{out}");
}

/// The other half of the control: one value kept across one call is a plain
/// `push` and `pop`, and the counter names nothing. A counter that refused
/// every slot would pass the crossed-order test alone. The word is spilled
/// from `de` and reloaded into `bc`: a word slot may come back in any pair (a
/// rule of "the same register" refused it and lost the whole saving).
#[test]
fn a_slot_that_is_a_stack_is_not_refused() {
    let ir = include_str!("kernels/ir/stack_slots_single.ll");
    llrm_z80::compile::take_stack_refusals();
    let out = text(ir, "f", 0, &Request::new(Level::Os)).unwrap_or_else(|why| panic!("{why}"));
    let refused = llrm_z80::compile::take_stack_refusals();
    assert!(refused.is_empty(), "{refused:?}\n{out}");
    assert!(out.contains("push") && !out.contains("(ix)"), "{out}");
}

/// copy_runs and loop_versioning at -Os gave wrong sums (164226 for 929463):
/// `sum` kept its loop count in a byte slot stored from `e` and reloaded into
/// `d`, and `push de` / `pop de` restores `e` into `e`. `sum` has stores from
/// both halves of a pair: such a byte slot stays in the frame (a load into the
/// other half than the one stored from is a pop and a copy,
/// `tests/stack_slots.rs`); a word may come back in another pair.
#[test]
fn a_byte_stored_from_one_half_of_a_pair_and_loaded_into_the_other_stays_in_the_frame() {
    let ir = include_str!("kernels/ir/stack_slot_other_register.ll");
    llrm_z80::compile::take_stack_refusals();
    let out = text(ir, "sum", 0, &Request::new(Level::Os)).unwrap_or_else(|why| panic!("{why}"));
    let refused = llrm_z80::compile::take_stack_refusals();
    assert!(
        refused.iter().any(|(_, why)| *why == llrm_z80::compile::StackRefusal::DifferentLane),
        "{refused:?}\n{out}"
    );
    assert!(!out.contains("pop de\n\tdec d"), "{out}");
}

/// Spill slots were push and pop only at -Os and -Oz: at -O2 and -O3 the
/// slot read again lost `pop bc; push bc` to two IX loads, 4,000 B and 12.8M T
/// over the corpus (div_constants_short -O2 1.36M T). A slot read again is now
/// peeked at every level.
#[test]
fn spill_slots_are_push_and_pop_at_every_level() {
    let ir = include_str!("kernels/ir/stack_slots_framed.ll");
    for level in [Level::O2, Level::O3, Level::Os] {
        let out = text(ir, "f", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{why}"));
        assert!(out.contains("call _g\n\tpush de") && !out.contains("ld -4(ix)"), "{level:?}\n{out}");
    }
}

/// The base pass at -O2: a function whose frame holds only spills loses the
/// frame to `push` and `pop`, at every level.
#[test]
fn a_function_with_only_spills_loses_its_frame_at_o2() {
    let ir = include_str!("kernels/ir/stack_slots_single.ll");
    let out = text(ir, "f", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("push de") && !out.contains("(ix)"), "{out}");
}

/// Peeking every slot that is read again made logical_value -Os 152 lines
/// instead of 148 (+12 B): the frame stayed for the other slots and each moved
/// slot added its own `ld`. The function is priced with and without the peeks,
/// and the cheaper stays.
#[test]
fn peeking_slots_is_kept_only_where_it_is_smaller() {
    let out = text(include_str!("kernels/ir/stack_peek_not_always_cheaper.ll"), "main", 0, &Request::new(Level::Os))
        .expect("compiles");
    let lines = out.lines().count();
    assert!(lines <= 148, "{lines} lines\n{out}");
}

/// An `internal` function was labelled `name::`, a global: two modules that
/// each define the same `static inline` helper failed to link (`_sf_clz64` in
/// the soft-float f64 mul and div: float_bits, float_in_place_update).
#[test]
fn an_internal_function_is_a_local_label_and_an_external_one_is_global() {
    let ir = include_str!("kernels/ir/stack_slot_other_register.ll");
    let internal = text(ir, "sum", 0, &Request::new(Level::Os)).unwrap_or_else(|why| panic!("{why}"));
    assert!(internal.starts_with("_sum:\n"), "{internal}");
    let external = text(include_str!("kernels/ir/digits.ll"), "digits", 0, &Request::new(Level::Os)).expect("compiles");
    assert!(external.starts_with("_digits::\n"), "{external}");
}

/// A byte of growth is worth 3 T from -O2 (z80
/// `speed_inline_milliclocks_per_byte`): `scale`, a 100-trip loop that
/// stays for other callers, is not copied into `caller` for the one jump the
/// copy saves. (-O1 prices no byte in
/// clocks: `a_rate_that_binds_from_o2_leaves_o1_to_the_pin`; since the O1
/// trials, `from` is copied at -O1 because the caller shrinks,
/// `a_refused_inline_that_shrinks_the_caller_is_tried_at_o1`.)
#[test]
fn the_speed_rate_refuses_a_big_copy_at_o2() {
    let text = text(include_str!("kernels/ir/scale_call.ll"), "caller", 0, &Request::new(Level::O2))
        .unwrap_or_else(|why| panic!("{why}"));
    assert!(text.contains("jp _scale"), "{text}");
}

/// -O1 kept the size bound's refusals: `fives` (cost -40, folds into `main`)
/// stayed a call, 498 B and 3,534 T against SDCC's 367 B and 2,548 T. Refused
/// sites are tried inline as at -Os: the copy folds, 259 B and 355 T.
#[test]
fn a_refused_inline_that_shrinks_the_caller_is_tried_at_o1() {
    let ir = include_str!("kernels/ir/struct_odd_sizes.ll");
    let out = text(ir, "main", 0, &Request::new(Level::O1)).unwrap_or_else(|why| panic!("{why}"));
    assert!(!out.contains("call _fives") && !out.contains("call _three"), "{out}");
}

/// A byte shifted by five or more took `sla`/`srl` a step each (`word << 13` of
/// a volatile bit field: `ld b, c; ld c, #0; sla b` x5, 12 B and 48 T); `a`
/// rotated round the shorter way and masked is 8 B and 27 T (volatile_bitfield,
/// 6 sites).
#[test]
fn a_byte_shifted_far_rotates_through_a_and_masks() {
    let ir = |op: &str, ty: &str, n: u32| {
        format!(
            "target datalayout = \"e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8\"\n\
             define {ty} @f({ty} %x) {{\n  %y = {op} {ty} %x, {n}\n  ret {ty} %y\n}}\n"
        )
    };
    for (op, ty, n, rotates) in
        [("shl", "i16", 13, "rrca\n\trrca\n\trrca\n\tand a, #224"), ("shl", "i8", 6, "rrca\n\trrca\n\tand a, #192")]
    {
        let out = text(&ir(op, ty, n), "f", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
        assert!(out.contains(rotates) && !out.contains("sla") && !out.contains("add a, a"), "{op} {ty} {n}\n{out}");
    }
}

/// A test that tail-calls one function or falls on to a second test was `jr nz,
/// L; L1: jp _h; L:` (sibling_call_callees: 5 B where `jp z, _h` is 3).
#[test]
fn a_branch_over_a_tail_call_is_the_tail_call_on_the_opposite_condition() {
    let ir = include_str!("kernels/ir/sibling_call_callees.ll");
    let out = text(ir, "g", 0, &Request::new(Level::O1)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("jp z, _h") && !out.contains("jr nz") && !out.contains("jp nz"), "{out}");
}

/// A byte widened and combined with a word (`or`, `and`, `xor`, with a register
/// or a constant) ran the zero high lane through `a` (`ld b, #0; ld a, b; or a,
/// #129; ld b, a`): volatile_bitfield's bit-field inserts, 4 instructions where
/// `ld b, #129` does.
#[test]
fn a_widened_byte_combined_with_a_word_skips_its_zero_lane() {
    let ir = "target datalayout = \"e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8\"\n\
              define i16 @or_const(i8 %a) {\n  %z = zext i8 %a to i16\n  %r = or i16 %z, 33280\n  ret i16 %r\n}\n\
              define i16 @or_word(i16 %x, i8 %a) {\n  %z = zext i8 %a to i16\n  %r = or i16 %x, %z\n  ret i16 %r\n}\n\
              define i16 @and_word(i16 %x, i8 %a) {\n  %z = zext i8 %a to i16\n  %r = and i16 %x, %z\n  ret i16 %r\n}\n";
    let ors = |name| text(ir, name, 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    let constant = ors("or_const");
    assert!(constant.contains("#130") && !constant.contains("or a,"), "{constant}");
    let word = ors("or_word");
    assert_eq!(word.matches("or a,").count(), 1, "only the low lane: {word}");
    let both = ors("and_word");
    assert_eq!(both.matches("and a,").count(), 1, "only the low lane: {both}");
}

/// The sign of a sign mask is the mask: widening `a` right after `sbc a, a` (0
/// or 255) ran `rla; sbc a, a` again (high_byte's signed_high, 2 B and 8 T).
#[test]
fn a_sign_mask_widens_without_taking_its_sign_again() {
    let ir = include_str!("kernels/ir/high_byte.ll");
    let out = text(ir, "signed_high", 0, &Request::new(Level::O1)).unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(out.matches("rla").count(), 1, "{out}");
}

/// A dense switch of three targets became bit tests, `1 << x` and a mask per
/// target, and the Z80's shift by a variable count is a call: two `__ashlhi3`
/// calls (each tens of clocks) to pick among eight cases.
/// `isOperationLegal(SHL)` is false here, so the pin builds no bit tests.
#[test]
fn a_dense_switch_builds_no_bit_tests_where_a_variable_shift_is_a_call() {
    let ir = include_str!("kernels/ir/switch_dense_bit_tests.ll");
    for level in [Level::O2, Level::Os] {
        let out = text(ir, "f", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{why}"));
        assert!(!out.contains("__ashlhi3"), "{out}");
    }
}

/// Eight dense cases to three targets were a compare tree. The DAG builder
/// now plans a jump table: one range check, `jp (hl)`, and the `.dw` table
/// (kept by the branch folder, which took `jp (hl)` for a jump to its first
/// block and dropped the table's label).
#[test]
fn a_dense_switch_jumps_through_a_table() {
    let ir = include_str!("kernels/ir/switch_jump_table_dispatch.ll");
    let out = text(ir, "f", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(out.matches("jp (hl)").count(), 1, "{out}");
    assert_eq!(out.matches(".dw ").count(), 8, "{out}");
    assert!(out.contains("_JT0:"), "{out}");
    assert_eq!(out.matches("sbc a, #0").count(), 1, "one range check: {out}");
}

/// The block that follows a switch gets its case tested last, so it falls
/// through. The block made for a phi edge sat between them, so no case was
/// moved and div_constants_{long,short,ulong} reloaded a value per site
/// (+24..+98 B): case 1 (the next block) is tested last, not first.
#[test]
fn a_switch_looks_past_phi_edge_blocks_for_the_next_block() {
    let ir = include_str!("kernels/ir/switch_next_past_phi_edge.ll");
    let out = text(ir, "h", 0, &Request::new(Level::Os)).unwrap_or_else(|why| panic!("{why}"));
    let tests: Vec<&str> = out.lines().map(str::trim).filter(|line| line.starts_with("cp a, #")).collect();
    assert_eq!(tests, ["cp a, #3", "cp a, #2", "cp a, #1"], "{out}");
}

/// A long multiply in a function not tuned for size was four word multiplies
/// and their sums inline, bigger and slower than the routine:
/// phi_slot_unknown_arm -O1 980 B and 3.95M T, 664 B and 3.04M T called; idioms
/// -O2 7763 B. A module with two or more of them calls `__mulsi3` at every
/// level.
#[test]
fn a_long_multiply_calls_the_routine_at_every_level() {
    let ir = include_str!("kernels/ir/long_multiply_call.ll");
    for level in [Level::O1, Level::O2, Level::O3, Level::Os] {
        let out = text(ir, "g", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{level:?}: {why}"));
        assert_eq!(out.matches("call __mulsi3").count(), 2, "{level:?}: {out}");
        assert!(!out.contains("__mulhi3"), "{level:?}: {out}");
    }
}

/// Bytes come first on the z80 (ruling 11-14, #9872): the `x * 3` of an `i64`
/// beside the calls is built as calls per half where that module is smaller (it
/// was shifts and an add inline, +8k T of 37k on compare_to_int64). The
/// variable multiplies of the module stay one call each.
#[test]
fn a_long_multiply_beside_the_calls_is_a_call_each_where_bytes_come_first() {
    let ir = "target datalayout = \"e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8\"\n\
              define i64 @f(i64 %a) {\n  %m = mul i64 %a, 3\n  ret i64 %m\n}\n\
              define i32 @g(i32 %a, i32 %b, i32 %c) {\n  %m = mul i32 %a, %b\n  %n = mul i32 %m, %c\n  ret i32 %n\n}";
    text(ir, "f", 0, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    let out = text(ir, "g", 1, &Request::new(Level::O2)).unwrap_or_else(|why| panic!("{why}"));
    assert_eq!(out.matches("call __mulsi3").count(), 2, "{out}");
}

/// A signed order of two words that are not constants biased both (`ld a, h` /
/// `xor a, #128` / `ld b, a`, twice) to compare them unsigned: 9 B and 34 T
/// before the subtract. The sign of the difference, corrected where it
/// overflowed (`jp po` / `xor a, #128` / `rlca`), needs one bias:
/// huffman_decode's `code > maxcode[..]`.
#[test]
fn a_signed_word_order_is_the_difference_corrected_for_overflow() {
    let ir = include_str!("kernels/ir/signed_word_compare.ll");
    for level in [Level::O1, Level::O2, Level::Os] {
        let out = text(ir, "f", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{why}"));
        assert!(out.contains("jp po") && out.contains("rlca"), "{level:?}: {out}");
        assert_eq!(out.matches("xor a, #128").count(), 1, "{level:?}: {out}");
    }
}

/// `x * 36` shifted a copy of `x` in bc (`sla c`/`rl b`, 4 B a bit): 17 B.
/// The shifts belong in hl: 8 B.
#[test]
fn a_word_times_a_shifted_factor_shifts_in_hl() {
    let ir = include_str!("kernels/ir/mul_word_by_shifted_factor.ll");
    for level in [Level::O1, Level::O2, Level::Os] {
        let out = text(ir, "f", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{why}"));
        assert!(!out.contains("sla c") && !out.contains("rl b"), "{level:?}: {out}");
        assert_eq!(out.matches("add hl, hl").count(), 5, "{level:?}: {out}");
    }
}

/// `ld c, l; ld b, h` then `sla c; rl b` twice (4 B a bit) with `hl` dead:
/// 8 B of doublings, and a table index of `x * 36` 16 B. The doublings belong
/// in `hl` before the copy: 2 B.
#[test]
fn a_copy_of_hl_shifted_with_hl_dead_shifts_in_hl_first() {
    let ir = include_str!("kernels/ir/shift_copy_of_hl_when_dead.ll");
    for level in [Level::O1, Level::O2, Level::Os] {
        let out = text(ir, "f", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{why}"));
        assert!(!out.contains("sla c") && !out.contains("rl b"), "{level:?}: {out}");
        assert_eq!(out.matches("add hl, hl").count(), 5, "{level:?}: {out}");
    }
}

/// `llvm.is.constant` reached the backend at -O0 and the compile was refused
/// (`intrinsic call llvm.is.constant.i16`; builtins_table -O0 failed).
#[test]
fn is_constant_is_lowered_at_o0() {
    let ir = include_str!("kernels/ir/is_constant_o0.ll");
    let out = text(ir, "f", 0, &Request::new(Level::O0)).unwrap_or_else(|why| panic!("{why}"));
    assert!(out.contains("ret"), "{out}");
}

/// The `i32` scale of `llvm.smul.fix.sat.i16` is illegal on a 16-bit target
/// and had no expand case: refused with `Unsupported { op: SMulFixSat, ty: I32,
/// what: "expand operand" }` (fixed_point, every level).
#[test]
fn a_fixed_point_multiply_with_an_i32_scale_compiles() {
    let ir = include_str!("kernels/ir/mul_fix_sat_i16.ll");
    for level in [Level::O0, Level::O2, Level::Os] {
        text(ir, "f", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{level:?}: {why}"));
    }
}

/// `llvm.frameaddress` has no lowering; it was tail called as a symbol named
/// `llvm$2eframeaddress$2ep0` (silent wrong code). Now a refusal naming it.
#[test]
fn an_intrinsic_nobody_lowered_is_refused_by_name() {
    let ir = include_str!("kernels/ir/frameaddress_refused.ll");
    for level in [Level::O0, Level::O2] {
        let why = text(ir, "f", 0, &Request::new(level)).expect_err("a refusal");
        assert!(why.contains("llvm.frameaddress"), "{level:?}: {why}");
    }
}

/// A call with 18 B of stack arguments was refused ("18 bytes of stack
/// arguments"; five programs). It compiles, and each of the nine words is
/// pushed: no reserve, no store through `ix` or `iy`, whose sum came first.
#[test]
fn a_large_stack_argument_area_is_pushed_not_a_refusal() {
    let ir = include_str!("kernels/ir/stack_args_nine_words.ll");
    for level in [Level::O0, Level::O2, Level::Os] {
        let out = text(ir, "f", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{level:?}: {why}"));
        assert_eq!(out.matches("push bc").count(), 9, "{level:?}: {out}");
        assert!(!out.contains("(ix)") && !out.contains("(iy)") && !out.contains("ld iy, #-18"), "{level:?}: {out}");
    }
}

/// A function with `...` was refused ("CannotSelect VAStart", then "VAEnd";
/// `variadic.c`, `long_double_variadic.c`), and `va_start` is the address of
/// the first unnamed argument: above the return address and the saved ix.
#[test]
fn va_start_names_the_first_unnamed_argument_on_the_stack() {
    let ir = include_str!("kernels/ir/variadic_unnamed_on_stack.ll");
    for level in [Level::O0, Level::O2, Level::Os] {
        let callee = text(ir, "first", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{level:?}: {why}"));
        // the word is read from 4(ix), 5(ix), into whichever pair the
        // allocation gives it (the list pointer is a register since the
        // va_list promotion, no longer a frame slot read through de)
        // (an SP-addressed frame reaches the word through a base it sets:
        // `0(iy)`, `1(iy)` from `ld iy, #2; add iy, sp`)
        let from_ix = callee.contains(", 4(ix)") && callee.contains(", 5(ix)");
        let from_sp = callee.contains("add iy, sp") && callee.contains("(iy)");
        assert!(from_ix || from_sp, "{level:?}: {callee}");
    }
}

/// The unnamed words of a call passed in the registers the named ones left
/// free, where the callee reads them from the stack. Both go on the stack,
/// pushed in reverse, though the second would fit in de.
#[test]
fn the_unnamed_arguments_of_a_variadic_call_go_on_the_stack() {
    let ir = include_str!("kernels/ir/variadic_unnamed_on_stack.ll");
    for level in [Level::O0, Level::O2, Level::Os] {
        let caller = text(ir, "caller", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{level:?}: {why}"));
        assert_eq!(caller.matches("push").count(), 2, "{level:?}: both unnamed words are pushed\n{caller}");
    }
}

/// A long shifted by a variable on each arm of a diamond, a library call per
/// arm, panicked in `tail_calls` ("attempt to subtract with overflow", a block
/// of only the bare stack release); the soft-float member `fix_usi` could not
/// be built.
#[test]
fn a_library_call_on_each_arm_of_a_diamond_compiles() {
    let ir = "target datalayout = \"e-p:16:8-i16:8-i32:8-i64:8-f32:8-f64:8-a:8-n8:16-S8\"\n\
              define i32 @f(i1 %c, i32 %x, i16 %n) {\n  %k = zext i16 %n to i32\n  br i1 %c, label %a, label %b\n\
              a:\n  %s = shl i32 %x, %k\n  br label %j\nb:\n  %t = lshr i32 %x, %k\n  br label %j\n\
              j:\n  %p = phi i32 [ %s, %a ], [ %t, %b ]\n  ret i32 %p\n}\n";
    for level in [Level::O0, Level::O1, Level::Os, Level::O2] {
        let out = text(ir, "f", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{level:?}: {why}"));
        // a library call at the end of an arm is a tail call (`jp __ashlsi3`,
        // #9853): the test is that it compiles
        assert!(out.contains("ret") || out.contains("jp __"), "{level:?}: {out}");
    }
}

/// `(float)1L` was 0xCF800000 and `(long)(float)100000L` INT_MIN: in
/// `__floatsisf` the sign mask of the argument, `x >> 31` of a spilled long,
/// shared register `a` with its high byte; `use_lanes_in_place` removed the
/// load of that byte (`ld a, d`) because only a physical use of `a` stopped it,
/// so `add a, a; sbc a, a` shifted a stale `a`.
#[test]
fn the_high_byte_is_loaded_into_a_before_its_sign_is_taken() {
    let ir = include_str!("kernels/ir/long_sign_byte_shared_register.ll");
    for level in [Level::Os, Level::O2] {
        let out = text(ir, "__floatsisf", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{level:?}: {why}"));
        let lines: Vec<&str> = out.lines().map(str::trim).collect();
        let sign = lines
            .iter()
            .position(|line| *line == "add a, a")
            .unwrap_or_else(|| panic!("{level:?}: no sign step\n{out}"));
        // the byte comes from the register that holds it (`ld a, d`, or `ld a,
        // b` where the zero test kept a copy)
        assert!(
            lines[..sign].contains(&"ld a, d") || lines[..sign].contains(&"ld a, b"),
            "{level:?}: `add a, a` reads a stale a\n{out}"
        );
    }
}

/// `(a & 0x80000000) != 0` as a branch condition with a phi after it (the
/// soft-float library's `x < 0 ? -m : m`) was refused in the legalizer:
/// `SetCCCarry` with the low words' borrow folded to a constant (`x - 0` never
/// borrows), which the Custom lowering did not take ("Unsupported SetCCCarry I1
/// convert node to libcall"; 19 of 24 soft-float members, every level above
/// -O0). The sign is one `bit 7, d`.
#[test]
fn a_long_sign_test_whose_low_borrow_folded_compiles_as_a_bit_test() {
    let ir = include_str!("kernels/ir/long_compare_folded_borrow.ll");
    for level in [Level::O1, Level::O2, Level::Os] {
        let out = text(ir, "sign_branch", 0, &Request::new(level)).unwrap_or_else(|why| panic!("{level:?}: {why}"));
        // the register is the convention's business (the high word of `a` is on
        // the stack, loaded into bc)
        assert!(out.contains("bit 7, ") && !out.contains("sbc"), "{level:?}: {out}");
    }
}

/// A long step (`inc bc; ld a, b; or c; jr nz; inc de`) sat between a loop's
/// exit test and its branch, so the test's byte in `a` was stored and reloaded
/// around it (`ld -1(ix), a` ... `ld a, -1(ix)`, 38 T a trip,
/// shift_until_idioms offset_count +10% T over SDCC). The step is on the
/// continuing edge now: the test branches first.
#[test]
fn a_long_step_after_the_exit_test_does_not_spill_the_test() {
    let out = text(include_str!("kernels/ir/step_after_test.ll"), "offset_count", 0, &Request::new(Level::O2))
        .unwrap_or_else(|why| panic!("{why}"));
    let spilled = |line: &&str| {
        let line = line.trim();
        (line.starts_with("ld -") && line.ends_with("(ix), a"))
            || (line.starts_with("ld a, -") && line.ends_with("(ix)"))
    };
    assert!(!out.lines().any(|line| spilled(&line)), "the exit test is spilled around the step:\n{out}");
}

/// switch_peeled_table -O1: `main` kept the table index and the sum across
/// `report` in two spill slots stored in one order and reloaded in the same
/// order, so the first stayed in the IX frame: `ld -2(ix), c` ... `ld c,
/// -2(ix)` and 13 B of frame, 230 B against SDCC's 225. Reloaded in reverse
/// both are `push`/`pop`, no frame, 207 B.
#[test]
fn two_words_kept_across_a_call_are_pushes_not_frame_slots() {
    let ir = include_str!("kernels/ir/switch_peeled_main.ll");
    let out = text(ir, "main", 0, &Request::new(Level::O1)).unwrap_or_else(|why| panic!("{why}"));
    assert!(!out.contains("(ix)"), "{out}");
    // which pair is kept is the allocator's choice (it kept `de` once #9963
    // scaled the second induction variable)
    let has = |op: &str| out.lines().any(|line| line.trim_start().starts_with(op));
    assert!(has("push ") && has("pop "), "{out}");
}

/// `stack_slot_report_by` ran its whole-function read-again fixpoint and its
/// byte-mate sweep once for each slot it refused: lz4 -Oz refuses 420 slots in
/// 236 reports, overflow_builtins -O2 spent a fifth of its compile there
/// (52.7 G instructions, 35.4 G once they are computed once). They do not
/// depend on which slots are chosen: one analysis a report.
#[test]
fn a_stack_slot_report_runs_its_whole_function_analysis_once_however_many_slots_it_refuses() {
    llrm_z80::compile::take_slot_analyses();
    llrm_z80::compile::take_stack_refusals();
    text(include_str!("kernels/ir/lz4.ll"), "lz4", 0, &Request::new(Level::Oz)).expect("compiles");
    let refusals = llrm_z80::compile::take_stack_refusals().len();
    let (reports, analyses) = llrm_z80::compile::take_slot_analyses();
    assert!(refusals > reports, "the fixture refuses {refusals} slots in {reports} reports");
    assert!(analyses <= reports, "{analyses} analyses for {reports} reports");
}
