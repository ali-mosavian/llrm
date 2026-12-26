#!/usr/bin/env python3
"""The 6502 runtime as an archive of per-routine objects, for ld65 to pull members of by undefined symbol (what cc65 and llvm-mos ship).
usage: mkrt.py LLRM_CC OUT.lib [WORKDIR] [--level=N]. Members: every top-level label of runtime/mos_rt.s (a helper that was private is renamed
`__rt_<name>` and exported, so a user symbol cannot meet it), the BSS cells as one member, and every runtime/compiler-rt file of the groups
`tests/rt_index.sh` lists, compiled per file (`member_flags` of the program's level). rc0..rc25 are equated at ZP (default $80)."""
import re, subprocess, sys, tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
MOS_RT = ROOT / "crates/target/llrm-6502/runtime/mos_rt.s"
SIM_CFG = ROOT / "crates/target/llrm-6502/src/machines/sim6502.cfg"

def split_rt(text, zp=0x80, cells=26, scratch_at=None):
    """{member name: ca65 source} for mos_rt.s text. scratch_at: the BSS scratch cells (`__sa`, `__st`..) are zero-page equates from this
    address, addressed in two bytes where an absolute address takes three (the platform row's `scratch_zero_page`, after the registers)."""
    equates = "".join(f"rc{i} = ${zp + i:02X}\n" for i in range(cells))
    macros, bss, blocks, pending, in_macro, in_bss = [], [], [], [], False, False
    for line in text.splitlines():
        if line.startswith(".macro"):
            in_macro = True
        if in_macro:
            macros.append(line)
            in_macro = not line.startswith(".endmacro")
            continue
        if line.startswith('.segment "BSS"'):
            in_bss = True
        if in_bss:
            bss.append(line)
            in_bss = not line.startswith('.segment "CODE"')
            continue
        m = re.match(r"([A-Za-z_]\w*):", line)
        if line.startswith(".export"):
            pending += [n.strip() for n in line[len(".export"):].split(",")]
            continue
        if m:
            blocks.append([m.group(1), pending, []])
            pending = []
        if blocks:
            blocks[-1][2].append(line)
    exported = {n for _, e, _ in blocks for n in e}
    cell_names = [m.group(1) for l in bss if (m := re.match(r"([A-Za-z_]\w*):", l))]
    rename = {name: f"__rt_{name}" for name, _, _ in blocks if name not in exported}
    def tokens(s):
        return re.sub(r"[A-Za-z_]\w*", lambda m: rename.get(m.group(0), m.group(0)), s)
    # a block that does not end in rts/jmp falls into the next: such blocks are one member
    index = {name: i for i, (name, _, _) in enumerate(blocks)}
    parent = list(range(len(blocks)))
    def find(i):
        while parent[i] != i:
            parent[i] = parent[parent[i]]
            i = parent[i]
        return i
    INVERSE = {"bcc": "bcs", "bcs": "bcc", "beq": "bne", "bne": "beq", "bmi": "bpl", "bpl": "bmi", "bvc": "bvs", "bvs": "bvc"}
    skips = 0
    for i, (name, _, body) in enumerate(blocks):
        # a branch to another block cannot cross objects: it becomes the opposite branch over a jmp
        for at, line in enumerate(body):
            c = re.sub(r";.*", "", line).split()
            if len(c) > 1 and c[0].lower() in INVERSE | {"bra": ""} and c[1] in index and index[c[1]] != i:
                skips += 1
                if c[0].lower() == "bra":
                    body[at] = f"  jmp {c[1]}"
                else:
                    body[at] = f"  {INVERSE[c[0].lower()]} @rt_skip{skips}\n  jmp {c[1]}\n@rt_skip{skips}:"
        code = [re.sub(r";.*", "", l).split() for l in body[1:]]
        code = [c for c in code if c and not c[0].startswith((".", "@")) and not c[0].endswith(":")]
        if i + 1 < len(blocks) and (not code or code[-1][0].lower() not in {"rts", "jmp", "rti", "bra"}):
            parent[find(i + 1)] = find(i)
    groups = {}
    for i in range(len(blocks)):
        groups.setdefault(find(i), []).append(i)
    sizes = {m.group(1): int(m.group(2)) for l in bss if (m := re.match(r"([A-Za-z_]\w*):\s*\.res\s+(\d+)", l))}
    scratch = ""
    if scratch_at is not None:
        at = scratch_at
        for name in cell_names:
            scratch += f"{name} = ${at:02X}\n"
            at += sizes[name]
        assert at <= 0x100, "the scratch cells do not fit in zero page"
    head = ".autoimport +\n" + equates + scratch + "\n".join(macros) + "\n"
    out = {}
    for members in groups.values():
        names = [rename.get(blocks[i][0], blocks[i][0]) for i in members]
        body = "\n".join(tokens("\n".join(blocks[i][2])) for i in members)
        out[names[0]] = head + ".export " + ", ".join(names) + "\n" + body + "\n"
    if scratch_at is None:
        out["__rt_cells"] = head + ".export " + ", ".join(cell_names) + "\n" + "\n".join(bss) + "\n"
    return out

