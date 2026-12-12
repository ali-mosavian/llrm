"""The checked-in table of perfect-shuffle costs is what the generator makes of the pin's AArch64PerfectShuffle.cpp."""
import subprocess
import sys
from pathlib import Path

import gen_perfect_shuffle


def test_the_table_is_not_stale():
    if not (gen_perfect_shuffle.TREE / ".git").exists():
        return
    done = subprocess.run([sys.executable, str(Path(gen_perfect_shuffle.__file__)), "--check"], capture_output=True, text=True)
    assert done.returncode == 0, done.stderr
