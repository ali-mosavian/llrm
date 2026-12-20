"""`uv run --project tools python -m unittest discover -s crates/target/llrm-x86-m16/bench -p "test_stack_phase.py"`

DEVIATE STACK-PHASE (llrm-codegen `stackphase.rs`) at -march=i486: a frame's dword cells on a dword where the function's entry SP is
known modulo 4. Counted, not timed: icount's operand hook (Unicorn) counts the dword operands that cross a dword and traces entry SPs. A build or run error is an error, never a pass.
"""

import collections
import os
import re
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

from iced_x86 import Register

REPO = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(Path(__file__).parent))
sys.path.insert(0, str(REPO / "tools" / "dosbatch"))
sys.path.insert(0, str(REPO / "tools" / "bench"))

import dosbatch  # noqa: E402
import icount  # noqa: E402
import maps  # noqa: E402
import qbbuild  # noqa: E402

DATALAYOUT = tomllib.loads((REPO / "crates/target/llrm-x86-m16/src/machines/datalayout.toml").read_text())
START_UP_CALL_PHASE = DATALAYOUT["start_up_call_phase"]
# Where llrm's QB start-up enters the module body: its code segment's HEADER_CODE.
HEADER_CODE = int(re.search(r"HEADER_CODE\s+equ\s+(\w+)h", (REPO / "runtime/qb/dos/m16/start.asm").read_text())[1], 16)

KERNEL = r"""
__attribute__((noinline)) long kernel(int n) { volatile long a = 0, b = 1; int i; for (i = 0; i < n; i++) { a += b; b += a; } return a + b; }
"""
DIRECT = KERNEL + r"""
extern void report(long value);
int main(void) { report(kernel(20)); report(kernel(20)); return 0; }
"""
PADDED = KERNEL + r"""
extern void report(long value);
__attribute__((noinline)) long padded(int n) { volatile short pad = 0; return kernel(n + pad); }
int main(void) { report(padded(20)); report(padded(20)); return 0; }
"""
CALLER = r"""
extern long kernel(int n);
long elsewhere(int n) { volatile short pad = 0; return kernel(n + pad); }
"""
TWO_UNITS = KERNEL + r"""
extern void report(long value);
extern long elsewhere(int n);
int main(void) { report(kernel(20)); report(elsewhere(20)); return 0; }
"""
# Each level holds a long, a saved register and the return address: 2 bytes off a dword a level unless its frame is padded.
RECURSIVE = r"""
extern void report(long value);
__attribute__((noinline)) long walk(int n) { volatile long a = n; if (n < 2) return a; return a + walk(n - 1) + walk(n - 2); }
int main(void) { report(walk(16)); return 0; }
"""
DEEP = r"""
extern void report(long value);
__attribute__((noinline)) long walk(int n) { volatile long a = n; volatile short p = 1; if (n < 1) return a; return a - walk(n - p) * n; }
int main(void) { report(walk(%d)); return 0; }
"""
EXPECTED = b"267914296\r\n267914296"
BASIC = """DECLARE FUNCTION Kernel& (n AS INTEGER, m AS INTEGER)
PRINT Kernel&(20, 1000)
PRINT Kernel&(20, 1000)
END

FUNCTION Kernel& (n AS INTEGER, m AS INTEGER)
  DIM x AS SINGLE, y AS SINGLE, s AS SINGLE, i AS INTEGER
  x = 1.5: y = .25: s = 0
  FOR i = 1 TO n
    s = s + x * y
    x = x + y
    y = y * .5 + s * .001
  NEXT
  Kernel& = CLNG(s * m)
END FUNCTION
"""


