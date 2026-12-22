"""The targets' LLVM facts, read from `crates/target/*/src/machines`: tools name no triple, CPU or datalayout themselves."""
from __future__ import annotations

import os
import re
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def _described() -> dict[str, tuple[Path, dict]]:
    """`m<mode>` -> its `machines` directory and its datalayout.toml."""
    found = ((path.parent, tomllib.loads(path.read_text())) for path in sorted((ROOT / "crates/target").glob("*/src/machines/datalayout.toml")))
    return {f"m{one['mode']}": (machines, one) for machines, one in found}


def targets() -> dict[str, dict]:
    """`m<mode>` -> its datalayout.toml (mode, datalayout, llvm_triple, llvm_cpu, tti)."""
    return {name: one for name, (_, one) in _described().items()}


def c_convention(which: str) -> int:
    """MIR's number for what LLVM's C convention is on the target's triple: on a System V one that of the `sysv` ABI (calling.toml),
    else 0, C's own."""
    machines, layout = _described()[which]
    if "-linux-" not in layout["llvm_triple"]:
        return 0
    calling = tomllib.loads((machines / "calling.toml").read_text())
    abi = calling.get("abi", {}).get("sysv")
    cc = calling[abi["convention"]]["cc"] if abi else "cdecl"
    if cc == "cdecl":
        return 0
    opcodes = (ROOT / "crates/ir/llrm-mir/src/opcode.rs").read_text()
    constant = re.search(rf'\("{cc}cc", (\w+)\)', opcodes)[1]  # `CONVENTIONS`
    return int(re.search(rf"^pub const {constant}: u32 = (\d+);", opcodes, re.M)[1])


def default() -> str:
    """The target the oracles compare at unless LLRM_DIFFTEST_TARGET (or `host`) says otherwise: the widest."""
    all_ = targets()
    return os.environ.get("LLRM_DIFFTEST_TARGET", max(all_, key=lambda name: all_[name]["mode"]))


def triple_cpu(which: str | None = None) -> list[str]:
    """opt's `-mtriple` and `-mcpu` for the target; none for `host`, which restates an old claim at opt's own default."""
    which = which or default()
    if which == "host":
        return []
    one = targets()[which]
    triple, cpu = one["llvm_triple"], one["llvm_cpu"]
    return [f"-mtriple={triple}", f"-mcpu={cpu}"]


def opt_args(which: str | None = None) -> list[str]:
    """`triple_cpu` and `--data-layout`: a dump carries neither, and opt prices for x86-64 without them."""
    which = which or default()
    return [] if which == "host" else [*triple_cpu(which), f"--data-layout={targets()[which]['datalayout']}"]
