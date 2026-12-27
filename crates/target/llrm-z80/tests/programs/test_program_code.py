"""`python3 -m unittest discover -s crates/target/llrm-z80/tests/programs`"""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import program_code as pc  # noqa: E402

PROGRAM = "\t.area _CODE\n_main::\n{body}\tret\n"


def code(body):
    with tempfile.TemporaryDirectory() as work:
        source = Path(work) / "p.s"
        source.write_text(PROGRAM.format(body=body))
        return pc.program_code(source)


class ProgramCode(unittest.TestCase):
    def test_a_routine_the_program_calls_is_counted(self):
        """The ratchet read the object alone: histo, scroll and loop_versioning took a multiply inline, lost the routine
        and read 29 to 65 B over their ceilings while the linked programs were 7 to 23 B smaller."""
        self.assertEqual(code("\tnop\n"), 2)
        self.assertGreater(code("\tcall __mulsi3\n"), 4 + 20)

    def test_the_routines_a_routine_calls_are_counted_once(self):
        both = code("\tcall __modsi3\n\tcall __udivmodsi4\n")
        self.assertEqual(both, code("\tcall __modsi3\n") + 3)
