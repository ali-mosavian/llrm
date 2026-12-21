#!/usr/bin/env python3
"""QuickrBasic host-build clock harness: every column (ours, gcc, clang) is compiled with `tools/external_flags.py`'s set.

  qbclock.py build [--detclock] ARCH LEVEL VARIANT DIST SRC OUT
                                                      copy SRC to OUT and make build/hostperf/basic (VARIANT ours|gcc|clang; ARCH m32|m64|arm64);
                                                      --detclock: the execution-count build. Links the fixed clock (execcount) and
                                                      qbsimclock.c, which runs QB on its simulated clock: no tick thread
  qbclock.py bench OUT_PREFIX...                      perf stat each OUT_PREFIX-{ours,gcc,clang}/build/hostperf/basic over tools/bench/*.bas, then the module drivers (qbdrivers.py)
  qbclock.py bench --instructions OUT_PREFIX...       instructions:u only, ours against the per-program best column: no quiet core needed (x86 O1-O3 judge)
  qbclock.py count EXE PROG                           guest instructions of an arm64 EXE on PROG (qemu-aarch64, one instruction per block)
                                                      count, count-ab and bench --instructions refuse an arm64 exe without the fixed clock
                                                      (build --detclock); --accept-real-clock-noise counts it anyway
  qbclock.py count-ab EXE_A EXE_B PROG                the same for two builds, copied into one directory and run from one cwd: an A/B (pair form: A counted three times)
  qbclock.py count-ab --set EXE_A EXE_B [EXE_C...] PROG  set form: A at its own path and at a copy (the noise), every other build once; `set (A×2, B, C)`
  qbclock.py table ARCH LEVEL DIST SRC OUT_PREFIX     the bytes table (qbbars.py) with the linked images of OUT_PREFIX-{ours,gcc,clang} and their link line's module set
  qbclock.py symsets REF_OUT OUT                      the unit objects of two builds must define the same global symbols: a differing unit is named and its bytes or instructions are not comparable (rc 1)
  qbclock.py cc ARGS...                               the make's HOST_CC (env QBV, QBA, QBDIST, PIN_BIN)

A module llrm-cc refuses fails the build: there is no gcc fallback, so a refused module cannot read as 'unchanged'.
The clang column is the pin's clang: set PIN_BIN to its bin directory (an unset one is refused); check `readelf -p .comment OBJ` says the pin's `24.0.0git d1106deb71cc`.
The m32 column is an i486 everywhere (-march=i486): gcc defaults to i686 and clang to pentium4, which have cmov and SSE2.
"""

import glob
import math
import os
import shutil
import subprocess
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import execcount  # noqa: E402
import qbdrivers  # noqa: E402
import qbrow  # noqa: E402
import symbolset  # noqa: E402
import stamp  # noqa: E402
from bar_compilers import ARM64_GCC, GCC, gcc_major  # noqa: E402,F401  (the bar compilers: one resolver, `bar_compilers`)
from external_flags import flags as external_flags  # noqa: E402

# The perf build (no EXEC_COUNT counters, no -g): what the clock bars measure; `build/host` is the -O1 test build.
BUILD_TARGET = "build/hostperf/basic"
MULTIARCH = ("-isystem", "/usr/include/x86_64-linux-gnu")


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


