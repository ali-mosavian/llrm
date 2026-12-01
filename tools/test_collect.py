"""A name two test dirs share breaks collection of the whole tools/ tree.

The hosted gate went red on both: tools/ladder/gen.py shadowed tools/intrinsics/gen.py (`ImportError: cannot import name 'SHAPES' from 'gen'`)
and tools/test_pr_state.py shared a basename with tools/ci/test_pr_state.py (`import file mismatch`)."""

import os
import re
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

TOOLS = Path(__file__).resolve().parent


def test_no_two_test_files_share_a_basename():
    seen = defaultdict(list)
    for one in TOOLS.rglob("test_*.py"):
        if ".venv" not in one.parts:
            seen[one.name].append(str(one.relative_to(TOOLS)))
    assert {name: where for name, where in seen.items() if len(where) > 1} == {}


def test_the_dirs_that_shared_a_module_name_collect_together():
    cmd = [sys.executable, "-m", "pytest", "--collect-only", "-q", "-p", "no:cacheprovider",
           "ladder/test_ladder.py", "intrinsics/test_gen.py", "test_landing_pr_state.py", "ci/test_pr_state.py"]
    run = subprocess.run(cmd, cwd=TOOLS, capture_output=True, text=True, timeout=120)
    assert run.returncode == 0, run.stdout[-1500:] + run.stderr[-500:]


def test_nothing_imports_the_ladder_generator_under_its_old_name():
    """#5961 renamed ladder/gen.py to ladder_gen.py; test_alloc_scaling.py kept an indented `import gen` the rename's grep missed, and the
    batch's tool-tests failed `module 'gen' has no attribute 'generate'`. A file with its own gen.py beside it (difftest's) imports that one."""
    old_import = re.compile(r"^\s*(import gen|from gen import)\b", re.MULTILINE)
    stale = [str(one.relative_to(TOOLS)) for one in TOOLS.rglob("*.py") if ".venv" not in one.parts and "ladder" in one.read_text() and old_import.search(one.read_text()) and not (one.parent / "gen.py").exists()]
    assert stale == []


def test_the_tools_tests_collect_with_no_errors_and_no_built_binaries(tmp_path):
    """`pytest tools` stopped at collection with 34 errors when no llrm-cc was built: qb32 ran the compiler at import (33 modules import it), and two
    test files named test_conftest.py collided. No tools PR could show a whole-directory run with zero red."""
    env = dict(os.environ, LLRM_BIN=str(tmp_path))  # an empty bin dir: importing a tool must not need a compiler
    run = subprocess.run([sys.executable, "-m", "pytest", str(TOOLS), "--collect-only", "-q", "-p", "no:cacheprovider"], capture_output=True, text=True, env=env, cwd=tmp_path, timeout=300)
    errors = [line for line in run.stdout.splitlines() if line.startswith("ERROR")]
    assert run.returncode == 0 and not errors, "\n".join(errors) or run.stdout[-2000:]