def run(units: list[str], level: str, names: tuple[str, ...], flags: list[str] = ()) -> tuple[icount.Run, dict[str, collections.Counter]]:
    """The whole run of `units` linked at `level`, and each of `names`' entry SP modulo 4 over its calls."""
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        objects = []
        for at, text in enumerate(units):
            source, obj = work / f"u{at}.c", work / f"u{at}.obj"
            source.write_text(text)
            command, env = dosbatch.c_compile(source, obj, dosbatch.REAL_MODE, level, None, [], ["-march=i486", *flags])
            done = subprocess.run(command, env={**os.environ, **env}, capture_output=True, text=True)
            if done.returncode != 0:
                raise RuntimeError(done.stderr.strip()[-400:])
            objects.append(obj)
        listing = work / "t.map"
        dosbatch.link_target(dosbatch.REAL_MODE, objects[0], work / "t.exe", work, listing, objects_after=tuple(objects[1:]))
        table = maps.symbols(listing)
        where = {icount.LOAD * 16 + table[spelling]: name for name in names for spelling in (f"_{name}", f"{name}_") if spelling in table}
        result, seen = traced_run(work / "t.exe", work, where)
        return result, {name: seen[name] for name in names}


def traced_run(exe: Path, work: Path, where: dict[int, str], entry: int | None = None) -> tuple[icount.Run, dict[str, collections.Counter]]:
    """The run of `exe`, counted from `entry` (the whole run where None), and SP modulo 4 each time an address of `where` runs, by its name;
    under "frame", the counted misaligned operands addressed off BP or SP."""
    seen = collections.defaultdict(collections.Counter)
    make, misaligned = icount.Uc, icount._misaligned

    def framed(uc, one):
        on486, onp5 = misaligned(uc, one)
        seen["frame"]["misaligned"] += on486 and one.memory_base in (Register.BP, Register.SP)
        return on486, onp5

    def traced(*args):
        uc = make(*args)
        uc.hook_add(icount.UC_HOOK_CODE, lambda uc, address, _size, _data: seen[where[address]].update([uc.reg_read(icount.UC_X86_REG_SP) % 4]) if address in where else None)
        return uc

    icount.Uc, icount._misaligned = traced, framed
    try:
        result = icount.run(exe, entry, work, whole=entry is None)
    finally:
        icount.Uc, icount._misaligned = make, misaligned
    if result.error:
        raise RuntimeError(result.error)
    return result, seen


def run_basic(source: str, level: str, counted: bool = True) -> tuple[icount.Run, dict[str, collections.Counter]]:
    """The run of the BASIC `source` on llrm's runtime, built as the bench builds a kernel, counted from `KERNEL`'s first call (the whole
    run where not `counted`), and the entry SP modulo 4 of `KERNEL` and of the module body over their entries."""
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        program, obj, exe, listing = work / "t.bas", work / "t.obj", work / "t.exe", work / "t.map"
        program.write_text(source)
        flags = (level, "-fno-inline-functions", "-fno-inline-functions-called-once", "--whole-program", "--export", "Kernel")
        done = subprocess.run([str(dosbatch.BIN / "llrm-qb"), *qbbuild.compile_arguments(program, flags, qbbuild.REAL, obj)], capture_output=True, text=True)
        if done.returncode != 0:
            raise RuntimeError(done.stderr.strip()[-400:])
        qbbuild.link16(obj, qbbuild.runtime16(work / "runtime"), exe, (), listing)
        starts = {name: at for name, at, _ in maps.segments(listing)}
        where = {icount.LOAD * 16 + maps.symbols(listing)["KERNEL"]: "KERNEL", icount.LOAD * 16 + starts["T_CODE"] + HEADER_CODE: "module"}
        return traced_run(exe, work, where, maps.locate(exe, listing, "KERNEL") if counted else None)


