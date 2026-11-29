"""The runner's tests touch no runner state: run with the runner's LAND_TMP and a HOME of their own, they leave both as they were, and the repository's worktrees too."""

import os
import subprocess
import sys
from pathlib import Path

TOOLS = Path(__file__).resolve().parent


def snapshot(*roots: Path) -> dict[str, bytes]:
    return {str(path): path.read_bytes() if path.is_file() else b"" for root in roots for path in sorted(root.rglob("*"))}


def test_the_runner_tests_leave_land_tmp_home_and_the_worktrees_alone(tmp_path):
    """Run under the landing runner, test_parity_squash wrote `{}` over $LAND_TMP/head-failure-seen.json (19:06 on 11-29, #11028's tool tests): every
    excused red's first-seen time was lost, so a red older than HEAD_RED_HOURS no longer refused. Its tests also cached head failures under ~/scratch/results."""
    land, home = tmp_path / "land", tmp_path / "home"
    land.mkdir()
    home.mkdir()
    (land / "head-failure-seen.json").write_text('{"integration docs_links::t": 1}')
    before = snapshot(land, home)
    worktrees = subprocess.run(["git", "worktree", "list"], cwd=TOOLS, capture_output=True, text=True).stdout
    real = Path.home()
    # the toolchains stay where they are installed: they are no runner state, and a test that builds needs them
    env = {"RUSTUP_HOME": str(real / ".rustup"), "CARGO_HOME": str(real / ".cargo"), **os.environ, "LAND_TMP": str(land), "HOME": str(home)}
    done = subprocess.run([sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", "test_parity_squash.py"], cwd=TOOLS, env=env, capture_output=True, text=True)
    assert done.returncode == 0, done.stdout[-2000:]
    assert snapshot(land, home) == before
    assert subprocess.run(["git", "worktree", "list"], cwd=TOOLS, capture_output=True, text=True).stdout == worktrees
