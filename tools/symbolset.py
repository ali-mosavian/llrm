"""The global symbols an object defines, and the difference between two objects' sets.

A byte or instruction column that sums two builds of a unit is void when one build lost a function: the smaller sum is a missing function,
not a better compile. Every column builder asks `differs` first and reports a unit whose sets differ instead of summing it. Only global
definitions count (T D B R C): a static helper may be inlined away or outlined by any compiler, and weak definitions (inline functions) are
emitted on use.
"""
import subprocess

GLOBAL_TYPES = ('T', 'D', 'B', 'R', 'C')


def defined_globals(obj):
    out = subprocess.run(['nm', '--defined-only', '-P', obj], capture_output=True, text=True, check=True).stdout
    return {f[0] for f in map(str.split, out.splitlines()) if len(f) > 1 and f[1] in GLOBAL_TYPES}


def differs(ref_obj, obj):
    """(defined in ref, lacking in obj; defined in obj, lacking in ref), sorted name lists; both empty when the two define the same globals."""
    ref, other = defined_globals(ref_obj), defined_globals(obj)
    return sorted(ref - other), sorted(other - ref)


def message(name, missing, extra):
    return f'symbol set differs: {name}: lacks {missing[:6]} extra {extra[:6]}'
