"""Two branches that each add a row at the same place in a plan table conflict: the owners merge it by hand.

`merge=union` on these tables kept both rows and also brought back rows a merged PR had deleted, with no conflict (8433360d53, tools/test_gitattributes_rows_merge.py).
This test still read "must merge without a conflict" for the old setting: red on every tip since, so the runner refused any head that changed tools/.
"""
import shutil
import subprocess
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
TABLES = ["docs/working/selectiondag-plan.md", "docs/working/codegen-slot-table.md"]


def git(cwd, *args, check=True):
    return subprocess.run(["git", *args], cwd=cwd, check=check, capture_output=True, text=True)


@pytest.mark.parametrize("table", TABLES)
def test_two_branches_each_adding_a_row_at_one_place_conflict_and_lose_neither_row(tmp_path, table):
    git(tmp_path, "init", "-q", "-b", "main")
    git(tmp_path, "config", "user.email", "t@t")
    git(tmp_path, "config", "user.name", "t")
    shutil.copy(ROOT / ".gitattributes", tmp_path / ".gitattributes")
    page = tmp_path / table
    page.parent.mkdir(parents=True)
    page.write_text("| # | name |\n|---|---|\n| 1 | a |\n\nend\n")
    git(tmp_path, "add", "-A")
    git(tmp_path, "commit", "-q", "-m", "base")
    for name in ("one", "two"):
        git(tmp_path, "checkout", "-q", "-b", name, "main")
        page.write_text(page.read_text().replace("| 1 | a |\n", f"| 1 | a |\n| {name} | row |\n"))
        git(tmp_path, "commit", "-qam", name)
    git(tmp_path, "checkout", "-q", "one")
    merged = git(tmp_path, "merge", "--no-edit", "two", check=False)
    assert merged.returncode != 0, f"the merge took both rows with no conflict: {page.read_text()}"
    text = page.read_text()
    assert "| one | row |" in text and "| two | row |" in text, text
