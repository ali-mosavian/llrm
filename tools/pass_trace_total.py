#!/usr/bin/env python3
"""The deficit by pass over a whole project: how many instructions the pin removes that ours does not, pass by pass.

  pass_trace_total.py --make-dir DIR [--make-target T] --dist DIST --pin-bin PIN/bin [--cc-target ROW] [--jobs N] -- CC FLAGS

Each module `make -n -B T` compiles in DIR is run through `pass_trace_diff.collect` (its own -D/-I/-isystem, then CC FLAGS,
which carry the level and the target words). For every function both outputs hold, a pass's delta is the instructions it
added (+) or removed (-) on each side; the deficit of a pass is ours minus the pin, summed over functions: positive where
ours removes less or adds more. Passes are ranked by deficit and tagged with what the parity registry says of the slots
that stand in for them (Partial, Old, Missing, Translated; none for a pass ours has no slot for).

The sums are over the passes' net effect in each side's own pipeline order, so a pass that works on what an earlier one
left carries that one's gap. Read the head of the list, not the decimals.
"""

import argparse
import os
import re
import shlex
import shutil
import subprocess
import sys
import tempfile
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import pass_trace_diff as ptd

KEPT = ("-D", "-I", "-isystem")


def compile_lines(make_dir, target):
    """[(source, its own -D/-I/-isystem words)] of every compile in `make -n -B target`."""
    made = subprocess.run(["make", "-n", "-B", target], cwd=make_dir, capture_output=True, text=True).stdout
    modules = []
    for line in made.splitlines():
        try:
            words = shlex.split(line)
        except ValueError:
            continue
        if "-c" not in words[:-1]:
            continue
        keep, at = [], 1
        while at < len(words):
            if words[at] in ("-isystem", "-I") and at + 1 < len(words):
                keep += words[at : at + 2]
                at += 2
                continue
            if words[at].startswith(KEPT):
                keep.append(words[at])
            at += 1
        modules.append((words[words.index("-c") + 1], keep))
    return modules


def pass_deltas(run):
    """{pass: (pin delta, ours delta)} summed over the functions both outputs hold, and how many functions each pass has a deficit in."""
    pin_sum, ours_sum, worse = Counter(), Counter(), Counter()
    for function in ptd.common_functions(run):
        start = run.pin.start[function]
        pin = ptd.deltas(run.pin.events.get(function, []), start)
        ours = ptd.deltas(run.ours.events.get(function, []), start)
        pin_sum.update(pin)
        ours_sum.update(ours)
        worse.update(name for name in set(pin) | set(ours) if ours[name] > pin[name])
    return {name: (pin_sum[name], ours_sum[name], worse[name]) for name in set(pin_sum) | set(ours_sum)}


def merge(parts):
    total = {}
    for part in parts:
        for name, (pin, ours, worse) in part.items():
            old = total.get(name, (0, 0, 0))
            total[name] = (old[0] + pin, old[1] + ours, old[2] + worse)
    return total


def ranked(total, kinds):
    """[(deficit, pass, pin, ours, functions, kinds)], the biggest deficit first."""
    rows = [(ours - pin, name, pin, ours, worse, "/".join(sorted(kinds.get(name, ()))) or "none") for name, (pin, ours, worse) in total.items()]
    return sorted(rows, reverse=True)


def by_kind(rows):
    """The positive deficits summed by registry kind: which kind of slot carries the gap."""
    out = Counter()
    for deficit, _, _, _, _, kind in rows:
        if deficit > 0:
            out[kind] += deficit
    return out


def one_module(args, source, own, cc_flags):
    work = Path(tempfile.mkdtemp(prefix="total-", dir=args.work))
    try:
        run = ptd.collect(argparse.Namespace(**{**vars(args), "source": source}), [*own, *cc_flags], work)
        return pass_deltas(run), run.checks
    except SystemExit as failed:  # one module that does not compile is a missing row, not the end of the sweep
        return None, str(failed)
    finally:
        shutil.rmtree(work, ignore_errors=True)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--make-dir", required=True)
    parser.add_argument("--make-target", default="all")
    parser.add_argument("--cc-target")
    parser.add_argument("--dist", default=os.environ.get("LLRM_DIST"))
    parser.add_argument("--pin-bin", default=os.environ.get("PIN_BIN"))
    parser.add_argument("--pin-cc", nargs="*", default=[])
    parser.add_argument("--registry", default=ptd.REGISTRY_FILE)
    parser.add_argument("--jobs", type=int, default=6)
    parser.add_argument("--top", type=int, default=14)
    parser.add_argument("--work", default=os.environ.get("PASS_TRACE_WORK", Path.home() / ".cache/llrm/pass-trace"))
    parser.add_argument("--only", nargs="*", help="only these sources (as the make lines name them)")
    args, cc_flags = parser.parse_known_args(argv if argv is not None else sys.argv[1:])
    cc_flags = [flag for flag in cc_flags if flag != "--"]
    if not (args.dist and args.pin_bin):
        parser.error("--dist and --pin-bin are required")
    args.no_backend_ir, args.backend = False, False
    Path(args.work).mkdir(parents=True, exist_ok=True)
    os.chdir(args.make_dir)
    modules = [m for m in compile_lines(args.make_dir, args.make_target) if not args.only or m[0] in args.only]
    with ThreadPoolExecutor(args.jobs) as pool:
        results = list(pool.map(lambda m: one_module(args, m[0], m[1], cc_flags), modules))
    done = [deltas for deltas, _ in results if deltas is not None]
    failed = [(m[0], note) for m, (deltas, note) in zip(modules, results) if deltas is None]
    audit = Counter()
    for deltas, checks in results:
        if deltas is not None and isinstance(checks, Counter):
            audit.update({re.sub(r" \(of \d+\)", "", key): value for key, value in checks.items()})
    rows = ranked(merge(done), ptd.kinds_by_pass(args.registry))
    print(f"{len(done)} of {len(modules)} modules; failed: {[name for name, _ in failed]}")
    print("audit: " + ("; ".join(f"{key}: {value}" for key, value in sorted(audit.items()) if value) or "ok"))
    print(f"{'pass':30}{'pin':>9}{'ours':>9}{'deficit':>9}{'funcs':>7}  registry")
    for deficit, name, pin, ours, worse, kind in rows[: args.top]:
        print(f"{name:30}{pin:>+9}{ours:>+9}{deficit:>+9}{worse:>7}  {kind}")
    print(f"net deficit over all passes (the final IR gap of the functions in both outputs): {sum(row[0] for row in rows):+d}")
    print("deficit by registry kind (positive deficits): " + ", ".join(f"{k} {v}" for k, v in by_kind(rows).most_common()))
    print("ours ahead of the pin: " + ", ".join(f"{n} {d}" for d, n, *_ in sorted(rows)[:5] if d < 0))


if __name__ == "__main__":
    main()
