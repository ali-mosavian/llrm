"""A symbol at every basic-block leader of an MZ image's code, for a dosrun `:profile`: the profiler credits each executed instruction
to the nearest public symbol at or before it, so the map this writes gives exact block executions.

    uv run --project tools python tools/bench/blockmap.py EXE MAP OUTMAP

Writes OUTMAP (MAP plus a `~MODULE.OFFS` symbol at each leader that has no public one) and OUTMAP.blocks.json
{symbol: {seg, off, lin, mod, insns: [[offset, length, text]]}} for the `*_TEXT` code segments other than `_TEXT`.
"""

from __future__ import annotations

import bisect
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import maps  # noqa: E402

x86 = maps.x86()
FlowControl, Formatter, FormatterSyntax, OpKind = x86.FlowControl, x86.Formatter, x86.FormatterSyntax, x86.OpKind
ENDS = (FlowControl.CONDITIONAL_BRANCH, FlowControl.UNCONDITIONAL_BRANCH, FlowControl.RETURN, FlowControl.INDIRECT_BRANCH, FlowControl.INTERRUPT)


def formatter() -> Formatter:
    out = Formatter(FormatterSyntax.INTEL)
    out.hex_prefix, out.hex_suffix, out.uppercase_hex = "0x", "", False
    out.show_branch_size = False
    return out


def code_segments(listing: Path) -> list[tuple[str, int, int, int]]:
    """(name, frame, offset, size) of each code segment the compiler named `MODULE_TEXT`."""
    out = []
    for line in listing.read_text(errors="replace").splitlines():
        match = maps.SEGMENT.match(line)
        if match and match[1].upper().endswith("_TEXT") and match[1].upper() != "_TEXT":
            out.append((match[1], int(match[2], 16), int(match[3], 16), int(match[4], 16)))
    return out


def leaders(instructions, start: int, size: int, publics: list[int], frame: int) -> set[int]:
    """Block starts: the segment's start; a branch target inside it; the instruction after a branch, jump, return or interrupt; each
    `rep` string instruction and the one after it (dosrun counts a `rep` in chunks); and the first instruction at or after a public
    symbol inside the segment. An absolute symbol (a runtime flag at 0000:xxxx) can land in code: the profiler then credits the
    instructions after it to it, and a block that spans it reads the wrong count."""
    found = {start}
    starts = [one.ip for one in instructions]
    for at, one in enumerate(instructions):
        after = starts[at + 1] if at + 1 < len(starts) else None
        if one.has_rep_prefix or one.has_repe_prefix or one.has_repne_prefix:
            found.add(one.ip)
            if after is not None:
                found.add(after)
        if one.flow_control in ENDS:
            if after is not None:
                found.add(after)
            if one.op_count and one.op0_kind == OpKind.NEAR_BRANCH16 and start <= one.near_branch16 < start + size:
                found.add(one.near_branch16)
    for linear in publics:
        offset = linear - frame * 16
        if start < offset < start + size:
            at = bisect.bisect_left(starts, offset)
            if at < len(starts):
                found.add(starts[at])
    return found


def blocks(exe: bytes, listing: Path) -> tuple[dict, list[str]]:
    """The blocks of every module code segment, and the map lines of the leader symbols the map lacks."""
    header = int.from_bytes(exe[8:10], "little") * 16
    publics = sorted(set(all_publics(listing)))
    text = formatter()
    out, extra = {}, []
    for name, frame, start, size in code_segments(listing):
        if size == 0:
            continue
        code = exe[header + frame * 16 + start : header + frame * 16 + start + size]
        instructions = list(maps.decode(code, start))
        module = name[: -len("_TEXT")]
        ordered = sorted(leaders(instructions, start, size, publics, frame))
        for offset in ordered:
            symbol = f"~{module}.{offset:04x}"
            if frame * 16 + offset not in publics:
                extra.append(f"{frame:04x}:{offset:04x}      {symbol}")
            out[symbol] = {"seg": frame, "off": offset, "lin": frame * 16 + offset, "mod": module, "insns": []}
        for one in instructions:
            owner = ordered[bisect.bisect_right(ordered, one.ip) - 1]
            out[f"~{module}.{owner:04x}"]["insns"].append((one.ip, one.len, text.format(one)))
    return out, extra


def all_publics(listing: Path) -> list[int]:
    """Every public's linear address, absolute ones and a name defined twice included."""
    out = []
    for line in listing.read_text(errors="replace").splitlines():
        match = maps.SYMBOL.match(line)
        if match:
            out.append(int(match[1], 16) * 16 + int(match[2], 16))
    return out


def with_symbols(listing: Path, extra: list[str]) -> str:
    """The map with `extra` after the `Address Symbol` header's underline, where dosrun reads publics."""
    lines = listing.read_text(errors="replace").splitlines()
    for at, line in enumerate(lines):
        if line.split()[:2] == ["Address", "Symbol"]:
            return "\n".join(lines[: at + 2] + extra + lines[at + 2 :]) + "\n"
    raise SystemExit(f"{listing}: no `Address Symbol` table")


def main(argv: list[str]) -> int:
    exe, listing, outmap = Path(argv[0]), Path(argv[1]), Path(argv[2])
    found, extra = blocks(exe.read_bytes(), listing)
    outmap.write_text(with_symbols(listing, extra))
    Path(f"{outmap}.blocks.json").write_text(json.dumps(found))
    print(f"{len(found)} blocks, {len(extra)} symbols added")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
