import os
import shutil
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).parent))

import pass_trace_diff as ptd  # noqa: E402

FUNCTION = """define i32 @f(i32 %x) {
entry:
  %a = add i32 %x, 1
  switch i32 %a, label %d [
    i32 0, label %z
    i32 1, label %z
  ]
z:
  %p = phi i32 [ 1, %entry ]
  ret i32 %p
d:
  tail call void @g(), !dbg !1
  ret i32 0

  uselistorder i32 %x, { 1, 0 }
}
"""


def test_scan_counts_instructions_not_labels_case_lines_or_uselistorder():
    """`-emit-llvm-uselists` writes a `uselistorder` line per function: it counted as an instruction, so ours (which
    drops it) read one instruction smaller than the input in every function that had one, and the input check failed."""
    snap = dict(ptd.scan(FUNCTION.splitlines()))["f"]
    assert (snap.insts, snap.blocks) == (6, 3)
    assert snap.histogram()["call"] == 1 and "uselistorder" not in snap.histogram() and "i32" not in snap.histogram()


def step(name, entered, left, state="changed"):
    return f"[runs] step {name} {state} 10 with-analyses 10 in={entered} out={left}"


def body(name):
    return f'[runs] body 0 trigger "": 1 fixed points, 1 rounds, 5 pass runs, 0 skipped as settled in an earlier run, 1 changes, work idle 1 useful 1 name {name}'


def stage_file(directory, name, count):
    text = f"define void @f() {{\nentry:\n" + "  ret void\n" * count + "}\n"
    (Path(directory) / name).write_text(text)


def test_the_compile_the_dump_belongs_to_is_the_last_one_that_dumped():
    """At -O1 a trial recompiles the module (no dump), and a kept trial compiles a third time with the dump on. Read from the
    top, the trace restarted at the original size and charged the whole second compile to an `unseen` pass."""
    log = [
        "[runs] stage 01-inferattrs.ll", step("r01-a@1", 5, 4), body("f"), "[runs] stage 04-pipeline.ll",  # base compile
        step("r01-a@1", 5, 3), body("f"),  # the trial, no dump
        "[runs] stage 01-inferattrs.ll", step("r01-a@1", 5, 3), body("f"), "[runs] stage 04-pipeline.ll",  # kept trial, dumped
        step("r01-a@1", 5, 4), body("f"),  # a put-back recompile
    ]
    kept, left_out = ptd.last_compile(log)
    assert kept == log[6:10] and left_out == len(log) - 4


def test_an_inline_the_log_cannot_see_is_named_by_the_stage_that_follows(tmp_path):
    """Inlining changes a body between two of its logged groups. Naming it `unseen` hid the inliner's +1973 instructions
    at comp.c m64 -O1 under a pass nobody could align with the pin's."""
    stage_file(tmp_path, "01-inferattrs.ll", 4)
    stage_file(tmp_path, "11-walk.ll", 2)
    log = ["[runs] stage 01-inferattrs.ll", step("r01-combine@5", 9, 2), body("f"), "[runs] stage 11-walk.ll"]
    start = {"f": ptd.Snap(4)}
    trace, checks = ptd.ours_trace(log, tmp_path, start, {"combine@5": "instcombine"})
    assert [(e.name, e.insts) for e in trace.events["f"]] == [("inliner", 9), ("instcombine", 2)] and not checks


def test_a_trial_run_of_a_body_is_not_part_of_its_history(tmp_path):
    """The walk runs a body speculatively (`trigger "walk.trial."`) and drops the result. Read as history it put 116->114
    steps after a 79-instruction body, and 37 functions of comp.c m32 -O1 disagreed with their stage dump."""
    stage_file(tmp_path, "11-walk.ll", 70)
    trial = body("f").replace('trigger ""', 'trigger "walk.trial."')
    log = [step("r01-combine@5", 79, 70), body("f"), step("r01-combine@5", 116, 114), trial, "[runs] stage 11-walk.ll"]
    trace, checks = ptd.ours_trace(log, tmp_path, {"f": ptd.Snap(79)}, {})
    assert [e.insts for e in trace.events["f"]] == [70] and checks == {}


