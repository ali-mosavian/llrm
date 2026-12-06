#!/usr/bin/env python3
"""The pinned opt's cost of a `shufflevector` of the vectors the exhaustive oracle cannot list at x86-64 (`-mcpu=x86-64`): more than one
SSE2 register (`<8 x float>`) and lanes of 8 or 16 bits. `python3 tti_shuffle_wide_oracle.py` writes tti_shuffle_wide_oracle.txt
beside it: `<N>x<lane> <mask, -1 poison> <throughput> <latency> <code-size> <size-latency>`. The masks are the shapes the vectorizers ask
for (identity, reverse, splat, unpack, even/odd, blend, one lane, a register moved or swapped) and a seeded random sample of one- and
two-source masks with and without poison. LLVM_BIN (required) is the directory of the pinned opt."""
import os, random, re, subprocess, tempfile
HERE = os.path.dirname(os.path.abspath(__file__))
if "LLVM_BIN" not in os.environ:
    raise SystemExit("LLVM_BIN is not set: it names the directory of the pinned opt (a build of the pin)")
OPT = os.path.join(os.path.expanduser(os.environ["LLVM_BIN"]), "opt")
TRIPLE = "x86_64-unknown-linux-gnu"
LAYOUT = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
KINDS = ["throughput", "latency", "code-size", "size-latency"]
TYPES = [(8, "float"), (16, "float"), (4, "double"), (8, "double"), (8, "i32"), (16, "i32"), (4, "i64"), (8, "i64"),
         (8, "i16"), (16, "i16"), (16, "i8"), (32, "i8"), (4, "i16"), (8, "i8"), (4, "i8"), (2, "i16"), (2, "i8"), (2, "i1"), (4, "i1"), (8, "i1"), (16, "i1"), (32, "i1"), (3, "float"), (6, "float"), (3, "i32"), (6, "i16"), (12, "i32")]
SAMPLES = 700


def shaped(n):
    """The masks of one `n`-lane type that vectorizers form."""
    out = [list(range(n)), list(range(n - 1, -1, -1)), [0] * n, [n] * n, [n - 1] * n, [-1] * (n - 1) + [0], [0] + [-1] * (n - 1)]
    out += [[i + n if i % 2 else i for i in range(n)], [n + i if i < n // 2 else i for i in range(n)]]
    out += [[(i // 2) + (n if i % 2 else 0) for i in range(n)], [(n // 2 + i // 2) + (n if i % 2 else 0) for i in range(n)]]
    out += [[2 * i for i in range(n // 2)] + [2 * i + 1 for i in range(n // 2)], [2 * i % n + (n if i >= n // 2 else 0) for i in range(n)]]
    out += [[(i + n // 2) % n for i in range(n)], [(i + 1) % n for i in range(n)], [i + n for i in range(n)], [n + n - 1 - i for i in range(n)]]
    out += [[i // 2 * 2 for i in range(n)], [i // 2 * 2 + 1 for i in range(n)], [i % 4 for i in range(n)], [n + i % 4 for i in range(n)]]
    for lane in range(n):
        out.append([lane] + [-1] * (n - 1))
        out.append([-1] * (n - 1) + [lane])
    return out


def sample(n, rng):
    out = []
    for _ in range(SAMPLES):
        kind = rng.randrange(4)
        high = n if kind in (0, 1) else 2 * n
        mask = [rng.randrange(high) for _ in range(n)]
        if kind in (1, 3):
            mask = [m if rng.random() > 0.35 else -1 for m in mask]
        out.append(mask)
    return out


rng = random.Random(24)
rows = []
for n, lane in TYPES:
    seen, masks = set(), []
    for mask in shaped(n) + sample(n, rng):
        if len(mask) != n or all(m < 0 for m in mask) or tuple(mask) in seen:
            continue
        seen.add(tuple(mask))
        masks.append(mask)
    ty = f"<{n} x {lane}>"
    body = []
    for i, mask in enumerate(masks):
        text = ", ".join("i32 poison" if m < 0 else f"i32 {m}" for m in mask)
        body.append(f"  %r{i} = shufflevector {ty} %a, {ty} %b, <{n} x i32> <{text}>")
    ir = f'target datalayout = "{LAYOUT}"\ntarget triple = "{TRIPLE}"\ndefine void @f({ty} %a, {ty} %b) {{\n' + "\n".join(body) + "\n  ret void\n}\n"
    path = os.path.join(tempfile.mkdtemp(), "sh.ll")
    open(path, "w").write(ir)
    per_kind = []
    for kind in KINDS:
        r = subprocess.run([OPT, "-passes=print<cost-model>", "-disable-output", f"-mtriple={TRIPLE}", "-mcpu=x86-64", f"-cost-kind={kind}", path], capture_output=True, text=True)
        costs = re.findall(r"Cost Model: Found an estimated cost of (\d+|Invalid) for instruction:", r.stderr)
        assert len(costs) == len(masks) + 1, (kind, ty, len(costs), len(masks), r.stderr[:300])
        per_kind.append(costs[:-1])
    for i, mask in enumerate(masks):
        rows.append(f"{n}x{lane} {','.join(map(str, mask))} " + " ".join(per_kind[k][i] for k in range(4)))
version = subprocess.run([OPT, "--version"], capture_output=True, text=True).stdout.splitlines()[1].strip()
clang = subprocess.run([os.path.join(os.path.dirname(OPT), "clang"), "--version"], capture_output=True, text=True).stdout.split("\n")[0]
version += " " + (clang.split("llvm-project.git ")[1].rstrip(")")[:12] if "llvm-project.git " in clang else "")
open(os.path.join(HERE, "tti_shuffle_wide_oracle.txt"), "w").write(f"# {version}; python3 tti_shuffle_wide_oracle.py\n" + "\n".join(rows) + "\n")
print(len(rows), "rows", version)
