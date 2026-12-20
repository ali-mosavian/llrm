import os
import subprocess
import sys
from pathlib import Path


def test_difftest_tests_pass_when_the_caller_exports_llrm_verify():
    """The runner exported LLRM_VERIFY=1, two difftest tests failed on envguard's refusal and #11876 was refused: the suite must not read the caller's LLRM_* env."""
    here = Path(__file__).parent
    env = {**os.environ, "LLRM_VERIFY": "1"}
    run = subprocess.run([sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", str(here / "test_difftest.py")], env=env, capture_output=True, text=True)
    assert run.returncode == 0, run.stdout[-800:]
