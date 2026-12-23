"""`uv run --project tools python -m unittest discover -s crates/target/llrm-x86-m16/bench -p "test_icount.py"`"""

import os
import sys
import tempfile
import subprocess
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
REPO = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(REPO / "tools" / "dosbatch"))
sys.path.insert(0, str(REPO / "tools" / "bench"))

import maps  # noqa: E402
import icount  # noqa: E402
from dosbatch import BIN  # noqa: E402

# A region of known cost: 1 + 5*2 + 4 + 16 (the REP) + 3 = 34 instructions, 2*16 + 2 = 34 memory operands.
PROGRAM = """\
.model small
.386
.stack 256
.data
src dw 16 dup (1)
dst dw 16 dup (0)
.code
region proc near
    mov cx, 5
l1: dec cx
    jnz l1
    mov cx, 16
    mov si, offset src
    mov di, offset dst
    cld
    rep movsw
    mov ax, [src]
    mov [dst], ax
    ret
region endp
other proc near
    mov cx, 0
    mov si, offset src
    mov di, offset dst
    rep movsw
    ret
other endp
start:
    mov ax, @data
    mov ds, ax
    mov es, ax
    call region
    call other
    mov ax, 4C00h
    int 21h
end start
"""


def build(directory: Path) -> tuple[Path, Path]:
    (directory / "T.ASM").write_text(PROGRAM)
    subprocess.run([str(BIN / "jwasm"), "-q", "-c", "-Cp", "-Zg", "-omf", f"-Fo{directory}/T.OBJ", str(directory / "T.ASM")], check=True)
    subprocess.run([str(BIN / "jwlink"), "option", "quiet", f"option", f"map={directory}/T.MAP", "format", "dos", "name", str(directory / "T.EXE"), "file", str(directory / "T.OBJ")], check=True)
    return directory / "T.EXE", directory / "T.MAP"


@unittest.skipUnless((BIN / "jwasm").exists(), "needs jwasm and jwlink beside llrm's binaries (cargo build)")
class CountTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.directory = Path(self.temp.name)
        self.exe, self.listing = build(self.directory)

    def tearDown(self):
        self.temp.cleanup()

    def test_only_the_code_named_is_counted_and_the_region_still_ends_at_its_return(self):
        """A scene around the code under test (d_faces' stand-ins) was counted with it: `only` limits the count to a range of the
        image, and the `ret` that ends the region is outside the range here."""
        entry = maps.find(maps.symbols(self.listing), "region")
        # `mov cx, 5` and `dec cx` (4 bytes) are 1 + 5 instructions; the rest of the region is outside.
        result = icount.run(self.exe, entry, self.directory, only=(entry, entry + 4))
        self.assertEqual(result.error, "")
        self.assertEqual(result.region.instructions, 6)

    def test_a_region_costs_what_its_instructions_add_up_to(self):
        """The first count read 155 for this region: a REP fires the hook once per iteration and the count also multiplied by CX."""
        entry = maps.find(maps.symbols(self.listing), "region")
        result = icount.run(self.exe, entry, self.directory)
        self.assertEqual(result.error, "")
        self.assertEqual((result.region.instructions, result.region.memory_operands), (34, 34))

    def test_a_region_costs_the_486s_clocks_by_vsgccs_table(self):
        """1 + 5 dec + 4 jnz taken at 3 and one not at 1 + 3 movs at 1 + cld at 2 + the rep movsw (15 for the first,
        3 for each of the 15 after) + 2 movs + a ret at 5 = 91. A branch taken costs more than one not taken: the
        stream's price, not the count's."""
        entry = maps.find(maps.symbols(self.listing), "region")
        result = icount.run(self.exe, entry, self.directory)
        self.assertEqual(result.region.clocks, 1 + 5 + (4 * 3 + 1) + 3 + 2 + (15 + 15 * 3) + 2 + 5)

    def test_a_rep_with_nothing_to_repeat_costs_nothing(self):
        """The hook still fires once with CX at 0: 4 instructions in `other`, not 5, and no memory operand."""
        entry = maps.find(maps.symbols(self.listing), "other")
        result = icount.run(self.exe, entry, self.directory)
        self.assertEqual((result.region.instructions, result.region.memory_operands), (3 + 1, 0))

    def test_a_whole_program_is_counted_from_its_first_instruction_to_its_exit(self):
        """A program with no region to name (tests/run's, for the clocks sweep) counted nothing: `entry=None` only ran it.
        `whole` counts the 34 of `region`, the 4 of `other` and the 7 of the start-up, the exit's `int 21h` included."""
        result = icount.run(self.exe, None, self.directory, whole=True)
        self.assertEqual((result.error, result.exit_code), ("", 0))
        self.assertEqual(result.region.instructions, 34 + 4 + 7)

    def test_a_profile_counts_each_address_as_often_as_it_ran(self):
        """A hot loop in grep.bas (2.1x the clocks of main) was found by reading two listings: `profile` names the addresses that ran, and how often."""
        entry = maps.find(maps.symbols(self.listing), "region")
        profile = {}
        icount.run(self.exe, None, self.directory, whole=True, profile=profile)
        # `mov cx, 5` (3 bytes), then `dec cx`: the loop body runs five times
        self.assertEqual((profile[entry], profile[entry + 3]), (1, 5))

    def test_a_function_the_program_never_calls_is_reported_not_counted_as_zero(self):
        result = icount.run(self.exe, 0x7000, self.directory)
        self.assertIsNone(result.region)
        self.assertIn("never entered", result.error)


