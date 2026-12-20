"""`uv run --project tools python -m unittest discover -s crates/target/llrm-x86-m16/bench -p "test_data_align.py"`

BASIC's data on dwords: a SINGLE constant in the pool and a SINGLE array in _BSS, each read in a loop."""

import unittest

import test_stack_phase as phase

# Constants and arrays of words before the SINGLE ones, so each lies off a dword unless it is aligned.
PROGRAM = """DECLARE FUNCTION Kernel& (n AS INTEGER, m AS INTEGER)
DIM SHARED w%(2), v!(15)
PRINT "a"; : PRINT Kernel&(20, 1000)
PRINT "bc"; : PRINT Kernel&(20, 1000)
END

FUNCTION Kernel& (n AS INTEGER, m AS INTEGER)
  DIM i AS INTEGER, s AS SINGLE
  FOR i = 0 TO 15: v!(i) = i * .375: NEXT
  FOR i = 1 TO n
    s = s * .5 + v!(i AND 15) * 1.25
    w%(i MOD 3) = i
  NEXT
  Kernel& = CLNG(s * m) + w%(2)
END FUNCTION
"""


class DataAlign(unittest.TestCase):
    def test_basic_constants_and_arrays_of_dwords_are_read_on_a_dword(self):
        """The pool aligned only 8-byte constants and the frontend typed a SINGLE array as bytes at a word: `* 1.25` and
        `v!()` were read across a dword every iteration, 3 clocks each on the 486 (jpeg_single/bq16 -O2: 1,295,770 such
        operands, 3.1% of its clocks)."""
        for level in ("-O1", "-O2", "-O3"):
            result, seen = phase.run_basic(PROGRAM, level)
            self.assertEqual(result.output.strip(), b"a 3301 \r\nbc 3301", level)
            data = result.region.misaligned - seen["frame"]["misaligned"]
            self.assertEqual(data, 0, (level, result.region.misaligned, seen))


if __name__ == "__main__":
    unittest.main()
