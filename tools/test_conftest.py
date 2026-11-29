"""Every setting the landing runner loaded from runner.env is gone before a tools test runs, not only the ones conftest names."""

import os
import subprocess
import sys
from pathlib import Path

TOOLS = Path(__file__).resolve().parent


def test_every_runner_env_key_is_dropped():
    """runner.env's GRACE=0 reached test-build-queue.sh through the hermetic scan: a freshly pushed PR "did not land alone" and #11029 was refused at tool-tests.
    RUNNER_ENV_KEYS (runner_env_load) lists every key the runner exported."""
    env = {**os.environ, "RUNNER_ENV_KEYS": "GRACE NEW_KNOB", "GRACE": "0", "NEW_KNOB": "1"}
    seen = subprocess.run([sys.executable, "-c", "import conftest, os; print(os.environ.get('GRACE'), os.environ.get('NEW_KNOB'), os.environ.get('RUNNER_ENV_KEYS'))"],
                          cwd=TOOLS, env=env, capture_output=True, text=True, check=True).stdout.split()
    assert seen == ["None", "None", "None"]
