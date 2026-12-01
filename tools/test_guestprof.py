import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import guestprof  # noqa: E402

HAVE = shutil.which("qemu-aarch64") and shutil.which("aarch64-linux-gnu-gcc")


@unittest.skipUnless(HAVE, "needs qemu-aarch64 and aarch64-linux-gnu-gcc")
class Refusals(unittest.TestCase):
    """locelem's table read empty: the reader saw the file before the run finished, so an
    empty table looked like a result. A failed or empty run must refuse and leave no table."""

    def build(self, d, body):
        src = os.path.join(d, "g.c")
        Path(src).write_text(body)
        exe = os.path.join(d, "g")
        subprocess.run(["aarch64-linux-gnu-gcc", "-static", "-O1", src, "-o", exe], check=True)
        return exe

    def test_a_failing_guest_is_refused_and_writes_no_table(self):
        with tempfile.TemporaryDirectory() as d:
            exe, out = self.build(d, "int main(void){return 3;}"), os.path.join(d, "t.txt")
            self.assertEqual(guestprof.main([out, exe]), 2)
            self.assertFalse(os.path.exists(out))

    def test_a_missing_guest_is_refused(self):
        with tempfile.TemporaryDirectory() as d:
            out = os.path.join(d, "t.txt")
            self.assertEqual(guestprof.main([out, os.path.join(d, "nope")]), 2)
            self.assertFalse(os.path.exists(out))

    def test_a_long_trace_is_counted_without_holding_it(self):
        """sng_math's trace is billions of bytes: held whole, four profiles at once
        ran the host out of memory and one died (segfault, no table)."""
        with tempfile.TemporaryDirectory() as d:
            exe = self.build(d, "int main(void){volatile int i; for (i = 0; i < 3000000; i++); return 0;}")
            out = os.path.join(d, "t.txt")
            probe = (
                "import resource, sys; sys.path.insert(0, %r); import guestprof; "
                "assert guestprof.main([%r, %r]) == 0; "
                "print(resource.getrusage(resource.RUSAGE_SELF).ru_maxrss)"
            ) % (str(Path(__file__).resolve().parent), out, exe)
            done = subprocess.run([sys.executable, "-c", probe], capture_output=True, text=True, check=True)
            self.assertLess(int(done.stdout.split()[-1]), 200_000, "peak KiB of the profiler itself")
            self.assertGreater(sum(int(line.split()[0]) for line in open(out)), 10_000_000)

    def test_a_good_guest_gives_a_nonempty_table_with_main(self):
        with tempfile.TemporaryDirectory() as d:
            exe, out = self.build(d, "int main(void){return 0;}"), os.path.join(d, "t.txt")
            self.assertEqual(guestprof.main([out, exe]), 0)
            self.assertIn("main", open(out).read())


if __name__ == "__main__":
    unittest.main()