def counted(cmd, env, run=subprocess.call):
    """`run(cmd)`, and where QBCLOCK_COUNT names a directory, under `perf stat -e instructions:u` (the compiler and every process it starts:
    gcc's cc1 and as, llrm-cc's llc) twice, the second to a scratch object: `<unit>.<variant>.{a,b}.csv`, the A/A being a over b."""
    where = env.get("QBCLOCK_COUNT")
    if not where or "-o" not in cmd:
        return run(cmd)
    at = cmd.index("-o") + 1
    unit = cmd[at].replace(os.sep, "__")  # the path: app/console.o and plat/host/console.o are two units
    stat = ["perf", "stat", "-x,", "-e", "instructions:u", "-o"]
    first = run([*stat, f"{where}/{unit}.{env['QBV']}.a.csv", "--", *cmd])
    with tempfile.TemporaryDirectory() as scratch:
        again = [*cmd[:at], os.path.join(scratch, unit), *cmd[at + 1:]]
        run([*stat, f"{where}/{unit}.{env['QBV']}.b.csv", "--", *again])
    return first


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
        # gcc -m32 -std=c2x rejects a QB module's `constexpr` doubles under x87 excess precision: the same flag the old column used.
        fast = ["-fexcess-precision=fast"] if arch == "m32" else []
        return counted([gcc, *args, *bar_flags(arch, gcc_major(gcc)), *fast, "-D__cdecl="], env)
    if variant == "clang":
        # An unset PIN_BIN made `clang` the PATH's (system clang 20.1.8): a column that read as the pin and was not.
        if not pin:
            return refuse_cc("PIN_BIN is unset: the clang column is the pin's clang, set it to the pin's bin directory")
        clang = os.path.join(pin, "clang")
        head = clang_arm64_headers(clang, env["LLRM_ARM64_SYSROOT"]) if arm64 else []
        return counted([clang, *head, *argv, *bar_flags(arch)], env)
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
    made = counted(
        [os.path.join(dist, "llrm-cc"), *kept, *bar_flags(arch), "-w"],
        ours,
        lambda cmd: subprocess.run(cmd, env=ours, capture_output=True, text=True),
    )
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


# The one compiler per arch that builds the fixed clock every column links: only the QB objects differ between columns.
SIMCLOCK_SRC = Path(__file__).with_name("qbsimclock.c")
DETCLOCK_CC = {"m32": [GCC, "-m32"], "m64": [GCC], "arm64": [ARM64_GCC]}


def build(arch, level, variant, dist, src, out, detclock=False):
    if variant == "ours":
        stamp.require_named(dist)  # the commit LLRM_EXPECT_SHA names, built clean
        qbrow.require_hosted(os.path.join(dist, "llrm-cc"), TARGETS[arch], {} if arch == "arm64" else {"LLRM_LLC": os.path.join(dist, "llrm-llc")})
    copy_tree(src, out)
    wrapper = os.path.join(os.path.dirname(os.path.abspath(__file__)), "qbcc")
    env = dict(os.environ, QBA=arch, QBV=variant, QBDIST=dist, QBL=level)
    link = []
    if detclock:
        shared = Path(out).resolve().parent
        obj = execcount.detclock_object(DETCLOCK_CC[arch], shared / f"detclock-{arch}.o")
        simulated = execcount.object_once(DETCLOCK_CC[arch], SIMCLOCK_SRC, shared / f"qbsimclock-{arch}.o")
        link = [f"HOST_DL=-ldl {simulated} {' '.join(execcount.detclock_link_args(obj))}"]
    made = subprocess.run(
        ["make", "-j6", "-k", BUILD_TARGET, f"HOST_CC={wrapper}", *link],
        cwd=out,
        env=env,
        capture_output=True,
        text=True,
    )
    open(os.path.join(out, "make.log"), "w").write(made.stdout + made.stderr)
    ok = os.path.exists(os.path.join(out, BUILD_TARGET)) and made.returncode == 0
    if ok and detclock and (found := execcount.unwrapped_time_sources(glob.glob(os.path.join(out, "build/hostperf/obj/**/*.o"), recursive=True))):
        os.remove(os.path.join(out, BUILD_TARGET))  # no image that would read as on the fixed clock
        print(f"{arch}-{level}-{variant}: REFUSED: calls {sorted(found)}, which the fixed clock does not cover")
        return 1
    print(f"{arch}-{level}-{variant}: {'built' if ok else 'FAILED (see make.log: a refused module fails the build)'}")
    return 0 if ok else 1


def program_stdin(prog, cwd="."):
    """The bytes a program reads: its sibling `.in`, else none. An empty stdin stopped every corpus game with a `.in` at its first
    prompt (01_aceyducey 728,619 instructions against 1,045,878 fed; ftball ours/gcc +1.1% against +2.8%). Every column gets the same bytes."""
    path = (Path(cwd) / prog).with_suffix(".in")
    return path.read_bytes() if path.is_file() else b""


