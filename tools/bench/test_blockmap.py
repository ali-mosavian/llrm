"""`uv run --project tools python -m unittest tools/bench/test_blockmap.py`"""

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import blockmap  # noqa: E402

# 0: mov ax,1 / 3: inc ax / 4: cmp ax,5 / 7: jne 3 / 9: rep movsw es:[di],fs:[si] / c: ret
CODE = bytes.fromhex("b80100" "40" "3d0500" "75fa" "64f3a5" "c3")
MAP = """Segment                Class          Group          Address         Size
=======                =====          =====          =======         ====

FOO_TEXT               CODE           AUTO           0000:0000       {size:08x}

Address        Symbol
=======        ======

Module: foo.obj(foo.c)
0000:0000      _foo
0000:0004*     _flag
"""


def image() -> bytes:
    """An MZ image of two header paragraphs, then CODE at linear 0."""
    header = bytearray(32)
    header[0:2] = b"MZ"
    header[8:10] = (2).to_bytes(2, "little")
    return bytes(header) + CODE


class Leaders(unittest.TestCase):
    def built(self):
        with tempfile.TemporaryDirectory() as scratch:
            exe, listing, out = Path(scratch, "a.exe"), Path(scratch, "a.map"), Path(scratch, "b.map")
            exe.write_bytes(image())
            listing.write_text(MAP.format(size=len(CODE)))
            blockmap.main([str(exe), str(listing), str(out)])
            return json.loads(Path(f"{out}.blocks.json").read_text()), out.read_text()

    def test_an_absolute_symbol_inside_a_block_starts_one(self):
        """A runtime flag at 0000:0004 landed inside the loop's block: the profiler credited the loop's tail to it, and a 2026-12-16
        report read a loop as 15.1M clocks where it ran 36.5M."""
        blocks, _ = self.built()
        self.assertEqual([one[0] for one in blocks["~FOO.0003"]["insns"]], [3])
        self.assertEqual([one[0] for one in blocks["~FOO.0004"]["insns"]], [4, 7])

    def test_a_rep_behind_a_segment_override_is_a_block_of_its_own(self):
        """dosrun counts a `rep` in chunks; the text of `fs rep movsw` starts with `fs`, which a reader of the mnemonic missed."""
        blocks, _ = self.built()
        self.assertEqual([one[0] for one in blocks["~FOO.0009"]["insns"]], [9])
        self.assertIn("~FOO.000c", blocks)

    def test_a_leader_with_no_public_gets_a_symbol_after_the_header(self):
        _, written = self.built()
        lines = written.splitlines()
        table = lines.index("Address        Symbol")
        self.assertIn("0000:0003      ~FOO.0003", lines[table + 2 : table + 8])
        self.assertNotIn("0000:0000      ~FOO.0000", written)


if __name__ == "__main__":
    unittest.main()
