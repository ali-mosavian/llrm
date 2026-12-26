#!/usr/bin/env python3
"""ours (llrm-cc 6502-sim65) over the same programs and instrument; gcc 6502 column over tests/run/c programs: run.py CC1 LEVEL OUT.tsv [names]. Same corpus as ~/scratch/z80-gcc-progs/run.py. Program output = the longs it report()s, logged to RAM and
dumped as stdout bytes at exit (one run, correctness); clocks = sim65 -c of a second run that skips the dump; bytes = CODE+RODATA+DATA of the program object and the helper-library
members the link pulls (map file), not the driver or cc65's startup."""
import sys, re, os, json, tempfile, shutil, subprocess
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor
HERE = Path(__file__).resolve().parent
# OURS_CPU=65c02: the 65C02 target and cc65 target
CPU = os.environ.get("OURS_CPU", "6502")
# the flag verifier (`flagcheck`): a compile where a flag is cleared before its reader fails, not runs wrong
os.environ.setdefault("LLRM_6502_CHECK_FLAGS", "1")
SIM = "sim" + CPU
GC = os.environ.get("GCC_COLUMNS", os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "gcc-columns"))
OVERLAY = HERE / "overlay"  # what must differ from the repo corpus (the empty program the floor is read from)
CORPUS = Path(os.environ.get("OURS_CORPUS", HERE.parents[1] / "tests" / "run" / "c"))
def default_programs():
    """The programs measured when none is named: the corpus ones for this CPU (corpus_targets.programs), no list kept beside it."""
    return corpus_targets.programs(f"{CPU}-sim65", CORPUS, listed_only=True)
def src_of(name):
    return OVERLAY / f"{name}.c" if (OVERLAY / f"{name}.c").exists() else CORPUS / f"{name}.c"
# the ours column is a linked program, as llvm-mos's is (--gc-sections): functions main does not reach are not in it (OURS_WHOLE_PROGRAM=0: the object of the file)
WHOLE = [] if os.environ.get("OURS_WHOLE_PROGRAM") == "0" else ["-fwhole-program"]
ZP = 26
LOG = 0xF000
EXTRA = os.environ.get("G6_EXTRA", "").split()
TYPES = [f"-D__{n}_TYPE__={t}" for n, t in (("INT8", "signed char"), ("UINT8", "unsigned char"), ("INT16", "short"), ("UINT16", "unsigned short"), ("INT32", "long"), ("UINT32", "unsigned long"), ("INT64", "long long"), ("UINT64", "unsigned long long"))]
INSNS = os.environ.get("SIM65_INSNS", os.path.expanduser("~/scratch/cc65-v2.19-src/sim65-insns"))
PADS = [int(x) for x in os.environ.get("OURS_PADS", os.environ.get("OURS_PAD", "0")).split(",")]
PAD = PADS[0]
if len(PADS) > 1 and max(PADS) - min(PADS) < 64:
    # sim65 charges a cycle per page crossing, which moves with the code's address: pads within a few bytes of
    # each other see one layout (wide_shift_by_one: 607,141 at pads 0..16 and 619,097 at 200, 2026-11-08)
    sys.exit(f"OURS_PADS={PADS}: the pads span {max(PADS) - min(PADS)} bytes; they must span 64 or more to sample page crossings")
# the runtime (mos_rt.s) of the tree under test: there is no default, a stale one hid 8 link failures and could skew an A/B
if not os.environ.get("OURS_RT"):
    sys.exit("ours_cr: OURS_RT is not set: name the mos_rt.s of the tree under test (one per side of an A/B)")
if not os.path.isfile(os.environ["OURS_RT"]):
    sys.exit(f"ours_cr: OURS_RT={os.environ['OURS_RT']} is not a file")
