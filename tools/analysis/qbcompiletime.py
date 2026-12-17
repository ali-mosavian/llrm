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


# What every column may differ in: the language-standard spelling and the driver's own target and header words. The words only
# gcc takes are named by the caller (`gcc_only`), from qbbars' table, not listed here.
DRIVER_WORDS = ("-std=", "-D__cdecl=", "--target=", "-target", "-nostdinc")


def flag_set(cmd):
    """The flags of a compile line: not the driver, the `-o` pair, the source, the driver words or the header paths that
    follow `-isystem`/`-idirafter`."""
    out, skip = set(), False
    for word in cmd[1:]:
        if skip:
            skip = False
        elif word in ("-o", "-isystem", "-idirafter"):
            skip = True
        elif not word.startswith(DRIVER_WORDS) and not word.endswith(".c"):
            out.add(word)
    return out


def check_parity(cmds, level, own, gcc_only=()):
    """The three compile lines must measure the same work: each is a plain `-c` at `-LEVEL` (no `-fsyntax-only`, no
    cache wrapper), carries the module's own -D/-I/-isystem words (`own`), and has the flags of ours except, on gcc's line, the
    words in `gcc_only`; any other difference is named."""
    for name, cmd in cmds.items():
        if "-c" not in cmd or f"-{level}" not in cmd:
            sys.exit(f"qbcompiletime: {name} is not a `-c` at -{level}: {cmd[:6]}")
        if "-fsyntax-only" in cmd or "-S" in cmd or "-E" in cmd or "ccache" in os.path.basename(cmd[0]):
            sys.exit(f"qbcompiletime: {name} is not a full compile: {cmd[:6]}")
    ours = flag_set(cmds["ours"])
    for name, cmd in cmds.items():
        theirs = flag_set(cmd) - (set(gcc_only) if name == "gcc" else set())
        if theirs != ours:
            sys.exit(f"qbcompiletime: {name} differs from ours in {sorted(theirs ^ ours)}")
    if any(not set(own) <= set(cmd) for cmd in cmds.values()):
        sys.exit("qbcompiletime: a compile line lacks the module's own -D/-I/-isystem words")


def summary(rows, has_clang=True):
    """The totals line of `rows` = [(module, [ours, gcc, clang])]."""
    ours = sum(r[0] for _, r in rows)
    best = sum(min(r[1:]) for _, r in rows)
    dearer = sorted(((r[0] / min(r[1:]), m) for m, r in rows if r[0] > min(r[1:])), reverse=True)
    clang = sum(r[2] for _, r in rows) if has_clang else "-"
    worst = f"{dearer[0][1]} {dearer[0][0]:.3f}" if dearer else "-"
    return (f"total ours {ours} gcc {sum(r[1] for _, r in rows)} clang {clang} sum(best) {best} ratio {ours / best:.4f} "
            f"modules {len(rows)} dearer {len(dearer)} worst {worst}")


def measure(cmds, envs, cwd, again, count=instrs):
    """The counts [ours, gcc, (clang), (ours again)] of one module, or `Refused` holding the columns that could not compile it:
    that module has no row and `measured` names it."""
    row, refused = [], []
    for name, cmd in cmds.items():
        try:
            row.append(count(cmd, envs.get(name), cwd))
        except SystemExit:
            refused.append(name)
    if refused:
        return Refused(refused)
    if again:
        row.append(count(cmds["ours"], envs.get("ours"), cwd))
    return row


class Refused(list):
    """The columns that refused a module."""


def measured(rows):
    """(rows that have counts, the lines naming the modules left out); no module measured at all ends the run: that is a broken
    setup, not a refusal."""
    kept = [(m, r) for m, r in rows if not isinstance(r, Refused)]
    left = [f"qbcompiletime: {m} left out: refused by {', '.join(r)}" for m, r in rows if isinstance(r, Refused)]
    if not kept:
        sys.exit("qbcompiletime: every module was refused:\n" + "\n".join(left))
    return kept, left


def main():
    arch, level, dist = sys.argv[1:4]
    again = "--aa" in sys.argv[4:]  # ours twice: the noise of the instrument
    check_only = "--check-parity" in sys.argv[4:]  # the command lines only: nothing is compiled or counted
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import qbbars as Q  # noqa: E402  (reads sys.argv[1:4] and the env; runs nothing at import)

    import external_flags  # noqa: E402

    # the words qbbars gives gcc alone: its table's `gcc_cc` and external_flags' padding word (gcc 15 and later)
    gcc_only = [*Q.R["gcc_cc"], external_flags.ZERO_INIT_PADDING]

    def one(mod):
        src, own = mod
        with tempfile.TemporaryDirectory(dir=Q.b) as t:
            ours_env = {"LLRM_CC_TARGET": Q.tgt, **({"LLRM_LLC": f"{Q.D}/{Q.R['llc']}"} if Q.R["llc"] else {})}
            cmds = {"ours": [f"{Q.D}/llrm-cc", *own, *Q.CF, "-c", src, "-o", f"{t}/o.o"],
                    "gcc": [Q.GCC, *own, *Q.GCC_CF, "-c", src, "-o", f"{t}/g.o"]}
            if Q.CLANG:
                cmds["clang"] = [Q.CLANG, *Q.R["clang"], *Q.clang_headers(), *own, *Q.CF, "-c", src, "-o", f"{t}/c.o"]
            check_parity(cmds, level, own, gcc_only)
            if check_only:
                return src, []
            return src, measure(cmds, {"ours": ours_env}, Q.T, again)

    if check_only:
        lines = [one(mod) for mod in Q.product_modules()]
        print(f"parity holds on {len(lines)} command lines of {len(lines)} modules at {arch} -{level}")
        return
    with ThreadPoolExecutor(3) as pool:
        rows = list(pool.map(one, Q.product_modules()))
    rows, left = measured(rows)
    print("\n".join(left), file=sys.stderr)
    for src, row in rows:
        print(src, *row)
    if again:
        spread = max(abs(r[-1] - r[0]) / r[0] for _, r in rows)
        print(f"A/A ours twice over {len(rows)} modules: largest difference {spread:.6f}")
        rows = [(m, r[:-1]) for m, r in rows]
    print(summary(rows, bool(Q.CLANG)))


if __name__ == "__main__":
    main()