def member_flags(level):
    """Which runtime a program of `-O{level}` links: built for speed at the speed levels, for size at every other."""
    return ["-O2"] if level in ("2", "3", "max") else ["-Os"]

SCRATCH_CELLS = 15  # `__sa`, `__ra`, `__st`, `__sr`, `__sg` of mos_rt.s

def platform_of(target):
    """The platform row (`machines/<name>.toml`) of an llrm-cc target such as `6502-sim65` or `65c02-sim65`."""
    return "sim65-cc65"

def platform_row(platform):
    import tomllib
    return tomllib.loads((ROOT / "crates/target/llrm-6502/src/machines" / f"{platform}.toml").read_text())["platform"]

def scratch_zero_page(platform):
    """Zero-page bytes after the registers that the platform row leaves the runtime's scratch (`scratch_zero_page`; 0 where not said)."""
    return int(platform_row(platform).get("scratch_zero_page", 0))

def scratch_address(platform):
    """Where the runtime's scratch cells start (after the registers) on a platform whose row has the bytes, else None (BSS)."""
    row = platform_row(platform)
    if scratch_zero_page(platform) < SCRATCH_CELLS:
        return None
    return row["imag_base"] + row.get("zero_page", 16)

def startup(platform="sim65-cc65"):
    """The object a program is linked with first: a constructor (cc65 runs them before `main`) that points the soft stack, rc0:rc1, at the
    platform's `soft_stack`. The platform's numbers are read from its description, not copied."""
    import tomllib
    p = tomllib.loads((ROOT / "crates/target/llrm-6502/src/machines" / f"{platform}.toml").read_text())["platform"]
    return (f".constructor __rt_init, 24\nrc0 = ${p['imag_base']:02X}\nrc1 = ${p['imag_base'] + 1:02X}\n.code\n__rt_init:\n"
            f"  lda #<${p['soft_stack']:04X}\n  sta rc0\n  lda #>${p['soft_stack']:04X}\n  sta rc1\n  rts\n")

def config(texts):
    """The ld65 config of a program whose ca65 texts are `texts`: cc65's stock one aligns no segment, so the project's, its segments
    aligned as far as the widest `.align` and no further (the fill is bytes of the image)."""
    widest = max((int(n) for text in texts for n in re.findall(r"^\.align (\d+)$", text, re.M)), default=1)
    return SIM_CFG.read_text().replace("align = 256", f"align = {widest}")

def pulled(map_text):
    """{object or archive member: bytes of CODE+RODATA+DATA} the link took, without the driver and cc65's own library."""
    sizes, cur = {}, None
    for line in map_text[map_text.index("Modules list"):map_text.index("Segment list")].splitlines():
        if line.endswith(":") and not line.startswith(" "):
            cur = line[:-1]
        elif cur and re.match(r"\s+(CODE|RODATA|DATA|ALIGNED|ALIGNEDRO)\s", line) and "sim6502.lib" not in cur and cur != "d.o":
            name = re.sub(r".*\((.*)\)", r"\1", cur)
            sizes[name] = sizes.get(name, 0) + int(re.search(r"Size=([0-9A-F]+)", line).group(1), 16)
    return sizes

def main():
    args = [a for a in sys.argv[1:] if not a.startswith("--")]
    if "--startup" in sys.argv:
        print(startup(), end="")
        return
    if "--config" in sys.argv:
        print(config([Path(one).read_text() for one in args]), end="")
        return
    target = next((a.split("=", 1)[1] for a in sys.argv if a.startswith("--target=")), "6502-sim65")
    level = next((a.split("=", 1)[1] for a in sys.argv if a.startswith("--level=")), "s")
    cc, out = args[0], Path(args[1]).resolve()
    rt_text = Path(next((a.split("=", 1)[1] for a in sys.argv if a.startswith("--rt=")), MOS_RT)).read_text()
    work = Path(args[2]) if len(args) > 2 else Path(tempfile.mkdtemp(prefix="rt-"))
    work.mkdir(parents=True, exist_ok=True)
    sys.path.insert(0, str(HERE))
    import crlib
    rt = ROOT / "runtime" / "compiler-rt"
    sources = {f"mos_{k}": v for k, v in split_rt(rt_text, scratch_at=scratch_address(platform_of(target))).items()}
    for f in sorted(set(crlib.index(rt).values())):
        sources[f.replace("/", "_")[:-2]] = ".autoimport +\n" + crlib.member(rt, cc, f, member_flags(level), target)
    objs = []
    for stem, text in sources.items():
        (work / f"{stem}.s").write_text(text)
        a = subprocess.run(["ca65", "-t", "sim65c02" if target.startswith("65c02") else "sim6502", "-I", str(rt / "config/6502"), "-o", f"{stem}.o", f"{stem}.s"], cwd=work, capture_output=True, text=True)
        if a.returncode:
            sys.exit(f"ca65 {stem}: {a.stderr[-200:]}")
        objs.append(f"{stem}.o")
    out.unlink(missing_ok=True)
    subprocess.run(["ar65", "a", str(out), *objs], cwd=work, check=True)
    print(f"{out}: {len(objs)} members")

if __name__ == "__main__":
    main()