EXIT_WITH = """\
.model small
.386
.stack 256
.data
{data}
.code
start:
    mov ax, @data
    mov ds, ax
{body}
    mov ah, 4Ch
    int 21h
end start
"""


@unittest.skipUnless((BIN / "jwasm").exists(), "needs jwasm and jwlink beside llrm's binaries (cargo build)")
class ServiceTests(unittest.TestCase):
    def run_body(self, body: str, file: bytes = b"", data: str = "dummy db 0"):
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp)
            (directory / "S.ASM").write_text(EXIT_WITH.format(body=body, data=data))
            (directory / "DATA.BIN").write_bytes(file)
            subprocess.run([str(BIN / "jwasm"), "-q", "-c", "-Cp", "-Zg", "-omf", f"-Fo{directory}/S.OBJ", str(directory / "S.ASM")], check=True)
            subprocess.run([str(BIN / "jwlink"), "option", "quiet", "format", "dos", "name", str(directory / "S.EXE"), "file", str(directory / "S.OBJ")], check=True)
            return icount.run(directory / "S.EXE", None, directory, whole=True)

    def test_zeros_the_image_stores_cost_their_load_as_zeros_the_program_writes_cost_their_stores(self):
        """A whole run counted from the first instruction: 4096 zero bytes stored in the image were free, while the same bytes zeroed
        by the program cost their `rep stosw`, so a link that stored zeros read faster than one that zeroed them (FAR_BSS, 11-29).
        DOS copies the image in: 2048 words at the 486's 3 clocks each (rep_movs_cell) is at least 6144 clocks."""
        empty = self.run_body("")
        stored = self.run_body("", data="dummy db 0\nzeros db 4096 dup (0)")
        zeroed = self.run_body("    push ds\n    pop es\n    mov di, offset zeros\n    mov cx, 2048\n    xor ax, ax\n    cld\n    rep stosw",
                               data="dummy db 0\n.data?\nzeros db 4096 dup (?)")
        self.assertGreaterEqual(stored.region.clocks - empty.region.clocks, 2048 * 3)
        self.assertEqual(stored.region.clocks - stored.region.load, empty.region.clocks - empty.region.load)  # the same instructions
        self.assertGreaterEqual(zeroed.region.clocks - empty.region.clocks, 2048 * 4)  # rep_stos_cell
        self.assertLess(zeroed.region.load - empty.region.load, 2048 * 3)  # it stores no zeros

    def test_an_instruction_the_program_rewrites_is_priced_as_what_runs(self):
        """BC's floating-point emulator rewrites each `int 34h`-`3Dh` as a `nop` and an x87 instruction once it has run. The count kept the first
        decode of an address: nbody_single's loops paid 30 clocks for each `nop`, 4 times the program's clocks."""
        body = "    mov cx, 2\nagain:\n    cli\n    mov byte ptr cs:[again], {opcode}\n    loop again"
        kept, rewritten = (self.run_body(body.format(opcode=opcode)) for opcode in ("0FAh", "90h"))
        self.assertEqual((kept.error, rewritten.error), ("", ""))
        self.assertEqual(kept.region.clocks - rewritten.region.clocks, 5 - 1)  # the second `cli`, a `nop` by then

    def test_a_program_that_asks_for_the_current_drive_runs_to_its_exit(self):
        """`int 21h ah=19h` (QuickBASIC's startup, grep.bas and stft_single.bas) stopped the run with `int 21h ah=0x19`: those
        programs had no clock row. The drive is C: (2) and AL carries it to the exit code."""
        result = self.run_body("    mov ah, 19h\n    int 21h\n    mov bl, al\n    mov al, bl")
        self.assertEqual((result.error, result.exit_code), ("", 2))

    def test_a_program_that_asks_for_the_free_disk_space_runs_to_its_exit(self):
        """`int 21h ah=36h` (pds71 and vbdos runtimes of grep, stft_fixed and stft_single) stopped the run with `int 21h ah=0x36`:
        six reference cells had no clock row. The drive has room: AX is the sectors per cluster, not 0FFFFh (invalid drive)."""
        result = self.run_body("    mov ah, 36h\n    mov dl, 0\n    int 21h\n    mov bl, 0\n    cmp ax, 0FFFFh\n    je done\n    mov bl, 5\ndone:\n    mov al, bl")
        self.assertEqual((result.error, result.exit_code), ("", 5))

    def test_a_file_opened_by_its_drive_and_root_path_is_found_in_the_programs_directory(self):
        """QuickBASIC names a file `C:\\DATA.BIN` once the drive is known: the emulator looked for a file of that very name, opened
        nothing and the program printed 0 where stft_single.bas and grep.bas want 78803551 and 4745."""
        body = """    mov dx, offset fname
    mov ax, 3D00h
    int 21h
    jc fail
    mov bx, ax
    mov dx, offset buf
    mov cx, 1
    mov ah, 3Fh
    int 21h
    mov al, buf
    jmp done
fail:
    mov al, 99
done:"""
        result = self.run_body(body, bytes([7]), "fname db 'C:\\DATA.BIN', 0\nbuf db 0")
        self.assertEqual((result.error, result.exit_code), ("", 7))

    def test_a_program_that_asks_for_a_files_attributes_learns_whether_it_exists(self):
        """Borland's open() calls `int 21h ah=43h` first: bcc, tc and tcpp stopped with `int 21h ah=0x43` on jpeg_single, jpeg_fixed,
        stft_single and stft_fixed and had no reference row. Found: carry clear; missing: carry set, AX=2."""
        body = """    mov dx, offset fname
    mov ax, 4300h
    int 21h
    jc fail
    mov al, 7
    jmp done
fail:
    mov al, ah
    cmp ax, 2
done:"""
        found = self.run_body(body, b"x", "fname db 'DATA.BIN', 0")
        self.assertEqual((found.error, found.exit_code), ("", 7))
        missing = self.run_body(body.replace("DATA", "NONE"), b"x", "fname db 'NONE.BIN', 0")
        self.assertEqual((missing.error, missing.exit_code), ("", 0))

    def test_a_program_still_running_at_the_limit_says_so(self):
        """tc and tcpp run stft_fixed and jpeg_fixed past 400 M instructions (8086 long multiply): the cells read "the region was entered but
        never returned", as if the program were broken. The run stopped at the limit; it says that."""
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp)
            (directory / "S.ASM").write_text(EXIT_WITH.format(body="spin:\n    jmp spin", data="dummy db 0"))
            subprocess.run([str(BIN / "jwasm"), "-q", "-c", "-Cp", "-Zg", "-omf", f"-Fo{directory}/S.OBJ", str(directory / "S.ASM")], check=True)
            subprocess.run([str(BIN / "jwlink"), "option", "quiet", "format", "dos", "name", str(directory / "S.EXE"), "file", str(directory / "S.OBJ")], check=True)
            result = icount.run(directory / "S.EXE", None, directory, limit=5000, whole=True)
        self.assertIn("5000-instruction limit", result.error)


