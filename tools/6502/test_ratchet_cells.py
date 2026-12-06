#!/usr/bin/env python3
"""ratchet_cells.py turns ours_cr's verdicts into the byte ratchet's rows: a program that is not for the 6502 is no cell,
a pass is its linked bytes (or clocks), anything else is a cell that does not build, never a number."""
import os, sys, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import ratchet_cells

RESULTS = [
    ["a", "PASS", {"bytes": 1372, "clks": 23846, "insns": None}],
    ["b", "N/A", "n/a, targets: x86-m16"],
    ["c", "NO-OUT", "a helper"],
    ["d", "WRONG", "got [1] want [2]"],
]


class Rows(unittest.TestCase):
    def test_a_pass_is_its_bytes_and_a_skipped_program_is_no_cell(self):
        self.assertEqual(ratchet_cells.rows(RESULTS, "bytes"), ["a\t1372", "d\tno:ours_cr:WRONG got [1] want [2]"])

    def test_the_clocks_column_reads_the_clocks(self):
        self.assertEqual(ratchet_cells.rows(RESULTS, "clks")[0], "a\t23846")


if __name__ == "__main__":
    unittest.main()
