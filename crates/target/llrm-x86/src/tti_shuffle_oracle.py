#!/usr/bin/env python3
"""The pinned opt's cost of every `shufflevector` of the vectors one SSE2 register holds at x86-64 (`-mcpu=x86-64`):
`python3 tti_shuffle_oracle.py` writes tti_shuffle_oracle.txt beside it. One line per type, `<N>x<lane> <digits>`: the digit at
position sum((m_i + 1) * (2N + 1)^(N - 1 - i)) is the cost of the mask m (-1 poison, lanes of the second source N..2N-1). The four
cost kinds agree on every row (asserted). LLVM_BIN (required) is the directory of the pinned opt."""
import itertools, os, re, subprocess, tempfile
HERE = os.path.dirname(os.path.abspath(__file__))
if "LLVM_BIN" not in os.environ:
    raise SystemExit("LLVM_BIN is not set: it names the directory of the pinned opt (a build of the pin)")
OPT = os.path.join(os.path.expanduser(os.environ["LLVM_BIN"]), "opt")
TRIPLE = "x86_64-unknown-linux-gnu"
LAYOUT = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
KINDS = ["throughput", "latency", "code-size", "size-latency"]
TYPES = [(2, "float"), (4, "float"), (2, "double"), (2, "i32"), (4, "i32"), (2, "i64")]
out = []
for n, lane in TYPES:
    masks = list(itertools.product(range(-1, 2 * n), repeat=n))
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
        assert len(costs) == len(masks) + 1, (kind, len(costs), len(masks), r.stderr[:300])
        per_kind.append(costs[:-1])  # the ret
    assert all(c == per_kind[0] for c in per_kind), f"cost kinds differ on {ty}"
    assert all(len(c) == 1 for c in per_kind[0]), f"a cost of two digits or Invalid on {ty}"
    out.append(f"{n}x{lane} " + "".join(per_kind[0]))
version = subprocess.run([OPT, "--version"], capture_output=True, text=True).stdout.splitlines()[1].strip()
clang = subprocess.run([os.path.join(os.path.dirname(OPT), "clang"), "--version"], capture_output=True, text=True).stdout.split("\n")[0]
version += " " + (clang.split("llvm-project.git ")[1].rstrip(")")[:12] if "llvm-project.git " in clang else "")
open(os.path.join(HERE, "tti_shuffle_oracle.txt"), "w").write(f"# {version}; python3 tti_shuffle_oracle.py\n" + "\n".join(out) + "\n")
print(len(out), "types", version)