def test_a_dropped_function_is_not_a_disagreement_between_the_log_and_the_dump(tmp_path):
    stage_file(tmp_path, "04-pipeline.ll", 1)
    log = [step("r01-combine@5", 4, 3), body("gone"), "[runs] stage 04-pipeline.ll"]
    _, checks = ptd.ours_trace(log, tmp_path, {"gone": ptd.Snap(4)}, {})
    assert not checks


def ev(*pairs):
    return [ptd.Event(ptd.normalize(name), insts, name) for name, insts in pairs]


def test_the_first_diverging_pass_is_where_ours_goes_over_the_pin_and_both_have_caught_up():
    pin = ev(("SROAPass", 10), ("InstCombinePass", 8), ("GVNPass", 7))
    ours = ev(("sroa", 10), ("instcombine", 8), ("licm", 13), ("gvn", 12))
    rows = ptd.align(pin, ours, 20)
    first = ptd.first_divergence(rows)
    assert rows[first].ours == "licm" and (rows[first].ours_insts, rows[first].pin_insts) == (13, 8)  # a pass only ours ran, and grew


def test_a_side_that_is_merely_ahead_is_not_a_divergence():
    """The pin's two passes shrink then grow the function while ours's one pass has not run yet: comparing the rows between
    carried ours's old count against the pin's low one and blamed ours at a row where it had only not got there."""
    rows = ptd.align(ev(("a", 5), ("b", 30)), ev(("c", 28)), 20)
    assert [row.synced for row in rows] == [False, False, True]
    assert ptd.first_divergence(rows) is None


def test_a_bump_the_next_pass_undoes_is_not_the_divergence():
    """dimsubs at comp.c m64 -O1: `lcssa@764` read +17 and was named the divergence, the next row was +2 and the final gap +1.
    loopsimplify and lcssa add blocks and phis that the next pass folds; only a gap that stays is a finding."""
    pin = ev(("InstCombinePass", 100), ("GVNPass", 99), ("SimplifyCFGPass", 98))
    ours = ev(("instcombine", 100), ("gvn", 117), ("simplifycfg", 99))
    rows = ptd.align(pin, ours, 120)
    assert ptd.first_divergence(rows) is None and rows[ptd.first_crossing(rows)].ours == "gvn"
    stays = ptd.align(pin, ev(("instcombine", 100), ("gvn", 117), ("simplifycfg", 116)), 120)
    assert stays[ptd.first_divergence(stays)].ours == "gvn"


def test_the_threshold_is_percent_and_instructions():
    row = ptd.Row("a", "b", 100, 108, True)
    assert not ptd.diverges(row) and ptd.diverges(row, percent=5, insns=3) and not ptd.diverges(row, percent=5, insns=9)
    assert not ptd.diverges(ptd.Row("a", "b", 10, 12, True))  # 20% but 2 instructions


def test_pin_does_more_names_the_pass_that_removes_more_in_the_pin():
    pin = ptd.deltas(ev(("InstSimplifyPass", 18), ("GVNPass", 15)), 20)
    ours = ptd.deltas(ev(("instsimplify", 20), ("gvn", 18)), 20)
    assert ptd.pin_does_more(pin, ours, 3) == [("instsimplify", -2, 0), ("gvn", -3, -2)]


PRINT_CHANGED = """*** IR Dump After InstCombinePass on f ***
define void @f() {
entry:
  ret void
}
*** IR Dump After LICMPass on loop %body in function g ***
define void @g() {
entry:
  %a = add i32 1, 2
  ret void
}
*** IR Dump After PostOrderFunctionAttrsPass on (f, g) ***
define void @f() {
entry:
  ret void
}
define void @g() {
entry:
  ret void
}
*** IR Dump After Loop Strength Reduction (loop-reduce) on g ***
define void @g() {
entry:
  %a = add i32 1, 2
  %b = add i32 1, 2
  ret void
}
"""


def test_pin_print_changed_headers_of_every_kind_make_events_of_the_function():
    start = {"f": ptd.Snap(3), "g": ptd.Snap(3)}
    trace = ptd.pin_trace([PRINT_CHANGED.splitlines()], start)
    assert [(e.name, e.insts) for e in trace.events["f"]] == [("instcombine", 1)]
    assert [(e.name, e.insts) for e in trace.events["g"]] == [("licm", 2), ("postorderfunctionattrs", 1), ("loopstrengthreduce", 3)]
    assert trace.final["g"].insts == 3


