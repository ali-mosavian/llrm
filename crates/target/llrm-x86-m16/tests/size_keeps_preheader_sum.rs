//! `sinkUnusedInvariants` moved the sum between two inner loops past the
//! second one: its loads stayed live across that loop in SI and DI, which the
//! function then saved (-Os, 7 public programs larger, up to 30 B).

use std::rc::Rc;

use llrm_mir::program::Program;
use llrm_mir::target::Machine;
use llrm_transforms::pipeline::{Applied, Options, applied};
use llrm_x86_m16::target::Dos;

const NEST: &str = "@a = global [100 x i16] zeroinitializer
@b = global [100 x i16] zeroinitializer

define i32 @walk(ptr %p) {
entry:
  br label %outer
outer:
  %r = phi i16 [ 0, %entry ], [ %r2, %latch ]
  %s = phi i32 [ 0, %entry ], [ %s2, %latch ]
  br label %first
first:
  %i = phi i16 [ 0, %outer ], [ %i2, %first ]
  %from = getelementptr i16, ptr @a, i16 %i
  %v = load volatile i16, ptr %from
  %w = add i16 %v, %r
  %to = getelementptr i16, ptr @b, i16 %i
  store volatile i16 %w, ptr %to
  %i2 = add i16 %i, 1
  %c = icmp eq i16 %i2, 100
  br i1 %c, label %between, label %first
between:
  %pq = getelementptr i16, ptr %p, i16 %r
  %x = load i16, ptr %pq
  %bq = getelementptr i16, ptr @b, i16 %r
  %y = load i16, ptr %bq
  %xl = sext i16 %x to i32
  %yl = sext i16 %y to i32
  %xy = add i32 %xl, %yl
  %s2 = add i32 %s, %xy
  br label %second
second:
  %j = phi i16 [ 0, %between ], [ %j2, %second ]
  %back = getelementptr i16, ptr @b, i16 %j
  %u = load volatile i16, ptr %back
  %out = getelementptr i16, ptr @a, i16 %j
  store volatile i16 %u, ptr %out
  %j2 = add i16 %j, 1
  %d = icmp eq i16 %j2, 100
  br i1 %d, label %latch, label %second
latch:
  %r2 = add i16 %r, 1
  %e = icmp eq i16 %r2, 100
  br i1 %e, label %exit, label %outer
exit:
  ret i32 %s2
}
";

/// Whether the block that loads `p[r]` still widens and adds it.
fn summed_before_the_second_loop(options: Options) -> bool {
    let layout = llrm_x86_m16::layout();
    let module =
        llrm_mir::parse::module(&format!("target datalayout = \"{}\"\n{NEST}", layout.datalayout)).expect("parses");
    let machine: Rc<dyn Machine> = Rc::new(Dos::pin_tuned());
    let mut program = Program::new(vec![module], machine).expect("program");
    applied(&mut program, &Applied { options, ..Default::default() }).expect("compiles");
    let text = llrm_mir::print::module(&program.modules[0]);
    text.split("\n\n").any(|block| block.contains("load i16") && block.contains("add i32"))
}

#[test]
fn at_size_the_sum_between_two_loops_stays_before_the_second() {
    assert!(summed_before_the_second_loop(Options::size()));
}

#[test]
fn at_speed_the_pins_sink_moves_it_past_the_second() {
    assert!(!summed_before_the_second_loop(Options::speed()));
}
