//! A runtime routine called once in a module is expanded at its call site. Left
//! as `jp __mulqi3` it cost the `mul8` row 17 B against SDCC's 15; expanded it
//! is 14.

use llrm_z80::RUNTIME;
use llrm_z80::inline_rt::inline_sole_uses;

#[test]
fn a_sole_tail_jump_to_a_leaf_routine_becomes_its_body() {
    let out = inline_sole_uses("_f::\n\tjp __mulqi3\n", RUNTIME);
    assert!(!out.contains("__mulqi3\n") && !out.contains("jp\t__mulqi3"), "{out}");
    assert!(out.contains("\tsrl\tl\n") && out.trim_end().ends_with("ret"), "{out}");
}

#[test]
fn a_sole_call_loses_the_routines_return() {
    let out = inline_sole_uses("_f::\n\tcall __mulqi3\n\tinc a\n\tret\n", RUNTIME);
    assert!(!out.contains("call"), "{out}");
    assert!(out.contains("\tjr\tnc") || out.contains("\tjr\tnz"), "{out}");
    assert_eq!(out.matches("\tret\n").count(), 1, "only the caller's ret is left:\n{out}");
    assert!(out.contains("\tinc a\n"), "{out}");
}

#[test]
fn a_routine_used_twice_stays_a_call() {
    let module = "_f::\n\tcall __mulqi3\n\tcall __mulqi3\n\tret\n";
    assert_eq!(inline_sole_uses(module, RUNTIME), module);
}

#[test]
fn a_routine_that_calls_another_stays_a_call() {
    let module = "_f::\n\tjp __udivqi3\n";
    assert_eq!(inline_sole_uses(module, RUNTIME), module);
}

/// The routine is placed after the jumps were relaxed: loop_interchange's `jr
/// nz` back over the multiply was 140 bytes from its target and did not
/// assemble.
#[test]
fn a_jump_the_routine_pushed_out_of_reach_is_made_long() {
    let module = |nops: usize| {
        let nops = "\tnop\n".repeat(nops);
        format!("_f::\nL0_1:\n{nops}\tcall __mulhi3\n\tjr nz, L0_1\n\tdjnz L0_1\n\tjr L0_2\nL0_2:\n\tret\n")
    };
    let near = inline_sole_uses(&module(20), RUNTIME);
    assert!(near.contains("\tjr nz, L0_1\n\tdjnz L0_1\n\tjr L0_2\n"), "{near}");
    let far = inline_sole_uses(&module(120), RUNTIME);
    assert!(far.contains("\tjp nz, L0_1\n\tdec b\n\tjp nz, L0_1\n\tjr L0_2\n"), "{far}");
}