class MapTests(unittest.TestCase):
    def test_a_name_matches_as_each_language_spells_it(self):
        table = {"_bench_sieve": 24, "BENCHSIEVE": 86, "BENCHFRAMES&": 9}
        self.assertEqual(maps.find(table, "bench_sieve"), 24)
        self.assertEqual(maps.find(table, "BenchFrames"), 9)
        self.assertIsNone(maps.find(table, "bench_crc"))





def test_a_dos_name_finds_the_file_of_another_case(tmp_path):
    """stft_fixed opens SIGNAL and the corpus file is `signal`: the emulator opened nothing and the program printed -1."""
    (tmp_path / "signal").write_bytes(b"x")
    assert icount.dos_file(tmp_path, "SIGNAL") == tmp_path / "signal"
    assert icount.dos_file(tmp_path, "C:\\SIGNAL") == tmp_path / "signal"
    assert icount.dos_file(tmp_path, "NEW") == tmp_path / "NEW"


@unittest.skipUnless((BIN / "jwasm").exists(), "needs jwasm and jwlink beside llrm's binaries (cargo build)")
def test_a_program_that_never_resets_the_fpu_starts_at_dos_control_word(tmp_path):
    """Unicorn starts with FPCW 0 (single precision): stft_single nib, which has no fninit, printed 204598972 for DOSBox's 78803551."""
    program = (
        ".model small\n.386\n.387\n.stack 256\n.data\ncw dw 0\n.code\nstart:\n    mov ax, @data\n    mov ds, ax\n"
        "    fnstcw [cw]\n    mov ah, 40h\n    mov bx, 1\n    mov cx, 2\n    mov dx, offset cw\n    int 21h\n    mov ax, 4C00h\n    int 21h\nend start\n"
    )
    (tmp_path / "F.ASM").write_text(program)
    subprocess.run([str(BIN / "jwasm"), "-q", "-c", "-Cp", "-Zg", "-omf", f"-Fo{tmp_path}/F.OBJ", str(tmp_path / "F.ASM")], check=True)
    subprocess.run([str(BIN / "jwlink"), "option", "quiet", "format", "dos", "name", str(tmp_path / "F.EXE"), "file", str(tmp_path / "F.OBJ")], check=True)
    assert icount.run(tmp_path / "F.EXE", None, tmp_path, whole=True).output == b"\x7f\x03"


