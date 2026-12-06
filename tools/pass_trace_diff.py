#!/usr/bin/env python3
"""Which pass first makes ours worse than the pin, per function.

  pass_trace_diff.py MODULE.c --pin-bin PIN/bin --dist DIST [--cc-target ROW] [--top N] -- CC FLAGS (-O2 -m32 -I... -D...)

Run it from the directory the product compiles from. `llrm-cc` compiles MODULE with `--dump` and `LLRM_DEBUG=runs`; its
pin-clang call is wrapped to keep the pre-optimization IR it asked for, and that same file is fed to the pin's
`opt -passes='default<On>' -print-changed=quiet` and `llc -print-changed=quiet` (the IR passes of code generation). So
both sides start from one module (its sha256 is printed, and the function sizes at ours's first dump are checked against it).

Each dump is reduced to instructions, blocks and an opcode histogram per function; names are never compared. A function's
events (the passes that changed its instruction count) are aligned by pass name (ours through the slot registry in
parity.rs, then `SYNONYMS`; the names that still do not align are listed), the counts are compared where both sides have
caught up, and the first such row where ours is over the pin by more than the threshold (default 10% and 3 instructions) and stays
over it is the first sustained divergence. `*` marks a row where one side is ahead in time. gcc has no such trace: for a cell gcc wins,
read `gcc -O2 -fdump-tree-all -fdump-rtl-all` by hand ("gcc: manual").

`--backend` adds the machine code: ours from `ISEL_DUMP=1` (every machine stage), the pin's from the same llc dump, in
machine instructions per function with the object's own count (padding left out) as the last row. `pass_trace_total.py`
sums the passes' deltas over every module of a make run.
"""

import argparse
import difflib
import hashlib
import os
import re
import shutil
import subprocess
import sys
import tempfile
from collections import Counter
from dataclasses import dataclass, field, replace
from pathlib import Path

LEVELS = ("O1", "O2", "O3", "Os", "Oz")
# llrm-cc's front-end flags (crates/driver/llrm-cc/src/lib.rs): the pin's clang, IR before any pass.
THRESHOLD_PERCENT, THRESHOLD_INSNS = 10, 3
REPO = Path(__file__).resolve().parent.parent
REGISTRY_FILE = REPO / "crates/opt/llrm-transforms/src/parity.rs"
# The pin's pass-class stem for the names its own flags and ours spell differently. Anything not here and not equal
# after normalization is listed as unaligned, never guessed.
SYNONYMS = {
    "indvars": "indvarsimplify",
    "loopreduce": "loopstrengthreduce",
    "lsr": "loopstrengthreduce",
    "correlatedpropagation": "correlatedvaluepropagation",
    "loopidiom": "loopidiomrecognize",
    "unroll": "loopunroll",
    "rotate": "looprotate",
    "interprocedural": "inliner",
    "walk": "inliner",
    "alwaysinline": "inliner",
    "alwaysinliner": "inliner",
    "ipsccp": "inliner",
    "inline": "inliner",
    "loopfullunroll": "loopunroll",
    "looploadelim": "looploadelimination",
    "cgpaddr": "codegenprepare",
    "cgpcondsplit": "codegenprepare",
    "cgpselectarms": "codegenprepare",
    "mem2reg": "sroa",
    "promote": "sroa",
    "tailcallelim": "tailrecursionelimination",
    "tailrec": "tailrecursionelimination",
}


def normalize(name):
    """`InstCombinePass`, `early-cse`, `sroa<modify-cfg>`, `r01-combine@1242`'s `combine`: one lowercase stem."""
    name = re.sub(r"<.*>|@\d+$|^r\d+-", "", name)
    name = re.sub(r"pass$", "", re.sub(r"[^a-z0-9]", "", name.lower()))
    return SYNONYMS.get(name, name)


def registry_entries(path=REGISTRY_FILE):
    """[(slot, LLVM pass, kind)] of every slot in the parity registry: `kind` is Translated, Old, Partial or Missing.
    A slot's LLVM pass is the first of a list (`a, b, c`) with its `<options>` dropped; a slot with no pin pass is left out."""
    text = Path(path).read_text() if Path(path).exists() else ""
    found = re.findall(r'(entry|partial)\(\s*"([^"]+)",\s*\w+,\s*"((?:[^"\\]|\\.)*)"(?:,\s*(\w+))?', text)
    first = lambda llvm: re.split(r"[,\s(;]", re.sub(r"<[^>]*>", "", llvm).strip())[0]
    return [(slot, first(llvm), "Partial" if how == "partial" else kind) for how, slot, llvm, kind in found if not llvm.startswith("none")]


def slot_registry(path=REGISTRY_FILE):
    """{our slot (`combine@1242`): the LLVM pass it stands in for}, from the parity registry that names them."""
    return {slot: llvm for slot, llvm, _ in registry_entries(path) if "@" in slot}


def kinds_by_pass(path=REGISTRY_FILE):
    """{canonical pass: the set of kinds of the slots that stand in for it}: what the registry says of ours, pass by pass."""
    out = {}
    for _, llvm, kind in registry_entries(path):
        out.setdefault(normalize(llvm), set()).add(kind)
    return out


def ours_name(step, registry):
    """Canonical name of one of our steps (`r01-combine@1242`, a stage file's `pipeline`)."""
    bare = re.sub(r"^r\d+-", "", step)
    return normalize(registry.get(bare, bare))


@dataclass(frozen=True)
class Snap:
    """A function's size after a step: what two IRs of one function compare by without names."""

    insts: int = 0
    blocks: int = 0
    ops: tuple = ()  # sorted (opcode, count) pairs

    def histogram(self):
        return Counter(dict(self.ops))


@dataclass
class Event:
    """A pass that changed a function's instruction count, and the count after it."""

    name: str  # canonical
    insts: int
    shown: str = ""  # the name as the side prints it


