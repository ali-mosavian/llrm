"""`uv run --project tools python -m unittest discover -s crates/target/llrm-x86-m16/bench -p "test_stack_phase.py"`

DEVIATE STACK-PHASE (llrm-codegen `stackphase.rs`) at -march=i486: a frame's dword cells on a dword where the function's entry SP is
known modulo 4. Counted, not timed: icount's operand hook (Unicorn) counts the dword operands that cross a dword and traces entry SPs. A build or run error is an error, never a pass.
"""

import collections
import os
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[4]
sys.path.insert(0, str(Path(__file__).parent))
sys.path.insert(0, str(REPO / "tools" / "dosbatch"))
sys.path.insert(0, str(REPO / "tools" / "bench"))

import dosbatch  # noqa: E402
import icount  # noqa: E402
import maps  # noqa: E402

START_UP_CALL_PHASE = tomllib.loads((REPO / "crates/target/llrm-x86-m16/src/machines/datalayout.toml").read_text())["start_up_call_phase"]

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
EXPECTED = b"267914296\r\n267914296"


def run(units: list[str], level: str, names: tuple[str, ...]) -> tuple[icount.Run, dict[str, collections.Counter]]:
    """The whole run of `units` linked at `level`, and each of `names`' entry SP modulo 4 over its calls."""
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        objects = []
        for at, text in enumerate(units):
            source, obj = work / f"u{at}.c", work / f"u{at}.obj"
            source.write_text(text)
            command, env = dosbatch.c_compile(source, obj, dosbatch.REAL_MODE, level, None, [], ["-march=i486"])
            done = subprocess.run(command, env={**os.environ, **env}, capture_output=True, text=True)
            if done.returncode != 0:
                raise RuntimeError(done.stderr.strip()[-400:])
            objects.append(obj)
        listing = work / "t.map"
        dosbatch.link_target(dosbatch.REAL_MODE, objects[0], work / "t.exe", work, listing, objects_after=tuple(objects[1:]))
        table = maps.symbols(listing)
        where = {icount.LOAD * 16 + table[spelling]: name for name in names for spelling in (f"_{name}", f"{name}_") if spelling in table}
        seen = {name: collections.Counter() for name in names}
        make = icount.Uc

        def traced(*args):
            uc = make(*args)
            uc.hook_add(icount.UC_HOOK_CODE, lambda uc, address, _size, _data: seen[where[address]].update([uc.reg_read(icount.UC_X86_REG_SP) % 4]) if address in where else None)
            return uc

        icount.Uc = traced
        try:
            result = icount.run(work / "t.exe", None, work, whole=True)
        finally:
            icount.Uc = make
        if result.error:
            raise RuntimeError(result.error)
        return result, seen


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


if __name__ == "__main__":
    unittest.main()
