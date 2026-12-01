"""`pytest tools` stopped at collection with 34 errors when no llrm-cc was built: qb32 ran the compiler at import (33 modules import it), and two test
files named test_conftest.py collided. No tools PR could show a whole-directory run with zero red."""

import os
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent


def test_the_tools_tests_collect_with_no_errors_and_no_built_binaries(tmp_path):
    env = dict(os.environ, LLRM_BIN=str(tmp_path))  # an empty bin dir: importing a tool must not need a compiler
    run = subprocess.run([sys.executable, "-m", "pytest", str(HERE), "--collect-only", "-q", "-p", "no:cacheprovider"], capture_output=True, text=True, env=env, cwd=tmp_path, timeout=300)
    errors = [line for line in run.stdout.splitlines() if line.startswith("ERROR")]
    assert run.returncode == 0 and not errors, "\n".join(errors) or run.stdout[-2000:]
