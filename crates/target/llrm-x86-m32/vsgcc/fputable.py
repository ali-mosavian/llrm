"""How a row of the m32 FPU table is judged against the best external: tools/verdict.py, target x87.

Values are (clocks, code bytes).
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[4] / "tools"))
import verdict as judge  # noqa: E402


def missing_reference(columns):
    """True when any reference column (gcc, clang) of a row has no cell: the row is refused, not judged against the next-best column."""
    return not columns or any(v is None for v in columns)


def worse(level, value, refs):
    """Worse than the best of `refs` (gcc, clang)."""
    points = {i: (code, clocks) for i, (clocks, code) in enumerate(refs)}
    return judge.judge("x87", level, (value[1], value[0]), points).sign == 1


def verdict(level, value, gcc, clang):
    """"ok" or "WORSE" for one row."""
    return "WORSE" if worse(level, value, [gcc, clang]) else "ok"
