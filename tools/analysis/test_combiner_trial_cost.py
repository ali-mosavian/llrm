"""COMBINER-OS-TRIAL (the -Os second assembly) costs at most +1.0% of the executed instructions of the whole llrm-cc run on the largest QB module.

The first form assembled the whole module again: +4.28% on qbbars m64 Os. The second takes the functions the lifted rule cannot change from the first
assembly. Needs QB_TREE (a QB checkout), PIN_BIN (the pin's clang bin directory) and LLRM_BIN (the dist under test); a missing one fails as an environment fault.
"""

import importlib
import os
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "tools"), str(ROOT / "tools/analysis"), str(ROOT / "crates/target/llrm-x86-m32/vsgcc")]

BAR = 1.010
MODULE = "src/core/comp/comp.c"  # the largest module of the QB product build that compiles at m64


def need(name: str) -> str:
    return os.environ.get(name) or pytest.fail(f"environment fault: {name} is not set", pytrace=False)


def test_the_trial_costs_at_most_one_percent_of_the_largest_qb_module_at_os():
    tree, dist, _ = need("QB_TREE"), need("LLRM_BIN"), need("PIN_BIN")
    import levels_time

    if not levels_time.perf_counts():
        pytest.fail("environment fault: perf stat reads no instruction count here", pytrace=False)
    sys.argv = ["qbbars", "m64", "Os", dist]
    qbbars = importlib.import_module("qbbars")
    own = dict(qbbars.product_modules()).get(MODULE) or pytest.fail(f"{MODULE} is not a module of {tree}'s product build", pytrace=False)
    env = {**os.environ, "LLRM_CC_TARGET": "x86_64-linux", "LLRM_LLC": f"{dist}/llrm-llc"}
    cmd = [f"{dist}/llrm-cc", *own, *qbbars.CF, "-c", MODULE, "-o", "/dev/null"]
    with_trial, _, done = levels_time.counted(cmd, env, cwd=tree)
    assert done.returncode == 0, done.stderr
    without, _, _ = levels_time.counted(cmd, {**env, "LLRM_NO_COMBINER_TRIAL": "1"}, cwd=tree)
    assert with_trial <= without * BAR, f"{MODULE}: {with_trial} instructions with the trial, {without} without: {with_trial / without - 1:+.2%}, the bar is +1.0%"
