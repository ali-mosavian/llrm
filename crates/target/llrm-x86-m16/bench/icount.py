"""
Deterministic work of a DOS program: run its EXE in a real-mode emulator (unicorn) and count, inside
one function and everything it calls, the instructions executed and the memory operands they name.

The numbers do not depend on the host, DOSBox's cycle setting or the time of day, so they gate: a
change that makes a benchmark execute more is a regression, whatever the clock says.

DOS is emulated just far enough for what the three runtimes call: file I/O and exit through INT 21h,
the BIOS tick, video and keyboard as a machine with nothing attached. An interrupt it does not know
stops the run and is reported, never guessed.
"""

from __future__ import annotations

import io
import os
import struct
import sys
import tomllib
from pathlib import Path
from dataclasses import field
from dataclasses import dataclass

from unicorn import x86_const
from unicorn import UC_ARCH_X86, UC_HOOK_CODE, UC_HOOK_INTR, UC_MODE_16, Uc, UcError
from unicorn.x86_const import (
    UC_X86_REG_AX, UC_X86_REG_BX, UC_X86_REG_CS, UC_X86_REG_CX, UC_X86_REG_DS, UC_X86_REG_DX, UC_X86_REG_EFLAGS, UC_X86_REG_SI,
    UC_X86_REG_ES, UC_X86_REG_FPCW, UC_X86_REG_IP, UC_X86_REG_SP, UC_X86_REG_SS,
)
from iced_x86 import Decoder, MemorySizeExt, Mnemonic, OpKind, Register, RegisterExt

PSP = 0x1000
LOAD = PSP + 0x10  # the image's first paragraph
MEMORY_KINDS = {OpKind.MEMORY, OpKind.MEMORY_SEG_SI, OpKind.MEMORY_SEG_ESI, OpKind.MEMORY_SEG_RSI, OpKind.MEMORY_ESDI, OpKind.MEMORY_ESEDI, OpKind.MEMORY_ESRDI}
RETURNS = {Mnemonic.RET, Mnemonic.RETF}

# The 486's extra clocks for an operand across a dword boundary, as its CPU file states them (the compiler's price too).
MISALIGNED_CLOCKS = tomllib.loads((Path(__file__).resolve().parents[4] / "machine/tune/x86/i486.toml").read_text())["misaligned_dword_clocks"]


@dataclass
class Counts:
    instructions: int = 0
    memory_operands: int = 0
    # The 486's clocks over the same instructions: vsgcc's table (crates/target/llrm-x86-m32/vsgcc/harness.py), the one the
    # m32 comparison with gcc and clang prices by. A branch taken costs more than one not taken, so it is the stream's, not the count's.
    clocks: int = 0
    # jwlink's far-call rewrite pads the return address with a `nop` that runs where the call's `push cs` sits at an even offset and with a
    # free `ds` prefix where it sits at an odd one (M16-CLOCK-FARCALL-PAD): an odd-sized change earlier in the segment moves the nop between call sites.
    # `pad_nops` are the executed ones, read from the bytes (`0E E8 rel16 90`); `clocks` stays raw, `layout_clocks` is it without them.
    pad_nops: int = 0
    pad_clocks: int = 0
    # Executed operands that cross a dword boundary: the 486 adds 3 clocks to each (i486 data sheet 240440-002, 10.1, assumption 2).
    # Not in `clocks`, which assumes every access aligned as vsgcc's table does: `priced_clocks` adds them.
    misaligned: int = 0
    # The same on the P5's 64-bit bus, 3 clocks each too (Pentium Developer's Manual Vol. 3, 24.2.2): a 2- or 4-byte operand across
    # a 4-byte boundary, an 8-byte one across an 8-byte boundary (p. 3-6); a 10-byte one as its 8 and 2 bytes.
    misaligned_p5: int = 0
    # A whole run's: what DOS's EXEC costs to bring the image into memory (load_clocks), part of `clocks`.
    load: int = 0

    @property
    def layout_clocks(self) -> int:
        return self.clocks - self.pad_clocks

    @property
    def misaligned_clocks(self) -> int:
        return MISALIGNED_CLOCKS * self.misaligned

    @property
    def priced_clocks(self) -> int:
        """`clocks` with each misaligned operand's extra 3: an alignment-blind total ranked a rule that misaligned 663,787
        accesses (jpeg_single -O2) equal to one that misaligned 10 (SLOTS-LOOPWIDTH)."""
        return self.clocks + self.misaligned_clocks


