"""fatmerge: fat binaries pair the two architectures by file name."""
from __future__ import annotations

import struct
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fatmerge as fm  # noqa: E402

X86, ARM = 0x01000007, 0x0100000C


def thin(cpu: int, tag: bytes) -> bytes:
    return struct.pack("<IIIIIII", fm.MH_MAGIC_64, cpu, 3, 2, 0, 0, 0) + tag * 100


def slices(fat_bytes: bytes) -> dict[int, bytes]:
    count = struct.unpack(">I", fat_bytes[4:8])[0]
    out = {}
    for i in range(count):
        cpu, _, offset, size, _ = struct.unpack(">5I", fat_bytes[8 + 20 * i : 28 + 20 * i])
        out[cpu] = fat_bytes[offset : offset + size]
    return out


def side(directory: Path, cpu: int, names: list[str]) -> dict[str, Path]:
    directory.mkdir()
    for name in names:
        path = directory / name
        path.write_bytes(thin(cpu, name.encode()))
        path.chmod(0o755)
    return fm.executables(directory)


def test_fat_binaries_pair_by_name_whatever_the_order(tmp_path):
    """zigbuild 0.25.1 zipped the two lists by position: llrm-cc got llrm-llc's arm64 slice, 18 of 22 fat binaries were wrong and `file` said fine."""
    first = side(tmp_path / "x", X86, ["alpha", "beta"])
    second = side(tmp_path / "a", ARM, ["alpha", "beta"])
    swapped = dict(reversed(list(second.items())))
    names = fm.merge(first, swapped, tmp_path / "out")
    assert names == ["alpha", "beta"]
    for name in names:
        got = slices((tmp_path / "out" / name).read_bytes())
        assert got == {X86: thin(X86, name.encode()), ARM: thin(ARM, name.encode())}


def test_a_name_on_one_side_only_is_an_error(tmp_path):
    """llrm-nib was skipped silently: one architecture had a binary the other lacked."""
    first = side(tmp_path / "x", X86, ["alpha", "nib"])
    second = side(tmp_path / "a", ARM, ["alpha"])
    with pytest.raises(ValueError, match="nib"):
        fm.merge(first, second, tmp_path / "out")


def test_a_file_that_is_not_macho_is_an_error(tmp_path):
    """zigbuild skipped a pair when one side was not Mach-O (an rlib); a skipped binary must fail the build."""
    first = side(tmp_path / "x", X86, ["alpha"])
    second = side(tmp_path / "a", ARM, ["alpha"])
    second["alpha"].write_bytes(b"!<arch>\n")
    with pytest.raises(ValueError, match="not a 64-bit Mach-O"):
        fm.merge(first, second, tmp_path / "out")
