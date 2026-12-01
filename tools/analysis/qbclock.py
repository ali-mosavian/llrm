#!/usr/bin/env python3
"""QuickrBasic host-build clock harness: every column (ours, gcc, clang) is compiled with `tools/external_flags.py`'s set.

  qbclock.py build ARCH LEVEL VARIANT DIST SRC OUT   copy SRC to OUT and make build/hostperf/basic (VARIANT ours|gcc|clang; ARCH m32|m64|arm64)
  qbclock.py bench OUT_PREFIX...                      perf stat each OUT_PREFIX-{ours,gcc,clang}/build/hostperf/basic over tools/bench/*.bas, then the module drivers (qbdrivers.py)
  qbclock.py count EXE PROG                           guest instructions of an arm64 EXE on PROG (qemu-aarch64, one instruction per block)
  qbclock.py table ARCH LEVEL DIST SRC OUT_PREFIX     the bytes table (qbbars.py) with the linked images of OUT_PREFIX-{ours,gcc,clang} and their link line's module set
  qbclock.py cc ARGS...                               the make's HOST_CC (env QBV, QBA, QBDIST, PIN_BIN)

A module llrm-cc refuses fails the build: there is no gcc fallback, so a refused module cannot read as 'unchanged'.
The m32 column is an i486 everywhere (-march=i486): gcc defaults to i686 and clang to pentium4, which have cmov and SSE2.
"""

import glob
import math
import os
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import qbdrivers  # noqa: E402
import qbrow  # noqa: E402
import stamp  # noqa: E402
from external_flags import flags as external_flags  # noqa: E402

# The bar compiler: baselines name gcc-15 (15.2); plain `gcc` is the distro's 13.4, which does not inline what 15 does (QB arrays.bas ran 2.6x the cycles).
GCC = os.environ.get("QB_GCC", "gcc-15")
ARM64_GCC = os.environ.get("QB_ARM64_GCC", "aarch64-linux-gnu-gcc-15")
# The perf build (no EXEC_COUNT counters, no -g): what the clock bars measure; `build/host` is the -O1 test build.
BUILD_TARGET = "build/hostperf/basic"
MULTIARCH = ("-isystem", "/usr/include/x86_64-linux-gnu")


def gcc_major(gcc=GCC):
    try:
        return int(subprocess.run([gcc, "-dumpversion"], capture_output=True, text=True).stdout.split(".")[0])
    except (ValueError, OSError):
        return None


def bar_flags(arch, major=None):
    """The flags every column's compile line carries, after the make's own."""
    if arch == "arm64":
        return [*external_flags("arm64", ("-fPIE",), major)]
    reloc, cpu = (("-fPIE",), ()) if arch == "m64" else (("-fno-pic", "-fno-pie"), ("-march=i486",))
    return [f"-{arch}", *cpu, *(MULTIARCH if arch == "m32" else ()), *external_flags("x86", reloc, major)]


def clang_arm64_headers(clang, sysroot):
    """The pin's clang on the arm64-glibc row: its own headers, the cross glibc last (`-idirafter`) so the project's `-isystem` wins."""
    resource = subprocess.run([clang, "-print-resource-dir"], capture_output=True, text=True).stdout.strip()
    return ["--target=aarch64-linux-gnu", "-nostdinc", "-isystem", resource + "/include", "-idirafter", sysroot + "/usr/aarch64-linux-gnu/include"]


def refuse_cc(message):
    print(message, file=sys.stderr)
    return 1


def cc(argv, env=os.environ):
    arch, variant, dist, pin = env["QBA"], env["QBV"], env["QBDIST"], env.get("PIN_BIN", "")
    if "-c" in argv:
        # The product's perf build appends its own -O2 and -g: the level under test replaces them.
        argv = [one for one in argv if not (one == "-g" or one.startswith(("-O", "-W")))] + [f"-{env['QBL']}", "-w"]
    arm64 = arch == "arm64"
    gcc = ARM64_GCC if arm64 else GCC
    if "-c" not in argv:
        # arm64 runs under qemu-user: static, so no guest sysroot is needed at run time.
        return subprocess.call([gcc, "-static", *argv, "-latomic"] if arm64 else [gcc, f"-{arch}", "-no-pie", *argv, "-latomic"])
    if variant == "gcc":
        args = ["-std=c2x" if one == "-std=c23" else one for one in argv]
        # gcc -m32 -std=c2x rejects pfpu.c's `constexpr` doubles under x87 excess precision: the same flag the old column used.
        fast = ["-fexcess-precision=fast"] if arch == "m32" else []
        return subprocess.call([gcc, *args, *bar_flags(arch, gcc_major(gcc)), *fast, "-D__cdecl="])
    if variant == "clang":
        clang = os.path.join(pin, "clang")
        head = clang_arm64_headers(clang, env["LLRM_ARM64_SYSROOT"]) if arm64 else []
        return subprocess.call([clang, *head, *argv, *bar_flags(arch)])
    drop, kept = False, []
    for one in argv:
        if drop:
            drop = False
        elif one in ("-MF", "-MT"):
            drop = True
        elif one not in ("-MMD", "-MP"):
            kept.append(one)
    target = TARGETS[arch]
    ours = dict(env, LLRM_CC_TARGET=target)
    if not arm64:  # the arm64 llc is the one beside llrm-cc
        ours["LLRM_LLC"] = os.path.join(dist, "llrm-llc")
    made = subprocess.run([os.path.join(dist, "llrm-cc"), *kept, *bar_flags(arch), "-w"], env=ours, capture_output=True, text=True)
    if made.returncode:
        return refuse_cc(f"llrm-cc refused {kept[-1]}: {made.stderr.strip()[:300]}")
    return 0


