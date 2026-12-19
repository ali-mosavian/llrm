#!/usr/bin/env python3
"""Merge single-arch Mach-O executables into fat ones, pairing by file name.

    fatmerge.py <x86_64-dir> <arm64-dir> <out-dir>

cargo-zigbuild 0.25.1 pairs the two architectures' artifacts by position, so a
different compile order gave `llrm-cc` another binary's arm64 slice. A name on
one side only, or a file that is not Mach-O, is an error here, never a skip.
"""
from __future__ import annotations

import os
import struct
import sys
from pathlib import Path

MH_MAGIC_64 = 0xFEEDFACF
FAT_MAGIC = 0xCAFEBABE
# cputype -> log2 of the slice alignment.
ALIGN = {0x01000007: 12, 0x0100000C: 14}


def thin_header(data: bytes, where: str) -> tuple[int, int]:
    """(cputype, cpusubtype) of a 64-bit little-endian Mach-O."""
    if len(data) < 12 or struct.unpack("<I", data[:4])[0] != MH_MAGIC_64:
        raise ValueError(f"{where}: not a 64-bit Mach-O")
    cpu, sub = struct.unpack("<II", data[4:12])
    if cpu not in ALIGN:
        raise ValueError(f"{where}: cputype {cpu:#x} is neither x86_64 nor arm64")
    return cpu, sub


def fat(slices: list[tuple[str, bytes]]) -> bytes:
    """A fat file of the named thin slices, in cputype order."""
    heads = sorted((*thin_header(data, name), data) for name, data in slices)
    if len({cpu for cpu, _, _ in heads}) != len(heads):
        raise ValueError("two slices of one architecture")
    offset = 8 + 20 * len(heads)
    table, body = b"", b""
    for cpu, sub, data in heads:
        align = 1 << ALIGN[cpu]
        pad = -(offset + len(body)) % align
        body += b"\0" * pad
        table += struct.pack(">5I", cpu, sub, offset + len(body), len(data), ALIGN[cpu])
        body += data
    return struct.pack(">II", FAT_MAGIC, len(heads)) + table + body


def executables(directory: Path) -> dict[str, Path]:
    return {p.name: p for p in sorted(directory.iterdir()) if p.is_file() and os.access(p, os.X_OK)}


def merge(first: dict[str, Path], second: dict[str, Path], out: Path) -> list[str]:
    """Write a fat file per name; the two sides must hold the same names."""
    if first.keys() != second.keys():
        only = sorted(first.keys() ^ second.keys())
        raise ValueError(f"names on one side only: {', '.join(only)}")
    out.mkdir(parents=True, exist_ok=True)
    for name in sorted(first):
        data = fat([(str(first[name]), first[name].read_bytes()), (str(second[name]), second[name].read_bytes())])
        target = out / name
        target.write_bytes(data)
        target.chmod(0o755)
    return sorted(first)


def main(argv: list[str]) -> int:
    if len(argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    try:
        names = merge(executables(Path(argv[0])), executables(Path(argv[1])), Path(argv[2]))
    except (ValueError, OSError) as error:
        print(f"fatmerge: {error}", file=sys.stderr)
        return 1
    print(f"fatmerge: {len(names)} fat binaries in {argv[2]}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
