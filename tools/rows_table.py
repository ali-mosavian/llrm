"""The rows table, docs/working/above-main-rows.md: one place that reads it."""

from __future__ import annotations

from pathlib import Path

TABLE = Path(__file__).resolve().parents[1] / "docs/working/above-main-rows.md"
COLUMNS = ["id", "program/module", "level", "metric", "main", "parity", "delta", "cause", "owner", "exit", "PR"]


def row_cells(line: str) -> list[str]:
    return [cell.strip() for cell in line.strip().strip("|").split("|")]


def rows(text: str) -> list[dict[str, str]]:
    """The table's rows by column name; a `| --- |` separator line, where there is one, is not a row."""
    lines = [row_cells(line) for line in text.splitlines() if line.startswith("|")]
    lines = [cells for cells in lines if not all(set(cell) <= set("-: ") for cell in cells)]
    return [dict(zip(lines[0], cells)) for cells in lines[1:]]
