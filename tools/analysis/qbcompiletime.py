#!/usr/bin/env python3
"""QB_TREE=<QB checkout> qbcompiletime.py ARCH LEVEL DIST: what compiling the QB product costs, per module and in total.

One compile of each module the product build compiles (`make -n -B`, as `qbbars.py`: its flags, -D/-I/-isystem and env), by ours
(DIST/llrm-cc, the whole compile with its children), gcc and the pin's clang, each measured as `perf stat -e instructions:u` of
that one compile (children included). Prints `module ours gcc clang`, then the totals, ours over the sum of the per-module best,
the modules where ours is dearer than the best, and the dearest. The one definition every target's table uses."""
import os
import subprocess
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor


def instrs(cmd, env=None, cwd=None):
    """User-space instructions of one run of `cmd` and its children; a tool that is missing or fails ends the run (a count of a
    failed compile is a few million, not a measurement)."""
    try:
        done = subprocess.run(["perf", "stat", "-x,", "-e", "instructions:u", *cmd], capture_output=True, text=True, cwd=cwd,
                              env={**os.environ, **(env or {})})
    except OSError as why:
        sys.exit(f"qbcompiletime: cannot run perf: {why}")
    if done.returncode:
        sys.exit(f"qbcompiletime: {' '.join(cmd[:3])} failed ({done.returncode}): {done.stderr[-300:]}")
    return next(int(line.split(",")[0]) for line in done.stderr.splitlines() if ",instructions" in line)


def summary(rows, has_clang=True):
    """The totals line of `rows` = [(module, [ours, gcc, clang])]."""
    ours = sum(r[0] for _, r in rows)
    best = sum(min(r[1:]) for _, r in rows)
    dearer = sorted(((r[0] / min(r[1:]), m) for m, r in rows if r[0] > min(r[1:])), reverse=True)
    clang = sum(r[2] for _, r in rows) if has_clang else "-"
    worst = f"{dearer[0][1]} {dearer[0][0]:.3f}" if dearer else "-"
    return (f"total ours {ours} gcc {sum(r[1] for _, r in rows)} clang {clang} sum(best) {best} ratio {ours / best:.4f} "
            f"modules {len(rows)} dearer {len(dearer)} worst {worst}")


def main():
    arch, level, dist = sys.argv[1:4]
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import qbbars as Q  # noqa: E402  (reads sys.argv[1:4] and the env; runs nothing at import)

    def one(mod):
        src, own = mod
        with tempfile.TemporaryDirectory(dir=Q.b) as t:
            ours_env = {"LLRM_CC_TARGET": Q.tgt, **({"LLRM_LLC": f"{Q.D}/{Q.R['llc']}"} if Q.R["llc"] else {})}
            row = [instrs([f"{Q.D}/llrm-cc", *own, *Q.CF, "-c", src, "-o", f"{t}/o.o"], ours_env, Q.T),
                   instrs([Q.GCC, *own, *Q.GCC_CF, "-c", src, "-o", f"{t}/g.o"], cwd=Q.T)]
            if Q.CLANG:
                row.append(instrs([Q.CLANG, *Q.R["clang"], *Q.clang_headers(), *own, *Q.CF, "-c", src, "-o", f"{t}/c.o"], cwd=Q.T))
            return src, row

    with ThreadPoolExecutor(3) as pool:
        rows = list(pool.map(one, Q.product_modules()))
    for src, row in rows:
        print(src, *row)
    print(summary(rows, bool(Q.CLANG)))


if __name__ == "__main__":
    main()