def count(exe, prog, cwd="."):
    """Guest instructions executed by an arm64 `exe prog` under qemu-user (`execcount.count`). One side alone: an A/B
    is `count_ab`, never two of these from two build directories (the QB runtime reads its directory)."""
    return execcount.count(("qemu-aarch64",), execcount.Run(Path(exe).resolve(), (prog,), Path(cwd), program_stdin(prog, cwd)))


def count_ab(exe_a, exe_b, prog, cwd="."):
    """(a, b, a again) for `exe_a prog` and `exe_b prog`, all copied into one directory and run from `cwd`: an A/B and
    the A/A that is its noise."""
    with tempfile.TemporaryDirectory(prefix="qbclock-ab-") as tmp:
        a, b, again = (execcount.Run(one, (prog,), Path(cwd), program_stdin(prog, cwd)) for one in execcount.staged([Path(exe_a), Path(exe_b), Path(exe_a)], Path(tmp)))
        first, second = execcount.count_pair(("qemu-aarch64",), a, b)
        return first, second, execcount.count_pair(("qemu-aarch64",), a, again)[1]


def count_set(exe_a, others, prog, cwd="."):
    """(a, [each other], a at a copy): A at its own path and at a copy, each other build once, all staged into one
    directory and run from `cwd`; `execcount.count_set` refuses sides that start differently."""
    with tempfile.TemporaryDirectory(prefix="qbclock-set-") as tmp:
        runs = [execcount.Run(one, (prog,), Path(cwd), program_stdin(prog, cwd)) for one in execcount.staged([Path(exe_a), *map(Path, others), Path(exe_a)], Path(tmp))]
        counts = execcount.count_set(("qemu-aarch64",), runs)
        return counts[0], counts[1:-1], counts[-1]


def set_line(a, others, again, conditions=execcount.CONDITIONS):
    """`a b c b/a c/a noise`, then its conditions and its form, `set (A×2, B, C)`: a ratio within the A/A noise reads as a tie."""
    noise = execcount.spread(a, again)
    ratios = " ".join(f"{o / a:.5f}{' tie' if abs(o / a - 1) <= noise else ''}" for o in others)
    names = ", ".join(["A×2", *"BCDEFGH"[: len(others)]])
    return f"{a} {' '.join(map(str, others))} {ratios} noise {noise:.5f} ({conditions}) set ({names})"


def ab_line(a, b, again, conditions=execcount.CONDITIONS):
    """`a b b/a noise`, then its conditions: a ratio within the A/A noise reads as a tie."""
    ratio, noise = b / a, execcount.spread(a, again)
    return f"{a} {b} {ratio:.5f} noise {noise:.5f}{' tie' if abs(ratio - 1) <= noise else ''} ({conditions}) pair"


def count_ab_command(rest):
    """`count-ab EXE_A EXE_B PROG` (pair) or `count-ab --set EXE_A EXE_B [EXE_C...] PROG` (set); prints the line.
    An exe without the fixed clock is refused unless `--accept-real-clock-noise`."""
    accept = execcount.ACCEPT_REAL_CLOCK in rest
    rest = [a for a in rest if a != execcount.ACCEPT_REAL_CLOCK]
    exes = rest[1:-1] if rest[:1] == ["--set"] else rest[:-1]
    try:
        execcount.require_fixed_clock(exes, accept)
    except execcount.Refused as refused:
        print(f"qbclock: {refused}", file=sys.stderr)
        return 2
    if rest[:1] == ["--set"]:
        exes, prog = rest[1:-1], rest[-1]
        print(set_line(*count_set(exes[0], exes[1:], prog), execcount.conditions(exes[0])))
    else:
        print(ab_line(*count_ab(*rest), execcount.conditions(rest[0])))
    return 0