def test_a_legacy_codegen_header_is_named_by_its_argument():
    """`Loop Strength Reduction (loop-reduce)`: normalized whole it matched no pass of ours; the argument is the pass."""
    trace = ptd.pin_trace([PRINT_CHANGED.splitlines()], {"f": ptd.Snap(3), "g": ptd.Snap(3)})
    assert trace.events["g"][-1].name == "loopstrengthreduce"


def test_the_slot_registry_names_one_pass_per_slot(tmp_path):
    """`decide@675` stands in for `simplifycfg, jump-threading, correlated-propagation`: normalized whole it was one
    name no pin pass has, and every one of its steps was unaligned."""
    registry = tmp_path / "parity.rs"
    registry.write_text(
        'entry("combine@1242", Cleanup, "instcombine", Translated, ""),\n'
        'partial(\n"decide@675", Simplify, "simplifycfg, jump-threading, correlated-propagation", "n"),\n'
        'entry("rotate@1621", Late, "loop-rotate<header-duplication;check-exit-count>", Old, ""),\n'
        'entry("backthread@1243", Cleanup, "none (DEVIATE X)", Old, ""),\n'
    )
    found = ptd.slot_registry(registry)
    assert found == {"combine@1242": "instcombine", "decide@675": "simplifycfg", "rotate@1621": "loop-rotate"}
    assert ptd.ours_name("r01-decide@675", found) == "simplifycfg" == ptd.normalize("SimplifyCFGPass")


PIN_BIN = Path(os.environ.get("PIN_BIN", Path.home() / ".cache/llrm/clang-d1106deb71cc/bin"))
DIST = Path(os.environ.get("LLRM_DIST", ""))


@pytest.mark.skipif("LLRM_DIST" not in os.environ or not (PIN_BIN / "opt").exists() or not shutil.which("nm"), reason="set LLRM_DIST to a release build with the stage marker; a stale target/release would fail it")
def test_both_sides_run_on_one_module_from_one_front_end_output(tmp_path):
    work = Path(tempfile.mkdtemp(dir=Path.home() / ".cache/llrm"))  # a dump on tmpfs (pytest's tmp_path) is refused
    source = tmp_path / "m.c"
    source.write_text("int g(int *a, int n) { int s = 0; for (int i = 0; i < n; i++) s += a[i] * 3; return s; }\n")
    done = subprocess.run(
        [sys.executable, ptd.__file__, source, "--cc-target", "x86_32-linux", "--dist", DIST, "--pin-bin", PIN_BIN, "--work", work, "--backend", "--", "-m32", "-march=i486", "-O2", "-std=c23"],
        capture_output=True, text=True,
    )
    assert done.returncode == 0, done.stderr
    shutil.rmtree(work, ignore_errors=True)
    assert "audit: ok" in done.stdout and "VERDICT g [IR]:" in done.stdout and "VERDICT g [machine]:" in done.stdout and "sha256" in done.stdout
    assert "same input: the [machine] tables" in done.stdout and "backend (same input):" in done.stdout


MIR = """# Machine code for function f: IsSSA, TracksLiveness
Function Live Ins: $rdi

bb.0 (%ir-block.2):
  successors: %bb.1(0x80000000); %bb.1(100.00%)
  liveins: $rdi
  %1:gr32 = COPY $edi
  %2:gr32 = KILL %1:gr32
  DBG_VALUE $edi, $noreg
  $eax, $edx = MOV32rr %1:gr32
  CFI_INSTRUCTION def_cfa_offset 16
  TEST32rr %1:gr32, %1:gr32, implicit-def $eflags
  JCC_1 %bb.1, 4, implicit $eflags

bb.1:
; predecessors: %bb.0
  RET64 $eax
# End machine code for function f.
"""


def test_mir_count_is_the_instructions_that_emit_code():
    """`successors:`/`liveins:` lines and KILL, DBG_VALUE and CFI pseudos are not instructions: counted, the pin's isel row
    read 1.2x its code and every backend gap was hiding behind it."""
    assert ptd.mir_count(MIR.splitlines()) == 5


def test_a_pins_machine_dump_makes_events_by_the_pass_argument():
    stream = ["*** IR Dump After X86 DAG->DAG Instruction Selection (x86-isel) on f ***", *MIR.splitlines(),
              "*** IR Dump After Two-Address instruction pass (twoaddressinstruction) on f ***", *MIR.replace("  RET64 $eax\n", "").splitlines()]
    trace = ptd.pin_backend_trace(stream)
    assert [(e.name, e.insts) for e in trace.events["f"]] == [("isel", 5), ("twoaddress", 4)]


