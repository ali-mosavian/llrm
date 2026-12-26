"""`python3 -m unittest discover -s crates/target/llrm-z80/tests/programs`"""

import importlib.util
import re
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("run", HERE / "run.py")
run = importlib.util.module_from_spec(spec)
spec.loader.exec_module(run)


def classified(text):
    with tempfile.TemporaryDirectory() as d:
        source = Path(d) / "p.c"
        source.write_text(text)
        return run.program_flags(source)[1]


class LinkVerdict(unittest.TestCase):
    def test_undefined_symbols_with_the_extra_library_unset_name_it(self):
        """Z80_LIBC_EXTRA unset (11-10): 12 float programs read LINK with bare undefined names, taken for missing members;
        the library was never given."""
        why = run.link_detail(["___adddf3"], extra="")
        self.assertIn("Z80_LIBC_EXTRA unset", why)
        self.assertIn("___adddf3", why)
        long = [f"__symbol_number_{i}" for i in range(30)]
        self.assertTrue(run.link_detail(long, extra="").endswith("Z80_LIBC_EXTRA unset"))
        self.assertNotIn("unset", run.link_detail(["___adddf3"], extra="/some/dir"))


class WidthClass(unittest.TestCase):
    def test_a_width_token_in_a_later_alternative_or_line_marks_the_program(self):
        """select_of_constants, shl_of_a_zero_extended_dividend and mulconst_i64 hold x86/m64 `int` and `long` values; the
        classifier read the first alternative of the first line only and reported them WRONG (11-07, three false miscompiles)."""
        self.assertTrue(classified("// flags: -O2 | -O2 -m32\nint main(void){return 0;}\n"))
        self.assertTrue(classified("// flags: -O2\n// flags: -Os -m32\nint main(void){return 0;}\n"))
        self.assertTrue(classified("// flags: -O2\nint main(void){return 0;}\n// x86-widths: long is 64 bits\n"))
        self.assertFalse(classified("// flags: -O2 | -Os\nint main(void){return 0;}\n"))

    def test_a_program_whose_output_exceeds_a_32_bit_long_names_its_width(self):
        """`report(long)` carries 32 bits here: a .out value past them can only come from a 64-bit long, and without a width
        token it reads as a miscompile (mulconst_i64: want 2147483648, got -2147483648). Values that fit but depend on a
        32-bit int (select_of_constants) are not caught here."""
        root = run.ROOT / "tests/run/c"
        sources = sorted(root.glob("*.c"))
        self.assertGreater(len(sources), 100, root)
        unmarked = []
        for source in sources:
            want = run.expected(source.with_suffix(".out")) if source.with_suffix(".out").exists() else None
            if want and not run.program_flags(source)[1] and any(not -(2**31) <= v < 2**31 for v in want):
                unmarked.append(source.name)
        self.assertEqual(unmarked, [], "add a `// x86-widths: WHY` line (or an x86 flags token) to " + ", ".join(unmarked))


class AlignedLink(unittest.TestCase):
    MODULE = "\t.module {name}\n\t.area _CODE\n\t.ds {code}\n\t.area _DATA4\n_{name}::\n\t.db 1,2,3\n\t.ds 1\n\t.area _BSS128\n_{name}z::\n\t.ds 128\n\t.area _INITIALIZER\n\t.db 1\n"

    def test_the_aligned_objects_of_every_module_are_placed(self):
        """sdldz80 lays an area at the end of the one before: with 3 bytes of code the aligned areas began at an odd address.
        The map cuts names at 9 characters: `_CONST256` read as `_CONST2`, and without `l__INITIALIZER` the sweep never took the copy
        of SDCC's initialised data off its clocks."""
        with tempfile.TemporaryDirectory() as work:
            for name, code in (("a", 3), ("b", 2)):
                (Path(work) / f"{name}.s").write_text(self.MODULE.format(name=name, code=code))
                self.assertEqual(run.sh(["sdasz80", "-g", "-o", f"{name}.rel", f"{name}.s"], work).returncode, 0)
            done = run.link(["a.rel", "b.rel"], work)
            self.assertEqual(done.returncode, 0, done.stderr)
            link_map = (Path(work) / "x.map").read_text()
        at = {name: int(value, 16) for value, name in re.findall(r"([0-9A-F]{8})\s+_([ab]z?)\b", link_map)}
        self.assertEqual([at["a"] % 4, at["b"] % 4, at["az"] % 128, at["bz"] % 128], [0, 0, 0, 0], at)
        self.assertGreaterEqual(at["az"], at["b"] + 4)
        self.assertIn(f"fill rom {at['az']:#x} {at['bz'] + 127:#x} 0", run.zero_areas(link_map))
        self.assertEqual(run.areas_of(link_map)["_INITIALIZER"][1], 2)


if __name__ == "__main__":
    unittest.main()