def test_the_default_limit_admits_the_slowest_reference_run():
    """Turbo C's jpeg_fixed runs 431,861,107 instructions; the 400 M limit left tc and tcpp jpeg_fixed unmeasured (REFERENCE BROKEN) in the m16 bless."""
    assert icount.LIMIT >= 431_861_107 or os.environ.get("LLRM_ICOUNT_LIMIT")


FARCALL = """\
.model small
.386
.stack 256
.code
f proc near
    ret
f endp
start:
    db 0Eh
{pad}    call f
{after}    mov ax, 4C00h
    int 21h
end start
"""


def farcall(directory: Path, pad: str, after: str) -> Path:
    (directory / "F.ASM").write_text(FARCALL.format(pad=pad, after=after))
    subprocess.run([str(BIN / "jwasm"), "-q", "-c", "-Cp", "-Zg", "-omf", f"-Fo{directory}/F.OBJ", str(directory / "F.ASM")], check=True)
    subprocess.run([str(BIN / "jwlink"), "option", "quiet", "format", "dos", "name", str(directory / "F.EXE"), "file", str(directory / "F.OBJ")], check=True)
    return directory / "F.EXE"


@unittest.skipUnless((BIN / "jwasm").exists(), "needs jwasm and jwlink beside llrm's binaries (cargo build)")
class FarCallPadTests(unittest.TestCase):
    def test_the_pad_nop_of_a_rewritten_far_call_is_counted_apart_from_the_clocks(self):
        """M16-CLOCK-FARCALL-PAD: jwlink pads `push cs; call near` with a `nop` at an even offset and a `ds` prefix at an odd one. The
        prefix was counted free, so a one-byte shift earlier in the segment moved 1 clk x the call's executions between sites (jpeg_fixed
        +172, jpeg_single -170 clk on #8545 with the same code). Each pad is a clock, and `layout_clocks` has neither."""
        with tempfile.TemporaryDirectory() as name:
            directory = Path(name)
            even = icount.run(farcall(directory, "", "    nop\n"), None, directory, whole=True)
            odd = icount.run(farcall(directory, "    db 3Eh\n", ""), None, directory, whole=True)
        self.assertEqual((even.region.pad_nops, odd.region.pad_nops), (1, 0))
        self.assertEqual(even.region.layout_clocks, odd.region.layout_clocks, "the pad is the only difference between the layouts")
        self.assertEqual((even.region.pad_clocks, odd.region.pad_clocks), (1, 1))


