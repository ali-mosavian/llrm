"""A row a landed PR deleted must not come back: a branch whose own .gitattributes still said `merge=union` merged parity and re-added the deleted row with no conflict
(CA-WRAP, deleted by #11041, came back in a merge of a branch that predated the attribute change). Git reads attributes from the branch merged INTO, so the fix on parity
does not protect that branch.

`resurrected(base, head)`: the rows of the rows tables that `head` adds over `base` word for word and that the history of `base` had and lost."""

from __future__ import annotations

import fnmatch
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TABLES = ("docs/working/*rows*.md", "docs/working/selectiondag-plan.md", "docs/working/codegen-slot-table.md")


def git(*args: str, cwd: Path = ROOT) -> str:
    return subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True, errors="replace").stdout


def row_lines(text: str) -> dict[str, str]:
    """{id: line} of the table rows (first cell) in `text`."""
    found = {}
    for line in text.splitlines():
        cells = line.split("|")
        if line.startswith("|") and len(cells) > 2 and (ident := cells[1].strip().strip("`")) and not set(ident) <= set("-: "):
            found.setdefault(ident, line)
    return found


def resurrected(base: str, head: str, cwd: Path = ROOT) -> list[str]:
    """`path: ID` for each row `head` adds over `base` that equals a line `base`'s history deleted."""
    out = []
    listed = git("ls-tree", "-r", "--name-only", head, "--", "docs/working", cwd=cwd).split()
    for path in (one for one in listed if any(fnmatch.fnmatch(one, pattern) for pattern in TABLES)):
        here = row_lines(git("show", f"{head}:{path}", cwd=cwd))
        there = row_lines(git("show", f"{base}:{path}", cwd=cwd))
        for ident, line in here.items():
            if ident not in there and git("log", base, "-1", "--format=%h", "-S", line, "--", path, cwd=cwd).strip():
                out.append(f"{path}: {ident}")
    return sorted(out)
