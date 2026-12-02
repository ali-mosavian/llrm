//! The outliner prices a place in a loop by the loop's trips: the ones the
//! compiler counted, else the pin's 32 (DEVIATE 6502-OUTLINE-COUNTED-TRIPS).
//! `mul_constants` at -O2: 32 functions shared one long body in a 200-trip loop
//! each, the outliner weighed 32 trips and kept 29 `jsr __outl_*` in the loops,
//! 3,975 bytes for 91,031 clocks (23 clocks a byte, the judge's rate is 3).

mod common;

use common::pipeline::datalayout;
use llrm_6502::driver::{Level, Request, assembly};
use llrm_6502::outline::{LoopTrips, run_counted};

/// `adds` volatile 32-bit adds of two globals: a long body, the same text in
/// every function that has it.
fn body(adds: usize) -> String {
    (0..adds)
        .map(|n| {
            format!(
                "  %a{n} = load volatile i32, ptr @x\n  %b{n} = load volatile i32, ptr @y\n  %s{n} = add i32 %a{n}, %b{n}\n  store volatile i32 %s{n}, ptr @x\n"
            )
        })
        .collect()
}

/// A function `name` that runs `body` in a loop: a counted one of 200 trips, or
/// one that leaves when a volatile load reads zero.
fn looped(
    name: &str,
    counted: bool,
    adds: usize,
) -> String {
    let exit = if counted {
        "  %in = add i32 %i, 1\n  %c = icmp ult i32 %in, 200\n".to_owned()
    } else {
        "  %in = add i32 %i, 1\n  %t = load volatile i32, ptr @z\n  %c = icmp ne i32 %t, 0\n".to_owned()
    };
    format!(
        "define void @{name}() {{\nentry:\n  br label %l\nl:\n  %i = phi i32 [ 0, %entry ], [ %in, %l ]\n{}{exit}  br i1 %c, label %l, label %done\ndone:\n  ret void\n}}\n",
        body(adds)
    )
}

fn module(counted: bool) -> String {
    format!(
        "target datalayout = \"{}\"\n@x = global i32 0\n@y = global i32 0\n@z = global i32 1\n{}{}",
        datalayout(),
        looped("f", counted, 6),
        looped("g", counted, 6)
    )
}

/// The calls of the shared body inside a loop: the lines between a label and the
/// branch back to it.
fn calls_in_loops(text: &str) -> usize {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = 0;
    for (at, line) in lines.iter().enumerate() {
        let Some(label) = line.trim().strip_suffix(':').filter(|l| !l.starts_with('.')) else { continue };
        let Some(back) = lines[at..].iter().position(|l| {
            let mut words = l.split_whitespace();
            matches!(words.next(), Some("jmp" | "bne" | "beq" | "bcc" | "bcs" | "bpl" | "bmi")) && words.next() == Some(label)
        }) else {
            continue;
        };
        found += lines[at..at + back].iter().filter(|l| l.trim().starts_with("jsr __outl_")).count();
    }
    found
}

/// A 200-trip loop that shares a long body with another function's loop keeps
/// the body inline at -O2 and -O3: a call is 12 clocks a trip. A loop that
/// counts nothing keeps the pin's 32 trips, and the calls.
#[test]
fn a_counted_200_trip_loop_keeps_a_long_shared_body_inline_and_an_uncounted_one_outlines_it() {
    for level in [Level::O2, Level::O3] {
        let counted = assembly(&module(true), &Request::new(level)).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(calls_in_loops(&counted), 0, "{level:?} counted:\n{counted}");
        let guessed = assembly(&module(false), &Request::new(level)).unwrap_or_else(|e| panic!("{e}"));
        assert!(calls_in_loops(&guessed) > 0, "{level:?} uncounted keeps the 32-trip guess:\n{guessed}");
    }
}

/// The same at the text: the trips `LoopTrips` holds for a header label are the
/// loop's weight, a header it does not hold weighs 32.
#[test]
fn trips_given_for_a_header_label_price_the_places_in_its_loop() {
    let seq = "  lda rc16\n  sta rc17\n".repeat(70);
    let text = |label: &str| {
        format!(
            ".export f\nf:\n{label}_b1:\n{seq}  dec rc30\n  bne {label}_b1\n  rts\n.export g\ng:\ng_b1:\n{seq}  dec rc31\n  bne g_b1\n  rts\n"
        )
    };
    let text = text("f");
    let mut trips = LoopTrips::default();
    assert!(run_counted(&text, Some(3), None, &trips).contains("jsr __outl_"), "32 trips keep the calls");
    trips.insert("f_b1".to_owned(), 200);
    trips.insert("g_b1".to_owned(), 200);
    assert!(!run_counted(&text, Some(3), None, &trips).contains("__outl_"), "200 trips give them up");
}