TARGETS = {"m64": "x86_64-linux", "m32": "x86_32-linux", "arm64": "arm64-glibc"}


def copy_tree(src, out):
    """A writable copy of `src` at `out`: the QB tree may be read-only (a handoff or checked-out one), and the build writes make.log and the objects into its copy. copytree kept the
    modes: make.log was refused (PermissionError) on a 0555 tree and no linked image was built."""
    make_writable(out)  # a leftover copy of an earlier run is as read-only as its source was
    shutil.rmtree(out, ignore_errors=True)
    shutil.copytree(src, out, copy_function=shutil.copyfile)
    make_writable(out)


def make_writable(path):
    for root, dirs, files in os.walk(path):
        for name in [root, *(os.path.join(root, one) for one in dirs + files)]:
            if not os.path.islink(name):
                os.chmod(name, os.stat(name).st_mode | 0o200 | (0o100 if os.path.isdir(name) else 0))


def build(arch, level, variant, dist, src, out):
    if variant == "ours":
        stamp.require_named(dist)  # the commit LLRM_EXPECT_SHA names, built clean
        qbrow.require_hosted(os.path.join(dist, "llrm-cc"), TARGETS[arch], {} if arch == "arm64" else {"LLRM_LLC": os.path.join(dist, "llrm-llc")})
    copy_tree(src, out)
    wrapper = os.path.join(os.path.dirname(os.path.abspath(__file__)), "qbcc")
    env = dict(os.environ, QBA=arch, QBV=variant, QBDIST=dist, QBL=level)
    made = subprocess.run(
        ["make", "-j6", "-k", BUILD_TARGET, f"HOST_CC={wrapper}"],
        cwd=out,
        env=env,
        capture_output=True,
        text=True,
    )
    open(os.path.join(out, "make.log"), "w").write(made.stdout + made.stderr)
    ok = os.path.exists(os.path.join(out, BUILD_TARGET)) and made.returncode == 0
    print(f"{arch}-{level}-{variant}: {'built' if ok else 'FAILED (see make.log: a refused module fails the build)'}")
    return 0 if ok else 1


def count(exe, prog, cwd="."):
    """Guest instructions executed by an arm64 `exe prog` under qemu-user: one instruction per translation block, one log line per block."""
    run = subprocess.Popen(
        ["qemu-aarch64", "-one-insn-per-tb", "-d", "exec,nochain", "-D", "/dev/stdout", exe, prog],
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        cwd=cwd,
    )
    mark, total, tail = b"Trace 0: ", 0, b""
    while chunk := run.stdout.read(1 << 22):
        data = tail + chunk
        total += data.count(mark)
        tail = data[-(len(mark) - 1) :]
    run.wait()
    return total


MIN_RUNS = 20  # a per-program cycle cell needs this many runs: strings.bas at Os ran 86-92M cycles in one run layout and 121.5M in the other
BIMODAL = 0.10  # a run range over this share of the median marks the cell bimodal


def measure(exe, prog, cwd, runs=MIN_RUNS):
    """([cycles per run], [instructions per run]): `runs` single runs, not perf's mean of five, so the layout modes show."""
    cycles, instructions = [], []
    for _ in range(runs):
        run = subprocess.run(["perf", "stat", "-x,", "-e", "instructions:u,cycles:u", exe, prog], capture_output=True, text=True, cwd=cwd, timeout=300)
        got = {}
        for line in run.stderr.splitlines():
            part = line.split(",")
            if len(part) > 3 and part[2] in ("instructions:u", "cycles:u"):
                try:
                    got[part[2]] = float(part[0])
                except ValueError:
                    pass
        if got.get("cycles:u") and got.get("instructions:u"):
            cycles.append(got["cycles:u"])
            instructions.append(got["instructions:u"])
    return cycles, instructions


