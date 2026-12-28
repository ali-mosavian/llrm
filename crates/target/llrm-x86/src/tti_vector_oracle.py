#!/usr/bin/env python3
"""The pinned opt's cost of the vector instructions a float loop is made of at x86-64 (`-mcpu=x86-64`: SSE2), per cost kind:
`python3 tti_vector_oracle.py` writes tti_vector_oracle.txt beside it, lines `kind op type cost` (a cast: `kind op dst src cost`),
after a header naming the opt. tti_vector.rs includes the file: the rows are the pin's `X86TTIImpl::getCastInstrCost`,
`getArithmeticInstrCost` and `getMemoryOpCost`, read off. LLVM_BIN (required) is the directory of the pinned opt."""
import os, re, subprocess, tempfile
HERE = os.path.dirname(os.path.abspath(__file__))
if "LLVM_BIN" not in os.environ:
    raise SystemExit("LLVM_BIN is not set: it names the directory of the pinned opt (a build of the pin)")
OPT = os.path.join(os.path.expanduser(os.environ["LLVM_BIN"]), "opt")
INTS = {"i8": 8, "i16": 16, "i32": 32, "i64": 64}
FLTS = {"float": 32, "double": 64}
LANES = [2, 4, 8, 16, 32]
MAX_BITS = 1024  # the widest vector the planner forms: 16 lanes of an i32 widened to i64 doubles that
KINDS = ["throughput", "latency", "code-size", "size-latency"]
TRIPLE = "x86_64-unknown-linux-gnu"
LAYOUT = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
casts = []
for n in LANES:
    for dn, db in {**INTS, **FLTS}.items():
        for sn, sb in {**INTS, **FLTS}.items():
            if max(db, sb) * n > MAX_BITS:
                continue
            di, si = dn in INTS, sn in INTS
            if di and si and db < sb: op = "trunc"
            elif di and si and db > sb: op = None
            elif not di and not si and db > sb: op = "fpext"
            elif not di and not si and db < sb: op = "fptrunc"
            else: op = None
            ops = [op] if op else []
            if di and si and db > sb: ops = ["zext", "sext"]
            if not si and di: ops = ["fptosi", "fptoui"]
            if si and not di: ops = ["sitofp", "uitofp"]
            if di != si and db == sb: ops = ops + ["bitcast"]
            for o in ops:
                casts.append((o, n, dn, sn))
others = []  # (text, (opname, type)) for each fp arithmetic and memory row
for n in LANES:
    for tn, tb in FLTS.items():
        if tb * n > MAX_BITS:
            continue
        ty = f"<{n} x {tn}>"
        for o in ("fadd", "fsub", "fmul", "fdiv"):
            others.append((f"{o} {ty} %a{{i}}, %a{{i}}", ty, (o, f"{n}x{tn}"), ty))
        others.append((f"fneg {ty} %a{{i}}", ty, ("fneg", f"{n}x{tn}"), ty))
        others.append((f"load {ty}, ptr %p, align {tb // 8}", ty, ("load", f"{n}x{tn}"), ty))
        others.append((f"store {ty} %a{{i}}, ptr %p, align {tb // 8}", ty, ("store", f"{n}x{tn}"), ty))
