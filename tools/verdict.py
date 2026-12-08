"""The one judge of a cell against the reference compilers (oversight, 2026-12-08). Every table tool reads it.

A point is (bytes, clocks), None where unmeasured; clocks is whatever speed count the table has. A rule is a list of axes judged in
order: the first on which ours differs from the best reference decides, and only the references tied for best go on to the next.
"""
import collections

BYTES = ("bytes", 1, 0)  # (name, weight of bytes, weight of clocks)
CLOCKS = ("clocks", 0, 1)
NET = ("net", 3, 1)  # 6502: 3 clocks a byte

BYTES_FIRST = (BYTES, CLOCKS)  # clocks only break a byte tie
CLOCKS_ALONE = (CLOCKS,)

LEVELS = ("O1", "O2", "O3", "Os", "Oz")
ALIASES = {"1": "O1", "2": "O2", "3": "O3", "s": "Os", "z": "Oz"}  # as the harnesses write them


def _rules(speed, **by_level):
    return {"O1": speed, "O2": speed, "O3": speed, "Os": BYTES_FIRST, "Oz": BYTES_FIRST, **by_level}


RULES = {
    "x86-m16": _rules(CLOCKS_ALONE),
    "x86-m32": _rules(CLOCKS_ALONE),
    "x86-m64": _rules(CLOCKS_ALONE),
    "x87": _rules(CLOCKS_ALONE),
    "arm64": _rules(CLOCKS_ALONE),
    "wasm": _rules(CLOCKS_ALONE),
    "m68k": _rules(CLOCKS_ALONE),
    "6502": _rules((NET,), O1=BYTES_FIRST),
    "z80": _rules(BYTES_FIRST),
}

CODE_GROWTH_CAP = {"x86-m16": 5}  # percent a change may grow code where clocks alone judge (user, 2026-11-27)

Verdict = collections.namedtuple("Verdict", "sign axis ours best who")
"""sign: -1 better, 0 level, 1 worse, None unmeasured; axis: the one that decided, or that has no number."""


TARGET_ALIASES = {"65c02": "6502", "wasm32": "wasm"}


def target_of(name):
    """The rule's name for a table's: `m68k-68000` is m68k, `x86-m32-linux` x86-m32, `6502-65c02` and `65c02` 6502."""
    found = TARGET_ALIASES.get(name, name)
    while found not in RULES and "-" in found:
        found = found.rsplit("-", 1)[0]
    if found not in RULES:
        raise ValueError(f"verdict: no rule for target {name!r}")
    return found


def rule(target, level):
    level = ALIASES.get(level, level)
    if level not in LEVELS:
        raise ValueError(f"verdict: unknown level {level!r}")
    return RULES[target_of(target)][level]


def growth_cap(target, level):
    """The percent a change may grow code at this level, or None: bytes already judge it, or the target has no cap."""
    return CODE_GROWTH_CAP.get(target_of(target)) if rule(target, level) == CLOCKS_ALONE else None


def over_growth_cap(target, level, code, base_code):
    cap = growth_cap(target, level)
    return cap is not None and code * 100 > base_code * (100 + cap)


def needs_code_size(target, level):
    """Whether a change cannot be judged without both code sizes: bytes rule the level, or the code is capped."""
    return rule(target, level)[0] == BYTES or growth_cap(target, level) is not None


def _value(axis, point):
    _, per_byte, per_clock = axis
    size, clocks = point
    if (per_byte and size is None) or (per_clock and clocks is None):
        return None
    return (per_byte * size if per_byte else 0) + (per_clock * clocks if per_clock else 0)


def judge(target, level, ours, refs):
    """`ours` against `refs` ({name: point}), with no tolerance."""
    axes = rule(target, level)
    tied = dict(refs)
    for axis in axes:
        mine = _value(axis, ours)
        theirs = {name: value for name, point in tied.items() if (value := _value(axis, point)) is not None}
        if mine is None or not theirs:
            return Verdict(None, axis[0], mine, None, None)
        who = min(theirs, key=theirs.get)
        best = theirs[who]
        if mine > best:
            return Verdict(1, axis[0], mine, best, who)
        if mine < best:
            return Verdict(-1, axis[0], mine, best, who)
        tied = {name: tied[name] for name, value in theirs.items() if value == best}
    return Verdict(0, axis[0], mine, best, who)