def median(values):
    ordered = sorted(values)
    middle = len(ordered) // 2
    return ordered[middle] if len(ordered) % 2 else (ordered[middle - 1] + ordered[middle]) / 2


def cycle_cell(runs):
    """{runs, median, range, bimodal} of one program's cycle counts; bimodal when the run range exceeds BIMODAL of the median."""
    mid = median(runs)
    spread = max(runs) - min(runs)
    return {"runs": len(runs), "median": mid, "range": spread, "bimodal": spread > BIMODAL * mid}


def cell_text(cell):
    return f"median {cell['median']:.0f} over {cell['runs']} runs" + (f", bimodal (range {cell['range'] / cell['median'] * 100:.0f}% of the median)" if cell["bimodal"] else "")


def ratio_text(name, ours, other):
    """`name ours/other cycles RATIO (cells)` from the medians, or `no per-program ratio` when either side has fewer than MIN_RUNS runs."""
    if min(len(ours), len(other)) < MIN_RUNS:
        return f"{name}: no per-program ratio ({len(ours)} runs ours, {len(other)} runs other; {MIN_RUNS} needed)"
    a, b = cycle_cell(ours), cycle_cell(other)
    return f"{name}: cycles ours/other {a['median'] / b['median']:.3f} (ours {cell_text(a)}; other {cell_text(b)})"


def geomean_of_medians(rows):
    """(geomean of the cycle ratios of medians, programs used) over {name: (ours runs, other runs)}; a program with fewer than MIN_RUNS runs on a side is left out."""
    ratios = [median(a) / median(b) for a, b in rows.values() if min(len(a), len(b)) >= MIN_RUNS]
    return (math.exp(sum(math.log(r) for r in ratios) / len(ratios)) if ratios else None), len(ratios)


def table_env(arch, src, prefix, environ=os.environ, level=""):
    """The environment qbbars.py reads the linked columns from: the images `build` made (ours, gcc, and clang where the arch has one) and the make target they link, so the
    table never ships with the linked column empty."""
    variants = ("ours", "gcc") if arch.startswith("m68k") else ("ours", "gcc", "clang")
    images = ",".join(f"{v}={prefix}-{v}/{BUILD_TARGET}" for v in variants)
    trial = {"QB_TRIAL_COST": "1"} if arch == "m64" and level == "Os" else {}  # COMBINER-OS-TRIAL's compile-cost bar
    return {**environ, "QB_TREE": src, "QB_LINKED_IMAGES": images, "QB_LINK_TARGET": BUILD_TARGET, **trial}


def table(arch, level, dist, src, prefix):
    qbbars = os.path.join(os.path.dirname(os.path.abspath(__file__)), "qbbars.py")
    return subprocess.run([sys.executable, qbbars, arch, level, dist], env=table_env(arch, src, prefix, level=level)).returncode


def bench(prefixes):
    for prefix in prefixes:
        rows = {}
        for prog in sorted(glob.glob(f"{prefix}-gcc/tools/bench/*.bas")):
            row = {}
            for variant in ("ours", "gcc", "clang"):
                scratch = tempfile.mkdtemp()
                try:
                    row[variant] = measure(f"{prefix}-{variant}/{BUILD_TARGET}", prog, scratch)
                finally:
                    shutil.rmtree(scratch, ignore_errors=True)
            rows[os.path.basename(prog)] = row
            for other in ("gcc", "clang"):
                print(prefix, ratio_text(os.path.basename(prog), row["ours"][0], row[other][0]), flush=True)
        for other in ("gcc", "clang"):
            cycles, used = geomean_of_medians({name: (r["ours"][0], r[other][0]) for name, r in rows.items()})
            pairs = [(median(r["ours"][1]), median(r[other][1])) for r in rows.values() if r["ours"][1] and r[other][1]]
            if pairs:  # instructions:u stays the headline: it does not move with the run layout
                insns = math.exp(sum(math.log(a / b) for a, b in pairs) / len(pairs))
                print(prefix, f"GEOMEAN ours/{other}: instructions {insns:.4f} over {len(pairs)} programs; cycles {'%.4f' % cycles if cycles else 'n/a'} (medians) over {used} programs with >= {MIN_RUNS} runs")
        for line in qbdrivers.lines(prefix, [v for v in ("ours", "gcc", "clang") if os.path.isdir(f"{prefix}-{v}")], measure, ratio_text):
            print(prefix, line, flush=True)
    return 0


if __name__ == "__main__":
    command, rest = sys.argv[1], sys.argv[2:]
    sys.exit({"cc": lambda: cc(rest), "build": lambda: build(*rest), "bench": lambda: bench(rest), "count": lambda: print(count(*rest)) or 0, "table": lambda: table(*rest)}[command]())