def count_command(rest):
    """`count EXE PROG`: the guest instructions of one exe on the fixed clock (or `--accept-real-clock-noise`)."""
    accept = execcount.ACCEPT_REAL_CLOCK in rest
    rest = [a for a in rest if a != execcount.ACCEPT_REAL_CLOCK]
    try:
        execcount.require_fixed_clock(rest[:1], accept)
    except execcount.Refused as refused:
        print(f"qbclock: {refused}", file=sys.stderr)
        return 2
    print(count(*rest))
    return 0


def column_conditions(exes):
    """The conditions every column ran under; columns that differ in clock are refused, not compared."""
    seen = {execcount.conditions(exe) for exe in exes.values()}
    if len(seen) != 1:
        raise SystemExit(f"qbclock: the columns were linked on different clocks: {sorted(seen)}")
    return seen.pop()


MIN_RUNS = 20  # a per-program cycle cell needs this many runs: strings.bas at Os ran 86-92M cycles in one run layout and 121.5M in the other
BIMODAL = 0.10  # a run range over this share of the min marks the cell bimodal
QUIET = 0.05  # a cpu busier than this share of a sample window is not quiet
SAMPLE = 0.2  # seconds of /proc/stat per quiet check
PATIENCE = 400  # quiet checks (SAMPLE each) per program before it is refused


def cpu_list(text):
    """[cpus] of a sysfs list such as `0-7,16-23`."""
    out = []
    for part in text.strip().split(","):
        low, _, high = part.partition("-")
        out += range(int(low), int(high or low) + 1)
    return out


def topology(sysfs="/sys/devices/system/cpu"):
    """(candidates, siblings): the cpus sharing cpu 0's L3 (one cache size for every run) and each cpu's SMT siblings."""
    def read(path):
        with open(os.path.join(sysfs, path)) as handle:
            return handle.read()

    candidates = cpu_list(read("cpu0/cache/index3/shared_cpu_list"))
    return candidates, {cpu: [one for one in cpu_list(read(f"cpu{cpu}/topology/thread_siblings_list")) if one != cpu] for cpu in candidates}


def busy_times(stat_text):
    """{cpu: (busy, total)} jiffies of /proc/stat."""
    out = {}
    for line in stat_text.splitlines():
        name, *fields = line.split()
        if name.startswith("cpu") and name[3:].isdigit():
            ticks = [int(one) for one in fields]
            out[int(name[3:])] = (sum(ticks) - ticks[3] - ticks[4], sum(ticks))
    return out


def read_stat():
    with open("/proc/stat") as handle:
        return handle.read()


def shares(before, after):
    """{cpu: busy share} between two /proc/stat texts."""
    then, now = busy_times(before), busy_times(after)
    out = {}
    for cpu, (busy, total) in now.items():
        spent = total - then[cpu][1]
        out[cpu] = (busy - then[cpu][0]) / spent if spent else 1.0
    return out


def quiet_core(candidates, siblings, stat=read_stat, wait=time.sleep):
    """A candidate cpu that, with every SMT sibling, was busy under QUIET of a SAMPLE window, or None: a busy sibling took a QB bench program at m64 O3 from 121M cycles to 290-383M."""
    before = stat()
    wait(SAMPLE)
    share = shares(before, stat())
    return next((cpu for cpu in candidates if all(share[one] < QUIET for one in [cpu, *siblings[cpu]])), None)


def run_once(exe, prog, cwd, cpu):
    """(cycles, instructions) of one run of `exe prog` pinned to `cpu`, or None when perf read neither."""
    run = subprocess.run([*execcount.NO_ASLR, "taskset", "-c", str(cpu), "perf", "stat", "-x,", "-e", "instructions:u,cycles:u", exe, prog], capture_output=True, text=True, cwd=cwd, timeout=execcount.cap(()))
    got = {}
    for line in run.stderr.splitlines():
        part = line.split(",")
        if len(part) > 3 and part[2] in ("instructions:u", "cycles:u"):
            try:
                got[part[2]] = float(part[0])
            except ValueError:
                pass
    return (got["cycles:u"], got["instructions:u"]) if got.get("cycles:u") and got.get("instructions:u") else None