# A load or store of integer lanes whose count is no power of two (an interleave group's, or an epilogue's), or of the
# two bytes no SSE2 move takes at once:
# the pin walks it in pieces of 16, 8, 4, 2, 1 bytes and what it takes depends on the alignment, so each of the
# alignments the planner forms (the lane's up to a register's) is a row. Throughput only: another kind is `TCC_Basic`.
ODD_ALIGNS = [1, 2, 4, 8, 16]
ODD = set()
for tn, tb in INTS.items():
    for n in range(2, MAX_BITS // tb + 1):
        if n & (n - 1) == 0 and n * tb > 16:
            continue
        ty = f"<{n} x {tn}>"
        for al in ODD_ALIGNS:
            if al < tb // 8:
                continue
            others.append((f"load {ty}, ptr %p, align {al}", ty, ("load", f"{n}x{tn} align {al}"), ty))
            others.append((f"store {ty} %a{{i}}, ptr %p, align {al}", ty, ("store", f"{n}x{tn} align {al}"), ty))
            ODD.update([("load", f"{n}x{tn} align {al}"), ("store", f"{n}x{tn} align {al}")])
# An integer divide or remainder, per cost kind: by a splat constant (by a power of two, by its negation, and by another
# constant), by constants that differ by lane (all powers of two, all negated ones, or mixed: the operand info of the
# pin says only whether every lane is one), and by a variable. `X86TTIImpl::getArithmeticInstrCost` gives the splat
# constants a row of their own; the rest is the base model's, scalarized.
DIV_SPLAT = {"pow2": 8, "neg": -8, "const": 10}
DIV_LANES = {"lane-pow2": [2, 4, 8, 16, 32, 64], "lane-neg": [-2, -4, -8, -16, -32, -64], "lane": [3, 5, 7, 9, 11, 13, 15, 17]}
for n in LANES:
    for tn, tb in INTS.items():
        if (tb * n) % 128 or tb * n > MAX_BITS:
            continue
        ty = f"<{n} x {tn}>"
        for o in ("sdiv", "udiv", "srem", "urem"):
            for cls, value in DIV_SPLAT.items():
                splat = ", ".join([f"{tn} {value}"] * n)
                others.append((f"{o} {ty} %a{{i}}, <{splat}>", ty, (f"{o}-{cls}", f"{n}x{tn}"), ty))
            for cls, values in DIV_LANES.items():
                lanes = ", ".join(f"{tn} {values[k % len(values)]}" for k in range(n))
                others.append((f"{o} {ty} %a{{i}}, <{lanes}>", ty, (f"{o}-{cls}", f"{n}x{tn}"), ty))
            others.append((f"{o} {ty} %a{{i}}, %a{{i}}", ty, (f"{o}-var", f"{n}x{tn}"), ty))
# A mask extended to integer lanes (`zext <4 x i1>` of a float compare).
for n in LANES:
    for dn, db in INTS.items():
        if db * n > MAX_BITS:
            continue
        for o in ("zext", "sext"):
            casts.append((o, n, dn, "i1"))
# The lanes: an `insertelement` into a vector or into poison, an `extractelement`, at each constant index.
# Integer lanes of one register too, and of the narrower vectors that widen to one (`<2 x i32>`: the lanes of a splat
# or a counter, a store window's operand): the gather of a counter that feeds a convert, and of a splat.
for n in LANES:
    for tn, tb in {**FLTS, **INTS}.items():
        if tb * n > MAX_BITS or (tn in INTS and not 16 <= tb * n <= 128):
            continue
        ty = f"<{n} x {tn}>"
        one = "1.0" if tn in FLTS else f"%s{tb}"  # an integer lane from a register: a constant costs more
        for idx in range(n):
            others.append((f"insertelement {ty} %a{{i}}, {tn} {one}, i64 {idx}", ty, ("insert", f"{n}x{tn} {idx} vector"), ty))
            others.append((f"insertelement {ty} poison, {tn} {one}, i64 {idx}", ty, ("insert", f"{n}x{tn} {idx} poison"), ty))
            others.append((f"extractelement {ty} %a{{i}}, i64 {idx}", ty, ("extract", f"{n}x{tn} {idx}"), ty))
# The lanes of the integer vectors one register holds (what the 128-bit legalization of any wider or narrower one is
# priced by): an `insertelement` into a zero vector (`getScalarizationOverhead` of `BaseT` passes the null constant, not
# poison) and an `extractelement`, at each constant index.
for tn, tb, n in [(tn, tb, n) for tn, tb in INTS.items() for n in LANES if 16 <= tb * n <= 128]:
    ty = f"<{n} x {tn}>"
    for idx in range(n):
        others.append((f"insertelement {ty} zeroinitializer, {tn} 1, i64 {idx}", ty, ("insert", f"{n}x{tn} {idx} null"), ty))
        others.append((f"extractelement {ty} %a{{i}}, i64 {idx}", ty, ("extract", f"{n}x{tn} {idx}"), ty))
# A vector of pointers taken apart (the addresses of a scalarized access).
for n in LANES:
    if 64 * n > MAX_BITS:
        continue
    ty = f"<{n} x ptr>"
    for idx in range(n):
        others.append((f"extractelement {ty} %a{{i}}, i64 {idx}", ty, ("extract", f"{n}xptr {idx}"), ty))
# A compare of 64-bit lanes (SSE2 has no `pcmpgtq`: the pin prices the expansion) and the integer min and max of every
# lane width: `getCmpSelInstrCost` and `getIntrinsicInstrCosts` of `X86TTIImpl`.
DECLS = set()
for n in LANES:
    if 64 * n > MAX_BITS:
        continue
    ty = f"<{n} x i64>"
    for pred in ("eq", "ne", "sgt", "sge", "slt", "sle", "ugt", "uge", "ult", "ule"):
        others.append((f"icmp {pred} {ty} %a{{i}}, %a{{i}}", ty, (f"icmp-{pred}", f"{n}xi64"), ty))
        # The pin's `CmpWithConstant`: a constant second operand drops an expansion step.
        others.append((f"icmp {pred} {ty} %a{{i}}, zeroinitializer", ty, (f"icmp-{pred}-const", f"{n}xi64"), ty))
for n in LANES:
    for tn, tb in INTS.items():
        if tb * n > MAX_BITS:
            continue
        ty = f"<{n} x {tn}>"
        for o in ("smax", "smin", "umax", "umin"):
            DECLS.add(f"declare {ty} @llvm.{o}.v{n}{tn}({ty}, {ty})")
            others.append((f"call {ty} @llvm.{o}.v{n}{tn}({ty} %a{{i}}, {ty} %a{{i}})", ty, (o, f"{n}x{tn}"), ty))
lines, names = [], []
for i, (o, n, dn, sn) in enumerate(casts):
    lines.append(f"  %c{i} = {o} <{n} x {sn}> %a{i} to <{n} x {dn}>")
args = ", ".join([f"<{n} x {sn}> %a{i}" for i, (o, n, dn, sn) in enumerate(casts)] + [f"{t} %a{len(casts) + j}" for j, (_, t, _, _) in enumerate(others)] + ["ptr %p"] + [f"{t} %s{b}" for t, b in INTS.items()])
for j, (text, t, key, _) in enumerate(others):
    k = len(casts) + j
    body = text.format(i=k)
    lines.append(("  %r" + str(k) + " = " + body) if not body.startswith("store") else "  " + body)
ir = f'target datalayout = "{LAYOUT}"\ntarget triple = "{TRIPLE}"\ndefine void @f({args}) {{\n' + "\n".join(lines) + "\n  ret void\n}\n" + "\n".join(sorted(DECLS)) + "\n"
path = os.path.join(tempfile.mkdtemp(), "vc.ll")
open(path, "w").write(ir)
out = []
for kind in KINDS:
    r = subprocess.run([OPT, "-passes=print<cost-model>", "-disable-output", f"-mtriple={TRIPLE}", "-mcpu=x86-64", f"-cost-kind={kind}", path], capture_output=True, text=True)
    costs = [m.group(1) for m in re.finditer(r"Cost Model: Found an estimated cost of (\d+|Invalid) for instruction:", r.stderr)]
    assert len(costs) == len(casts) + len(others) + 1, (kind, len(costs), len(casts), len(others), r.stderr[:300])  # + the ret
    for i, (o, n, dn, sn) in enumerate(casts):
        out.append(f"{kind} {o} {n}x{dn} {n}x{sn} {costs[i]}")
    for j, (_, _, (o, ty), _) in enumerate(others):
        if (o, ty) in ODD and kind != "throughput":
            continue
        out.append(f"{kind} {o} {ty} {costs[len(casts) + j]}")
version = subprocess.run([OPT, "--version"], capture_output=True, text=True).stdout.splitlines()[1].strip()
clang = subprocess.run([os.path.join(os.path.dirname(OPT), "clang"), "--version"], capture_output=True, text=True).stdout.split("\n")[0]
version += " " + (clang.split("llvm-project.git ")[1].rstrip(")")[:12] if "llvm-project.git " in clang else "")
# Sorted, so a regeneration diffs only the rows that changed. Two probes may ask the same row; it has one cost.
out = sorted(set(out))
assert len({row.rsplit(" ", 1)[0] for row in out}) == len(out), "one row, two costs"
open(os.path.join(HERE, "tti_vector_oracle.txt"), "w").write(f"# {version}; python3 tti_vector_oracle.py\n" + "\n".join(out) + "\n")
print(len(out), "rows", version)
