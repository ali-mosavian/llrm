//! A runtime routine called once in a module is expanded at its call site. Left
//! as `jp __mulqi3` it cost the `mul8` row 17 B against SDCC's 15; expanded it
//! is 14.

use llrm_z80::RUNTIME;
use llrm_z80::compile::{module_text, prepare};
use llrm_z80::driver::{Level, Request};
use llrm_z80::expand::{Line, price, relax};
use llrm_z80::inline_rt::place_sole_uses;

fn parsed(function: &[&str]) -> Vec<Line> {
    function
        .iter()
        .map(|text| match text.strip_suffix(':') {
            Some(label) => Line::Label(label.to_owned()),
            None => Line::Inst((*text).to_owned()),
        })
        .collect()
}

/// The instructions of one function after placement; labels end in `:`.
fn placed(function: &[&str]) -> Vec<String> {
    let mut lines = parsed(function);
    place_sole_uses(&mut [&mut lines], &[], RUNTIME);
    printed(lines)
}

fn printed(lines: Vec<Line>) -> Vec<String> {
    lines
        .into_iter()
        .map(|line| match line {
            Line::Label(label) => format!("{label}:"),
            Line::Inst(text) => text,
            Line::Loc(line) => panic!("a row {line}"),
        })
        .collect()
}

#[test]
fn a_sole_tail_jump_to_a_leaf_routine_becomes_its_body() {
    let out = placed(&["jp __mulqi3"]);
    assert!(!out.contains(&"jp __mulqi3".to_owned()), "{out:?}");
    assert!(out.contains(&"srl l".to_owned()) && out.last().is_some_and(|last| last == "ret"), "{out:?}");
}

#[test]
fn a_sole_call_loses_the_routines_return() {
    let out = placed(&["call __mulqi3", "inc a", "ret"]);
    assert!(!out.iter().any(|line| line.starts_with("call")), "{out:?}");
    assert!(out.iter().any(|line| line.starts_with("jr n")), "{out:?}");
    assert_eq!(out.iter().filter(|line| *line == "ret").count(), 1, "only the caller's ret is left: {out:?}");
    assert!(out.contains(&"inc a".to_owned()), "{out:?}");
}

#[test]
fn a_routine_used_twice_stays_a_call() {
    let function = ["call __mulqi3", "call __mulqi3", "ret"];
    assert_eq!(placed(&function), function);
    let (mut one, mut other) = (parsed(&["jp __mulqi3"]), parsed(&["jp __mulqi3"]));
    place_sole_uses(&mut [&mut one, &mut other], &[], RUNTIME);
    assert_eq!((printed(one), printed(other)), (vec!["jp __mulqi3".to_owned()], vec!["jp __mulqi3".to_owned()]));
}

#[test]
fn a_routine_that_calls_another_stays_a_call() {
    assert_eq!(placed(&["jp __udivqi3"]), ["jp __udivqi3"]);
}

#[test]
fn a_routine_the_module_defines_is_not_the_runtimes() {
    let mut lines = parsed(&["jp __mulqi3"]);
    place_sole_uses(&mut [&mut lines], &["__mulqi3".to_owned()], RUNTIME);
    assert_eq!(printed(lines), ["jp __mulqi3"]);
}

/// The routine was placed after the jumps were relaxed: loop_interchange's `jr
/// nz` back over the multiply was 140 bytes from its target and did not
/// assemble.
#[test]
fn a_jump_over_a_placed_routine_is_relaxed_with_its_bytes() {
    let back = |nops: usize| {
        let mut function = vec!["L0_1:"];
        function.extend(std::iter::repeat_n("nop", nops));
        function.extend(["call __mulhi3", "jp nz, L0_1", "ret"]);
        let mut lines = parsed(&function);
        place_sole_uses(&mut [&mut lines], &[], RUNTIME);
        printed(relax(lines))
    };
    assert!(back(90).contains(&"jr nz, L0_1".to_owned()), "{:?}", back(90));
    assert!(back(120).contains(&"jp nz, L0_1".to_owned()), "{:?}", back(120));
}

/// The same module as the driver prints it: every `jr` and `djnz` reaches.
#[test]
fn a_modules_short_jumps_reach_past_the_routine_placed_in_it() {
    let request = Request::new(Level::O2);
    let prepared = prepare(include_str!("data/loop_interchange_o2.ll"), &request).expect("prepares");
    let (text, refused) = module_text(&prepared, &request);
    assert_eq!(refused, []);
    assert!(text.contains("__mulhi3_1:"), "premise: the multiply is placed:\n{text}");
    let (mut at, mut labels, mut jumps) = (0i64, std::collections::HashMap::new(), Vec::new());
    for line in text.lines() {
        if let Some(label) = line.strip_suffix(':') {
            labels.insert(label.trim_end_matches(':'), at);
            continue;
        }
        let inst = line.trim();
        at += i64::from(price(&[Line::Inst(inst.to_owned())]).0);
        if inst.starts_with("jr ") || inst.starts_with("djnz ") {
            jumps.push((inst, at, inst.rsplit(' ').next().expect("a target")));
        }
    }
    for (inst, end, target) in jumps.into_iter().filter(|(.., target)| !target.ends_with('$')) {
        let distance = labels[target] - end;
        assert!((-128..=127).contains(&distance), "`{inst}` jumps {distance}");
    }
}