RT = open(os.environ["OURS_RT"]).read()
def reachable_runtime(text):
    """Port of tests/common/pipeline.rs reachable_runtime: routines are the top-level labels of mos_rt.s; one is reached when another's text names it."""
    blocks = []; bss = ""; in_bss = False; pending = ""; macros = ""; in_macro = False
    for line in RT.splitlines():
        if line.startswith(".macro"): in_macro = True
        if in_macro:
            macros += line + "\n"; in_macro = not line.startswith(".endmacro"); continue
        if line.startswith('.segment "BSS"'): in_bss = True
        if in_bss:
            bss += line + "\n"
            if line.startswith('.segment "CODE"'): in_bss = False
            continue
        label = line.split(":")[0] if ":" in line and re.fullmatch(r"[A-Za-z_]\w*", line.split(":")[0]) else None
        if label: blocks.append([label, pending]); pending = ""
        if blocks and (label or not line.startswith(".export")):
            blocks[-1][1] += line + "\n"
        if line.startswith(".export"): pending += line + "\n"
    by = {n: i for i, (n, _) in enumerate(blocks)}
    # a name in a comment is not a reference (the Rust port reads code only)
    toks = lambda t: [by[x] for line in t.splitlines() for x in re.split(r"[^A-Za-z0-9_]", line.split(";")[0]) if x in by]
    want = [False] * len(blocks); q = list(toks(text))
    while q:
        i = q.pop()
        if not want[i]:
            want[i] = True; q += [j for j in toks(blocks[i][1]) if j != i]
    out = "".join(b for (n, b), w in zip(blocks, want) if w)
    if out and ("__sa" in out or "__ra" in out or "__sa" in text or "__ra" in text): out += bss + ".export __sa, __ra, __st, __sr, __sg\n"
    return macros + out if out else out
def driver():
    s = ".export _main\n.import main\n.import _putchar\n.export report\nlp = $70\nptr = $72\n" + "".join(f"rc{i} = ${0x80 + i:X}\n" for i in range(6))
    s += """.segment "CODE"
_main:
  lda #0
  sta rc0
  sta lp
  lda #$F0
  sta rc1
  lda #$%02X
  sta lp+1
  jsr main
.ifdef DUMP
  lda #0
  sta ptr
  lda #$%02X
  sta ptr+1
d1:
  lda ptr
  cmp lp
  bne d2
  lda ptr+1
  cmp lp+1
  beq d3
d2:
  ldy #0
  lda (ptr),y
  ldx #0
  jsr _putchar
  inc ptr
  bne d1
  inc ptr+1
  jmp d1
d3:
  lda #10
  ldx #0
  jsr _putchar
.endif
  lda #0
  jmp $FFF9
report:
  ldy #0
  sta (lp),y
  iny
  txa
  sta (lp),y
  iny
  lda rc2
  sta (lp),y
  iny
  lda rc3
  sta (lp),y
  lda lp
  clc
  adc #4
  sta lp
  bcc r1
  inc lp+1
r1:
  rts
""" % (LOG >> 8, LOG >> 8)
    # a dist from before the A:X convention reads the first word from rc2
    return s if os.environ.get("OURS_ABI") != "cells" else s.replace('  sta (lp),y\n  iny\n  txa\n  sta (lp),y\n  iny\n  lda rc2\n  sta (lp),y\n  iny\n  lda rc3\n  sta (lp),y\n', '  lda rc2\n  sta (lp),y\n  iny\n  lda rc3\n  sta (lp),y\n  iny\n  lda rc4\n  sta (lp),y\n  iny\n  lda rc5\n  sta (lp),y\n')
def sh(cmd, cwd, timeout=300, text=True):
    return subprocess.run(cmd, cwd=cwd, capture_output=True, text=text, timeout=timeout)
def expected(p):
    t = p.read_text().split()
    return [int(x) for x in t] if all(re.fullmatch(r"-?\d+", x) for x in t) else None
# The runtime archive (tools/6502/mkrt.py): the product's link, ld65 pulls the members, the scratch cells (`__sa`, `__st`, `__sr`) in zero
# page where the platform row says `scratch_zero_page`. The default builds it from OURS_RT; OURS_RTLIB=FILE names one; OURS_RTLIB=bss is the
# harness's old paste of the runtime with the scratch in BSS (absolute operands): a program nobody ships. Every 6502 table and glue number
# measured that link until 2026-11-30.
RTLIB = os.environ.get("OURS_RTLIB")
if RTLIB == "bss":
    RTLIB = None
elif RTLIB:
    RTLIB = str(Path(RTLIB).resolve())
def bytes_of(mapfile, objs=()):
    tot = 0; cur = None
    for l in open(mapfile).read().split("Segment list:")[0].splitlines():
        if l.endswith(":") and not l.startswith(" "):
            cur = l[:-1]
        elif cur and re.match(r"\s+(CODE|RODATA|DATA|ALIGNED|ALIGNEDRO)\s", l) and (cur in ("f.o", *objs) or (RTLIB and cur.startswith(RTLIB + "("))):
            tot += int(re.search(r"Size=([0-9A-F]+)", l).group(1), 16)
    return tot
