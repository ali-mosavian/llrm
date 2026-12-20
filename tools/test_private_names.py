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
# Module names of the corpus, built from fragments for the same reason. A hit is a whole word, with its extension or in capitals: a longer identifier that contains one is not.
STEMS = ["d_" + "alias", "d_" + "beam", "d_" + "poly", "d_" + "sprite", "ent" + "items", "mdl" + "_ai", "mod" + "_tex", "pl_" + "move", "pl_" + "trace",
         "r_" + "portal", "r_" + "walk", "save" + "game", "sb_" + "build", "snd" + "_mix", "sys" + "_time",
         # Runtime and bench names that comments and tests cited as "QB's <name>".
         "dbl" + "_fn", "pf" + "pu", "pf" + "pu_fn", "pf" + "pu_dfn", "trig" + "_range"]
STEM_WORD = "|".join(STEMS)
# Source-file and function names of a corpus module, in the forms comments and rows quoted them: a path under its source tree, "QB <file>.c" with or without backticks, a file list after "QB modules" or "a QB module,", and its symbol-table functions.
CORPUS_SOURCE = "src/(core|plat)/[a-z_/]+\\.[ch]|QB `?[a-z_]+\\.c\\b|QB modules?[ ,(]+`?[a-z_]+\\.[ch]\\b|Quickr" + "Basic `?[a-z_/]+\\.[ch]\\b|\\bsy" + "mb_[a-z]"
# One of the stems is also an English verb: it counts only as a module path or a file name.
TRIGGERS = "(game/trig" + "gers|trig" + r"gers\.c)"
ALLOWLIST = ROOT / "tools" / "private_names_allowlist.toml"
NAMED = re.compile(f"{NAME}|(?<![A-Za-z0-9]|_)({STEM_WORD})(?![A-Za-z0-9_])|{TRIGGERS}|{CORPUS_SOURCE}", re.I)


def _git(*args: str) -> list[str]:
    done = subprocess.run(["git", *args], cwd=ROOT, capture_output=True, text=True)
    if done.returncode not in ((0, 1) if args[0] == "grep" else (0,)):  # grep exits 1 for no match; a bad pattern or revision is 2 or 128
        raise RuntimeError(f"git {' '.join(args)} exited {done.returncode}: {done.stderr.strip()}")
    return [line for line in done.stdout.split("\n") if line]


def spellings() -> dict[str, int]:
    """Tracked file or path -> number of case-insensitive matches (content lines, or 1 for a path)."""
    rev = os.environ.get("PRIVATE_NAMES_REV")
    at = [rev] if rev else []
    found: dict[str, int] = {}
    for flags, pattern in (("-Iic", NAME), ("-IicwE", STEM_WORD), ("-IicE", TRIGGERS), ("-IicE", CORPUS_SOURCE)):
        for line in _git("grep", flags, "-e", pattern, *at, "--", "."):
            path, count = line.rsplit(":", 1)
            if int(count):
                path = path.removeprefix(f"{rev}:") if rev else path
                found[path] = found.get(path, 0) + int(count)
    tree = _git("ls-tree", "-r", "--name-only", rev) if rev else _git("ls-files")
    for path in tree:
        if NAMED.search(path):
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


def test_a_git_command_that_fails_stops_the_scan():
    """A scan whose `git grep` failed read as "0 hits, clean": only exit codes 0 and 1 of grep, and 0 of the rest, are an answer."""
    import pytest

    with pytest.raises(RuntimeError):
        _git("grep", "-E", "-e", "(", "--", "tools/test_private_names.py")
    with pytest.raises(RuntimeError):
        _git("ls-tree", "-r", "--name-only", "no-such-revision")
    assert _git("grep", "-c", "-e", "no" + "-such-text-" + "anywhere", "--", "tools/test_private_names.py") == []


def test_runtime_and_bench_names_are_caught_as_whole_words():
    """Comments cited "QB's <runtime module>" and "<bench program>.bas" in 36 files while the scan listed only module stems: none was seen."""
    for text in ("dbl" + "_fn.bas", "a " + "pf" + "pu.c", "(pf" + "pu_dfn)", "@pf" + "pu_fn(", "trig" + "_range"):
        assert NAMED.search(text), text
    for text in ("dbl" + "_fnord", "xpf" + "pu", "pf" + "pu_rint32"):
        assert not NAMED.search(text), text


def test_corpus_source_file_and_function_names_are_caught():
    """Comments and rows quoted a corpus module's source file and symbol-table functions in 91 files while the scan listed only module stems: none was seen."""
    for text in ("src/core/" + "num/double.c", "QB " + "exec.c", "Quickr" + "Basic `synth.c`", "(sy" + "mb_name)",
                 "QB `" + "exec.c`", "a QB module, " + "select.c, program.c and four more", "QB modules (`" + "exec.c`, `linemap.c`..)", "Quickr" + "Basic operands.c -Os"):
        assert NAMED.search(text), text
    for text in ("a QB module", "the QB tree", "sy" + "mbol_table", "src/lib/a.c", "six QB modules refused", "a QB module, a QB function"):
        assert not NAMED.search(text), text