@unittest.skipUnless((dosbatch.BIN / "llrm-cc").exists(), "needs llrm's binaries (cargo build)")
class StackPhase(unittest.TestCase):
    def test_a_kernel_entered_at_either_phase_reads_no_dword_across_a_dword(self):
        """kernel's two `long` locals were laid by SP's even parity alone: entered at one of the two phases its callers give it, every
        read and write of them crossed a dword, 3 clocks each on the 486 (168 at -O1 for the two calls here). The frame is laid from the phase."""
        for program in (DIRECT, PADDED):
            for level in ("-O1", "-O2", "-O3"):
                result, seen = run([program], level, ("kernel",))
                self.assertEqual(result.output.strip(), EXPECTED, level)
                self.assertEqual(sum(seen["kernel"].values()), 2, level)
                self.assertEqual(result.region.misaligned, 0, (level, seen))

    def test_a_frame_whose_arrays_are_indexed_is_laid_too(self):
        """fpbench's float arrays are read through an index whose displacement lies past the array's first slot: the move refused
        such a frame as one that a far pointer reads across two slots, and its 3,660 misaligned operands at -O2 stayed."""
        source = (REPO / "bench/fpbench/fpbench.c").read_text().replace("report(bench_fpbench(20))", "report(via(20, 0))")
        # Entered at 0 modulo a dword, as the bench's harness enters it: BP at 2, every array cell off a dword in the old layout.
        via = "__attribute__((noinline)) long via(short steps, short pad) { volatile long held = pad; return bench_fpbench(steps + (short)held); }\n"
        result, seen = run([source.replace("int main(void)", via + "int main(void)")], "-O2", ("bench_fpbench",))
        self.assertEqual(seen["bench_fpbench"], collections.Counter({0: 1}))
        self.assertEqual(result.region.misaligned, 0)

    def test_main_is_entered_from_the_phase_the_target_states(self):
        """The phase walk starts from `start_up_call_phase` (datalayout.toml): `main`, entered by a far call, is at it less 4."""
        _, seen = run([DIRECT], "-O2", ("main",))
        self.assertEqual(seen["main"], collections.Counter({(START_UP_CALL_PHASE - 4) % 4: 1}))

    def test_a_caller_in_another_module_at_the_other_phase_still_reads_right(self):
        """kernel takes the phase of main's call; `elsewhere`, compiled apart, enters it at the other. Its locals are off a dword
        there, which costs clocks and never the result."""
        result, seen = run([TWO_UNITS, CALLER], "-O2", ("kernel",))
        self.assertEqual(result.output.strip(), EXPECTED)
        self.assertEqual(len(seen["kernel"]), 2, seen)
        self.assertGreater(result.region.misaligned, 0)

    def test_a_recursion_enters_every_level_at_one_phase(self):
        """Each level of `walk` entered 2 bytes off its caller's: the calls disagreed, `walk` had no phase and kept its layout, and its
        long crossed a dword at every other level (parent: 5,586 misaligned at -O1). A slot more of locals steps by whole dwords."""
        for level in ("-O1", "-O2", "-O3"):
            result, seen = run([RECURSIVE], level, ("walk", "frame"))
            self.assertEqual(result.output.strip(), b"6746", level)
            self.assertEqual(len(seen["walk"]), 1, (level, seen))
            self.assertEqual(seen["frame"]["misaligned"], 0, level)

    def test_a_padded_recursion_is_checked_with_its_pad(self):
        """`walk`'s level grows 22 -> 24 bytes; `-fsanitize=stack` compares SP after the pad, so the 15,840 bytes the start-up leaves hold
        660 levels, not 720 (parent: 720 passed, 721 overflowed), and the level past them stops with the runtime's error."""
        expected = {660: b"1345331992\r\n", 661: b"Stack Overflow!\r\n"}
        for depth, output in expected.items():
            result, _ = run([DEEP % depth], "-O2", (), ["-fsanitize=stack"])
            self.assertEqual(result.output, output, depth)

    def test_a_basic_kernel_reads_no_dword_across_a_dword(self):
        """BASIC is assembled apart from C (llrm-codegen `driver/basic.rs`) and never ran the phase walk: Kernel's SINGLE cells,
        laid by SP's even parity alone, crossed a dword on every access at the phase main calls it at (143 at -O1 here; nbody_single/bq16 -O2: 444,015)."""
        for level in ("-O1", "-O2", "-O3"):
            result, seen = run_basic(BASIC, level)
            self.assertEqual(result.output.strip(), b"891 \r\n 891", level)
            self.assertEqual(sum(seen["KERNEL"].values()), 2, level)
            self.assertEqual(result.region.misaligned, 0, level)

    def test_a_basic_kernel_left_by_an_error_reads_its_moved_cells_next_time(self):
        """An error inside Kernel leaves its moved frame through the runtime's handler (RESUME NEXT continues after the call); the
        next call reads its cells right."""
        source = BASIC.replace("PRINT Kernel&(20, 1000)\n", "ON ERROR GOTO Handler\nPRINT Kernel&(20, 0)\n", 1)
        source = source.replace("END\n", "END\nHandler:\nPRINT \"h\"\nRESUME NEXT\n", 1)
        source = source.replace("  NEXT\n", "    IF i = 10 AND m = 0 THEN ERROR 5\n  NEXT\n", 1)
        for level in ("-O1", "-O2", "-O3"):
            result, seen = run_basic(source, level, counted=False)
            self.assertEqual(result.output.strip(), b"h\r\n 891", level)
            self.assertEqual(sum(seen["KERNEL"].values()), 2, level)

    def test_a_procedure_called_from_a_frame_the_runtime_builds_is_laid_from_that_frame(self):
        """A Kernel with a string local gets its frame from the runtime's entry (B$ENRA), which no instruction shows: the walk
        counted none of it, gave Inner the wrong phase and laid its SINGLEs across dwords (82 at -O1 here; jpeg_fixed/bq16 -O2:
        IDCT and CONVERT, +938,688 misaligned). Frame operands only: the runtime's string copies misalign data of their own."""
        source = BASIC.replace("DECLARE FUNCTION Kernel&", "DECLARE FUNCTION Inner% (k AS INTEGER)\nDECLARE FUNCTION Kernel&", 1)
        # A frame of 22 bytes of locals: with BP and the runtime's 10-byte header, 34 below the entry SP, 2 modulo a dword. A third
        # argument enters Kernel at 2, where its own frame, which the walk leaves as the runtime lays it, lies on dwords.
        source = source.replace("m AS INTEGER)", "m AS INTEGER, w AS INTEGER)").replace("(20, 1000)", "(20, 1000, 0)")
        source = source.replace("  DIM x AS SINGLE", "  DIM t AS STRING, f AS STRING * 2\n  t = STR$(n): f = t\n  DIM x AS SINGLE", 1)
        source = source.replace("  Kernel& = CLNG(s * m)", "  Kernel& = CLNG(s * m) + Inner%(n) + LEN(t) + ASC(f)", 1)
        source += """
FUNCTION Inner% (k AS INTEGER)
  DIM a AS SINGLE, b AS SINGLE, j AS INTEGER
  a = .5: b = 0
  FOR j = 1 TO k
    b = b + a * a
    a = a + .125
  NEXT
  Inner% = CINT(b)
END FUNCTION
"""
        for level in ("-O1", "-O2", "-O3"):
            result, seen = run_basic(source, level)
            self.assertEqual(result.output.strip(), b"993 \r\n 993", level)
            self.assertEqual(sum(seen["KERNEL"].values()), 2, level)
            self.assertEqual(seen["frame"]["misaligned"], 0, (level, seen))

    def test_the_basic_module_is_entered_at_the_phase_its_runtime_states(self):
        """The walk starts the module body at `basic_module_call_phase.llrm` (datalayout.toml), which start.asm's stack gives."""
        _, seen = run_basic(BASIC, "-O2")
        self.assertEqual(seen["module"], collections.Counter({DATALAYOUT["basic_module_call_phase"]["llrm"]: 1}))


if __name__ == "__main__":
    unittest.main()