def bss_bytes(mapfile):
    """Bytes of the image's BSS, from the map's segment list."""
    m = re.search(r"^BSS\s+[0-9A-F]+\s+[0-9A-F]+\s+([0-9A-F]+)", open(mapfile).read().split("Segment list:")[1], re.M)
    return int(m.group(1), 16) if m else 0
def run_cycles(binary, cwd):
    return int(re.search(rb"(\d+) cycles", sh(["sim65", "-c", "-x", "4000000000", binary], cwd, timeout=120, text=False).stdout).group(1))
ZERO_CLOCKS = {}
def zero_clocks(n, work):
    """What crt0's zerobss costs for `n` bytes of BSS (12-15 clocks a byte): the empty program with that BSS against the one with none.
    sim65 starts with unzeroed memory, so the program needs the zeroing; mos-sim, which the llvm-mos bar runs in, starts zeroed and
    charges nothing. The clocks of a program are net of it (long_double_constant_store O3 read x4.01, ~1,450 of 3,930 clocks were
    the zeroing; 2026-11-22). OURS_ZEROBSS=1: the raw clocks."""
    if n == 0 or os.environ.get("OURS_ZEROBSS"):
        return 0
    if n not in ZERO_CLOCKS:
        w = Path(tempfile.mkdtemp(prefix="zero-", dir=work))
        (w / "d.s").write_text(driver())
        cycles = []
        for size in (0, n):
            (w / "f.s").write_text(".export main\nmain: rts\nrc0=$80\nrc1=$81\nrc2=$82\nrc3=$83\nrc4=$84\nrc5=$85\n" + (f'.segment "BSS"\nb: .res {size}\n' if size else ""))
            k = sh(["cl65", "-t", SIM, "-o", "x.bin", "d.s", "f.s"], w); assert k.returncode == 0, k.stderr
            cycles.append(run_cycles("x.bin", w))
        shutil.rmtree(w, True)
        ZERO_CLOCKS[n] = cycles[1] - cycles[0]
    return ZERO_CLOCKS[n]
def net_cycles(w):
    """The clocks of the image linked in `w` (x.bin, x.map), net of the zeroing of its BSS."""
    return run_cycles("x.bin", w) - zero_clocks(bss_bytes(w / "x.map"), w.parent)
def base_members(work):
    w = Path(tempfile.mkdtemp(prefix="base-", dir=work)); (w / "d.s").write_text(driver()); (w / "f.s").write_text(".export main\nmain: rts\nrc0=$80\nrc1=$81\nrc2=$82\nrc3=$83\nrc4=$84\nrc5=$85\n")
    k = sh(["cl65", "-t", SIM, "--asm-define", "DUMP", "-m", "x.map", "-o", "x.bin", "d.s", "f.s"], w); assert k.returncode == 0, k.stderr
    return set(re.findall(SIM + r"\.lib\((\w+)\.o\)", (w / "x.map").read_text()))
def split_output(stdout):
    """sim65 prints "<n> cycles" straight after the program's output; the driver ends its dump with a newline so a last byte that is an ASCII digit is not read as part of n."""
    m = re.search(rb"\n(\d+) cycles\n$", stdout)
    return (stdout[:m.start()], int(m.group(1))) if m else (None, None)

