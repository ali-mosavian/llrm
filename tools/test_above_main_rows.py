"""docs/working/above-main-rows.md: every row has an owner and an exit, and ids are unique."""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from rows_table import COLUMNS, TABLE, rows  # noqa: E402


def test_the_table_has_its_columns_and_rows():
    found = rows(TABLE.read_text())
    assert found and list(found[0]) == COLUMNS


def test_every_row_has_an_owner_and_an_exit():
    missing = [row["id"] for row in rows(TABLE.read_text()) if not row["owner"] or not row["exit"]]
    assert not missing, f"rows without an owner or an exit: {missing}"


def test_a_row_without_an_owner_or_an_exit_is_refused():
    text = TABLE.read_text() + "| AM-999 | x | O2 | clocks | 1 | 2 | +1 | c |  |  |  |\n"
    refused = [row["id"] for row in rows(text) if not row["owner"] or not row["exit"]]
    assert refused == ["AM-999"]


def test_row_ids_are_unique():
    ids = [row["id"] for row in rows(TABLE.read_text())]
    assert len(ids) == len(set(ids))


def test_the_first_row_of_a_table_without_a_separator_line_is_read():
    """rows() skipped two lines for a header and a `|---|` line the table does not have: CONSTRAINED-CONVERT, the first row, was never checked."""
    text = "| id | program/module |\n| A-1 | x |\n| A-2 | y |\n"
    assert [row["id"] for row in rows(text)] == ["A-1", "A-2"]
    assert [row["id"] for row in rows(text.replace("\n", "\n| --- | --- |\n", 1))] == ["A-1", "A-2"]
    lines = [line for line in TABLE.read_text().splitlines() if line.startswith("| ")]
    assert len(rows(TABLE.read_text())) == len(lines) - 1