LIR = """=== ISel dag
  f: 9 instructions
=== PhiElimination
  f: 12 instructions
=== RegAlloc
  f: 10 instructions
=== ISel dag
  f: 9 instructions
=== PhiElimination
  f: 12 instructions
=== RegAlloc
  f: 7 instructions
"""


def test_the_route_of_our_machine_stages_is_the_one_nearest_the_object():
    """The allocator route and the spiller route both print their stages; reading the first (or both in a row) charged the
    other route's copies to the stage that follows it."""
    runs = ptd.lir_runs(LIR.splitlines())
    assert [len(routes) for routes in runs.values()] == [2]
    trace = ptd.ours_backend_trace(runs, {"f": 7})
    assert [(e.name, e.insts) for e in trace.events["f"]] == [("isel", 9), ("phielimination", 12), ("regalloc", 7)]
    assert [e.insts for e in ptd.ours_backend_trace(runs, {"f": 10}).events["f"]] == [9, 12, 10]


def test_padding_is_not_an_instruction_of_the_object(tmp_path, monkeypatch):
    """The pin's entries and loops are padded with `nop`s that ours has none of: 451 in m32 synth.c's voice, which hid 596
    real instructions under an object count that read ours 113 over."""
    listing = "0000000000000000 <f>:\n   0:\tmov    %eax,%ebx\n   2:\tnopw   0x0(%rax,%rax,1)\n   8:\tcs nopw 0x0(%rax,%rax,1)\n   f:\txchg   %ax,%ax\n  11:\tret\n"
    monkeypatch.setattr(ptd.subprocess, "run", lambda *a, **k: type("R", (), {"stdout": listing})())
    assert ptd.object_counts(tmp_path / "x.o") == {"f": 2}


LOOP_ONLY = """*** IR Dump After LoopRotatePass on loop %5 in function g ***

; Preheader:
.lr.ph:
  br label %5

; Loop:
5:
  %a = add i32 1, 2
*** IR Dump After InstCombinePass on g ***
define void @g() {
entry:
  ret void
}
"""


def test_a_loop_pass_dump_without_a_function_is_counted_not_lost():
    """`-print-changed` prints a loop pass's loop alone (no `define`) unless `-print-loop-func-scope`: every pin LoopRotate,
    IndVars and LSR change was then charged to the next pass that printed the function, and the aggregate read the pin's loop
    passes as +0 in all four cells (ours +3714 at LSR against a pin that does roughly half of it)."""
    trace = ptd.pin_trace([LOOP_ONLY.splitlines()], {"g": ptd.Snap(5)})
    assert trace.notes["pin dumps that hold no function body"] == 1


PRINT_AFTER_ALL = """*** IR Dump After Loop Strength Reduction (loop-reduce) *** (loop: %.lr.ph)
define void @g() {
entry:
  %a = add i32 1, 2
  ret void
}
# *** IR Dump After Greedy Register Allocator (greedy) ***:
# Machine code for function g: NoPHIs
bb.0:
  RET64
# End machine code for function g.
"""


def test_print_after_all_headers_of_loop_and_machine_passes_are_read():
    trace = ptd.pin_trace([PRINT_AFTER_ALL.splitlines()], {"g": ptd.Snap(5)})
    assert [(e.name, e.insts) for e in trace.events["g"]] == [("loopstrengthreduce", 2)] and not trace.notes
    machine = ptd.pin_backend_trace(PRINT_AFTER_ALL.splitlines())
    assert [(e.name, e.insts) for e in machine.events["g"]] == [("regalloc", 1)]


def test_the_relocation_model_follows_the_compile_flags_last_pic_word():
    """llc does not read clang's -fPIE: the pin's llc object for m64 was static code against a PIE clang object."""
    assert ptd.relocation(["-O2", "-fPIE"]) == ["-relocation-model=pic"]
    assert ptd.relocation(["-fPIC", "-fno-pic"]) == ["-relocation-model=static"]
    assert ptd.relocation(["-O2"]) == []


