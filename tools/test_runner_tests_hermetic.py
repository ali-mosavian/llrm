"""The runner's tests write nothing outside their own tmp dir: run under strace with a TMPDIR of their own and stand-ins for the runner's HOME, XDG_CACHE_HOME
and LAND_TMP, every path they or their children write is inside TMPDIR, and the repository's tree is as it was."""

import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

import pytest

TOOLS = Path(__file__).resolve().parent
ROOT = TOOLS.parent
PYTHON_TESTS = [name for name in ("test_parity_squash.py", "test_parity_smoke.py", "test_behavioural.py", "test_os_bytes.py") if (TOOLS / name).exists()]
WRITES = "open,openat,creat,mkdir,mkdirat,rename,renameat,renameat2,unlink,unlinkat,rmdir,symlink,symlinkat,link,linkat,truncate"
# <pid> <call>(<dirfd>, "<path>", <flags>...: -y prints a directory fd as `3</its/path>`
CALL = re.compile(r'^\d+\s+(\w+)\((?:(?:AT_FDCWD|-?\d+(?:<([^>]*)>)?), )?"([^"]*)"(.*)$')
WRITE_FLAGS = ("O_WRONLY", "O_RDWR", "O_CREAT", "O_TRUNC")


def written_paths(log: Path) -> set[str]:
    """The absolute paths a strace log shows written, created, renamed or removed (an open only when its flags write)."""
    paths = set()
    for line in log.read_text(errors="replace").splitlines():
        found = CALL.match(line)
        if not found or "= -1 " in line:
            continue
        call, directory, path, rest = found.groups()
        if call in ("open", "openat") and not any(flag in rest for flag in WRITE_FLAGS):
            continue
        if not path.startswith("/"):
            if not directory:
                continue  # relative to a cwd: the tree is checked with git status
            path = f"{directory}/{path}"
        paths.add(os.path.normpath(path))
    return paths


def state(*commands: list[str]) -> list[str]:
    return [subprocess.run(command, cwd=ROOT, capture_output=True, text=True).stdout for command in commands]


def listing(path: str):
    return sorted(os.listdir(path)) if os.path.isdir(path) else None


@pytest.mark.skipif(shutil.which("strace") is None, reason="needs strace")
def test_the_runner_tests_write_nothing_outside_their_tmp_dir(tmp_path):
    """Run by the landing runner, test_parity_squash inherited its LAND_TMP and HOME: a test could rewrite head-failure-seen.json there, cached head failures
    under ~/scratch/results and built in ~/.cache/llrm/warn-target."""
    home, land, tmp = tmp_path / "home", tmp_path / "land", tmp_path / "tmp"
    for one in (home, land, tmp):
        one.mkdir()
    real = Path.home()
    env = {
        # the toolchains stay where they are installed: no runner state, and a test that builds needs them
        "RUSTUP_HOME": str(real / ".rustup"),
        "CARGO_HOME": str(real / ".cargo"),
        **os.environ,
        "HOME": str(home),
        "XDG_CACHE_HOME": str(home / ".cache"),
        "TMPDIR": str(tmp),
        "LAND_TMP": str(land),
        "PYTHONPYCACHEPREFIX": str(tmp / "pycache"),
    }
    # the shared repository's worktree list moves with other sessions: a worktree the tests add or remove writes under .git/worktrees, which strace sees
    tree = (["git", "status", "--porcelain", "--ignored"],)
    before, landing = state(*tree), listing("/tmp/landing")
    commands = [[sys.executable, "-m", "pytest", "-q", "-p", "no:cacheprovider", f"--basetemp={tmp / 'pytest'}", *PYTHON_TESTS]]
    commands += [["bash", str(script)] for script in sorted((TOOLS / "landing").glob("test-*.sh"))]
    # HOME, XDG_CACHE_HOME and LAND_TMP stand for the runner's own: a write there is a leak, as it would be on the runner. TMPDIR is the tests' own.
    allowed = (str(tmp) + "/", "/dev/", "/proc/", env["CARGO_HOME"] + "/")
    outside, seen = set(), 0
    for at, command in enumerate(commands):
        log = tmp_path / f"strace{at}.log"
        done = subprocess.run(["strace", "-f", "-qq", "-y", "-e", f"trace={WRITES}", "-o", str(log), *command], cwd=TOOLS, env=env, capture_output=True, text=True)
        assert done.returncode == 0, f"{command[-1]}: {(done.stdout + done.stderr)[-1500:]}"
        written = written_paths(log)
        seen += len(written)
        outside |= {f"{'pytest' if command[1] == '-m' else Path(command[-1]).name}: {path}" for path in written if not (path + "/").startswith(allowed)}
    assert seen, "strace saw no write at all: the scan reads nothing"
    assert sorted(outside) == []
    assert state(*tree) == before, "the tree"
    assert listing("/tmp/landing") == landing, "the runner's default LAND_TMP"
