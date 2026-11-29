"""The QuickrBasic product's module set and the code bytes of an object: one reading for every QB byte table (qbbars, qbclock text)."""

import re
import shlex
import subprocess


def compiles(tree, target):
    """Token lists of every compile (`-c`) the product's build runs, from `make -n -B TARGET` in TREE."""
    made = subprocess.run(["make", "-n", "-B", target], cwd=tree, capture_output=True, text=True).stdout
    out = []
    for line in made.splitlines():
        try:
            tokens = shlex.split(line)
        except ValueError:
            continue
        if "-c" in tokens[:-1]:
            out.append(tokens)
    return out


def executable(o):
    """Bytes of every section the object marks executable (SHF_EXECINSTR): .text, .text.*, .init, .fini and any named one, the same on every side. A name prefix misses a section a compiler puts code in under another name."""
    r = subprocess.run(["readelf", "-SW", o], capture_output=True, text=True).stdout
    total = 0
    for line in r.splitlines():
        m = re.match(r"\s*\[\s*\d+\]\s+(\S+)\s+\S+\s+\S+\s+\S+\s+([0-9a-f]+)\s+\S+\s+(\S*)", line)
        if m and "X" in m.group(3):
            total += int(m.group(2), 16)
    return total
