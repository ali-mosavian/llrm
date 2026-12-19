"""The name of the private corpus stays out of a public repository: a tracked file spells it only where its allowlist entry says so.

`PRIVATE_NAMES_REV` scans a git revision instead of the working tree (the red run on the parent).
"""
from __future__ import annotations

import os
import re
import subprocess
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
NAME = "q" + "cport"
ALLOWLIST = ROOT / "tools" / "private_names_allowlist.toml"


def _git(*args: str) -> list[str]:
    done = subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True, check=True)
    return [line for line in done.stdout.split("\n") if line]


def spellings() -> dict[str, int]:
    """Tracked file or path -> number of case-insensitive matches (content lines, or 1 for a path)."""
    rev = os.environ.get("PRIVATE_NAMES_REV")
    at = [rev] if rev else []
    found: dict[str, int] = {}
    for line in _git("grep", "-Iic", "-e", NAME, *at, "--", "."):
        path, count = line.rsplit(":", 1)
        if int(count):
            found[path.removeprefix(f"{rev}:") if rev else path] = int(count)
    tree = _git("ls-tree", "-r", "--name-only", rev) if rev else _git("ls-files")
    for path in tree:
        if re.search(NAME, path, re.I):
            found[path] = found.get(path, 0) + 1
    return found


def allowed() -> dict[str, dict]:
    with open(ALLOWLIST, "rb") as handle:
        return {entry["path"]: entry for entry in tomllib.load(handle)["allow"]}


def test_no_file_spells_the_corpus_name_outside_its_allowlist_entry():
    """The name had spread over 389 files of docs, rows, comments and tests before this scan: each was a leak of a private name."""
    found = spellings()
    allow = allowed()
    stray = {path: count for path, count in found.items() if path not in allow}
    assert not stray, f"{len(stray)} files ({sum(stray.values())} hits) spell the corpus name: {sorted(stray)[:20]}"


def test_an_allowlist_entry_still_has_a_hit():
    """A scrubbed file leaves the list: a stale entry would hide the name coming back."""
    found = spellings()
    stale = sorted(path for path in allowed() if path not in found)
    assert not stale, f"entries with no hit left (delete them): {stale}"


def test_every_entry_is_dated_and_says_why():
    for path, entry in allowed().items():
        assert re.fullmatch(r"\d{4}-\d{2}-\d{2}", entry.get("since", "")), path
        assert entry.get("reason"), path