def test_a_dump_after_slot_numbering_counts_like_one_before_it():
    """After `slotindexes` every instruction line starts `16B<tab>`: unread, the pin's count fell from 40155 to 48 at that
    pass and `slotindexes` led the deficit list."""
    numbered = "# Machine code for function f: IsSSA\n0B\tbb.0 (%ir-block.2):\n\t  successors: %bb.1\n16B\t  %1:gr32 = COPY $edi\n32B\t  RET64\n"
    assert ptd.mir_count(numbered.splitlines()) == 2


def test_a_backend_comparison_refuses_two_sides_that_start_from_different_ir(tmp_path):
    """Before: the pin's llc read the pin's own opt output and ours read its own, so a +634 'Coalescer gap' on synth voice was the
    mid-end's difference; on one input it does not reproduce."""
    ours, pin = tmp_path / "ours.ll", tmp_path / "pin.ll"
    ours.write_text("define i32 @f() {\n  ret i32 0\n}\n")
    pin.write_text("define i32 @f() {\n  ret i32 1\n}\n")
    with pytest.raises(SystemExit, match="does not start from one input"):
        ptd.same_input(ours, pin)
    pin.write_text(ours.read_text())
    assert ptd.same_input(ours, pin) == ptd.sha256(ours)


def test_ours_post_midend_ir_is_what_the_pins_llc_can_read(tmp_path):
    """The dump has a datalayout but no triple, and `llrm-end-biased` as a bare attribute word the pin's parser rejects."""
    dump = tmp_path / "dump"
    dump.mkdir()
    (dump / "01-first.ll").write_text("define void @a() {\n  ret void\n}\n")
    (dump / "02-last.ll").write_text('target datalayout = "e-m:e"\n\ndefine i32 @g(i32 %n) nounwind "target-cpu"="x86-64" nearcode llrm-end-biased {\n  ret i32 %n\n}\n')
    recorded = tmp_path / "m.ll"
    recorded.write_text('target datalayout = "e"\ntarget triple = "x86_64-unknown-linux-gnu"\n')
    name, text = ptd.post_midend_ir(dump, recorded)
    assert name == "02-last.ll"
    assert text.splitlines()[0] == 'target triple = "x86_64-unknown-linux-gnu"'
    assert "llrm-end-biased" not in text and "nearcode" not in text and '"target-cpu"="x86-64"' in text and "@a" not in text


def test_the_flags_llrm_llc_reads_come_from_the_compile_line():
    assert ptd.backend_flags(["-m32", "-march=i486", "-O2", "-std=c23", "-fPIE", "-w"]) == ["-O2", "-m32", "-march=i486", "-fobject-format=elf", "-relocation-model=pic"]


def test_functions_with_our_own_calling_convention_are_counted():
    assert ptd.own_conventions("define cc1003 i32 @g(i32 %n) {\n}\ndefine i32 @h() {\n}\ndefine internal cc1001 void @k() {\n}\n") == 2


def test_frame_objects_and_pools_before_the_first_block_are_not_instructions():
    """A dump that lists `Frame Objects:` heads each stack slot with an indented `fi#N:` line: 1140 of them read as instructions in
    the pin's m64 synth.c voice (16840 against the object's 15720), and made ours look 2500 'selected fewer' at ISel."""
    dump = ("# Machine code for function f: NoPHIs\nFrame Objects:\n  fi#0: size=4, align=4, at location [SP-4]\n"
            "  fi#1: size=8, align=8, at location [SP-12]\nConstant Pool:\n  cp#0: float 1.0, align=4\n"
            "bb.0:\n  $eax = MOV32ri 1\n  RET64 $eax\n# End machine code for function f.\n")
    assert ptd.mir_count(dump.splitlines()) == 2


def test_the_object_gap_splits_into_midend_backend_and_other():
    """Before: the whole gap was read as the backend's. The pin's llc on ours' IR and on its own tells the IR's share."""
    run_ = ptd.Run(Path("x.ll"), ptd.Trace(), ptd.Trace(), Counter(), {}, {}, "", 0,
                   pin_insts={"f": 15649}, ours_insts={"f": 16088}, pin_own_insts={"f": 15147}, product_insts={"f": 16088})
    assert ptd.object_split("f", run_) == {"pin": 15147, "mid-end": 502, "backend": 439, "other": 0, "ours": 16088}
    assert ptd.object_split("g", run_) is None
