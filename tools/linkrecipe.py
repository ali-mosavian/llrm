#!/usr/bin/env python3
"""A target's link recipe, read from its `object.toml`: the one place that says how its objects are assembled and linked.

    linkrecipe.py TARGET assembler   the assembler's flag for the object format the target writes
    linkrecipe.py TARGET format      the linker's format words (`format dos`)
    linkrecipe.py TARGET FIELD       one `[link]` field (`first`, `last`, `final`, `options`, `loader`), words
    linkrecipe.py TARGET ld-emulation  GNU ld's -m for the target's ELF objects
    linkrecipe.py TARGET coff-machine  lld-link's /machine: for the target's COFF objects
    linkrecipe.py TARGET symbol NAME   how the target's object spells the C function NAME under its default ABI
"""

import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# jwasm's flag for each object format a target may write.
ASSEMBLER = {"omf": "-omf"}


def recipe(target: str) -> dict:
    """`target`'s `object.toml`, parsed."""
    with open(ROOT / "crates" / "target" / f"llrm-{target}" / "src" / "machines" / "object.toml", "rb") as text:
        return tomllib.load(text)


def modes() -> dict[str, int]:
    """Each target's gcc `-m` number, from its `datalayout.toml`: the one place that says."""
    found = {}
    for crate in sorted((ROOT / "crates" / "target").glob("llrm-x86-m*")):
        # A select crate (llrm-x86-m16-select) holds generated code, not a description.
        if not (crate / "src" / "machines" / "datalayout.toml").is_file():
            continue
        with open(crate / "src" / "machines" / "datalayout.toml", "rb") as text:
            found[crate.name.removeprefix("llrm-")] = tomllib.load(text)["mode"]
    return found


def unknown(targets: list[str]) -> str | None:
    """Why `targets` are not all target names (`modes`), naming the valid ones; None when they are."""
    wrong = [one for one in targets if one not in modes()]
    return f"not a target: {', '.join(wrong)} (targets: {', '.join(modes())})" if wrong else None


def named(mode: int) -> str:
    """The target `-m<mode>` names."""
    return next(name for name, one in modes().items() if one == mode)


def assembler(target: str) -> str:
    """The flag that makes the assembler write `target`'s object format."""
    return ASSEMBLER[recipe(target)["default"]]


def default_abi(target: str) -> str:
    """The ABI family `target` has without `-mabi=` (`calling.toml`'s `default`), as the flag spells it."""
    with open(ROOT / "crates" / "target" / f"llrm-{target}" / "src" / "machines" / "calling.toml", "rb") as text:
        return tomllib.load(text)["default"]


def symbol(target: str, name: str, form: str | None = None) -> str:
    """`name` as the target's object spells a function of the default ABI's convention: `calling.toml`'s symbol pattern, `*` the name.
    A convention states what it differs in from the one it is `like`; `form` is the object format, the target's own by default."""
    with open(ROOT / "crates" / "target" / f"llrm-{target}" / "src" / "machines" / "calling.toml", "rb") as text:
        table = tomllib.load(text)
    convention = table["abi"][table["default"]]["convention"]
    while "symbol" not in table[convention]:
        convention = table[convention]["like"]
    pattern = table[convention]["symbol"][form or recipe(target)["default"]]
    return pattern.replace("^*", name.upper()).replace("*", name)


def undecorated(target: str, spelled: str) -> str:
    """The function name a default-ABI symbol `spelled` is: `symbol` the other way round; `spelled` itself where it is not that shape."""
    probe = symbol(target, "\0")
    head, tail = probe.split("\0")
    if spelled.startswith(head) and spelled.endswith(tail) and len(spelled) > len(head) + len(tail):
        return spelled[len(head) : len(spelled) - len(tail)]
    return spelled


def link(target: str, field: str) -> list[str]:
    """One field of `target`'s `[link]`, as the words a linker command takes."""
    value = recipe(target)["link"][field]
    return value if isinstance(value, list) else [value]


def ld_emulation(target: str) -> str:
    """GNU ld's `-m` for the target's ELF objects: `[link.elf]`'s `emulation`."""
    return recipe(target)["link"]["elf"]["emulation"]


def coff_machine(target: str) -> str:
    """lld-link's `/machine:` for the target's COFF objects: `[link.coff]`'s `machine`."""
    return recipe(target)["link"]["coff"]["machine"]


if __name__ == "__main__":
    target, field = sys.argv[1], sys.argv[2]
    if field == "symbol":
        sys.exit(print(symbol(target, sys.argv[3])))
    print({"assembler": lambda: assembler(target), "ld-emulation": lambda: ld_emulation(target), "coff-machine": lambda: coff_machine(target)}.get(field, lambda: " ".join(link(target, field)))())
