#!/usr/bin/env python3
"""The loop vectorizer's cost of a scalarized load at x86-64 (`-mcpu=x86-64`: SSE2), what no `print<cost-model>` row prices: the
`REPLICATE load` recipe of `VPReplicateRecipe::computeCost` (lane loads, addresses, the inserts that build the vector).
`LLVM_ASSERT_BIN=<dir of an assertions-enabled opt> python3 tti_lv_oracle.py` writes tti_lv_oracle.txt beside it, lines
`scalarized-load <lane> stride <bytes> vf <n> <cost>`, each read off `opt -passes=loop-vectorize -mcpu=x86-64
-force-vector-width=<n> -force-vector-interleave=1 -debug-only=loop-vectorize` (`Cost of <cost> for VF <n>: REPLICATE ... load`)."""
import os, re, subprocess, tempfile
HERE = os.path.dirname(os.path.abspath(__file__))
if "LLVM_ASSERT_BIN" not in os.environ:
    raise SystemExit("LLVM_ASSERT_BIN is not set: it names the directory of an assertions-enabled opt of the pin")
OPT = os.path.join(os.path.expanduser(os.environ["LLVM_ASSERT_BIN"]), "opt")
LAYOUT = "e-m:e-p270:32:32-p271:32:32-p272:64:64-i64:64-i128:128-f80:128-n8:16:32:64-S128"
LANES = {"i8": 1, "i16": 2, "i32": 4, "float": 4, "i64": 8, "double": 8}
# Strides of 5 elements or more: a shorter one is an interleave group, not a scalarized load.
STRIDE_ELEMENTS = [5, 11, 25]
VFS = [2, 4, 8, 16]
out = []
for lane, size in LANES.items():
    for elements in STRIDE_ELEMENTS:
        stride = elements * size
        ir = f"""target datalayout = "{LAYOUT}"
target triple = "x86_64-unknown-linux-gnu"
define void @f(ptr %p, ptr %q, i64 %n) {{
entry:
  br label %loop
loop:
  %i = phi i64 [ 0, %entry ], [ %next, %loop ]
  %off = mul nuw nsw i64 %i, {stride}
  %g = getelementptr inbounds i8, ptr %p, i64 %off
  %v = load {lane}, ptr %g, align {size}
  %d = getelementptr inbounds {lane}, ptr %q, i64 %i
  store {lane} %v, ptr %d, align {size}
  %next = add nuw nsw i64 %i, 1
  %c = icmp eq i64 %next, %n
  br i1 %c, label %exit, label %loop
exit:
  ret void
}}
"""
        path = os.path.join(tempfile.mkdtemp(), "g.ll")
        open(path, "w").write(ir)
        for vf in VFS:
            r = subprocess.run([OPT, "-passes=loop-vectorize", "-mcpu=x86-64", f"-force-vector-width={vf}", "-force-vector-interleave=1",
                                "-debug-only=loop-vectorize", "-disable-output", path], capture_output=True, text=True)
            costs = sorted(set(int(m.group(1)) for m in re.finditer(rf"Cost of (\d+) for VF {vf}: REPLICATE ir<%v> = load", r.stderr)))
            assert len(costs) == 1, (lane, stride, vf, costs, r.stderr[:300])
            out.append(f"scalarized-load {lane} stride {stride} vf {vf} {costs[0]}")
version = subprocess.run([OPT, "--version"], capture_output=True, text=True).stdout.splitlines()[1].strip()
open(os.path.join(HERE, "tti_lv_oracle.txt"), "w").write(f"# {version}; python3 tti_lv_oracle.py\n" + "\n".join(out) + "\n")
print(len(out), "rows", version)
