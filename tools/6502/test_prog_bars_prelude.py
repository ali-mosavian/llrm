#!/usr/bin/env python3
"""static_inline had no cc65 or sdcc bar (2026-12-06): neither compiler has the `inline` keyword, so both refused the
program and its cells went ungraded. The bars' prelude drops the keyword."""
import importlib.util, os, subprocess, sys, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, ".."))
spec = importlib.util.spec_from_file_location("prog_bars", os.path.join(HERE, "prog_bars.py"))
prog_bars = importlib.util.module_from_spec(spec)
spec.loader.exec_module(prog_bars)


class Prelude(unittest.TestCase):
    def test_inline_is_dropped_for_cc65_and_sdcc(self):
        for keyword in ("inline", "__inline"):
            self.assertIn(f"#define {keyword}\n", prog_bars.PRELUDE)

    def test_the_two_builtins_the_programs_use_map_to_c(self):
        self.assertIn("#define __builtin_expect(x, y) (x)\n", prog_bars.PRELUDE)
        self.assertIn("#define __builtin_memcpy(d, s, n) memcpy(d, s, n)\n", prog_bars.PRELUDE)

    def test_a_program_with_inline_functions_has_a_number_for_each_bar(self):
        rows = [l.split("\t") for l in open(os.path.join(HERE, "prog_bars.tsv"))]
        bars = {(r[0], r[1], r[2]): r[4] for r in rows if len(r) > 4}
        for program in ("static_inline", "builtin_expect", "memcpy_libcall"):
            for compiler in ("cc65", "sdcc"):
                for level in prog_bars.LEVELS:
                    got = bars[(program, compiler, level)]
                    self.assertTrue(got.isdigit(), (program, compiler, level, got))


if __name__ == "__main__":
    unittest.main()