def measure(exes, prog, cwd, runs=MIN_RUNS, topo=None, stat=read_stat, wait=time.sleep, once=run_once):
    """{column: ([cycles per run], [instructions per run])}: `runs` rounds, each running every column once on one quiet core, so a side never owns the
    quiet rounds. A round whose sibling turned busy while it ran is run again: the check before it cannot see a job that starts during it."""
    candidates, siblings = topo or topology()
    out = {name: ([], []) for name in exes}
    done = tries = 0
    while done < runs:
        if tries == PATIENCE:
            raise SystemExit(f"qbclock: no cpu with a quiet SMT sibling in {PATIENCE} checks; refusing to time {os.path.basename(prog)}")
        tries += 1
        cpu = quiet_core(candidates, siblings, stat, wait)
        if cpu is None:
            continue
        before = stat()
        got = {name: once(exe, prog, cwd, cpu) for name, exe in exes.items()}
        share = shares(before, stat())
        if any(share[one] >= QUIET for one in siblings[cpu]):
            continue
        for name, one in got.items():
            if not one:
                raise SystemExit(f"qbclock: perf read no cycles from {exes[name]} {prog}; refusing to print a program with no runs")
            out[name][0].append(one[0])
            out[name][1].append(one[1])
        done += 1
    return out


def median(values):
    ordered = sorted(values)
    middle = len(ordered) // 2
    return ordered[middle] if len(ordered) % 2 else (ordered[middle - 1] + ordered[middle]) / 2


def cycle_cell(runs):
    """{runs, min, median, range, bimodal} of one program's cycle counts; the min is the run nothing else on the core slowed, bimodal when the range exceeds BIMODAL of it."""
    low = min(runs)
    spread = max(runs) - low
    return {"runs": len(runs), "min": low, "median": median(runs), "range": spread, "bimodal": spread > BIMODAL * low}


def cell_text(cell):
    return f"min {cell['min']:.0f}, median {cell['median']:.0f} over {cell['runs']} runs" + (f", bimodal (range {cell['range'] / cell['min'] * 100:.0f}% of the min)" if cell["bimodal"] else "")


def ratio_text(name, ours, other, insns=None):
    """`name ours/other cycles RATIO (cells)` from the mins, the medians' ratio second, or `no per-program ratio` when either side has fewer than MIN_RUNS runs."""
    if min(len(ours), len(other)) < MIN_RUNS:
        return f"{name}: no per-program ratio ({len(ours)} runs ours, {len(other)} runs other; {MIN_RUNS} needed)"
    a, b = cycle_cell(ours), cycle_cell(other)
    counted = f", instructions {median(insns[0]) / median(insns[1]):.3f}" if insns and insns[0] and insns[1] else ""
    return f"{name}: cycles ours/other {a['min'] / b['min']:.3f} (median {a['median'] / b['median']:.3f}){counted} (ours {cell_text(a)}; other {cell_text(b)})"


def geomean_of_mins(rows, pick=min):
    """(geomean of the cycle ratios of `pick`, programs used) over {name: (ours runs, other runs)}; a program with fewer than MIN_RUNS runs on a side is left out."""
    ratios = [pick(a) / pick(b) for a, b in rows.values() if min(len(a), len(b)) >= MIN_RUNS]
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


INSN_RUNS = 3  # instructions:u moves by a few hundred per run, not with the core's neighbours


def launcher_of(prefix):
    """The guest launcher for the build at `prefix` (its basename starts with the arch, as `ARCH-LEVEL`): arm64 runs under qemu-user, one instruction per block; x86 runs natively under perf."""
    return ("qemu-aarch64",) if os.path.basename(prefix).startswith("arm64") else ()


def instructions_once(exe, prog, cwd, launcher=()):
    """instructions:u of one unpinned run of `exe prog`, main thread only (`execcount.count`); under `launcher` the guest instructions."""
    got = execcount.count(launcher, execcount.Run(Path(exe), (prog,), Path(cwd), program_stdin(prog, cwd)), timeout=execcount.cap(launcher))
    if got is None:
        raise SystemExit(f"qbclock: perf read no instructions from {exe} {prog}")
    return float(got)


