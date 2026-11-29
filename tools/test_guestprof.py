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

    def test_a_good_guest_gives_a_nonempty_table_with_main(self):
        with tempfile.TemporaryDirectory() as d:
            exe, out = self.build(d, "int main(void){return 0;}"), os.path.join(d, "t.txt")
            self.assertEqual(guestprof.main([out, exe]), 0)
            self.assertIn("main", open(out).read())


if __name__ == "__main__":
    unittest.main()
