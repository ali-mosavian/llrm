"""A virtual cell, as the z80 owner table marks it (informational: the verdicts are tools/verdict.py's).

A point is a tuple of costs, one per axis, lower is better (bytes, clocks: the caller fixes the order). Each axis has a bar:
the best of the references on it.
"""


def is_virtual(refs):
    """No single reference attains the bar on every axis (one has the best clocks, another the best bytes)."""
    bars = tuple(min(axis) for axis in zip(*refs))
    return bool(refs) and all(r != bars for r in refs)