def staged_columns(prefix, variants, into):
    """{column: its build's binary copied into `into`}: every column starts from one directory under a name of one
    length (`execcount.staged`); `ours`, `gcc` and `clang` paths differ in length, which moves a count."""
    return staged_exes({v: f"{prefix}-{v}/{BUILD_TARGET}" for v in variants}, into)


def staged_exes(exes, into):
    """{column: copy}: `exes` copied into `into` under names of one length (`execcount.staged`)."""
    copies = execcount.staged([Path(exe) for exe in exes.values()], Path(into))
    return {v: str(copy) for v, copy in zip(exes, copies)}


def present_columns(prefix):
    """(the columns whose build left an image, the columns whose build did not): a failed build leaves its directory behind and must not read as a column."""
    found = [(v, os.path.exists(f"{prefix}-{v}/{BUILD_TARGET}")) for v in ("ours", "gcc", "clang") if os.path.isdir(f"{prefix}-{v}")]
    return [v for v, ok in found if ok], [v for v, ok in found if not ok]


def instructions_bench(prefixes, accept=False):
    """Per program ours/best instructions:u (best: the fewer of the other columns, median of INSN_RUNS runs each), then the geomean, worse count and worst program."""
    for given in prefixes:
        prefix = os.path.abspath(given)
        variants, missing = present_columns(prefix)
        ratios = []
        if missing:
            print(given, f"COLUMN MISSING {missing}: its build left no image; the best column is over the others", flush=True)
        bins = tempfile.mkdtemp(prefix="qbclock-bins-")
        # `again` is ours under another name of the same length: the A/A whose spread is each program's noise.
        exes = staged_columns(prefix, variants, bins)
        exes["again"] = str(shutil.copy2(exes["ours"], Path(bins) / f"x{len(variants)}"))
        conditions = column_conditions(exes)
        if launcher_of(prefix):  # a guest count: the real clock moves it (a host perf count has its own floor)
            execcount.require_fixed_clock(list(exes.values()), accept)
        print(given, f"instructions:u; {conditions}", flush=True)
        for prog in sorted(glob.glob(f"{prefix}-gcc/tools/bench/*.bas")):
            with tempfile.TemporaryDirectory() as scratch:
                launcher = launcher_of(prefix)
                runs = 1 if launcher else INSN_RUNS  # a guest count on the fixed clock does not move: A/A is the `again` column
                names = [*variants, "again"]
                # Guest traces are one text line per instruction (about 30 min a column): count the columns at once. Host runs stay serial, they are timing-sensitive.
                name = os.path.basename(prog)
                try:
                    with ThreadPoolExecutor(len(names) if launcher else 1) as pool:
                        counts = list(pool.map(lambda v: median([instructions_once(exes[v], prog, scratch, launcher) for _ in range(runs)]), names))
                except execcount.NonTerminating:
                    print(given, f"{name}: UNMEASURED: timed out after {execcount.cap(launcher)} s", flush=True)
                    continue
                got = dict(zip(names, counts))
            best = min(variants[1:], key=got.get)
            ratio, noise = got["ours"] / got[best], execcount.spread(got["ours"], got["again"])
            ratios.append((ratio, name, abs(ratio - 1) <= noise))
            print(given, f"{name}: instructions ours/best({best}) {ratio:.4f} noise {noise:.5f}{' tie' if ratios[-1][2] else ''} (" + ", ".join(f"{v} {got[v] / 1e6:.2f}M" for v in variants) + ")", flush=True)
        if ratios:
            worst = max(ratios)
            geomean = math.exp(sum(math.log(r) for r, *_ in ratios) / len(ratios))
            worse = sum(r > 1 and not tie for r, _, tie in ratios)
            print(given, f"GEOMEAN ours/best instructions {geomean:.4f} over {len(ratios)} programs; worse {worse} beyond the A/A noise, ties {sum(t for *_, t in ratios)}; worst {worst[1]} {worst[0]:.3f} (instructions, cycles pending)", flush=True)
        shutil.rmtree(bins, ignore_errors=True)
    return 0


