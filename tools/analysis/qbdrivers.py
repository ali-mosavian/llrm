"""Module drivers: QB modules no bench program executes, timed through a driver of their own.

The host build has no audio device, so PLAY never reaches the synthesizer: src/plat/synth/synth.c ran 0 instructions in all
14 bench programs. A driver row names the module, the functions the driver must reach and the driver source. The driver is
compiled once by one fixed compiler and linked against each column's object of the module from the same build as the bars,
so only the module under test varies. Before any clock, every column's output must be the same and every entry must run.
"""

import hashlib
import os
import re
import subprocess
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
DRIVERS = (
    {"module": "src/plat/synth/synth.c", "entries": ("voice", "voices", "render"), "driver": "qbdrivers/synth.c", "args": ("3",)},
)
# The driver's one compiler, per the module object's machine (readelf): a column's own compiler would vary the driver too.
# m32 objects are -fno-pic, so the driver links -no-pie like qbclock's m32 link.
FIXED = {"Advanced Micro Devices X86-64": ("gcc-15", []), "Intel 80386": ("gcc-15", ["-m32", "-march=i486", "-fno-pie", "-no-pie"])}


def module_object(prefix, variant, module):
    """The column's object of `module`, from its bar build (qbclock.py build): build/hostperf/obj/<path under src>.o."""
    return os.path.join(f"{prefix}-{variant}", "build/hostperf/obj", module.removeprefix("src/").removesuffix(".c") + ".o")


def machine(obj, run=subprocess.run):
    found = re.search(r"Machine:\s+(.+)", run(["readelf", "-h", obj], capture_output=True, text=True).stdout)
    return found[1].strip() if found else "?"


def link(row, tree, obj, work, name, run=subprocess.run):
    """The driver linked against one column's module object, as WORK/NAME; the driver object is compiled once per work dir."""
    cc, flags = FIXED[machine(obj, run)]
    driver = os.path.join(work, "driver.o")
    if not os.path.exists(driver):
        run([cc, "-std=c2x", "-O2", *flags, f"-I{tree}/src", "-c", os.path.join(HERE, row["driver"]), "-o", driver], check=True)
    exe = os.path.join(work, name)
    run([cc, *flags, driver, obj, "-o", exe], check=True)
    return exe


def entry_counts(annotated, entries):
    """Instructions of each entry in `callgrind_annotate` text; a gcc clone (`voice.part.0`, `.isra.0`) counts as its function."""
    counts = dict.fromkeys(entries, 0)
    for line in annotated.splitlines():
        found = re.match(r"\s*([\d,]+)\s.*?:(\S+?)\s", line)
        if found:
            name = found[2].split(".")[0]
            if name in counts:
                counts[name] += int(found[1].replace(",", ""))
    return counts


def reached(exe, args, entries, run=subprocess.run):
    """{entry: instructions} of one run under callgrind. `--threshold=100`: the default lists only the functions making 99% of the total, so a small entry read 0."""
    with tempfile.TemporaryDirectory() as work:
        out = os.path.join(work, "cg")
        run(["valgrind", "--tool=callgrind", f"--callgrind-out-file={out}", exe, *args], capture_output=True, check=True)
        return entry_counts(run(["callgrind_annotate", "--threshold=100", out], capture_output=True, text=True).stdout, entries)


def refusal(outputs, counts):
    """Why a driver row is not timed, or "": columns that print different output, or an entry a column never ran."""
    if len(set(outputs.values())) > 1:
        return "outputs differ: " + ", ".join(f"{v} {h[:12]}" for v, h in outputs.items())
    unreached = sorted({f"{v}:{e}" for v, c in counts.items() for e, n in c.items() if not n})
    return f"entries not reached: {' '.join(unreached)}" if unreached else ""


def check(row, tree, prefix, variants, work, run=subprocess.run):
    """(exes, why): the linked driver of each column, and "" when it may be timed."""
    exes = {v: link(row, tree, module_object(prefix, v, row["module"]), work, v, run) for v in variants}
    outputs = {v: hashlib.md5(run([exe, *row["args"]], capture_output=True, check=True).stdout).hexdigest() for v, exe in exes.items()}
    return exes, refusal(outputs, {v: reached(exe, row["args"], row["entries"], run) for v, exe in exes.items()})


def lines(prefix, variants, measure, ratio_text, run=subprocess.run):
    """The table's `module drivers` rows for one bar build (OUT_PREFIX): kept out of the bench programs' geomean."""
    out = []
    for row in DRIVERS:
        name = os.path.basename(row["module"])
        with tempfile.TemporaryDirectory() as work:
            try:
                exes, why = check(row, f"{prefix}-gcc", prefix, variants, work, run)
            except (subprocess.CalledProcessError, OSError, KeyError) as error:
                exes, why = {}, f"not built: {error}"
            if why:
                out.append(f"module drivers (not in the geomean): {name}: refused: {why}")
                continue
            runs = {v: cycles for v, (cycles, _) in measure(exes, row["args"][0], work).items()}
            out += [f"module drivers (not in the geomean): {ratio_text(name, runs['ours'], runs[other]).replace('ours/other', f'ours/{other}')}" for other in variants if other != "ours"]
    return out