sys.path.insert(0, str(HERE))
import crlib, mkrt
sys.path.insert(0, str(HERE.parent))
import corpus_targets
from flagset import CORPUS_COMMON, program_flags
RTDIR = Path(os.environ.get("RT_DIR", HERE.parents[1] / "runtime" / "compiler-rt"))
def resolve(w, asm_text, cc, flags):  # asm_text(mods) = the program, plus the runtime routines the program and the modules name
    """Add the compiler-rt member of every symbol the link leaves unresolved, until it links."""
    objs = []; have = set(); mods = ""; index = crlib.index(RTDIR)
    for _ in range(12):
        (w / "f.s").write_text(".autoimport +\n" + asm_text(mods))
        k = sh(["cl65", "-t", SIM, "-m", "x.map", "-o", "x.bin", "-C", "f.cfg", "d.s", "f.s", *objs], w)
        if k.returncode == 0: return objs, None
        und = sorted(set(re.findall(r"Unresolved external '(\w+)'", k.stderr)))
        new = {index[u] for u in und if u in index} - have
        if not new: return objs, " ".join(und) or k.stderr[-100:]
        for file in sorted(new):  # set order follows PYTHONHASHSEED and moves code across pages
            stem = file.replace("/", "_")[:-2]
            text = crlib.member(RTDIR, cc, file, flags)
            have.add(file); (w / (stem + ".s")).write_text(".autoimport +\n" + text); mods += text
            a = sh(["ca65", "-t", SIM, "-I", str(RTDIR / "config/6502"), "-o", stem + ".o", stem + ".s"], w)
            if a.returncode: return objs, "ca65 " + stem + ": " + a.stderr[-150:]
            objs.append(stem + ".o")
    return objs, "no fixpoint"
def one(job):
    path, level, lib = job
    name = path.stem
    if not path.with_suffix(".out").exists():
        return name, "NO-OUT", "no .out beside the source: a helper, not a program (counted, not measured)"
    listed = corpus_targets.tags(path.read_text())  # only an explicit `// targets:` line: the 6502 corpus measures -m32 and DOS-marked programs on purpose
    if listed is not None and not corpus_targets.applies("6502-sim65", "// targets: " + " ".join(listed) + "\n"):
        return name, "N/A", "n/a, targets: " + " ".join(listed)
    w = Path(tempfile.mkdtemp(prefix=f"o6-{name}-", dir=WORK))
    want = expected(corpus_targets.expected_output(path, f"{CPU}-sim65"))  # NAME.6502.out / NAME.65c02.out where the 16-bit int changes the answer
    (w / "d.s").write_text(driver())
    flag = {"O0": "-O0", "O1": "-O1", "O2": "-O2", "O3": "-O3", "Os": "-Os"}[level]
    try:
        c = sh([OURS, f"--target={CPU}-sim65", flag, "-S", "-w", *CORPUS_COMMON, *WHOLE, *program_flags(path), "-I", str(HERE / "inc"), str(path), "-o", "o.s"], w, timeout=300)
    except subprocess.TimeoutExpired:
        return name, "SLOW", "llrm-cc over 300 s"
    if c.returncode:
        why = [l for l in c.stderr.splitlines() if "rror" in l or "panick" in l]
        return name, "REFUSED", (why or [c.stderr[-100:]])[0][:140]
    asm = (w / "o.s").read_text()
    (w / "f.cfg").write_text(mkrt.config([asm]))
    modtext = ""
    if RTLIB:
        objs, why = [RTLIB], None
    else:
        (w / "f.s").write_text(".autoimport +\n" + (f'.segment "CODE"\n.res {PAD}\n' if PAD else "") + asm + reachable_runtime(asm))
        objs, why = resolve(w, lambda mods: (f'.segment "CODE"\n.res {PAD}\n' if PAD else '') + asm + reachable_runtime(asm + mods), OURS, [flag])
        if why: return name, "LINK", why[:140]
        modtext = "".join((w / o.replace('.o', '.s')).read_text() for o in objs)
    runtime = (lambda text: "") if RTLIB else reachable_runtime
    if RTLIB:
        (w / "f.s").write_text(".autoimport +\n" + (f'.segment "CODE"\n.res {PAD}\n' if PAD else "") + asm)
    out = []
    for dump in (True, False):
        k = sh(["cl65", "-t", SIM, *(["--asm-define", "DUMP"] if dump else []), "-m", "x.map", "-o", "x.bin", "-C", "f.cfg", "d.s", "f.s", *objs], w)
        if k.returncode:
            und = sorted(set(re.findall(r"Unresolved external '(\w+)'", k.stderr)))
            return name, "LINK", (" ".join(und) or k.stderr[-100:])[:140]
        alien = set(re.findall(SIM + r"\.lib\((\w+)\.o\)", (w / "x.map").read_text())) - BASE
        if alien:
            return name, "ALIEN", "links the cc65 library: " + ",".join(sorted(alien))
        try:
            r = sh(["sim65", "-c", "-x", "4000000000", "x.bin"], w, timeout=120, text=False)
        except subprocess.TimeoutExpired:
            return name, "HALT", "no halt in 120 s"
        out.append(r)
    r = out[0]; body, _ = split_output(r.stdout)
    if r.returncode or body is None:
        return name, "HALT", f"exit {r.returncode}"
    got = [int.from_bytes(body[i:i + 4], "little", signed=True) for i in range(0, len(body), 4)]
    if got != want:
        return name, "WRONG", f"got {got[:3]} want {want[:3]}" + (f" first diff at {next(i for i in range(min(len(got), len(want))) if got[i] != want[i])}: {got[next(i for i in range(min(len(got), len(want))) if got[i] != want[i])]} want {want[next(i for i in range(min(len(got), len(want))) if got[i] != want[i])]}" if any(a != b for a, b in zip(got, want)) else f" length {len(got)} v {len(want)}")
    cycles = [int(re.search(rb"(\d+) cycles", out[1].stdout).group(1))]
    # sim65 adds a cycle per page-crossing branch or indexed access: one layout
    # is not the program's clocks. Mean over the other paddings of code.
    for pad in PADS[1:]:
        (w / "f.s").write_text(".autoimport +\n" + f'.segment "CODE"\n.res {pad}\n' + asm + runtime(asm + modtext))
        k = sh(["cl65", "-t", SIM, "-m", "x.map", "-o", "x.bin", "-C", "f.cfg", "d.s", "f.s", *objs], w)
        if k.returncode:
            return name, "LINK", k.stderr[-100:]
        r = sh(["sim65", "-c", "-x", "4000000000", "x.bin"], w, timeout=120, text=False)
        cycles.append(int(re.search(rb"(\d+) cycles", r.stdout).group(1)))
    # executed instructions and bytes of the first layout (the padding is not the program's bytes)
    (w / "f.s").write_text(".autoimport +\n" + (f'.segment "CODE"\n.res {PADS[0]}\n' if PADS[0] else "") + asm + runtime(asm + modtext))
    sh(["cl65", "-t", SIM, "-m", "x.map", "-o", "x.bin", "-C", "f.cfg", "d.s", "f.s", *objs], w)
    nb = bytes_of(w / "x.map", objs)
    zero = zero_clocks(bss_bytes(w / "x.map"), WORK)
    cycles = [c - zero for c in cycles]
    # the instruction count needs cc65's instrumented sim65; a tree without it measures bytes and clocks
    ins = sh([INSNS, "-c", "-x", "4000000000", "x.bin"], w, timeout=300, text=False) if os.path.exists(INSNS) else None
    m = re.search(rb"(\d+) instructions", ins.stdout + ins.stderr) if ins else None
    shutil.rmtree(w, True)
    return name, "PASS", {"bytes": nb, "clks": round(sum(cycles) / len(cycles)), "insns": int(m.group(1)) if m else None, "layouts": cycles}
