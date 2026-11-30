"""A deleted row that a merge brings back with no conflict is named (tools/rows_resurrected.py)."""

import subprocess
from pathlib import Path

import rows_resurrected as rr

PATH = "docs/working/x-rows.md"


def repo(tmp_path: Path):
    def git(*args: str) -> str:
        return subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@t", *args], cwd=tmp_path, capture_output=True, text=True).stdout

    (tmp_path / "docs/working").mkdir(parents=True)
    git("init", "-q", "-b", "main")
    return git


def test_a_row_the_base_deleted_and_an_old_union_merge_brought_back_is_named(tmp_path):
    """CA-WRAP: #11041 deleted the row; a branch that predated the attribute change merged parity under `merge=union` and the row came back."""
    git = repo(tmp_path)
    path = tmp_path / PATH
    path.write_text("| A | 1 |\n| CA-WRAP | 2 |\n| C | 3 |\n")
    git("add", ".")
    git("commit", "-qm", "base")
    git("checkout", "-qb", "old")
    (tmp_path / ".gitattributes").write_text("*rows.md merge=union\n")  # the branch's own, older attributes
    path.write_text("| A | 1 |\n| CA-WRAP | 2 |\n| C | 30 |\n")
    git("add", ".")
    git("commit", "-qm", "edit C")
    git("checkout", "-q", "main")
    path.write_text("| A | 1 |\n| C | 3 |\n")
    git("commit", "-qam", "delete CA-WRAP")
    git("checkout", "-q", "old")
    git("merge", "-q", "--no-edit", "main")
    assert "| CA-WRAP | 2 |" in path.read_text(), "the replay no longer brings the row back: the test proves nothing"
    assert rr.resurrected("main", "HEAD", tmp_path) == [f"{PATH}: CA-WRAP"]


def test_a_new_row_and_a_row_edited_since_it_was_deleted_are_not_resurrected(tmp_path):
    git = repo(tmp_path)
    path = tmp_path / PATH
    path.write_text("| A | 1 |\n| B | 2 |\n")
    git("add", ".")
    git("commit", "-qm", "base")
    path.write_text("| A | 1 |\n")
    git("commit", "-qam", "delete B")
    git("checkout", "-qb", "pr")
    path.write_text("| A | 1 |\n| B | 2, measured again |\n| NEW | 9 |\n")
    git("commit", "-qam", "re-add B changed, add NEW")
    assert rr.resurrected("main", "pr", tmp_path) == []


def test_the_runner_refuses_a_head_that_brings_a_deleted_row_back(tmp_path):
    """The same replay through `refusals`, the runner's own check: the PR is refused, naming the row."""
    import parity_squash as ps

    git = repo(tmp_path)
    path = tmp_path / PATH
    path.write_text("| A | 1 |\n| CA-WRAP | 2 |\n| C | 3 |\n")
    git("add", ".")
    git("commit", "-qm", "base")
    git("checkout", "-qb", "old")
    (tmp_path / ".gitattributes").write_text("*rows.md merge=union\n")
    path.write_text("| A | 1 |\n| CA-WRAP | 2 |\n| C | 30 |\n")
    git("add", ".")
    git("commit", "-qm", "edit C")
    git("checkout", "-q", "main")
    path.write_text("| A | 1 |\n| C | 3 |\n")
    git("commit", "-qam", "delete CA-WRAP")
    git("checkout", "-q", "old")
    git("merge", "-q", "--no-edit", "main")
    said = ps.refusals("HEAD", "", base="main", cwd=tmp_path, title="fix(x): y")
    assert any("CA-WRAP" in line and "brought back" in line for line in said), said