@dataclass
class Trace:
    start: dict = field(default_factory=dict)  # function -> instructions of the input
    events: dict = field(default_factory=dict)  # function -> [Event] in pass order
    final: dict = field(default_factory=dict)  # function -> Snap after the last dump seen
    now: dict = field(default_factory=dict)  # function -> instructions as of the last event
    notes: Counter = field(default_factory=Counter)  # what the reader could not use: the instrument's own audit

    def begin(self, snaps):
        self.start = {name: snap.insts for name, snap in snaps.items()}
        self.now = dict(self.start)
        self.final = dict(snaps)

    def record(self, function, name, shown, insts):
        """`function` is `insts` long after pass `name`; a pass that left the count alone is no event."""
        if insts != self.now.get(function):
            self.events.setdefault(function, []).append(Event(name, insts, shown))
            self.now[function] = insts

    def passes(self):
        return Counter(event.name for events in self.events.values() for event in events)


_NAME = re.compile(r'@("(?:[^"\\]|\\.)*"|[\w.$-]+)\(')
_LABEL = re.compile(r'^(?:[\w.$-]+|"[^"]*"):')
_ASSIGN = re.compile(r'^(?:%[\w.$-]+|%"[^"]*")\s*=\s*')
_MODIFIERS = {"tail", "musttail", "notail"}


def opcode(line):
    """The opcode of an instruction line (`%x = add nsw ...`, `store ...`, `tail call ...`)."""
    words = _ASSIGN.sub("", line).split()
    while words and words[0] in _MODIFIERS:
        words.pop(0)
    return words[0] if words else ""


def scan(lines):
    """(function, Snap) of every body in IR text. A `switch`'s case lines, labels and debug records are not instructions."""
    name = None
    for raw in lines:
        if name is None:
            if raw.startswith("define "):
                found = _NAME.search(raw)
                name = found.group(1).strip('"') if found else raw
                insts, blocks, ops, in_list, in_code = 0, 0, Counter(), False, False
            continue
        if raw.startswith("}"):
            yield name, Snap(insts, blocks, tuple(sorted(ops.items())))
            name = None
            continue
        line = raw.strip()
        if not line or line.startswith((";", "#dbg_", "uselistorder")):
            continue
        if in_list:
            in_list = not line.startswith("]")
            continue
        if _LABEL.match(line):
            blocks, in_code = blocks + 1, True
            continue
        if not in_code:  # an unlabeled entry block
            blocks, in_code = blocks + 1, True
        insts += 1
        ops[opcode(line)] += 1
        in_list = line.endswith("[")


def snapshots(text):
    return dict(scan(text.splitlines()))


