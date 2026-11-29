"""The m16 datalayout aligns each scalar as Open Watcom's 16-bit compiler places it after a char at its default pack (-zp2).

The datalayout named no f32 or f64, so LLVM's defaults aligned a float 4 and a double 8 where Watcom (and clang's m16 `_Alignof`) give 2.
"""

import re
import subprocess
import sys
import tomllib
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import dosbatch  # noqa: E402

ROOT = Path(__file__).resolve().parents[2]
DATALAYOUT = ROOT / "crates/target/llrm-x86-m16/src/machines/datalayout.toml"
# Each type after a char: Watcom's offset of it is its alignment at the pack.
TYPES = {"long": "i32", "__int64": "i64", "float": "f32", "double": "f64", "long double": "f80"}


def stated(key: str) -> int:
    """The ABI alignment in bytes the datalayout gives `key`."""
    layout = tomllib.loads(DATALAYOUT.read_text())["datalayout"]
    found = re.search(rf"(?:^|-){key}:(\d+)", layout)
    assert found, f"{key} is not stated: {layout}"
    return int(found.group(1)) // 8


def watcom_offsets(tmp: Path) -> list[int]:
    fields = "".join(f"struct s{at} {{ char c; {name} x; }};\n" for at, name in enumerate(TYPES))
    offsets = ", ".join(f"offsetof(struct s{at}, x)" for at in range(len(TYPES)))
    source = tmp / "layout.c"
    # stddef.h's own definition: the cached tree has no built headers.
    source.write_text(f"#define offsetof(t, m) ((unsigned)&(((t *)0)->m))\n{fields}int facts[] = {{ {offsets} }};\n")
    obj = tmp / "layout.obj"
    binbuild = dosbatch.ow_root() / "build" / "binbuild"
    subprocess.run([str(binbuild / "bwcc"), "-zq", "-mm", f"-fo={obj}", str(source)], check=True, capture_output=True)
    listing = subprocess.run([str(binbuild / "bwdis"), str(obj)], check=True, capture_output=True, text=True).stdout
    data = listing.split("_facts:", 1)[1].splitlines()[1]
    words = [int(byte, 16) for byte in data.split()[1 : 1 + 2 * len(TYPES)]]
    return [low | high << 8 for low, high in zip(words[::2], words[1::2])]


def test_each_scalar_is_aligned_as_watcom_places_it_at_its_default_pack(tmp_path):
    placed = dict(zip(TYPES.values(), watcom_offsets(tmp_path)))
    assert {key: stated(key) for key in TYPES.values()} == placed
