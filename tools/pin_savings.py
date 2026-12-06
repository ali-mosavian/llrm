#!/usr/bin/env python3
r"""The pin's function-specialization savings, read off its thresholds.

The pin's `opt` (a release build) prints no bonus lines. A candidate passes
`-funcspec-min-codesize-savings=X` when its code size savings `s` satisfy
`s >= X * FuncSize / 100`, so the largest X that still specializes bounds `s`
(exactly, for FuncSize <= 100). Latency the same through
`-funcspec-min-latency-savings`; FuncSize through
`-funcspec-min-function-size`.

usage: pin_savings.py MODULE.ll [--call REGEX] [PIN_OPT_FLAGS...]
prints `size X latency Y funcsize F` (X, Y: -1 when not specialized at 0).
With several specializations, X is the largest of theirs, unless REGEX names
the call to the one (`--call '@f\.specialized\.\d+\(i64 3,'`).
"""
import os
import re
import subprocess
import sys

OPT = os.path.expanduser("~/.cache/llrm/clang-d1106deb71cc/bin/opt")
COMMON = [
    "-funcspec-min-inlining-bonus=100000000",
    "-funcspec-max-codesize-growth=1000000",
]


def specializes(path, size_percent, latency_percent, extra, min_size=0, call=r"\.specialized\."):
    flags = [
        "-passes=ipsccp<func-spec>",
        f"-funcspec-min-function-size={min_size}",
        f"-funcspec-min-codesize-savings={size_percent}",
        f"-funcspec-min-latency-savings={latency_percent}",
        *COMMON,
        *extra,
        "-S",
        path,
    ]
    run = subprocess.run([OPT, *flags], capture_output=True, text=True, check=True)
    return re.search(call, run.stdout) is not None


def largest(path, kind, extra, call, high=100000):
    def at(x):
        if kind == "funcsize":
            return specializes(path, 0, 0, extra, x, call)
        return specializes(path, x if kind == "size" else 0, x if kind == "latency" else 0, extra, 0, call)

    if not at(0):
        return -1
    low = 0
    while low < high:
        mid = (low + high + 1) // 2
        if at(mid):
            low = mid
        else:
            high = mid - 1
    return low


if __name__ == "__main__":
    module, extra = sys.argv[1], sys.argv[2:]
    call = r"\.specialized\."
    if extra[:1] == ["--call"]:
        call, extra = extra[1], extra[2:]
    print(
        "size", largest(module, "size", extra, call),
        "latency", largest(module, "latency", extra, call),
        "funcsize", largest(module, "funcsize", extra, call),
    )