def bench(prefixes):
    if prefixes[:1] == ["--instructions"]:
        accept = execcount.ACCEPT_REAL_CLOCK in prefixes
        try:
            return instructions_bench([p for p in prefixes[1:] if p != execcount.ACCEPT_REAL_CLOCK], accept)
        except execcount.Refused as refused:
            print(f"qbclock: {refused}", file=sys.stderr)
            return 2
    for given in prefixes:
        prefix = os.path.abspath(given)  # the runs start in a scratch directory
        rows = {}
        variants = [v for v in ("ours", "gcc", "clang") if os.path.isdir(f"{prefix}-{v}")]
        bins = tempfile.mkdtemp(prefix="qbclock-bins-")
        exes = staged_columns(prefix, variants, bins)
        print(given, f"cycles:u; {column_conditions(exes)}", flush=True)
        for prog in sorted(glob.glob(f"{prefix}-gcc/tools/bench/*.bas")):
            scratch = tempfile.mkdtemp()
            try:
                row = measure(exes, prog, scratch)
            finally:
                shutil.rmtree(scratch, ignore_errors=True)
            rows[os.path.basename(prog)] = row
            for other in variants[1:]:
                print(given, ratio_text(os.path.basename(prog), row["ours"][0], row[other][0], (row["ours"][1], row[other][1])), flush=True)
        for other in variants[1:]:
            cycles, used = geomean_of_mins({name: (r["ours"][0], r[other][0]) for name, r in rows.items()})
            medians, _ = geomean_of_mins({name: (r["ours"][0], r[other][0]) for name, r in rows.items()}, median)
            pairs = [(median(r["ours"][1]), median(r[other][1])) for r in rows.values() if r["ours"][1] and r[other][1]]
            if pairs:
                insns = math.exp(sum(math.log(a / b) for a, b in pairs) / len(pairs))
                print(given, f"GEOMEAN ours/{other}: instructions {insns:.4f} over {len(pairs)} programs; cycles {'%.4f' % cycles if cycles else 'n/a'} (mins), {'%.4f' % medians if medians else 'n/a'} (medians) over {used} programs with >= {MIN_RUNS} runs")
        # a driver is linked as WORK/ours, WORK/gcc, WORK/clang: staged like the columns
        drivers = lambda exes, prog, cwd: measure(staged_exes(exes, Path(cwd) / "ab"), prog, cwd)
        for line in qbdrivers.lines(prefix, variants, drivers, ratio_text):
            print(given, line, flush=True)
    return 0


def symsets(ref_out, out):
    """0 when every unit object of OUT defines the globals REF_OUT's does; else the units that differ (or exist on one side only), named."""
    def objects(root):
        return {os.path.relpath(p, root): p for p in glob.glob(f"{root}/build/hostperf/**/*.o", recursive=True)}

    ref, var = objects(ref_out), objects(out)
    bad = [f"symbol set differs: {k}: only in {'REF_OUT' if k in ref else 'OUT'}" for k in sorted(set(ref) ^ set(var))]
    for k in sorted(set(ref) & set(var)):
        missing, extra = symbolset.differs(ref[k], var[k])
        if missing or extra:
            bad.append(symbolset.message(k, missing, extra))
    print("\n".join(bad) if bad else f"symbol sets equal on {len(ref)} units")
    return 1 if bad else 0


if __name__ == "__main__":
    command, rest = sys.argv[1], sys.argv[2:]
    sys.exit({"cc": lambda: cc(rest), "build": lambda: build(*[a for a in rest if a != "--detclock"], detclock="--detclock" in rest), "bench": lambda: bench(rest), "count": lambda: count_command(rest), "count-ab": lambda: count_ab_command(rest), "table": lambda: table(*rest), "symsets": lambda: symsets(*rest)}[command]())