def _prices():
    """vsgcc's `cost`, `multiplier_of` and the prefixes of an instruction's bytes: one table for both targets, not a copy of it."""
    path = str(Path(__file__).resolve().parents[2] / "llrm-x86-m32" / "vsgcc")
    if path not in sys.path:
        sys.path.insert(0, path)
    import harness  # noqa: E402

    return harness.cost, harness.multiplier_of, harness.clocks.prefixes


FACTS = Path(__file__).resolve().parents[4] / "runtime/shared/dos/facts.toml"


def load_clocks(image: int) -> int:
    """What EXEC costs to copy `image` bytes into memory, as DOS's facts state the copy ([image_load]) and the timing table prices it.
    A program that stores zeros pays for them here, as one that zeroes them at run time pays in its own instructions."""
    import tomllib

    _prices()  # puts vsgcc's tables on the path
    import clocks

    load = tomllib.loads(FACTS.read_text())["image_load"]
    return clocks.clocks(load["copy"]) + -(-image // load["cell"]) * clocks.clocks(f"{load['copy']}_cell")


# Instructions a run may take before it is stopped: LLRM_ICOUNT_LIMIT raises it for a program the reference compiler makes slow (Turbo C's
# 8086 long multiply: Turbo C's jpeg_fixed runs 431.9 M and Turbo C++'s 428.8 M, past the former 400 M).
LIMIT = int(os.environ.get("LLRM_ICOUNT_LIMIT", 1_000_000_000))
NEVER_ENTERED = "the region was never entered"


@dataclass
class Run:
    output: bytes = b""
    exit_code: int | None = None
    region: Counts | None = None  # None: the region was never entered
    error: str = ""
    files: dict[str, bytes] = field(default_factory=dict)
    rep_iterations: int = 0  # flat target: the region's repeated string instructions' iterations after the first of each (tools/bench/flatcount.py)


_NAME = {value: name for name, value in vars(Register).items() if name.isupper() and isinstance(value, int)}  # iced's Register is a module of ints


def _linear(uc, one):
    """The linear address of `one`'s memory operand, the way real mode addresses it: the effective segment register's base plus the 16-bit
    (or, with an address-size prefix, 32-bit) offset."""
    offset = one.memory_displacement
    for register, scale in ((one.memory_base, 1), (one.memory_index, one.memory_index_scale)):
        if register != Register.NONE:
            offset += uc.reg_read(getattr(x86_const, f"UC_X86_REG_{_NAME[register]}")) * scale
    wide = any(RegisterExt.is_gpr32(r) for r in (one.memory_base, one.memory_index))
    segment = uc.reg_read(getattr(x86_const, f"UC_X86_REG_{_NAME[one.memory_segment]}"))
    return segment * 16 + (offset & (0xFFFFFFFF if wide else 0xFFFF))


def _segmented(uc, one):
    """The multiplier of a MUL/IMUL whose operand is memory, read through its segment (_linear) at the operand's own width (vsgcc's reader
    takes 4 flat bytes of a 32-bit form)."""
    return int.from_bytes(bytes(uc.mem_read(_linear(uc, one), MemorySizeExt.size(one.memory_size))), "little")


def _crosses(at: int, size: int, unit: int) -> bool:
    """Whether `size` bytes at `at` touch more `unit`-byte units than their size needs."""
    at %= unit
    return (at + size + unit - 1) // unit > (size + unit - 1) // unit


def _misaligned(uc, one) -> tuple[bool, bool]:
    """Whether `one`'s explicit memory operand is misaligned on the 486 (more dwords than its size needs) and on the P5 (an 8-byte
    part across an 8-byte boundary, or what is left of it, under 8 bytes, across a 4-byte one)."""
    if one.mnemonic == Mnemonic.LEA or not any(one.op_kind(at) == OpKind.MEMORY for at in range(one.op_count)):
        return False, False
    size = MemorySizeExt.size(one.memory_size)
    if size < 2:
        return False, False
    at = _linear(uc, one)
    eights, rest = divmod(size, 8)
    p5 = any(_crosses(at + 8 * part, 8, 8) for part in range(eights)) or (rest > 1 and _crosses(at + 8 * eights, rest, 4))
    return _crosses(at, size, 4), p5


def _multiplier(multiplier_of, uc, one):
    """The multiplier operand's value, or None (the table's least) where it cannot be read. A memory operand is read through its segment
    (_segmented): vsgcc's reader is flat and raised on the 16-bit registers, so every such multiply was priced as the table's least."""
    try:
        if one.op_kind(one.op_count - 1) == OpKind.MEMORY:
            return _segmented(uc, one)
        return multiplier_of(uc, one)
    except (KeyError, ValueError, AttributeError):
        return None


def _decode(raw: bytes) -> tuple[int, bool, bool]:
    """(memory operands, is a return, is repeated) of the instruction at the start of `raw`."""
    one = Decoder(16, raw).decode()
    memory = 0 if one.mnemonic == Mnemonic.LEA else sum(1 for at in range(one.op_count) if one.op_kind(at) in MEMORY_KINDS)
    return memory, one.mnemonic in RETURNS, one.has_rep_prefix or one.has_repe_prefix or one.has_repne_prefix


def dos_file(cwd: Path, name: str) -> Path:
    """`C:\\DIR\\FILE` as a path under the program's directory: the drive and the leading backslash name the root, which is `cwd`. DOS names
    ignore case: an existing file of another case (`signal` for `SIGNAL`) is the one named; stft_fixed read -1 from a corpus file `signal`."""
    path = cwd / (name[2:] if name[1:2] == ":" else name).replace("\\", "/").lstrip("/")
    if not path.exists() and path.parent.is_dir():
        for one in path.parent.iterdir():
            if one.name.lower() == path.name.lower():
                return one
    return path


def run(exe: Path, entry: int | None, cwd: Path, limit: int = LIMIT, watch: set | None = None, only: tuple[int, int] | None = None, whole: bool = False, stdin: bytes | None = None, profile: dict | None = None, poison: int | None = None) -> Run:
    """`exe` to its exit; `entry` is the linear address, from the image's first byte, of the function whose
    work is counted (None: count nothing, only run). `only` is a range of such addresses: of the region, what runs outside it
    (the scene around the code under test) is not counted, and the region still ends where `entry` returns. Files the program
    opens live in `cwd`. `whole` counts the program from its first instruction to its exit (the start-up, the runtime and what it calls
    included, and DOS's copy of the image into memory: load_clocks), `entry` unused; `stdin` is what handle 0 reads; `profile` collects how often each address (from the image's first byte) ran. `poison`: memory is filled with this byte before the
    image is loaded (DOS does not zero what it gives a program: a byte the image does not hold must not be assumed zero)."""
    data = exe.read_bytes()
    (_, last, pages, nrel, header, _, _, ss, sp, _, ip, cs, relocations, _) = struct.unpack("<2sHHHHHHHHHHHHH", data[:28])
    size = (pages - 1) * 512 + (last or 512)
    uc = Uc(UC_ARCH_X86, UC_MODE_16)
    uc.mem_map(0, 0x100000)
    if poison is not None:
        uc.mem_write(0, bytes([poison]) * 0x100000)
    uc.mem_write(LOAD * 16, data[header * 16 : size])
    for at in range(nrel):
        offset, segment = struct.unpack("<HH", data[relocations + 4 * at : relocations + 4 * at + 4])
        where = (LOAD + segment) * 16 + offset
        word = struct.unpack("<H", uc.mem_read(where, 2))[0]
        uc.mem_write(where, struct.pack("<H", (word + LOAD) & 0xFFFF))
    uc.mem_write((PSP - 1) * 16, b"Z" + struct.pack("<HH", PSP, 0x9FFF - PSP))  # the one memory block, the last, ours
    uc.mem_write(PSP * 16 + 2, struct.pack("<H", 0x9FFF))
    uc.mem_write(PSP * 16 + 0x2C, struct.pack("<H", 0x0FF0))
    uc.mem_write(PSP * 16 + 0x80, b"\x00\r")
    for register, value in ((UC_X86_REG_DS, PSP), (UC_X86_REG_ES, PSP), (UC_X86_REG_SS, LOAD + ss), (UC_X86_REG_SP, sp), (UC_X86_REG_CS, LOAD + cs), (UC_X86_REG_IP, ip)):
        uc.reg_write(register, value)

    uc.reg_write(UC_X86_REG_FPCW, 0x037F)  # DOS's FPU state; Unicorn's own is 0 (single precision)
    result = Run()
    state = {"active": whole, "done": False, "entry_sp": -1 if whole else 0, "files": {0: io.BytesIO(stdin)} if stdin is not None else {}, "next": 5, "vectors": {}}
    counts = Counts()
    if whole:
        counts.load = load_clocks(size - header * 16)
        counts.clocks = counts.load
    price, multiplier_of, _prefixes = _prices()
    decoded: dict[int, tuple[int, bool, bool]] = {}
    instructions = {}  # address -> iced instruction
    prefixes = {}  # address -> operand- and address-size prefixes it carries
    pads = set()  # addresses of a `nop` that follows `push cs; call near`: jwlink's return-address pad
    target = None if entry is None else LOAD * 16 + entry

    steps = [0]

    def step(uc, address, size, _):
        steps[0] += 1
        if watch is not None:
            watch.add(address - LOAD * 16)
        if profile is not None:
            profile[address - LOAD * 16] = profile.get(address - LOAD * 16, 0) + 1
        if not state["active"]:
            if address != target or state["done"]:
                return
            state["active"] = True
            state["entry_sp"] = uc.reg_read(UC_X86_REG_SP)
        info = decoded.get(address)
        if info is None:
            info = decoded[address] = _decode(bytes(uc.mem_read(address, min(size, 15))))
        memory, returns, repeated = info
        # A repeated string instruction fires the hook once per iteration, and once more with CX at 0, when it does nothing.
        if repeated and uc.reg_read(UC_X86_REG_CX) == 0:
            return
        if only is not None and not only[0] <= address - LOAD * 16 < only[1]:
            # Outside the code counted: what left it (a call, a return) is charged as taken, and nothing here is.
            before = state.get("before")
            if before is not None:
                counts.clocks += price(before[1], True, state["first"], before[2], before[3], before[4])
                state["before"] = None
            if returns and uc.reg_read(UC_X86_REG_SP) == state["entry_sp"]:
                state["active"] = False
                state["done"] = True
            return
        one = instructions.get(address)
        if one is None:
            raw = bytes(uc.mem_read(address, min(size, 15)))
            one = instructions[address] = Decoder(16, raw, ip=address).decode()
            prefixes[address] = _prefixes(raw)
            if raw[:1] == b"\x90" and bytes(uc.mem_read(address - 4, 2)) == b"\x0e\xe8":
                pads.add(address)
        # An instruction costs what it did once the next one's address says whether its branch was taken.
        before = state.get("before")
        if before is not None:
            counts.clocks += price(before[1], address != before[0] + before[1].len, state["first"], before[2], before[3], before[4])
        state["first"] = not (repeated and before is not None and before[0] == address)
        # The 486's multiply is data dependent: its multiplier, read before the instruction runs.
        factor = _multiplier(multiplier_of, uc, one) if one.mnemonic in (Mnemonic.MUL, Mnemonic.IMUL) else None
        state["before"] = (address, one, memory, factor, prefixes[address])
        counts.instructions += 1
        counts.memory_operands += memory
        if memory:
            on486, onp5 = _misaligned(uc, one)
            counts.misaligned += on486
            counts.misaligned_p5 += onp5
        if address in pads:
            counts.pad_nops += 1
            counts.pad_clocks += price(one, False, True, 0, None, prefixes[address])
        if returns and uc.reg_read(UC_X86_REG_SP) == state["entry_sp"]:
            counts.clocks += price(one, True, True, memory, factor, prefixes[address])
            state["active"] = False
            state["done"] = True

    def cstring(segment, offset):
        out = b""
        while (byte := bytes(uc.mem_read(segment * 16 + offset, 1))) != b"\0":
            out += byte
            offset += 1
        return out.decode("latin1")

    def carry(on):
        flags = uc.reg_read(UC_X86_REG_EFLAGS)
        uc.reg_write(UC_X86_REG_EFLAGS, (flags | 1) if on else (flags & ~1))

    def dos_path(name):
        return dos_file(cwd, name)

    def exit_(ax):
        result.exit_code = ax & 0xFF
        uc.emu_stop()

    def open_(ax):
        name = cstring(uc.reg_read(UC_X86_REG_DS), uc.reg_read(UC_X86_REG_DX))
        try:
            handle = state["next"]
            state["files"][handle] = open(dos_path(name), "w+b" if ax >> 8 == 0x3C else "r+b")
            state["next"] += 1
            uc.reg_write(UC_X86_REG_AX, handle)
            carry(False)
        except OSError:
            uc.reg_write(UC_X86_REG_AX, 2)
            carry(True)

    def attributes(ax):
        # Borland's open() asks for the attributes first (_chmod): get (AL=0) says whether the file is there, set (AL=1) is taken.
        if ax & 0xFF == 1:
            carry(False)
            return
        if dos_path(cstring(uc.reg_read(UC_X86_REG_DS), uc.reg_read(UC_X86_REG_DX))).is_file():
            uc.reg_write(UC_X86_REG_CX, 0x20)  # archive
            carry(False)
        else:
            uc.reg_write(UC_X86_REG_AX, 2)  # file not found
            carry(True)

    def read_(ax):
        handle, count = uc.reg_read(UC_X86_REG_BX), uc.reg_read(UC_X86_REG_CX)
        got = state["files"][handle].read(count) if handle in state["files"] else b""
        uc.mem_write(uc.reg_read(UC_X86_REG_DS) * 16 + uc.reg_read(UC_X86_REG_DX), got)
        uc.reg_write(UC_X86_REG_AX, len(got))
        carry(False)

    def write_(ax):
        handle, count = uc.reg_read(UC_X86_REG_BX), uc.reg_read(UC_X86_REG_CX)
        chunk = bytes(uc.mem_read(uc.reg_read(UC_X86_REG_DS) * 16 + uc.reg_read(UC_X86_REG_DX), count))
        if handle in (1, 2):
            result.output += chunk
        else:
            state["files"][handle].write(chunk)
        uc.reg_write(UC_X86_REG_AX, count)
        carry(False)

    def close_(ax):
        file = state["files"].pop(uc.reg_read(UC_X86_REG_BX), None)
        file and file.close()
        carry(False)

    def ioctl_(ax):
        if ax & 0xFF == 0:
            uc.reg_write(UC_X86_REG_DX, 0)  # every handle a file: the runtimes then write through 40h
            carry(False)

    def print_string(ax):
        at = uc.reg_read(UC_X86_REG_DS) * 16 + uc.reg_read(UC_X86_REG_DX)
        text = b""
        while (byte := bytes(uc.mem_read(at + len(text), 1))) != b"$":
            text += byte
        result.output += text

    def print_char(ax):
        result.output += bytes([uc.reg_read(UC_X86_REG_DX) & 0xFF])

    def version(ax):
        uc.reg_write(UC_X86_REG_AX, 0x0005)

    def time_(ax):
        uc.reg_write(UC_X86_REG_CX, 0)
        uc.reg_write(UC_X86_REG_DX, 0)

    def get_vector(ax):
        segment, offset = state["vectors"].get(ax & 0xFF, (0, 0))
        uc.reg_write(UC_X86_REG_BX, offset)
        uc.reg_write(UC_X86_REG_ES, segment)
        carry(False)

    def break_flag(ax):
        uc.reg_write(UC_X86_REG_DX, uc.reg_read(UC_X86_REG_DX) & 0xFF00)  # break checking off
        carry(False)

    def console_io(ax):
        if uc.reg_read(UC_X86_REG_DX) & 0xFF == 0xFF:
            uc.reg_write(UC_X86_REG_EFLAGS, uc.reg_read(UC_X86_REG_EFLAGS) | 0x40)  # no key waiting
        else:
            result.output += bytes([uc.reg_read(UC_X86_REG_DX) & 0xFF])

    def input_status(ax):
        uc.reg_write(UC_X86_REG_AX, ax & 0xFF00)

    def resize(ax):
        room = 0xA000 - uc.reg_read(UC_X86_REG_ES)  # paragraphs from the block to the top of conventional memory
        if uc.reg_read(UC_X86_REG_BX) > room:
            uc.reg_write(UC_X86_REG_BX, room)
            uc.reg_write(UC_X86_REG_AX, 8)  # not enough memory: the program learns how much there is
            carry(True)
        else:
            carry(False)

    def set_vector(ax):
        state["vectors"][ax & 0xFF] = (uc.reg_read(UC_X86_REG_DS), uc.reg_read(UC_X86_REG_DX))
        carry(False)

    def accepted(ax):
        carry(False)

    def seek(ax):
        file = state["files"].get(uc.reg_read(UC_X86_REG_BX))
        if file is None:
            uc.reg_write(UC_X86_REG_AX, 6)  # invalid handle
            carry(True)
            return
        offset = (uc.reg_read(UC_X86_REG_CX) << 16) | uc.reg_read(UC_X86_REG_DX)
        if offset & 0x80000000:
            offset -= 1 << 32
        at = file.seek(offset, ax & 3)
        uc.reg_write(UC_X86_REG_DX, at >> 16)
        uc.reg_write(UC_X86_REG_AX, at & 0xFFFF)
        carry(False)

    def get_directory(ax):
        uc.mem_write(uc.reg_read(UC_X86_REG_DS) * 16 + uc.reg_read(UC_X86_REG_SI), b"\0")  # the root: no leading or trailing backslash
        carry(False)

    def set_dta(ax):
        state["dta"] = (uc.reg_read(UC_X86_REG_DS), uc.reg_read(UC_X86_REG_DX))

    def get_dta(ax):
        segment, offset = state.get("dta", (PSP, 0x80))
        uc.reg_write(UC_X86_REG_ES, segment)
        uc.reg_write(UC_X86_REG_BX, offset)

    def unlink(ax):
        try:
            dos_path(cstring(uc.reg_read(UC_X86_REG_DS), uc.reg_read(UC_X86_REG_DX))).unlink()
            carry(False)
        except OSError:
            uc.reg_write(UC_X86_REG_AX, 2)
            carry(True)

    def find_record(path):
        segment, offset = state.get("dta", (PSP, 0x80))
        name = path.name.upper().encode("latin1")[:12]
        record = struct.pack("<BHHI", 0x20, 0, 0x21, path.stat().st_size) + name + b"\0"
        uc.mem_write(segment * 16 + offset + 0x15, record)

    def find_first(ax):
        pattern = dos_path(cstring(uc.reg_read(UC_X86_REG_DS), uc.reg_read(UC_X86_REG_DX)))
        state["found"] = iter(sorted(path for path in pattern.parent.glob(pattern.name or "*") if path.is_file()))
        find_next(ax)

    def find_next(ax):
        path = next(state["found"], None)
        if path is None:
            uc.reg_write(UC_X86_REG_AX, 18)  # no more files
            carry(True)
        else:
            find_record(path)
            carry(False)

    def current_drive(ax):
        uc.reg_write(UC_X86_REG_AX, (ax & 0xFF00) | 2)  # C:

    def free_space(ax):
        # a drive of 32 MB, all free: AX sectors per cluster, BX free clusters, CX bytes per sector, DX clusters in all
        uc.reg_write(UC_X86_REG_AX, 4)
        uc.reg_write(UC_X86_REG_BX, 0x4000)
        uc.reg_write(UC_X86_REG_CX, 512)
        uc.reg_write(UC_X86_REG_DX, 0x8000)

    # int 21h by function (AH): a service the program reaches that is not here stops the run with its number
    dos = {
        0x4C: exit_, 0x3C: open_, 0x3D: open_, 0x3F: read_, 0x40: write_, 0x3E: close_, 0x44: ioctl_, 0x09: print_string,
        0x02: print_char, 0x30: version, 0x2C: time_, 0x35: get_vector, 0x33: break_flag, 0x06: console_io,
        0x0B: input_status, 0x4A: resize, 0x25: set_vector, 0x0E: accepted, 0x42: seek,
        0x19: current_drive, 0x47: get_directory, 0x1A: set_dta, 0x2F: get_dta, 0x41: unlink, 0x4E: find_first,
        0x4F: find_next, 0x36: free_space, 0x43: attributes, 0x3B: accepted, 0x39: accepted, 0x3A: accepted,
    }

    def interrupt(uc, number, _):
        read, write = uc.reg_read, uc.reg_write
        ax = read(UC_X86_REG_AX)
        ah = ax >> 8
        if watch is not None:
            watch.add(("int", number, ax, read(UC_X86_REG_BX), read(UC_X86_REG_CX), read(UC_X86_REG_DX), read(UC_X86_REG_ES)))
        if number in state["vectors"] and number != 0x21:
            # an interrupt the program installed a handler for (BC's floating-point emulator, on INT 34h-3Dh): enter it
            segment, offset = state["vectors"][number]
            sp, ss = read(UC_X86_REG_SP), read(UC_X86_REG_SS)
            frame = struct.pack("<HHH", read(UC_X86_REG_IP) & 0xFFFF, read(UC_X86_REG_CS), read(UC_X86_REG_EFLAGS) & 0xFFFF)
            uc.mem_write(ss * 16 + ((sp - 6) & 0xFFFF), frame)
            write(UC_X86_REG_SP, (sp - 6) & 0xFFFF)
            write(UC_X86_REG_CS, segment)
            write(UC_X86_REG_IP, offset)
        elif number == 0x21:
            service = dos.get(ah)
            if service is None:
                result.error = f"int 21h ah={ah:#x}"
                uc.emu_stop()
            else:
                service(ax)
        elif number == 0x1A and ah == 0:
            write(UC_X86_REG_CX, 0)
            write(UC_X86_REG_DX, 0)
            write(UC_X86_REG_AX, 0)
        elif number == 0x10:
            if ah == 0x0F:
                write(UC_X86_REG_AX, 0x5003)
                write(UC_X86_REG_BX, 0)
        elif number == 0x11:
            write(UC_X86_REG_AX, 0x0023)  # a floppy, an 8087, 80x25 colour
        elif number == 0x12:
            write(UC_X86_REG_AX, 640)
        elif number == 0x16:
            if ah in (1, 0x11):
                flags = read(UC_X86_REG_EFLAGS)
                write(UC_X86_REG_EFLAGS, flags | 0x40)  # no key waiting
        elif number == 0x33:
            write(UC_X86_REG_AX, 0)  # no mouse
        elif number in (0x28, 0x2A):
            pass  # DOS idle and critical section hooks, with no network and nothing to do
        else:
            result.error = f"int {number:#x}"
            uc.emu_stop()

    uc.hook_add(UC_HOOK_CODE, step)
    uc.hook_add(UC_HOOK_INTR, interrupt)
    try:
        uc.emu_start((LOAD + cs) * 16 + ip, 0xFFFFF, count=limit)
    except UcError as error:
        result.error = result.error or f"emulator: {error} at {uc.reg_read(UC_X86_REG_CS):x}:{uc.reg_read(UC_X86_REG_IP):x}"
    for handle, file in state["files"].items():
        file.close()
    if result.exit_code is None and not result.error and steps[0] >= limit:
        # unicorn stops quietly at `limit` instructions: the program has not finished, not failed to return
        result.error = f"stopped at the {limit}-instruction limit (LLRM_ICOUNT_LIMIT raises it)"
        return result
    if whole and result.exit_code is not None:
        result.region = counts
    elif entry is not None and state["done"]:
        result.region = counts
    elif entry is not None and not result.error:
        result.error = "the region was entered but never returned" if state["active"] else NEVER_ENTERED
    return result