def sha256(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


_HEADER = re.compile(r"^(?:# )?\*\*\* IR Dump After (.+?)(?: on (.+?))? \*\*\*:?(?: \(loop: .*\))?$")
_ARG = re.compile(r"\(([\w.-]+)\)\s*$")


def dump_chunks(lines):
    """(pass, unit, body lines) of each `*** IR Dump After PASS on UNIT ***` of a `-print-changed` or `-print-after-all` stream
    (a machine pass's header has a `# ` before it, a legacy pass's no unit). The legacy codegen passes print `Name (arg)`; the
    arg is the name."""
    header, body = None, []
    for line in lines:
        line = line.rstrip("\n")
        if line.startswith(("*** ", "# *** ")):
            if header:
                yield (*header, body)
            found = _HEADER.match(line)
            header, body = (found.group(1), found.group(2)) if found else None, []
        elif header:
            body.append(line)
    if header:
        yield (*header, body)


def pin_trace(streams, start):
    """The pin's Trace from `-print-changed` streams (opt, then llc's IR passes) of one module, against `start` snapshots."""
    trace = Trace()
    trace.begin(start)
    for stream in streams:
        for shown, unit, body in dump_chunks(stream):
            arg = _ARG.search(shown)
            name = normalize(arg.group(1) if arg else shown)
            snaps = dict(scan(body))
            if not snaps and any(line.strip() for line in body) and not any(line.startswith("# Machine code") for line in body):
                # a loop pass prints its loop alone unless -print-loop-func-scope: its change would land on the next dump
                trace.notes["pin dumps that hold no function body"] += 1
            if unit == "[module]":  # the whole module: what it no longer holds is gone
                trace.final = {f: s for f, s in trace.final.items() if f in snaps}
            for function, snap in snaps.items():
                trace.final[function] = snap
                trace.record(function, name, shown, snap.insts)
    return trace


LOGGED_STAGES = ("pipeline", "walk")  # every step of these is in the log, so the dump must agree with it
_STAGE_NUMBER = re.compile(r"^\[runs\] stage (\d+)-")
_STEP = re.compile(r"^\[runs\] step (\S+) (idle|changed) .* in=(\d+) out=(\d+)$")
_BODY = re.compile(r'^\[runs\] body \S+ trigger "([^"]*)".* name (.+)$')
_STAGE = re.compile(r"^\[runs\] stage (\S+)$")


def last_compile(log_lines):
    """(the lines of the compile whose stage files are on disk, how many lines were left out). A target that prices a trial
    compiles the module again, and a kept trial is compiled a third time with the dump on: the stage numbers restart
    there, the last restart is the compile the files and the object come from, and what follows its last stage line is a
    recompile that was put back."""
    lines = list(log_lines)
    marks = [(at, int(found.group(1))) for at, line in enumerate(lines) if (found := _STAGE_NUMBER.match(line))]
    if not marks:
        return lines, 0
    begin = marks[0][0]
    for (at, number), (_, before) in zip(marks[1:], marks):
        if number <= before:
            begin = at
    end = marks[-1][0] + 1
    return lines[begin:end], len(lines) - (end - begin)


def ours_trace(log_lines, dump, start, registry):
    """Our Trace from a `LLRM_DEBUG=runs` log and the `--dump DIR` it ran with.

    A body's steps are logged before its `body ... name F` line, so they are held until it (a trial run's are dropped); a `stage FILE` line says the
    module dump FILE was just written, and any function whose size it shows differently from the log's own count
    (inlining, the loop passes after the walk) is an event of that stage. `checks` counts the stages where the log and
    the scanner disagree on a function the log had been following: the instrument's own audit."""
    trace = Trace()
    trace.begin(start)
    held, unseen, disagree, checks = [], [], [], Counter()
    for line in log_lines:
        step = _STEP.match(line)
        if step:
            held.append(step.groups())
            continue
        body = _BODY.match(line)
        if body:
            trigger, function = body.group(1), body.group(2).strip()
            if "trial" in trigger:  # a speculative run of the body (the walk's inline trial): its result is dropped
                held = []
                continue
            for name, _, entered, left in held:
                if int(entered) != trace.now.get(function):  # a module pass changed it since: the next stage line names it
                    trace.record(function, "unseen", "(module pass)", int(entered))
                    unseen.append(trace.events[function][-1])
                trace.record(function, ours_name(name, registry), name, int(left))
            held = []
            continue
        stage = _STAGE.match(line)
        if stage:
            stem = re.sub(r"^\d+-|\.ll$", "", stage.group(1))
            for event in unseen:
                event.name, event.shown = ours_name(stem, registry), stage.group(1)
            unseen = []
            trace.final = dict(scan((Path(dump) / stage.group(1)).read_text().splitlines()))
            for function, snap in trace.final.items():
                if function not in trace.now:
                    trace.now[function] = snap.insts
                elif trace.now[function] != snap.insts:
                    if stem in LOGGED_STAGES:
                        disagree.append((stem, function))
                    trace.record(function, ours_name(stem, registry), stage.group(1), snap.insts)
    # a function the last dump no longer holds (inlined everywhere, then dropped) has no count to disagree about
    for stem, function in disagree:
        if function in trace.final:
            checks[f"{stem}: the log's count and the dump's differ"] += 1
    return trace, checks


@dataclass
class Row:
    pin: str  # shown pass name, "" if the pin has no event here
    ours: str
    pin_insts: int
    ours_insts: int
    synced: bool  # both sides have caught up: the counts are comparable


def align(pin_events, ours_events, start):
    """The two event lists as one table, matched by canonical pass name (`difflib`, so a pass one side skipped or ran
    again costs one unmatched row, not the whole order). A row is `synced` where both sides finished a matched pass or an
    unmatched stretch: only there are the counts compared, so a side that is merely ahead in time is not a divergence."""
    names = lambda events: [event.name for event in events]
    rows, pin_now, ours_now = [], start, start
    matcher = difflib.SequenceMatcher(None, names(pin_events), names(ours_events), autojunk=False)
    for op, p0, p1, o0, o1 in matcher.get_opcodes():
        block = []
        pins, ours = pin_events[p0:p1], ours_events[o0:o1]
        if op == "equal":
            for p, o in zip(pins, ours):
                pin_now, ours_now = p.insts, o.insts
                block.append(Row(p.shown, o.shown, pin_now, ours_now, True))
        else:
            for p in pins:
                pin_now = p.insts
                block.append(Row(p.shown, "", pin_now, ours_now, False))
            for o in ours:
                ours_now = o.insts
                block.append(Row("", o.shown, pin_now, ours_now, False))
            if block:
                block[-1].synced = True
        rows += block
    return rows


def diverges(row, percent=THRESHOLD_PERCENT, insns=THRESHOLD_INSNS):
    over = row.ours_insts - row.pin_insts
    return row.synced and over >= insns and over * 100 > percent * max(row.pin_insts, 1)


def first_divergence(rows, percent=THRESHOLD_PERCENT, insns=THRESHOLD_INSNS):
    """Index of the first synced row ours is over the pin at and stays over: no later synced row is back under the
    threshold. A loopsimplify or lcssa bump that the next pass undoes is canonicalization, not a divergence."""
    synced = [at for at, row in enumerate(rows) if row.synced]
    last_under = max((at for at in synced if not diverges(rows[at], percent, insns)), default=-1)
    return next((at for at in synced if at > last_under), None)


def first_crossing(rows, percent=THRESHOLD_PERCENT, insns=THRESHOLD_INSNS):
    """Index of the first synced row over the threshold, whether or not it stays: the transient, shown beside the verdict."""
    return next((at for at, row in enumerate(rows) if diverges(row, percent, insns)), None)


def deltas(events, start):
    """{canonical pass: total change in instructions it made} over one function's events."""
    out, before = Counter(), start
    for event in events:
        out[event.name] += event.insts - before
        before = event.insts
    return out


def pin_does_more(pin, ours, limit=3):
    """[(pass, pin delta, ours delta)] where the pin removes more (or adds less) than ours, biggest difference first."""
    gaps = [(ours[name] - pin[name], name, pin[name], ours[name]) for name in set(pin) | set(ours)]
    return [(name, p, o) for gap, name, p, o in sorted(gaps, reverse=True)[:limit] if gap > 0]


def unaligned(pin, ours):
    """Pass names only one side ran, with how often it changed a function: the names the alias table does not align."""
    return {"pin only": {n: pin[n] for n in pin if n not in ours}, "ours only": {n: ours[n] for n in ours if n not in pin}}


RECORDER = """#!/bin/sh
# the pin's clang, and a copy of every .ll it writes into $PASS_TRACE_RECORD
"$PASS_TRACE_CLANG" "$@" || exit $?
prev=
for arg in "$@"; do
  case "$prev:$arg" in -o:*.ll) cp "$arg" "$PASS_TRACE_RECORD/" ;; esac
  prev=$arg
done
"""


def relocation(flags):
    """llc's `-relocation-model` for the compile flags' last `-fpic`-family word (clang passes it to its backend; llc does not read it)."""
    words = [flag for flag in flags if flag.lower() in ("-fpic", "-fpie", "-fno-pic", "-fno-pie")]
    return [] if not words else ["-relocation-model=" + ("static" if "no" in words[-1] else "pic")]


def level_of(flags):
    """The optimization level of a compile line (the last `-O<level>`), as the pin's pipeline names it."""
    levels = [flag[1:] for flag in flags if flag[1:] in LEVELS]
    if not levels:
        sys.exit(f"pass_trace_diff: no -O1/-O2/-O3/-Os/-Oz in the compile flags {flags}")
    return levels[-1]


def run(command, stderr_to=None, **kwargs):
    """Runs `command`; its stderr goes to the file `stderr_to` (a pin dump of a big module is gigabytes: it is read back
    from the file, line by line), and the tail of that file is in the message if the command fails."""
    with open(stderr_to or os.devnull, "w") as err:
        done = subprocess.run(command, text=True, stderr=err if stderr_to else kwargs.pop("stderr", None), **kwargs)
    if done.returncode:
        tail = "".join(list(lines(stderr_to))[-5:]) if stderr_to else ""
        sys.exit(f"pass_trace_diff: {' '.join(map(str, command[:3]))} ... exited {done.returncode}\n{tail}")
    return done


def run_filtered(command, env, stderr_to, keep):
    """Runs `command` and returns the stdout lines `keep` matches, read as they are written (a full LIR dump is gigabytes)."""
    with open(stderr_to, "w") as err:
        child = subprocess.Popen(command, env=env, text=True, stdout=subprocess.PIPE, stderr=err, errors="replace")
        kept = [line.rstrip("\n") for line in child.stdout if keep.match(line)]
        if child.wait():
            sys.exit(f"pass_trace_diff: {' '.join(map(str, command[:3]))} ... exited {child.returncode}")
    return kept


def stream(command, path):
    run(command, stderr_to=path, stdout=subprocess.DEVNULL)
    return path


def lines(path):
    with open(path, errors="replace") as handle:
        yield from handle


def symbol_sizes(obj):
    """{function: bytes} of an object's text symbols (`nm -S`)."""
    out = subprocess.run(["nm", "-S", "--defined-only", str(obj)], capture_output=True, text=True).stdout
    sizes = {}
    for entry in out.splitlines():
        fields = entry.split()
        if len(fields) == 4 and fields[2] in "tT":
            sizes[fields[3]] = int(fields[1], 16)
    return sizes


def input_check(start, first_stage):
    """Functions whose size at ours's first module dump (after inferattrs, which only adds attributes) is not the input's."""
    return sorted(f for f, snap in first_stage.items() if f in start and snap.insts != start[f].insts), sorted(set(start) - set(first_stage))


@dataclass
class Run:
    ll: Path
    pin: Trace
    ours: Trace
    checks: Counter
    pin_bytes: dict
    ours_bytes: dict
    version: str
    left_out: int  # log lines of trial recompiles, not the compile the object comes from
    lir: dict = field(default_factory=dict)  # `ISEL_DUMP` stages of ours, with --backend
    pin_llc_log: Path = None  # the pin's llc -print-changed dump, which holds its machine code
    pin_insts: dict = field(default_factory=dict)  # function -> instructions of each object
    ours_insts: dict = field(default_factory=dict)
    backend_input: Path = None  # the one IR file both llcs read, with --backend
    backend_sha: str = ""
    pin_own_insts: dict = field(default_factory=dict)  # objects of the pin's own pipeline (llc on its opt output), and of the product
    product_insts: dict = field(default_factory=dict)


# Attribute words only ours knows (`FLAG_ATTRIBUTES` in llrm-mir opcode.rs); the pin's parser rejects them.
_OWN_ATTRIBUTE = re.compile(r"(?<= )(?:llrm-[a-z0-9-]+|nearcode|flagsresult|frame_bound|releases|threeway|tre-deferred)(?=[ ,)#{]|$)")


def post_midend_ir(dump, recorded_ll):
    """The module as ours' backend takes it: the last stage file of the dump, which has a datalayout but no triple (taken from
    clang's output), and none of ours' own bare attribute words (`llrm-end-biased`, `nearcode`: the pin's parser rejects them, and both sides read the file without them)."""
    last = sorted(dump.glob("[0-9]*-*.ll"))[-1]
    triple = next((line for line in recorded_ll.read_text().splitlines() if line.startswith("target triple")), None) or sys.exit("pass_trace_diff: clang's output has no target triple")
    body = [_OWN_ATTRIBUTE.sub("", line) for line in last.read_text().splitlines() if not line.startswith("target triple")]
    return last.name, triple + "\n" + "\n".join(body) + "\n"


def own_conventions(text):
    """Functions of the IR that carry one of ours' own calling-convention numbers (`cc1003`), which the pin's llc cannot know: the two
    sides then agree on the input but not on that function's ABI."""
    return len(re.findall(r"^define [^@]*\bcc\d+\b", text, re.M))


def backend_flags(cc_flags):
    """The compile flags llrm-llc reads (the level, the mode and cpu, the relocation model, ELF objects like the pin's); the pin's llc reads the cpu from the IR's attributes."""
    keep = [flag for flag in cc_flags if flag in ("-m16", "-m32", "-m64") or flag.startswith(("-march=", "-mtune="))]
    return [f"-{level_of(cc_flags)}", *keep, "-fobject-format=elf", *relocation(cc_flags)]  # llrm-llc writes OMF below 64 bits unless told


def same_input(ours_read, pin_read):
    """sha256 of the file both llcs read; the two sides of a backend comparison must start from the same bytes."""
    ours, pin = sha256(ours_read), sha256(pin_read)
    if ours != pin:
        sys.exit(f"pass_trace_diff: the backend comparison does not start from one input: ours reads {ours[:16]}, the pin {pin[:16]} ({ours_read} / {pin_read})")
    return ours


def collect(args, cc_flags, work):
    """Runs both sides on one module and returns what they did."""
    pin_bin, level = Path(args.pin_bin), level_of(cc_flags)
    record, dump = work / "record", work / "dump"
    record.mkdir()
    recorder = work / "clang-record"
    recorder.write_text(RECORDER)
    recorder.chmod(0o755)
    env = dict(os.environ, LLRM_PIN_CLANG=str(recorder), PASS_TRACE_CLANG=str(pin_bin / "clang"), PASS_TRACE_RECORD=str(record), LLRM_DEBUG="runs")
    env.pop("LLRM_MIR_STAGES", None)
    if args.cc_target:
        env["LLRM_CC_TARGET"] = args.cc_target
    ours_obj, log = work / "ours.o", work / "ours.runs"
    command = [Path(args.dist) / "llrm-cc", *cc_flags, "-c", args.source, "-o", ours_obj, "--dump", dump]
    run(command, env=env, stderr_to=log, stdout=subprocess.DEVNULL)
    ll = next(record.glob("*.ll"), None) or sys.exit("pass_trace_diff: llrm-cc never ran the pin's clang on a source (no .ll recorded)")
    input_ir = snapshots(ll.read_text())
    opt_out = work / "pin.opt.ll"
    opt = [pin_bin / "opt", f"-passes=default<{level}>", "-print-changed=quiet", "-print-loop-func-scope", "-S", ll, "-o", opt_out]
    streams = [lines(stream(opt, work / "pin.opt.log"))]
    llc_obj = work / "pin.llc.o"
    if not args.no_backend_ir:
        codegen = [pin_bin / "llc", f"-{'O2' if level in ('Os', 'Oz') else level}", "-print-after-all", "-print-loop-func-scope", *relocation(cc_flags), "-filetype=obj", opt_out, "-o", llc_obj]
        streams.append(lines(stream(codegen, work / "pin.llc.log")))
    pin = pin_trace(streams, input_ir)
    checks = Counter(pin.notes)
    registry = slot_registry(args.registry)
    first = sorted(dump.glob("[0-9]*-*.ll"))[0]
    log_lines, left_out = last_compile(lines(log))
    if not any(_STAGE.match(line) for line in log_lines):
        sys.exit("pass_trace_diff: the log has no `[runs] stage` lines: this llrm-cc predates the stage marker (llrm-mir `observe_stages`), so module-pass changes cannot be placed")
    ours, ours_checks = ours_trace(log_lines, dump, input_ir, registry)
    checks.update(ours_checks)
    changed, gone = input_check(input_ir, dict(scan(first.read_text().splitlines())))
    checks["input: functions whose size differs at ours's first dump"] += len(changed)
    checks["input: functions the front end wrote that ours's first dump lacks"] += len(gone)
    pin_obj = work / "pin.o"
    run([pin_bin / "clang", *args.pin_cc, *cc_flags, "-c", args.source, "-o", pin_obj], stderr=subprocess.DEVNULL)
    version = subprocess.run([pin_bin / "clang", "--version"], capture_output=True, text=True).stdout.splitlines()[0]
    lir, llc_log, backend_input, backend_sha = {}, None, None, ""
    backend_pin, backend_ours = {}, {}
    if args.backend:  # both llcs read one file: ours' post-midend IR; ISEL_DUMP prints every machine stage of every function, only the stage and count lines are kept
        name, text = post_midend_ir(dump, ll)
        backend_input = work / "post-midend.ll"
        backend_input.write_text(text)
        checks["backend: functions with ours' own calling convention, which the pin's llc reads as another"] += own_conventions(text)
        ours_nm, pin_nm = work / "ours.no-midend.o", work / "pin.backend.o"
        ours_llc = [Path(args.dist) / "llrm-llc", *backend_flags(cc_flags), "--no-midend", backend_input, "-o", ours_nm]
        lir = lir_runs(run_filtered(ours_llc, dict(os.environ, ISEL_DUMP="1"), work / "ours.no-midend.log", re.compile(r"^(=== |  \S+: \d+ instructions$)")))
        llc_log = work / "pin.backend.log"
        run([pin_bin / "llc", f"-{'O2' if level in ('Os', 'Oz') else level}", "-print-after-all", "-print-loop-func-scope", *relocation(cc_flags), "-filetype=obj", backend_input, "-o", pin_nm], stderr_to=llc_log, stdout=subprocess.DEVNULL)
        backend_sha = same_input(backend_input, backend_input)  # after both runs: neither changed the file
        backend_pin, backend_ours = object_counts(pin_nm), object_counts(ours_nm)
        product = object_counts(ours_obj)
        differing_nm = [abs(product[f] - backend_ours[f]) for f in product if f in backend_ours and product[f] != backend_ours[f]]
        checks["backend: functions whose llrm-llc --no-midend object differs in instructions from the product's"] += len(differing_nm)
        checks["backend: instructions those differ by (of %d)" % sum(product.values())] += sum(differing_nm)
    clang_counts, pin_counts = object_counts(pin_obj), object_counts(llc_obj) if llc_obj.exists() else {}
    differing = [abs(clang_counts[f] - pin_counts[f]) for f in clang_counts if f in pin_counts and clang_counts[f] != pin_counts[f]]
    checks["pin: functions whose llc object differs in instructions from clang's"] += len(differing)
    checks["pin: instructions those differ by (of %d)" % sum(clang_counts.values())] += sum(differing)
    return Run(ll, pin, ours, checks, symbol_sizes(pin_obj), symbol_sizes(ours_obj), version, left_out, lir, llc_log, backend_pin or pin_counts or clang_counts, backend_ours or object_counts(ours_obj), backend_input, backend_sha, pin_counts or clang_counts, object_counts(ours_obj))


# Our machine stages and the pin's machine passes, spelled as `normalize` leaves them, to one name. A machine pass of ours is
# named for the class of the pin's (PhiElimination, TwoAddress, Coalescer), so the table is short.
BACKEND_SYNONYMS = {
    "iseldag": "isel",
    "x86isel": "isel",
    "aarch64isel": "isel",
    "phinodeelimination": "phielimination",
    "twoaddressinstruction": "twoaddress",
    "registercoalescer": "coalescer",
    "peepholeopt": "peepholeoptimizer",
    "tailduplication": "tailduplicate",
    "processimpdefs": "processimplicitdefs",
    "deadmi": "deadmachineinstructionelim",
    "greedy": "regalloc",
    "virtregrewriter": "regalloc",
    "x86optimizeleas": "x86optimizeleas",
    "blockplacement": "controlflow",
    "branchfolder": "branchfolder",
}
PSEUDO = ("KILL", "IMPLICIT_DEF", "CFI_INSTRUCTION", "ANNOTATION_LABEL", "LIFETIME_START", "LIFETIME_END", "EH_LABEL", "GC_LABEL", "PSEUDO_PROBE")
_DEF = re.compile(r"^[%$][^=]*? = (\S+)")
_SLOT_INDEX = re.compile(r"^\d+[A-Za-z]\t")  # `16B<tab>`: the numbering the register allocator's dumps prefix to a line


def backend_name(name):
    name = normalize(name)
    return BACKEND_SYNONYMS.get(name, name)


def mir_count(body):
    """Instructions in one `# Machine code for function` dump: the indented lines of its blocks that are not edge lists or
    bundle brackets, and not a pseudo that emits nothing."""
    count, in_block = 0, False
    for raw in body:
        raw = _SLOT_INDEX.sub("", raw)
        in_block = in_block or raw.startswith("bb.")  # before the first block: `Frame Objects:` (`  fi#3: size=...`), `Constant Pool:`, `Jump Tables:`
        if not in_block or not raw.startswith("  ") or raw.startswith("  ;"):
            continue
        line = raw.strip()
        if line.startswith(("successors:", "liveins:", "BUNDLE", "}", "Predecessors")) or not line:
            continue
        found = _DEF.match(line)
        word = found.group(1) if found else line.split()[0]
        count += not (word.startswith("DBG_") or word in PSEUDO)
    return count


def pin_backend_trace(stream):
    """Trace of machine-instruction counts per function from `llc -print-changed=quiet` (the pin's MIR dumps), starting at 0
    so that instruction selection is the first event."""
    trace = Trace()
    functions = {}
    for shown, unit, body in dump_chunks(stream):
        text = [line for line in body]
        if not any(line.startswith("# Machine code for function") for line in text):
            continue
        arg = _ARG.search(shown)
        function = re.search(r"# Machine code for function (\S+?):", "\n".join(text)).group(1)
        functions[function] = 0
        trace.start.setdefault(function, 0)
        trace.now.setdefault(function, 0)
        count = mir_count(text)
        trace.final[function] = Snap(count)
        trace.record(function, backend_name(arg.group(1) if arg else shown), shown, count)
    return trace


_LIR_STAGE = re.compile(r"^=== (.+)$")
_LIR_BODY = re.compile(r"^  (\S+): (\d+) instructions$")


def lir_runs(lines):
    """{function: [[(stage, instructions)] per compile route]} from `ISEL_DUMP=1` text: a route starts at the `ISel` stage."""
    out, stage = {}, None
    for line in lines:
        found = _LIR_STAGE.match(line)
        if found:
            stage = found.group(1)
            continue
        found = _LIR_BODY.match(line)
        if found and stage:
            routes = out.setdefault(found.group(1), [])
            if stage.startswith("ISel") or not routes:
                routes.append([])
            routes[-1].append((stage, int(found.group(2))))
    return out


def ours_backend_trace(runs, object_counts):
    """Trace of our LIR counts from `lir_runs`: of a function's routes, the one whose last count is nearest the instructions of
    the object it was assembled into (the allocator route and the spiller route are both printed, one is kept)."""
    trace = Trace()
    for function, routes in runs.items():
        aim = object_counts.get(function)
        route = min(reversed(routes), key=lambda r: abs(r[-1][1] - aim) if aim is not None else 0)
        trace.start[function] = trace.now[function] = 0
        trace.final[function] = Snap(route[-1][1])
        for stage, count in route:
            trace.record(function, backend_name(stage), stage, count)
    return trace


_PAD = re.compile(r"^(?:nop|data16|cs nop|xchg\s+%ax,%ax|int3)")


def object_counts(path):
    """{function: instructions} of an object, from `objdump -d`, alignment padding left out: the pin pads loops and entries
    with `nop`s that ours does not, and counted as instructions they hid +596 real ones in m32 synth.c's voice."""
    out = subprocess.run(["objdump", "-d", "--no-show-raw-insn", str(path)], capture_output=True, text=True).stdout
    counts, current = {}, None
    for line in out.splitlines():
        header = re.match(r"^[0-9a-f]+ <(.+)>:$", line)
        if header:
            current = header.group(1)
            counts[current] = 0
        elif current:
            text = re.match(r"^\s+[0-9a-f]+:\s*(.*)$", line)
            counts[current] += bool(text) and not _PAD.match(text.group(1))
    return counts


def with_object_row(trace, counts):
    """The object's own instruction count as the last event, on a copy of the trace: LIR counts what masm still rewrites."""
    for function, count in counts.items():
        if function in trace.final:
            trace.record(function, "object", "(objdump)", count)
            trace.final[function] = Snap(count)
    return trace


def common_functions(run_):
    return sorted(set(run_.pin.final) & set(run_.ours.final))


def ranked(run_):
    """Functions in both outputs, the biggest gap first: bytes of the object where both sides have them, else final IR size."""
    def gap(function):
        have = function in run_.pin_bytes and function in run_.ours_bytes
        ir = run_.ours.final[function].insts - run_.pin.final[function].insts
        return (run_.ours_bytes[function] - run_.pin_bytes[function]) if have else None, ir

    return sorted(common_functions(run_), key=lambda f: (gap(f)[0] is not None, gap(f)[0] or 0, gap(f)[1]), reverse=True)


def opcode_gap(ours, pin, limit=4):
    both = ours.histogram() - pin.histogram(), pin.histogram() - ours.histogram()
    more = [f"{op} +{n}" for op, n in both[0].most_common(limit)]
    less = [f"{op} -{n}" for op, n in both[1].most_common(limit)]
    return ", ".join(more + less) or "same opcodes"


def window(rows, first, keep=24):
    """The row indexes to print: all of a short table, else the ends and the neighbourhood of the first divergence."""
    if len(rows) <= keep:
        return list(range(len(rows)))
    around = range(0) if first is None else range(max(0, first - 6), min(len(rows), first + 4))
    return sorted({*range(2), *around, *range(len(rows) - 3, len(rows))})


def render_function(run_, function, args, kind="IR"):
    """One function's table and verdict; `kind` says what the counts are (`IR` instructions, or `machine` instructions)."""
    pin, ours = run_.pin.events.get(function, []), run_.ours.events.get(function, [])
    start = run_.pin.start[function]
    rows = align(pin, ours, start)
    first = first_divergence(rows, args.percent, args.insns)
    out = [f"--- {function} [{kind}]: input {start} insts, final pin {run_.pin.final[function].insts} / ours {run_.ours.final[function].insts}"
           + (f", bytes pin {run_.pin_bytes[function]} / ours {run_.ours_bytes[function]}" if function in run_.pin_bytes and function in run_.ours_bytes else "")]
    out.append(f"{'pin pass':30}{'pin':>6} | {'ours step':30}{'ours':>6} | gap")
    shown = range(len(rows)) if args.all_rows else window(rows, first)
    previous = None
    for at in shown:
        if previous is not None and at != previous + 1:
            out.append("  ...")
        row = rows[at]
        mark = "  <-- first sustained divergence" if at == first else ""
        out.append(f"{row.pin[:29]:30}{row.pin_insts:>6} | {row.ours[:29]:30}{row.ours_insts:>6} | {row.ours_insts - row.pin_insts:+d}{'' if row.synced else '*'}{mark}")
        previous = at
    more = pin_does_more(deltas(pin, start), deltas(ours, start))
    pass_more = "; ".join(f"{name} (pin {p:+d}, ours {o:+d})" for name, p, o in more) or "none"
    final_gap = run_.ours.final[function].insts - run_.pin.final[function].insts
    crossing = first_crossing(rows, args.percent, args.insns)
    if first is None:
        verdict = f"no sustained divergence beyond {args.percent}% and {args.insns} insts (final {kind} gap {final_gap:+d})"
        if crossing is not None:
            verdict += f"; transient crossing at {rows[crossing].ours or rows[crossing].pin}, undone later"
        if kind == "IR" and function in run_.pin_bytes and function in run_.ours_bytes and (
            run_.ours_bytes[function] - run_.pin_bytes[function] >= args.insns * 4
            and (run_.ours_bytes[function] - run_.pin_bytes[function]) * 100 > args.percent * run_.pin_bytes[function]
        ):
            verdict += "; IR is not over the pin but bytes are: the gap is after the mid-end (tools/llc_backend_diff.sh)"
    else:
        begin = max((i for i in range(first) if rows[i].synced), default=-1) + 1
        block = rows[begin : first + 1]
        def names(side, limit=4):
            shown = [r.pin if side else r.ours for r in block if (r.pin if side else r.ours)]
            return ", ".join(shown[:limit]) + (f", +{len(shown) - limit} more" if len(shown) > limit else "") or "-"

        row = rows[first]
        verdict = f"first sustained divergence after pin [{names(True)}] / ours [{names(False)}]: ours {row.ours_insts} vs pin {row.pin_insts} ({row.ours_insts - row.pin_insts:+d})"
        steps = [(rows[i].ours_insts - (rows[i - 1].ours_insts if i else start), rows[i].ours) for i in range(begin, first + 1) if rows[i].ours]
        biggest = max(steps, default=(0, ""))
        if biggest[0] > 0 and len(block) > 1:
            verdict += f"; biggest ours step in it: {biggest[1]} ({biggest[0]:+d})"
        if crossing is not None and crossing < first:
            verdict += f"; earlier transient at {rows[crossing].ours or rows[crossing].pin}"
    opcodes = f"; final opcodes ours vs pin: {opcode_gap(run_.ours.final[function], run_.pin.final[function])}" if kind == "IR" else ""
    out.append(f"VERDICT {function} [{kind}]: {verdict}; pin does more in: {pass_more}{opcodes}")
    return "\n".join(out)


def object_split(function, run_):
    """Where a function's object gap comes from, in object instructions: `mid-end` is the pin's llc on ours' IR against on its own
    (the IR's effect), `backend` is ours against the pin on the one input; `other` is what the product's own run adds to ours'
    --no-midend object."""
    own, pin, ours, product = (d.get(function) for d in (run_.pin_own_insts, run_.pin_insts, run_.ours_insts, run_.product_insts))
    if None in (own, pin, ours, product):
        return None
    return {"pin": own, "mid-end": pin - own, "backend": ours - pin, "other": product - ours, "ours": product}


def backend_view(run_):
    """`run_` with the machine-code traces in place of the mid-end's: the pin's from its llc dump, ours from `ISEL_DUMP`, both
    llcs reading `run_.backend_input`, and the object's own instruction count as the last row of both."""
    pin = with_object_row(pin_backend_trace(lines(run_.pin_llc_log)), run_.pin_insts)
    ours = with_object_row(ours_backend_trace(run_.lir, run_.ours_insts), run_.ours_insts)
    return replace(run_, pin=pin, ours=ours, pin_bytes={}, ours_bytes={})


def render(run_, args):
    pin, ours = run_.pin, run_.ours
    common = common_functions(run_)
    out = [f"instrument: {run_.version}",
           f"input: {run_.ll.name} sha256 {sha256(run_.ll)[:16]} ({len(run_.pin.start)} functions): clang's raw output, which the pin reads as is; ours reads it after llrm-cc's own rewrite of the datalayout line and upgrade of lifetime intrinsics (instruction counts are checked equal at ours's first dump, nothing else is)"]
    if args.backend:
        out.append(f"same input: the [machine] tables and the backend line start from {run_.backend_input.name} sha256 {run_.backend_sha[:16]} (ours' post-midend IR, read by llrm-llc --no-midend and by the pin's llc). "
                   "Not same input: the [IR] tables and the bytes in their headers (each side's own mid-end, and clang's and llrm-cc's own objects).")
    audit = [f"{k}: {v}" for k, v in sorted(run_.checks.items()) if v]
    out.append(f"ours: {run_.left_out} log lines of trial recompiles left out" if run_.left_out else "ours: one compile in the log")
    out.append("audit: " + ("; ".join(audit) if audit else "ok (log counts, dump counts and first-dump sizes agree)"))
    unmatched = unaligned(pin.passes(), ours.passes())
    for side, names in unmatched.items():
        out.append(f"unaligned, {side}: " + (", ".join(f"{n} x{c}" for n, c in sorted(names.items(), key=lambda kv: -kv[1])[:14]) or "none"))
    total = lambda trace: sum(trace.final[f].insts for f in common)
    out.append(f"module: {len(common)} functions in both outputs; final IR insts pin {total(pin)} / ours {total(ours)}; object bytes pin {sum(run_.pin_bytes.values())} / ours {sum(run_.ours_bytes.values())}")
    pin_sum, ours_sum = Counter(), Counter()
    for f in common:
        pin_sum.update(deltas(pin.events.get(f, []), pin.start[f]))
        ours_sum.update(deltas(ours.events.get(f, []), pin.start[f]))
    worse = pin_does_more(pin_sum, ours_sum, 8)
    out.append("module, passes where the pin removes more than ours: " + ("; ".join(f"{n} (pin {p:+d}, ours {o:+d})" for n, p, o in worse) or "none"))
    chosen = args.function or ranked(run_)[: args.top]
    for function in chosen:
        out.append(render_function(run_, function, args) if function in common else f"--- {function}: not in both outputs")
    if args.backend:
        machine = backend_view(run_)
        out.append(f"backend (same input): pin {sum(machine.pin.final[f].insts for f in common_functions(machine))} / ours {sum(machine.ours.final[f].insts for f in common_functions(machine))} object instructions over {len(common_functions(machine))} functions")
        for function in chosen:
            out.append(render_function(machine, function, args, "machine") if function in common_functions(machine) else f"--- {function}: not in both backend traces")
            split = object_split(function, run_)
            if split:
                out.append(f"OBJECT {function}: pin {split['pin']} -> ours {split['ours']} ({split['ours'] - split['pin']:+d}) = mid-end {split['mid-end']:+d} (the pin's llc on ours' IR against its own) + backend {split['backend']:+d} (same input) + other {split['other']:+d} (the product against llrm-llc --no-midend)")
    return "\n".join(out)


def parse(argv):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("source", help="the C module (compiled from the current directory, like the product build)")
    parser.add_argument("--cc-target", help="LLRM_CC_TARGET, the llrm-cc target row (x86_64-linux, x86_32-linux, arm64-glibc)")
    parser.add_argument("--dist", default=os.environ.get("LLRM_DIST", REPO / "target/release"), help="the directory with llrm-cc and llrm-llc")
    parser.add_argument("--pin-bin", default=os.environ.get("PIN_BIN"), help="the pin's bin directory: clang, opt, llc")
    parser.add_argument("--pin-cc", nargs="*", default=[], help="extra clang flags for the pin's object only (a cross target's headers)")
    parser.add_argument("--registry", default=REGISTRY_FILE, help="parity.rs, which names the LLVM pass of each of our slots")
    parser.add_argument("--top", type=int, default=3, help="functions to print, by gap")
    parser.add_argument("--function", action="append", help="print this function (repeatable) instead of the top gaps")
    parser.add_argument("--percent", type=int, default=THRESHOLD_PERCENT)
    parser.add_argument("--insns", type=int, default=THRESHOLD_INSNS)
    parser.add_argument("--all-rows", action="store_true")
    parser.add_argument("--backend", action="store_true", help="also trace the machine code of one input: ours' post-midend IR through llrm-llc --no-midend (ISEL_DUMP stages) and through the pin's llc (-print-after-all)")
    parser.add_argument("--no-backend-ir", action="store_true", help="the pin's trace stops at opt: no llc IR passes (lsr, codegenprepare)")
    parser.add_argument("--work", default=os.environ.get("PASS_TRACE_WORK", Path.home() / ".cache/llrm/pass-trace"), help="scratch directory (not tmpfs: a dump is refused there)")
    parser.add_argument("--keep", action="store_true", help="keep the dumps")
    args, cc_flags = parser.parse_known_args(argv)
    cc_flags = [flag for flag in cc_flags if flag != "--"]
    if not args.pin_bin:
        parser.error("--pin-bin (or PIN_BIN) names the pin's bin directory")
    return args, cc_flags


def main(argv=None):
    args, cc_flags = parse(argv if argv is not None else sys.argv[1:])
    Path(args.work).mkdir(parents=True, exist_ok=True)
    work = Path(tempfile.mkdtemp(prefix="trace-", dir=args.work))
    try:
        print(render(collect(args, cc_flags, work), args))
    finally:
        if args.keep:
            print(f"kept {work}", file=sys.stderr)
        else:
            shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
