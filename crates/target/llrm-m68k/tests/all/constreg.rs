//! `x & 1` of a copy (bench/kernels/popcount) was `move.l %d1, %d2; and.l #1,
//! %d2`, 8 B and 20 clocks at the 68000, against gcc's `moveq #1, %d2; and.l
//! %d1, %d2`, 4 B and 12.

use llrm_m68k::compile::{Options, text_with};
use llrm_m68k::dagisel::hooks::Cpu;

const POPCOUNT: &str = include_str!("../../bench/kernels/popcount.ll");

fn text(options: Options) -> String {
    let module = llrm_mir::parse::module(POPCOUNT).expect("parses");
    text_with(&module, "k", Cpu::M68000, options).expect("compiles")
}

#[test]
fn a_small_mask_of_a_copy_is_built_in_the_destination() {
    let out = text(Options { size: true, ..Options::default() });
    assert!(!out.contains("and.l\t#1,"), "the immediate form:\n{out}");
    assert!(out.contains("moveq\t#1,") && out.contains("and.l\t%d"), "no moveq and register and:\n{out}");
}

#[test]
fn the_pinned_build_keeps_the_immediate_form() {
    assert!(text(Options::PINNED).contains("and.l\t#1,"));
}

/// `x | 1` with `x` live after was narrowed to `move.l %d6,%d0; or.w #1,%d0`
/// before `constant_into_destination` ran, so the `moveq #1,%d0; or.l %d6,%d0`
/// form was lost: 6 B and 2 clocks more per use on the 68020.
const OR_OF_LIVE: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"\ndefine i32 @k(i32 %x, ptr %p) {\n  %y = or i32 %x, 1\n  store i32 %y, ptr %p\n  ret i32 %x\n}\n";

#[test]
fn an_or_of_a_live_copy_is_built_in_the_destination_not_narrowed() {
    for cpu in [Cpu::M68000, Cpu::M68020] {
        let module = llrm_mir::parse::module(OR_OF_LIVE).expect("parses");
        let out = text_with(&module, "k", cpu, Options { size: true, ..Options::default() }).expect("compiles");
        assert!(!out.contains("or.w\t#1,"), "narrowed:\n{out}");
        assert!(out.contains("moveq\t#1,") && out.contains("or.l\t%d"), "no moveq and register or:\n{out}");
    }
}

/// Both arms of a branch start with `move.l %d0,%d1`, the then-arm then or-ing
/// 64 into it. The hoist leaves `or.w #64` (12 clk with the copy on the 68000);
/// the then-arm became `moveq #64,%d1; or.l %d0,%d1`, the arms no longer shared
/// the copy for the branch folder to hoist, and a loop in
/// `word_compare_branches` ran 910 clocks longer on the 68000 (an extra `bra`
/// per trip, bytes 282 against 276).
const OR_IN_ONE_ARM: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"\ndefine i32 @k(i32 %x, i32 %c, ptr %p) {\nentry:\n  %t = icmp sgt i32 %c, 0\n  br i1 %t, label %a, label %j\na:\n  %o = or i32 %x, 64\n  br label %j\nj:\n  %y = phi i32 [ %o, %a ], [ %x, %entry ]\n  store i32 %y, ptr %p\n  ret i32 %x\n}\n";

#[test]
fn a_copy_both_arms_share_stays_hoistable_where_the_hoist_is_cheaper() {
    for cpu in [Cpu::M68000, Cpu::M68020] {
        let module = llrm_mir::parse::module(OR_IN_ONE_ARM).expect("parses");
        let out = text_with(&module, "k", cpu, Options::default()).expect("compiles");
        assert!(!out.contains("moveq\t#64,"), "the shared copy was split:\n{out}");
        assert!(!out.contains("\tbra\t"), "a diamond with a jump:\n{out}");
    }
}

/// A flag-reading `seq` sits between the `cmp` and the branch, so the folder
/// cannot hoist the shared copy (it would become a flag-setting `move`). The
/// rule skipped the `moveq` rewrite anyway and `long_equality` grew 2 bytes and
/// 8 clocks on the 68020.
const SHARED_COPY_AFTER_FLAG_USE: &str = "target datalayout = \"E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-n8:16:32-a:0:16-S16\"\ndefine i32 @k(i32 %x, i32 %y, i32 %n, ptr %p) {\nentry:\n  %e = icmp eq i32 %x, %y\n  %z = zext i1 %e to i32\n  store i32 %z, ptr %p\n  br i1 %e, label %a, label %b\na:\n  %u = add i32 %n, 100\n  br label %j\nb:\n  br label %j\nj:\n  %r = phi i32 [ %u, %a ], [ %n, %b ]\n  %s = mul i32 %r, %n\n  ret i32 %s\n}\n";

#[test]
fn a_shared_copy_the_folder_cannot_hoist_is_still_rewritten() {
    for cpu in [Cpu::M68000, Cpu::M68020] {
        let module = llrm_mir::parse::module(SHARED_COPY_AFTER_FLAG_USE).expect("parses");
        let out = text_with(&module, "k", cpu, Options::default()).expect("compiles");
        let lines: Vec<&str> = out.lines().collect();
        let copy_then_moveq = lines
            .windows(2)
            .any(|w| w[0].starts_with("\tmove.l\t%d") && w[0].contains(", %d") && w[1].starts_with("\tmoveq\t#100,"));
        assert!(!copy_then_moveq, "the then-arm kept the copy ahead of the add:\n{out}");
    }
}