if __name__ == "__main__":
    unittest.main()


MISALIGNED = """\
.model small
.386
.387
.stack 256
D segment para public 'FAR_DATA'
buf db 32 dup (0)
D ends
.code
start:
    mov ax, D
    mov ds, ax
    mov eax, dword ptr ds:[buf+2]
    mov eax, dword ptr ds:[buf+4]
    mov ax, word ptr ds:[buf+3]
    mov ax, word ptr ds:[buf+1]
    fld qword ptr ds:[buf+2]
    fld qword ptr ds:[buf+4]
    fld tbyte ptr ds:[buf+8]
    mov ah, 4Ch
    int 21h
end start
"""


@unittest.skipUnless((BIN / "jwasm").exists(), "needs jwasm and jwlink beside llrm's binaries (cargo build)")
class MisalignedTests(unittest.TestCase):
    def test_an_operand_that_crosses_a_dword_boundary_is_counted(self):
        """The counts could not see a misaligned operand, so a word-aligned double cost the same as an 8-aligned one (the m16
        global-alignment ruling, 2026-11-28). Of a paragraph-aligned buffer: the dword at +2, the word at +3 and the qword at +2
        cross a 4-byte boundary; the dword at +4, the word at +1, the qword at +4 and the tbyte at +8 do not."""
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp)
            (directory / "M.ASM").write_text(MISALIGNED)
            subprocess.run([str(BIN / "jwasm"), "-q", "-c", "-Cp", "-Zg", "-omf", f"-Fo{directory}/M.OBJ", str(directory / "M.ASM")], check=True)
            subprocess.run([str(BIN / "jwlink"), "option", "quiet", "format", "dos", "name", str(directory / "M.EXE"), "file", str(directory / "M.OBJ")], check=True)
            result = icount.run(directory / "M.EXE", None, directory, whole=True)
        self.assertEqual((result.error, result.region.memory_operands, result.region.misaligned), ("", 7, 3))
        # Three operands, 3 clocks each: the priced total, which a count alone left out of every comparison.
        self.assertEqual((result.region.misaligned_clocks, result.region.priced_clocks - result.region.clocks), (9, 9))


ACROSS_EIGHT = """\
.model small
.386
.387
.stack 256
D segment para public 'FAR_DATA'
buf db 32 dup (0)
D ends
.code
start:
    mov ax, D
    mov ds, ax
    fld qword ptr ds:[buf+4]
    fld qword ptr ds:[buf+8]
    mov eax, dword ptr ds:[buf+2]
    mov ah, 4Ch
    int 21h
end start
"""


@unittest.skipUnless((BIN / "jwasm").exists(), "needs jwasm and jwlink beside llrm's binaries (cargo build)")
class AcrossEightTests(unittest.TestCase):
    def test_a_double_at_four_mod_eight_is_misaligned_on_the_p5_only(self):
        """The 486 counter could not price a double at 4 mod 8 on the P5's 64-bit bus, which splits it (Pentium Developer's
        Manual Vol. 3, p. 3-6: an 8-byte operand that crosses an 8-byte boundary). At +4: 0 on the 486, 1 on the P5; at +8: 0 on both. A
        dword at +2, m16's word-aligned case, crosses a dword boundary on both."""
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp)
            (directory / "E.ASM").write_text(ACROSS_EIGHT)
            subprocess.run([str(BIN / "jwasm"), "-q", "-c", "-Cp", "-Zg", "-omf", f"-Fo{directory}/E.OBJ", str(directory / "E.ASM")], check=True)
            subprocess.run([str(BIN / "jwlink"), "option", "quiet", "format", "dos", "name", str(directory / "E.EXE"), "file", str(directory / "E.OBJ")], check=True)
            result = icount.run(directory / "E.EXE", None, directory, whole=True)
        self.assertEqual((result.error, result.region.misaligned, result.region.misaligned_p5), ("", 1, 2))