if __name__ == "__main__":
    OURS, level, out = sys.argv[1:4]; names = sys.argv[4:]
    WORK = tempfile.mkdtemp(prefix="o6progs-"); lib = None
    import atexit, signal; signal.signal(signal.SIGTERM, lambda *_: sys.exit(143)); atexit.register(shutil.rmtree, WORK, True)  # one work directory per run, gone at exit (516 left in /tmp ran it out of inodes, 2026-11-10)
    if os.environ.get("OURS_RTLIB") is None and os.path.exists(OURS):
        RTLIB = str(Path(WORK, "rt.a"))
        built = subprocess.run([sys.executable, str(HERE / "mkrt.py"), OURS, RTLIB, str(Path(WORK, "rt-work")), f"--rt={os.environ['OURS_RT']}", f"--target={CPU}-sim65", f"--level={level[1:]}"], capture_output=True, text=True)
        if built.returncode: sys.exit(f"ours_cr: the product runtime did not build: {built.stderr[-300:]}")
    BASE = base_members(WORK)
    srcs = [src_of(n) for n in (names or default_programs())]
    with ThreadPoolExecutor(4) as pool: res = list(pool.map(one, [(s, level, lib) for s in srcs]))
    json.dump(res, open(out + ".json", "w"), indent=1)
    open(out, "w").write("".join(f"{n}\tours\t{d['bytes']}\t{d['clks']}\n" for n, v, d in res if v == "PASS"))
    import collections; print(collections.Counter(v for _, v, _ in res))
