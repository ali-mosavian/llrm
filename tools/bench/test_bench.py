"""`uv run --project tools python -m unittest discover -s tools/bench`"""

import io
import os
import re
import sys
import json
import subprocess
import pytest
import types
import unittest
import unittest.mock
from unittest import mock
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

# bench.main re-runs itself under load_guard unless LG_GUARDED=1: above the guard's load limit every test that calls it waits (a 70 min hang)
os.environ.setdefault("LG_GUARDED", "1")
import bench  # noqa: E402

BASE = {"instructions": 100, "memory_operands": 40, "code_bytes": 50}


def scratch_dir():
    """Cargo's target directory, made if the tree has none (CARGO_TARGET_DIR elsewhere): temp dirs for the tool tests live under it."""
    where = bench.llrmbin.target_dir()
    where.mkdir(parents=True, exist_ok=True)
    return where


class GuardTests(unittest.TestCase):
    """A bench run started 32 pool workers beside the other jobs and starved them (the 02:33Z storm)."""

    def test_the_pool_size_is_the_guards_slot_count(self):
        for slots, size in (("3", 3), ("5", 5), ("", 3)):
            with unittest.mock.patch.dict(os.environ, {"LG_SLOTS": slots}):
                self.assertEqual(bench.workers(), size, slots)

    def test_unguarded_it_re_runs_itself_under_load_guard(self):
        with unittest.mock.patch.dict(os.environ, {"LG_GUARDED": ""}):
            self.assertEqual(Path(bench.guarded_argv()[0]).name, "load_guard.sh")
        with unittest.mock.patch.dict(os.environ, {"LG_GUARDED": "1"}):
            self.assertIsNone(bench.guarded_argv())


class GateTests(unittest.TestCase):
    def test_the_baseline_itself_passes(self):
        self.assertEqual(bench.against("x", dict(BASE), BASE, level="O2"), [])

    def test_a_worse_count_fails(self):
        """The reason the gate exists: +10k instructions on one benchmark showed only as a total in a PR body."""
        problems = bench.against("textfill c -O2", {"instructions": 101, "memory_operands": 40, "code_bytes": 50}, BASE, level="O2")
        self.assertEqual(len(problems), 1)
        self.assertIn("(worse)", problems[0])

    def test_a_better_count_passes_and_is_the_next_base(self):
        """A better count failed until someone blessed it into expected.toml: every PR that moved a count edited the file and conflicted with the next."""
        self.assertEqual(bench.against("x", {"instructions": 100, "memory_operands": 39, "code_bytes": 50}, BASE, level="O2"), [])

    def test_a_row_with_no_base_is_not_judged(self):
        """A new program has no base to be worse than."""
        self.assertEqual(bench.against("x", dict(BASE), None, level="O2"), [])


class LinkTests(unittest.TestCase):
    def test_a_nib_benchmark_links_the_files_its_link_header_names_resolved(self):
        """`link: @c-runtime` went to nib-build.sh as a file name (llrm-cc: wccq failed on .../@c-runtime) for parity and scalar."""
        extras = bench.nib_extras(bench.ROOT / "bench/parity/parity/parity.nib")
        self.assertEqual(extras, [str(bench.ROOT / "runtime/c/x86-m16/ext.asm")])


if __name__ == "__main__":
    unittest.main()


class KnownTests(unittest.TestCase):
    def variant(self):
        return bench.Variant("fpbench", "c", Path("x.c"), "bench_fpbench", "#358")

    def test_a_known_variant_that_fails_only_at_one_level_is_still_measured_at_the_other(self):
        """fpbench fails at -O2 (#358) and compiles at -Os: the -Os count has to gate."""
        got = {("fpbench", "c", "O2"): {"error": "stack operands"}, ("fpbench", "c", "Os"): dict(BASE)}
        marked = bench.mark_known(got, [self.variant()], ["O2", "Os"])
        self.assertIn("known", marked[("fpbench", "c", "O2")])
        self.assertEqual(marked[("fpbench", "c", "Os")], BASE)

    def test_a_known_mark_on_a_variant_that_works_everywhere_fails(self):
        got = {("fpbench", "c", "O2"): dict(BASE), ("fpbench", "c", "Os"): dict(BASE)}
        marked = bench.mark_known(got, [self.variant()], ["O2", "Os"])
        self.assertIn("xpass", marked[("fpbench", "c", "O2")])


class BlessTests(unittest.TestCase):
    def test_blessing_changes_the_files_whose_numbers_moved_and_no_others(self):
        """A bless rewrote the reason and date of every benchmark: a pull request of 43 files where 6 had moved (#1024, #1085)."""
        import tempfile
        import tomllib

        with tempfile.TemporaryDirectory() as where:
            one, other = Path(where) / "one", Path(where) / "other"
            for directory in (one, other):
                directory.mkdir()
                bench.write_expected(directory, {("x", "c", "O2"): dict(BASE)}, "x", "first")
            before = {d: (d / "expected.toml").read_bytes() for d in (one, other)}
            moved = dict(BASE, instructions=BASE["instructions"] - 7)
            self.assertFalse(bench.write_expected(other, {("x", "c", "O2"): dict(BASE)}, "x", "second"))
            self.assertTrue(bench.write_expected(one, {("x", "c", "O2"): moved}, "x", "second"))
            self.assertEqual((other / "expected.toml").read_bytes(), before[other])
            changed = tomllib.loads((one / "expected.toml").read_text())
        self.assertEqual(changed["reason"], "second")
        self.assertEqual(changed["c"]["O2"]["instructions"], BASE["instructions"] - 7)

    def test_a_reason_with_quotes_leaves_a_readable_file(self):
        """--reason 'VAL("0")' wrote reason = "...VAL("0")...": the next gate run died on the TOML."""
        import tempfile
        import tomllib

        with tempfile.TemporaryDirectory() as where:
            bench.write_expected(Path(where), {("x", "c", "O2"): dict(BASE)}, "x", 'folded VAL("0") \\ away')
            read = tomllib.loads((Path(where) / "expected.toml").read_text())
        self.assertEqual(read["reason"], 'folded VAL("0") \\ away')
        self.assertEqual(read["c"]["O2"], BASE)


class ReferenceTests(unittest.TestCase):
    """llrm against the reference compilers, through the gate's own entry point."""

    LLRM = {"instructions": 100, "memory_operands": 40, "code_bytes": 50, "kernel_ms": 1.0}
    BCC = {"instructions": 120, "memory_operands": 50, "kernel_ms": 1.2}

    def run_gate(self, measured: dict, extra: list[str] = ()) -> tuple[int, str]:
        """bench.main on a one-benchmark tree whose expected.toml blesses LLRM and BCC; `measured` stands in for the emulator."""
        import io
        import tempfile
        from contextlib import redirect_stdout
        from unittest import mock

        with tempfile.TemporaryDirectory() as where:
            root = Path(where)
            (root / "x").mkdir()
            (root / "x" / "bench.toml").write_text('[region]\nc = "f"\n')
            (root / "x" / "x.c").write_text("")
            (root / "x" / "x.out").write_text("0\n")
            bench.write_expected(root / "x", {("x", "c", "O2"): self.LLRM, ("x", "bcc", "O2"): self.BCC}, "x", "test")
            out = io.StringIO()
            base = {("x", "c", "O2"): self.LLRM}
            with mock.patch.object(bench, "BENCH", root), mock.patch.object(bench, "base_rows", return_value=(base, {"x"}, "0" * 40)), mock.patch.object(bench, "measure_all", return_value=measured), mock.patch("sys.argv", ["bench", "--opt", "O2", *extra]), redirect_stdout(out):
                return bench.main(), out.getvalue()

    def test_the_gate_passes_on_the_blessed_numbers(self):
        code, text = self.run_gate({("x", "c", "O2"): dict(self.LLRM)})
        self.assertEqual(code, 0, text)

    def test_a_worse_time_ratio_to_bcc_fails_with_the_counts_unchanged(self):
        """llrm's kernel time rose 20% against BCC's with every count equal to the blessed one: the old gate, which saw no time, said 0 problems."""
        code, text = self.run_gate({("x", "c", "O2"): self.LLRM | {"kernel_ms": 1.2}})
        self.assertEqual(code, 1)
        self.assertIn("kernel_ms vs bcc", text)

    def test_the_standing_is_printed_every_run(self):
        code, text = self.run_gate({("x", "c", "O2"): dict(self.LLRM)})
        self.assertIn("llrm c -O2 vs bcc -O2: instructions -16.7% (n=1)", text)

    def test_a_reference_that_measures_differently_from_the_stored_one_fails(self):
        """--references re-measured BCC at 130 instructions where 120 is stored: the instrument moved, not llrm."""
        code, text = self.run_gate({("x", "c", "O2"): dict(self.LLRM), ("x", "bcc", "O2"): self.BCC | {"instructions": 130}})
        self.assertEqual(code, 1)
        self.assertIn("reference changed", text)

    def test_blessing_one_level_keeps_the_references_and_the_other_level(self):
        """write_expected rebuilt the file from this run alone: `--bless --opt O2` erased every -Os and reference table."""
        import tempfile
        import tomllib

        with tempfile.TemporaryDirectory() as where:
            bench.write_expected(Path(where), {("x", "c", "Os"): dict(BASE), ("x", "bcc", "Os"): dict(BASE)}, "x", "first")
            bench.write_expected(Path(where), {("x", "c", "O2"): dict(BASE)}, "x", "second")
            read = tomllib.loads((Path(where) / "expected.toml").read_text())
        self.assertEqual((read["c"]["Os"], read["bcc"]["Os"], read["c"]["O2"]), (BASE, BASE, BASE))


class KernelTimeTests(unittest.TestCase):
    def test_a_toolchains_start_up_is_taken_out_of_its_time(self):
        """Whole-program time priced C0M's initialisation against llrm's small crt: sieve -O2 read BCC 15% slower than llrm (0.195 ms against 0.170) where the kernels differ by 2.4%: the rest was C0M's start-up."""
        measured = {("s", "c", "O2"): {"cycles": 7500}, ("startup", "c", "O2"): {"cycles": 1500}, ("s", "bcc", "O2"): {"cycles": 9000}, ("startup", "bcc", "O2"): {"cycles": 3000}}
        net = bench.net_times(measured)
        self.assertEqual((net[("s", "c", "O2")]["kernel_ms"], net[("s", "bcc", "O2")]["kernel_ms"]), (0.08, 0.08))
        self.assertFalse([key for key in net if key[0] == "startup"])


@unittest.skipUnless(bench.references_available(), "needs BCC, Open Watcom and BC")
class BccTests(unittest.TestCase):
    def test_a_bcc_floating_point_program_links_and_prints_its_output(self):
        """floats.c linked with crt.asm failed on `__version` and `_errno` (FP87, MATHM want BCC's own start-up): six programs had no BCC row."""
        import tempfile

        variant = next(one for one in bench.variants(bench.BENCH / "floats") if one.language == "c")
        with tempfile.TemporaryDirectory(dir=scratch_dir()) as where:
            built = bench.build_borland("bcc", [(variant, "B000")], "O2", Path(where))["B000"]
            self.assertNotIsInstance(built, str, built)
            got = bench.measure(("B000", built[0], built[1], variant.region, bench.expected_output(bench.BENCH / "floats"), built[0].with_suffix(".OBJ")))
        self.assertGreater(got.get("instructions", 0), 0, got)  # measure() fails on any other output than floats.out


@unittest.skipUnless(bench.references_available(), "needs BCC, Open Watcom and BC")
class ReferenceFloatTests(unittest.TestCase):
    def _counts(self, build, name="floats"):
        import tempfile

        variant = next(one for one in bench.variants(bench.BENCH / name) if one.language == "c")
        with tempfile.TemporaryDirectory(dir=scratch_dir()) as where:
            built = build(variant, Path(where))
            self.assertNotIsInstance(built, str, built)
            return bench.measure(("F000", built[0], built[1], variant.region, bench.expected_output(bench.BENCH / name), next(built[0].parent.glob(built[0].stem + ".[oO][bB][jJ]"))))

    def test_a_watcom_floating_point_program_links_and_prints_its_output(self):
        """floats.c linked with -zl and a stub had no Watcom row: its FP and long helpers (__CHP, __I4M) lived in a C library nobody linked."""
        self.assertGreater(self._counts(lambda variant, where: bench.build_watcom(variant, "O2", where, "F000")).get("instructions", 0), 0)

    def test_watcom_runs_a_4k_stack_array_and_keeps_the_kernel_a_call(self):
        """ring (4K of locals) died in Watcom's default stack with an invalid instruction; textfill's kernel was inlined into main at -ox, so no row ('never entered')."""
        for name in ("ring", "textfill"):
            got = self._counts(lambda variant, where: bench.build_watcom(variant, "O2", where, "F000"), name)
            self.assertGreater(got.get("instructions", 0), 0, got)

    def test_watcom_runs_a_2000_deep_recursion(self):
        """recsum, recmany and recfloat (2000 frames, not tail-called by Watcom) overran the 16K stack into the code: invalid instruction, no ow row."""
        for name in ("recsum", "recmany", "recfloat"):
            got = self._counts(lambda variant, where: bench.build_watcom(variant, "O2", where, "F000"), name)
            self.assertGreater(got.get("instructions", 0), 0, got)

    @unittest.skipUnless(bench.DOSERROR_ASM.exists(), "needs error086.asm from the Open Watcom v2 tree tools/ow-fetch.sh makes")
    def test_watcom_stft_single_prints_its_output_through_a_far_doserror(self):
        """stft_single's Watcom row died with UC_ERR_INSN_INVALID: error086.obj returns near and clibm.lib's `_dos_open` calls it far, so the first DOS error returned into the stack."""
        import tempfile

        name = "stft_single"
        variant = next(one for one in bench.variants(bench.BENCH / name) if one.language == "c")
        with tempfile.TemporaryDirectory(dir=scratch_dir()) as where:
            built = bench.build_watcom(variant, "O1", Path(where), "F000")
            self.assertNotIsInstance(built, str, built)
            obj = next(built[0].parent.glob(built[0].stem + ".[oO][bB][jJ]"))
            got = bench.measure(("F000", built[0], built[1], variant.region, bench.expected_output(bench.BENCH / name), obj, bench.input_files(variant)))
        self.assertGreater(got.get("instructions", 0), 0, got)

    @unittest.skipUnless(bench.DOSERROR_ASM.exists(), "needs error086.asm from the Open Watcom v2 tree tools/ow-fetch.sh makes")
    def test_watcom_gives_a_program_with_much_data_the_stack_that_is_left(self):
        """stft_single (7K of data) did not link with the 60K stack: DGROUP exceeds 64k by 2000 bytes. The stack shrinks by what is over."""
        import tempfile

        variant = next(one for one in bench.variants(bench.BENCH / "stft_single") if one.language == "c")
        with tempfile.TemporaryDirectory(dir=scratch_dir()) as where:
            built = bench.build_watcom(variant, "O2", Path(where), "F000")
        self.assertNotIsInstance(built, str, built)

    @unittest.skipUnless((bench.BORLAND["tc"][0] / "lib" / "MATHM.LIB").exists(), "needs Turbo C 2.01")
    def test_a_turbo_c_program_with_a_define_and_a_float_links_and_prints_its_output(self):
        """TC 2.01 read `#define` after a bare LF as an illegal character (no row for the 4 programs with one), and its MATHM.LIB was empty (no floats)."""
        for name in ("nbody_single", "floats"):
            got = self._counts(lambda variant, where: bench.build_borland("tc", [(variant, "F000")], "O2", where)["F000"], name)
            self.assertGreater(got.get("instructions", 0), 0, got)


@unittest.skipUnless(bench.references_available() and (bench.BORLAND["tcpp"][0] / "lib" / "CM.LIB").exists(), "needs Turbo C++ 3.0")
class TurboCppTests(unittest.TestCase):
    def test_a_turbo_cpp_program_links_and_runs_its_kernel(self):
        """tcpp links failed on `_isatty` (jwlink misses it in CM.LIB). Linking CS.LIB for it built small-model code into a medium-model
        program: 94 of 116 rows then never entered their kernel."""
        import tempfile

        variant = next(one for one in bench.variants(bench.BENCH / "floats") if one.language == "c")
        with tempfile.TemporaryDirectory(dir=scratch_dir()) as where:
            built = bench.build_borland("tcpp", [(variant, "T000")], "O2", Path(where))["T000"]
            self.assertNotIsInstance(built, str, built)
            got = bench.measure(("T000", built[0], built[1], variant.region, bench.expected_output(bench.BENCH / "floats"), built[0].with_suffix(".OBJ")))
        self.assertGreater(got.get("instructions", 0), 0, got)


@unittest.skipUnless(bench.references_available() and (bench.BORLAND["tc"][0] / "lib" / "MATHM.LIB").exists(), "needs Turbo C 2.01")
class TurboCHeaderTests(unittest.TestCase):
    def test_a_turbo_c_program_that_includes_the_shared_header_compiles(self):
        """TC 2.01 read bench_io.h (bare LF) as an unterminated conditional: jpeg and stft, four programs, had no tc row."""
        import tempfile

        variant = next(one for one in bench.variants(bench.BENCH / "jpeg_single") if one.language == "c")
        with tempfile.TemporaryDirectory(dir=scratch_dir()) as where:
            built = bench.build_borland("tc", [(variant, "H000")], "O2", Path(where))["H000"]
        self.assertNotIsInstance(built, str, built)


@unittest.skipUnless(bench.references_available() and (bench.BORLAND["tcpp"][0] / "lib" / "CM.LIB").exists(), "needs Turbo C++ 3.0")
class TurboCppHugeTests(unittest.TestCase):
    def test_a_turbo_cpp_program_with_a_huge_array_runs(self):
        """huge.c spells `__huge`, which Turbo C++ 3.0 does not know ("Declaration syntax error"): no tcpp row."""
        import tempfile

        variant = next(one for one in bench.variants(bench.BENCH / "huge") if one.language == "c")
        with tempfile.TemporaryDirectory(dir=scratch_dir()) as where:
            built = bench.build_borland("tcpp", [(variant, "U000")], "O2", Path(where))["U000"]
            self.assertNotIsInstance(built, str, built)
            got = bench.measure(("U000", built[0], built[1], variant.region, bench.expected_output(bench.BENCH / "huge"), built[0].with_suffix(".OBJ")))
        self.assertGreater(got.get("instructions", 0), 0, got)


SIZED = {"instructions": 100, "memory_operands": 40, "code_bytes": 200, "data_bytes": 10, "bss_bytes": 4}


class SizeTests(unittest.TestCase):
    """Code and data bytes of the program's own object, gated beside the counts."""

    def test_a_size_growth_fails(self):
        """A second copy of a helper grew code 200 -> 260 bytes with every count equal: the gate had no size to see."""
        problems = bench.against("x c -O2", SIZED | {"code_bytes": 260}, SIZED, level="Os")
        self.assertEqual(len(problems), 1)
        self.assertIn("code_bytes 260 > 200 (worse)", problems[0])

    def test_a_data_or_bss_growth_fails(self):
        for counter in ("data_bytes", "bss_bytes"):
            self.assertIn("(worse)", bench.against("x", SIZED | {counter: SIZED[counter] + 1}, SIZED, level="Os")[0])

    def test_a_size_the_base_lacks_is_unmeasured_and_fails(self):
        problems = bench.against("x", dict(SIZED), {"instructions": 100, "memory_operands": 40}, level="O2")
        self.assertEqual(problems, ["x: unmeasured: base has no code_bytes (not judged; regenerate the base)"])

    def test_a_real_clock_rise_under_a_base_without_the_column_is_still_raised(self):
        """A rise of 5 clocks against a base with no layout_clocks, the new side running 10 pad nops: the pad may or may not explain it, so the
        judge flags it (the excuse hid it until it was made opt-in)."""
        base = SIZED | {"clocks": 1000}
        self.assertEqual(len(bench.against("x", SIZED | {"clocks": 1005, "pad_nops": 10}, base, level="O2")), 1)

    def test_the_pad_excuse_for_a_base_without_the_column_is_opt_in_and_warns(self):
        """jpeg_fixed read +172 clocks on #8545 from 171 more executed jwlink pad nops, the code unchanged: with LLRM_BENCH_EXCUSE_PAD a rise of at
        most the new side's pad nops is not raised and the cell prints a warning; one past the pad nops is raised."""
        base = SIZED | {"clocks": 74423823}
        moved = SIZED | {"clocks": 74423995, "pad_nops": 199}
        with mock.patch.dict(os.environ, {"LLRM_BENCH_EXCUSE_PAD": "1"}), mock.patch("sys.stderr", new_callable=io.StringIO) as err:
            self.assertEqual(bench.against("jpeg_fixed", moved, base, level="O2"), [])
            self.assertEqual(len(bench.against("jpeg_fixed", moved | {"pad_nops": 100}, base, level="O2")), 1)
        self.assertIn("excused", err.getvalue())

    def test_clocks_are_judged_on_the_layout_corrected_column_where_both_sides_have_it(self):
        base = SIZED | {"clocks": 1000, "layout_clocks": 990, "pad_nops": 10}
        self.assertEqual(bench.against("x", SIZED | {"clocks": 1170, "layout_clocks": 990, "pad_nops": 180}, base, level="O2"), [])
        self.assertEqual(len(bench.against("x", SIZED | {"clocks": 1000, "layout_clocks": 995, "pad_nops": 5}, base, level="O2")), 1)

    def test_the_size_ratio_to_a_reference_may_not_worsen(self):
        """llrm's code grew 200 -> 260 against BCC's 300: the ratio went 0.67 -> 0.87."""
        problems = bench.ratio_problems("x", "bcc", SIZED | {"code_bytes": 260}, SIZED, SIZED | {"code_bytes": 300}, level="Os")
        self.assertTrue(any("code_bytes vs bcc" in one for one in problems), problems)

    def test_the_clock_ratio_to_a_reference_may_not_worsen(self):
        """m16 clock rows had no stored reference clocks: every clock comparison needed a rerun of the externals."""
        timed = SIZED | {"clocks": 1000}
        problems = bench.ratio_problems("x", "ow", timed | {"clocks": 1300}, timed, timed | {"clocks": 2000}, level="O2")
        self.assertTrue(any("clocks vs ow" in one for one in problems), problems)

    def test_a_clock_row_against_a_reference_without_stored_clocks_fails_loudly(self):
        timed = SIZED | {"clocks": 1000}
        problems = bench.ratio_problems("x", "ow", timed, timed, SIZED, level="O2")
        self.assertTrue(any("no stored clocks" in one for one in problems), problems)

    def test_the_reference_stamp_names_compilers_switches_and_load(self):
        stamp = bench.reference_stamp()
        self.assertEqual({"date", "load_average", "compilers_md5", "switches"}, set(stamp))
        self.assertEqual({"ow", "bcc", "tc", "tcpp"}, set(stamp["compilers_md5"]))

    def test_a_reference_whose_clocks_moved_fails(self):
        problems = bench.drift_problems("x ow -O2", SIZED | {"clocks": 1100}, SIZED | {"clocks": 1000})
        self.assertIn("clocks 1100 != stored 1000", problems[0])

    def test_a_reference_whose_size_moved_fails(self):
        problems = bench.drift_problems("x bcc -O2", SIZED | {"code_bytes": 210}, SIZED)
        self.assertIn("code_bytes 210 != stored 200", problems[0])

    def test_sizes_are_written_and_read_back(self):
        import tempfile
        import tomllib

        with tempfile.TemporaryDirectory() as where:
            bench.write_expected(Path(where), {("x", "c", "O2"): dict(SIZED), ("x", "bcc", "O2"): dict(SIZED)}, "x", "sizes")
            read = tomllib.loads((Path(where) / "expected.toml").read_text())
        self.assertEqual((read["c"]["O2"], read["bcc"]["O2"]), (SIZED, SIZED))

    def test_the_standing_prints_the_size_geomeans(self):
        import tempfile
        from unittest import mock

        with tempfile.TemporaryDirectory() as where:
            root = Path(where)
            (root / "x").mkdir()
            (root / "x" / "bench.toml").write_text('[region]\nc = "f"\n')
            bench.write_expected(root / "x", {("x", "bcc", "O2"): SIZED | {"code_bytes": 400}}, "x", "t")
            with mock.patch.object(bench, "BENCH", root):
                text = "\n".join(bench.standing({("x", "c", "O2"): dict(SIZED)}, [], ["O2"]))
        self.assertIn("code bytes -50.0% (n=1)", text)

    def test_a_program_is_sized_by_its_object_not_its_image(self):
        """The image holds the start-up and the libraries: 3000 bytes here for a 12-byte program. A size taken from it
        (or from a map that lists the libraries) reads the toolchain's bytes, which differ per compiler."""
        import tempfile
        from unittest import mock

        sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
        import test_sizes

        with tempfile.TemporaryDirectory() as where:
            obj, exe = Path(where) / "p.obj", Path(where) / "p.exe"
            obj.write_bytes(test_sizes.object_with(12))
            exe.write_bytes(b"MZ" + bytes(3000))
            run = mock.Mock(error=None, output=b"1\n", region=mock.Mock(instructions=50, memory_operands=2))
            with mock.patch.object(bench.maps, "locate", return_value=0), mock.patch.object(bench.icount, "run", return_value=run):
                got = bench.measure(("p", exe, exe, "f", ["1"], obj))
        self.assertEqual((got["code_bytes"], got["data_bytes"], got["bss_bytes"]), (12, 40, 0))


    def test_a_kernel_main_never_calls_because_its_value_folded_is_a_folded_row_not_an_error(self):
        """parity/branch, loop and qlight (bas, bq16) printed the right value with BenchX never called (the call folded to a constant): 6 rows of the m16 -Os
        table read "the region was never entered", an instrument fault listed beside real failures. The output decides: right is folded, wrong is an error."""
        import tempfile
        from unittest import mock

        sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
        import test_sizes

        with tempfile.TemporaryDirectory() as where:
            obj, exe = Path(where) / "p.obj", Path(where) / "p.exe"
            obj.write_bytes(test_sizes.object_with(12))
            exe.write_bytes(b"MZ" + bytes(3000))
            for printed, folded in ((b"1\n", True), (b"2\n", False)):
                run = mock.Mock(error=bench.icount.NEVER_ENTERED, output=printed, region=None)
                with mock.patch.object(bench.maps, "locate", return_value=0), mock.patch.object(bench.icount, "run", return_value=run):
                    got = bench.measure(("p", exe, exe, "f", ["1"], obj))
                self.assertEqual(bench.folded(got), folded)
                self.assertEqual("error" in got, not folded)


class OwnFramesTests(unittest.TestCase):
    def test_a_basic_source_is_measured_once_on_own_frames(self):
        """own frames are the default (fib 14.9 ms on the runtime's B$ENRA/B$EXSA against 5.0): `bas` is that build, with no second language for it."""
        languages = [one.language for one in bench.variants(bench.BENCH / "fib")]
        self.assertEqual(languages.count("bas"), 1)
        self.assertNotIn("basown", languages)

    def test_the_basic_build_asks_for_neither_frame_switch(self):
        import tempfile
        from unittest import mock

        variant = next(one for one in bench.variants(bench.BENCH / "fib") if one.language == "bas")
        with tempfile.TemporaryDirectory() as where, mock.patch.object(bench.cpulimit, "run") as run:
            run.return_value = mock.Mock(returncode=1, stderr="", stdout="")
            bench.build(variant, "O2", Path(where), "V000")
        command = run.call_args[0][0]
        self.assertNotIn("--runtime-frames", command)
        self.assertNotIn("--own-frames", command)

    def test_the_basic_build_passes_the_selector_the_run_asks_for(self):
        """`LLRM_ISEL=old` left llrm-qb's command line alone, so an A/B of the selectors on QB compared the default with itself (123 identical rows)."""
        import os
        import tempfile
        from unittest import mock

        variant = next(one for one in bench.variants(bench.BENCH / "fib") if one.language == "bq16")
        with tempfile.TemporaryDirectory() as where, mock.patch.object(bench.cpulimit, "run") as run, mock.patch.dict(os.environ, {"LLRM_ISEL": "old"}):
            run.return_value = mock.Mock(returncode=1, stderr="", stdout="")
            bench.build(variant, "O2", Path(where), "V000")
        self.assertIn("--isel=old", run.call_args[0][0])


class StartupTests(unittest.TestCase):
    def test_every_language_has_a_startup_program(self):
        """Nib had no startup/startup.nib: its whole-program time was never netted, so it had no kernel_ms."""
        have = {one.language for one in bench.variants(bench.STARTUP)}
        self.assertEqual(have, {"bas", "bq16", "bq32", "c", "nib"})

@pytest.fixture(autouse=True)
def no_waivers(monkeypatch):
    """The repo's own waivers (tools/bench/waivers) are not these tests' fixtures: every exception whose row the one-row base lacks is stale, so the
    gate failed ("FAIL EXCEPTION ... delete it") on 10 tests the day an exception file landed."""
    monkeypatch.setattr(bench.basecounts, "waivers", lambda root=None: [])



def test_every_basic_benchmark_has_a_variant_on_our_runtime_with_the_same_kernel():
    """BASIC on our runtime (bq16: llrm runtime, real mode, jwlink) runs beside the Microsoft-runtime `bas` and needs no QB45."""
    have = {one.language: one for one in bench.variants(bench.BENCH / "fib")}
    assert have["bq16"].region == have["bas"].region
    assert have["bq16"].source == have["bas"].source



class TimedOnlyTests(unittest.TestCase):
    """grep scans 10 MB: the emulator would step ~10^8 instructions, so it is sized and timed, not counted."""

    def test_a_timed_only_program_is_sized_and_never_run_in_the_emulator(self):
        import tempfile
        from unittest import mock

        sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
        import test_sizes

        with tempfile.TemporaryDirectory() as where:
            obj = Path(where) / "p.obj"
            obj.write_bytes(test_sizes.object_with(12))
            with mock.patch.object(bench.icount, "run", side_effect=AssertionError("stepped it")):
                got = bench.measure(("p", obj, obj, None, ["1"], obj))
        self.assertEqual(got, {"code_bytes": 12, "align_bytes": 0, "data_bytes": 40, "bss_bytes": 0})

    def test_a_cell_that_calls_library_helpers_says_its_bytes_exclude_them(self):
        """qlight bcc -O2 read 216 B beside ours 389: the long divides were helpers outside code_bytes, unsaid."""
        measured = {("qlight", "bcc", "O2"): {"code_bytes": 216, "externs": ["__I4D"]}, ("qlight", "c", "O2"): {"code_bytes": 389}}
        self.assertEqual(bench.helper_lines(measured), ["HELPERS qlight bcc -O2: code_bytes excludes __I4D"])

    def test_a_baseline_without_counts_does_not_fail_a_run_without_them(self):
        """against() read got['instructions'] for a measurement that has none: a KeyError, and the gate died."""
        sized = {"code_bytes": 12, "data_bytes": 0, "bss_bytes": 40}
        self.assertEqual(bench.against("grep c -O2", sized, sized | {"kernel_ms": 3.4}, level="O2"), [])

    def test_the_time_of_a_timed_only_program_may_not_rise(self):
        want = {"kernel_ms": 100.0}
        self.assertEqual(bench.time_against("g", {"kernel_ms": 100.5}, want), [])
        self.assertIn("(worse)", bench.time_against("g", {"kernel_ms": 103.0}, want)[0])
        self.assertEqual(bench.time_against("g", {"kernel_ms": 97.0}, want), [])
        self.assertEqual(bench.time_against("g", {}, want), [])  # not run with --time

    def test_sizes_and_time_are_blessed_without_an_instruction_count(self):
        """write_expected read new['instructions'] to decide whether to keep the old time: a KeyError for a timed-only program."""
        import tempfile
        import tomllib

        counts = {"code_bytes": 12, "data_bytes": 0, "bss_bytes": 40, "kernel_ms": 3.4}
        with tempfile.TemporaryDirectory() as where:
            bench.write_expected(Path(where), {("g", "c", "O2"): counts}, "g", "t")
            self.assertEqual(tomllib.loads((Path(where) / "expected.toml").read_text())["c"]["O2"], counts)

    def test_priced_clocks_are_blessed_beside_the_old_numbers_and_move_none_of_them(self):
        """The stored references had no priced_clocks (47 of 47), so the m16 verdict column (3 clk per misaligned operand, oversight 2026-12-17) could not be read
        against them: worse_cells fell back to clocks with a note. A bless of the same counts adds the key and leaves every stored value as it was."""
        import tempfile
        import tomllib

        old = {"instructions": 100, "memory_operands": 40, "clocks": 900, "layout_clocks": 899, "pad_nops": 1, "code_bytes": 50, "data_bytes": 0, "bss_bytes": 0}
        with tempfile.TemporaryDirectory() as where:
            bench.write_expected(Path(where), {("g", "ow", "O2"): old}, "g", "first")
            now = {**old, "priced_clocks": 912}
            self.assertTrue(bench.write_expected(Path(where), {("g", "ow", "O2"): now}, "g", "priced"))
            stored = tomllib.loads((Path(where) / "expected.toml").read_text())["ow"]["O2"]
            self.assertEqual(stored, now)
            self.assertFalse(bench.write_expected(Path(where), {("g", "ow", "O2"): now}, "g", "again"), "a second bless of the same numbers rewrites nothing")

    def run_timed(self, text: str, inputs: dict):
        import tempfile
        from unittest import mock

        with tempfile.TemporaryDirectory() as where:
            exe = Path(where) / "p.exe"
            exe.write_bytes(b"MZ")
            with mock.patch.object(bench.dosbatch, "run", return_value={"W000": bench.dosbatch.Result("ok", text)}), mock.patch.object(bench.subprocess, "run", return_value=mock.Mock(returncode=0)):
                return bench.time_programs({("g", "c", "O2"): exe}, Path(where) / "t", inputs)[("g", "c", "O2")]

    def test_a_timed_only_program_that_prints_other_numbers_is_an_error_not_a_time(self):
        """Nothing else checks its output: a scan over a short or wrong file would have been timed and blessed."""
        got = self.run_timed("4745\r\n999\r\nTSC 75000\r\n", {("g", "c", "O2"): {"files": (), "want": ["4745", "200504993"]}})
        self.assertIn("want", got["error"])
        good = self.run_timed("4745\r\n200504993\r\nTSC 75000\r\n", {("g", "c", "O2"): {"files": (), "want": ["4745", "200504993"]}})
        self.assertEqual(good["ms"], 1.0)

    def test_an_unavailable_corpus_skips_the_timing_with_the_reason(self):
        import io
        from contextlib import redirect_stdout

        out = io.StringIO()
        with redirect_stdout(out):
            got = self.run_timed("", {("g", "c", "O2"): {"skip": "dickens is not cached and could not be fetched (offline?)"}})
        self.assertIn("skipped", got["error"])
        self.assertIn("offline", out.getvalue())


class CSourceTests(unittest.TestCase):
    def test_header_lines_are_not_sent_to_the_reference_compilers(self):
        """grep.c opens with `// data: @dickens`: Turbo C 2.01 stopped on it, so TC had no grep row."""
        import tempfile

        with tempfile.TemporaryDirectory() as where:
            source = Path(where) / "g.c"
            source.write_bytes(b"// data: @dickens\n// flags: -O2\n// a comment\nint main(void) { return 0; }\n")
            self.assertEqual(bench.c_source(source), b"// a comment\nint main(void) { return 0; }\n")


def test_reference_builds_find_bench_io_in_the_volume_root(tmp_path):
    """jpeg.c includes "../bench_io.h", which a DOS volume's root cannot name: the Borland builds' copy includes it beside the source, and BC and TC had no row."""
    text = bench.stage_shared_headers(tmp_path, b'#include "../bench_io.h"\nint x;\n')
    assert text == b'#include "bench_io.h"\nint x;\n'
    assert bench.stage_shared_headers(tmp_path, b'#include "../../bench_io.h"\n') == b'#include "bench_io.h"\n', "a twin sits one folder deeper"
    assert (tmp_path / "bench_io.h").read_bytes() == (bench.BENCH / "bench_io.h").read_bytes()


def test_a_c_benches_os_layer_header_is_the_rows_not_a_stale_one(tmp_path):
    """A `-I` for llrm-cc's llrm_os.h shadowed llrm-cc's: jpeg and stft (the file readers) built, then printed 0 and -1 (a failed open)."""
    if not (bench.BIN / "llrm-cc").is_file():
        pytest.skip("no llrm-cc in the dist")
    variant = next(one for one in bench.variants(bench.BENCH / "stft_fixed") if one.language == "c")
    (_, arguments, _), *_ = bench.compiles(variant, "Os", tmp_path, "stft")
    done = subprocess.run([str(bench.BIN / "llrm-cc"), *arguments, "-E", "-H", "-o", str(tmp_path / "stft.i")], env=bench.c_environment(variant), capture_output=True, text=True)
    headers = [line for line in done.stderr.splitlines() if line.endswith("llrm_os.h")]
    assert headers and not any(str(tmp_path) in line for line in headers), done.stderr


def test_without_the_microsoft_install_its_basic_is_skipped_by_name_and_ours_is_not(monkeypatch, tmp_path):
    """The reason names the dialect, the directory and the variable, as the other unavailable tools do; bq16 and bq32 need none."""
    monkeypatch.setitem(bench.run_tests.TOOLS, "qb45", bench.run_tests.TOOLS["qb45"]._replace(mount=tmp_path / "none") if hasattr(bench.run_tests.TOOLS["qb45"], "_replace") else __import__("dataclasses").replace(bench.run_tests.TOOLS["qb45"], mount=tmp_path / "none"))
    have = {one.language: one for one in bench.variants(bench.BENCH / "fib")}
    reason = bench.tools_missing(have["bas"])
    assert "QB45_DIR" in reason and str(tmp_path / "none") in reason
    assert bench.tools_missing(have["bq16"]) is None and bench.tools_missing(have["bq32"]) is None


def test_a_flat_programs_count_is_net_of_the_empty_startup_program(tmp_path):
    """The start-up program prints ` 0` and was compared with `0`: it errored, nothing was subtracted, and every bq32 row held
    DOS/32A's load and the runtime's start-up too (41,766 of sum_three's 43,290 instructions), so a change to the start-up code moved
    every row (+149 on #1591's)."""
    counts = bench.measure_all(["parity/sum_three"], ["O2"], tmp_path)[("parity/sum_three", "bq32", "O2")]
    assert "error" not in counts, counts
    assert counts["instructions"] < 5000, counts


def test_a_real_mode_basic_program_runs_in_the_emulator_with_its_output_checked(tmp_path):
    """Every bq16 program died in the emulator ("int 0x5", KeyError 426 from an INT 21h write) while test_bench stayed green: the neighbouring test runs bq32 only.
    measure() checks the output against the program's expected lines, so a count is a program that printed them."""
    counts = bench.measure_all(["parity/sum_three"], ["O2"], tmp_path)[("parity/sum_three", "bq16", "O2")]
    assert "error" not in counts, counts
    assert 0 < counts["instructions"] < 1000, counts


def test_a_flat_kernels_count_does_not_move_with_work_outside_it(tmp_path):
    """bq32 counted the whole run: DOS/32A's load and the runtime's start-up were in every row (about 41.8k instructions), so work
    outside the kernel moved every row (a function pointer added to the runtime: +165).  What does not move a run: one more
    referenced byte array (its statics add no relocations; that was the first guess and it failed).  What does: work the program
    does outside the kernel, here 200 loop iterations before it.  The kernel's count is the emulator's own for its function."""
    kernel = "FUNCTION Kern%\n  s% = 0\n  FOR i% = 1 TO 100: s% = s% + i%: NEXT\n  Kern% = s%\nEND FUNCTION\n"
    plain = "DECLARE FUNCTION Kern% ()\nPRINT Kern%\nEND\n" + kernel
    more = "DECLARE FUNCTION Kern% ()\nFOR j% = 1 TO 200: t% = t% + j%: NEXT\nPRINT Kern%\nEND\n" + kernel
    objects = bench.qbbuild.runtimes(tmp_path / "runtime")
    flat, whole = {}, {}
    for name, text in (("PLAIN", plain), ("MORE", more)):
        source = tmp_path / f"{name}.BAS"
        source.write_text(text)
        (tmp_path / name).mkdir()
        built = bench.qbbuild.one_target(
            source, tmp_path / name, objects, ("-O2", "-fno-inline-functions", "-fno-inline-functions-called-once", "-g"), bench.qbbuild.FLAT, listing=tmp_path / f"{name}.map", before=("debug", "codeview")
        )
        bench.LOADERS[built.exe] = built.files
        flat[(name, "bq32", "O2")] = (name, built.exe, tmp_path / name / f"{name}.{bench.qbbuild.FLAT}.obj", ["5050"], None, tmp_path / f"{name}.map", "Kern")
        whole[name] = bench.qbbuild.run(built, tmp_path / f"whole{name}", conf=bench.qb32.BENCH_CONF, budget_ms=bench.qb32.BUDGET_MS).instructions
    counts = bench.measure_flat(flat, tmp_path / "flat")
    assert all("instructions" in one for one in counts.values()), counts
    assert whole["MORE"] != whole["PLAIN"], "the experiment moves the whole run"
    assert counts[("MORE", "bq32", "O2")]["instructions"] == counts[("PLAIN", "bq32", "O2")]["instructions"], (counts, whole)


def test_a_kernels_count_does_not_hold_the_code_after_it(tmp_path):
    """The link map gives a function no length, so a kernel that was the last function of its module took in the module's
    main code after it and every call from there into the runtime: an empty kernel (`Kern% = g%`, 2 instructions) beside a
    PRINT in main read 785 (bq32: lru 895 against bq16's 145).  The kernel's length is the image's CodeView procedure
    record."""
    source = tmp_path / "EMPTY.BAS"
    source.write_text(
        "DECLARE FUNCTION Kern% ()\nDIM SHARED g%\ng% = LEN(COMMAND$) + 7\nr% = Kern%\nPRINT r%\nEND\nFUNCTION Kern%\n  Kern% = g%\nEND FUNCTION\n"
    )
    objects = bench.qbbuild.runtimes(tmp_path / "runtime")
    (tmp_path / "b").mkdir()
    built = bench.qbbuild.one_target(
        source, tmp_path / "b", objects, ("-O2", "-fno-inline-functions", "-fno-inline-functions-called-once", "-g"), bench.qbbuild.FLAT, listing=tmp_path / "e.map", before=("debug", "codeview")
    )
    bench.LOADERS[built.exe] = built.files
    flat = {("EMPTY", "bq32", "O2"): ("EMPTY", built.exe, tmp_path / "b" / f"EMPTY.{bench.qbbuild.FLAT}.obj", ["7"], None, tmp_path / "e.map", "Kern")}
    counts = bench.measure_flat(flat, tmp_path / "flat")
    assert counts[("EMPTY", "bq32", "O2")]["instructions"] <= 5, counts


def test_a_file_readers_count_does_not_move_with_what_dos_does(tmp_path):
    """A flat kernel that reads a file runs DOS and the extender inside its window, and their instruction count follows where
    in the file and in memory a read falls: 93,464 of the kernel below were 73,383 of DOS's, and the same program reading from
    another offset moved the number (grep, #1603: -119; stft, jpeg: up to 5).  The kernel's count leaves out what ran in code
    the link map does not name, so the same code reading from several offsets counts the same."""
    data = tmp_path / "DATA.BIN"
    data.write_bytes(bytes(range(256)) * 800)
    flat = {}
    objects = bench.qbbuild.runtimes(tmp_path / "runtime")
    for start in (1, 2, 7, 129, 1001):
        name = f"S{start}"
        source = tmp_path / f"{name}.BAS"
        source.write_text(
            "DECLARE FUNCTION Kern% ()\nPRINT Kern%\nEND\n"
            f'FUNCTION Kern%\n  OPEN "DATA.BIN" FOR BINARY AS #1\n  SEEK #1, {start}\n  buf$ = SPACE$(1000)\n  n% = 0\n'
            "  FOR i& = 1 TO 150\n    GET #1, , buf$\n    n% = n% + 1\n  NEXT\n  CLOSE #1\n  Kern% = n%\nEND FUNCTION\n"
        )
        (tmp_path / name).mkdir()
        built = bench.qbbuild.one_target(
            source, tmp_path / name, objects, ("-O2", "-fno-inline-functions", "-fno-inline-functions-called-once", "-g"), bench.qbbuild.FLAT, listing=tmp_path / f"{name}.map", before=("debug", "codeview")
        )
        bench.LOADERS[built.exe] = built.files
        flat[(name, "bq32", "O2")] = (name, built.exe, tmp_path / name / f"{name}.{bench.qbbuild.FLAT}.obj", ["150"], {"files": (data,)}, tmp_path / f"{name}.map", "Kern")
    counts = bench.measure_flat(flat, tmp_path / "flat")
    ran = bench.qbbuild.run(
        bench.qbbuild.Built(built.exe, built.files), tmp_path / "ran", (data,), bench.qb32.BENCH_CONF, bench.qb32.BUDGET_MS, profile=tmp_path / f"{name}.map"
    )
    assert ran.outside["KERN"] > 3 * ran.inclusive["KERN"], ran
    assert all("instructions" in one for one in counts.values()), counts
    assert len({one["instructions"] for one in counts.values()}) == 1, counts

def test_a_bq32_program_that_runs_long_enough_for_a_timer_tick_at_the_flat_rate_fails():
    """A tick is 55 ms of the emulated clock: at 100,000 instructions a millisecond that was 5.5M instructions, and each of the
    13 to 114 ticks in a long kernel (stft, grep) ran the extender's interrupt handler (~120 instructions, its length by where it
    landed) inside the counted function: a few bytes of code anywhere moved the row by tens (#1603: -40 on stft_single). The check read the
    committed counts; the counts are measured now, so the judge reads them."""
    limit = bench.qb32.BENCH_RATE * 55
    fib = bench.BENCH / "fib"

    def rows(instructions):
        return {("fib", one.language, "O2"): {"instructions": instructions} if one.language == "bq32" else {"skip": "not this test's"} for one in bench.variants(fib)}

    assert not [one for one in bench.judge(rows(limit - 1), ["fib"], ["O2"], {}, set()) if "timer tick" in one]
    assert [one for one in bench.judge(rows(limit), ["fib"], ["O2"], {}, set()) if "timer tick" in one]


def test_the_levels_are_measured_at_once_and_a_failure_at_any_of_them_reaches_the_result(monkeypatch, tmp_path):
    """The levels went one after the other (96 s of 4 x 24 s). Run side by side, an error at one level must still be in the result and
    every level must be there once."""
    from concurrent.futures import ThreadPoolExecutor

    def measure_opt(selected, opt, work, timing=False):
        return {("b", "c", opt): {"error": "boom"} if opt == "O2" else {"instructions": 1}}

    monkeypatch.setattr(bench, "measure_opt", measure_opt)
    monkeypatch.setattr(bench, "ProcessPoolExecutor", ThreadPoolExecutor)  # a process pool cannot carry a patched function
    monkeypatch.setattr(bench, "mark_known", lambda measured, variants, opts: measured)
    monkeypatch.setattr(bench, "benchmarks", lambda selected: [])
    got = bench.measure_all([], ["O1", "O2", "O3", "Os"], tmp_path)
    assert sorted(got) == [("b", "c", o) for o in ("O1", "O2", "O3", "Os")]
    assert got[("b", "c", "O2")] == {"error": "boom"} and got[("b", "c", "O1")] == {"instructions": 1}


def test_a_timed_run_measures_the_levels_one_after_the_other(monkeypatch, tmp_path):
    seen = []
    monkeypatch.setattr(bench, "measure_opt", lambda selected, opt, work, timing=False: seen.append(opt) or {})
    monkeypatch.setattr(bench, "net_times", lambda out: out)
    monkeypatch.setattr(bench, "mark_known", lambda measured, variants, opts: measured)
    monkeypatch.setattr(bench, "benchmarks", lambda selected: [])
    bench.measure_all([], ["O1", "O2"], tmp_path, timing=True)
    assert seen == ["O1", "O2"]


def _main(monkeypatch, capsys, argv, problems, tmp_path):
    monkeypatch.setattr(sys, "argv", ["bench.py", *argv, "--work", str(tmp_path)])
    monkeypatch.setattr(bench, "measure_all", lambda *a, **k: {})
    monkeypatch.setattr(bench, "judge", lambda *a: list(problems))
    monkeypatch.setattr(bench, "base_rows", lambda args: ({}, set(), "0" * 40))
    monkeypatch.setattr(bench, "standing", lambda *a: [])
    monkeypatch.setattr(bench, "benchmarks", lambda selected: [])
    code = bench.main()
    return code, capsys.readouterr().out


WORSE = "b c -O2: instructions 110 > 100 (worse)"


def test_a_worse_count_fails_the_gate_and_nothing_else_does(monkeypatch, capsys, tmp_path):
    code, out = _main(monkeypatch, capsys, [], [WORSE], tmp_path)
    assert code == 1 and f"FAIL {WORSE}" in out
    code, out = _main(monkeypatch, capsys, [], [], tmp_path)
    assert code == 0 and "BETTER" not in out and "0 problems" in out


def test_the_run_tells_its_stages_on_stderr_and_keeps_stdout_for_the_verdict(monkeypatch, capsys, tmp_path):
    """bench-3 of gate run 2 printed nothing for 45 minutes before the job timeout cancelled it: nobody could tell the build from the base pass from a DOSBox run."""
    monkeypatch.setattr(sys, "argv", ["bench.py", "--work", str(tmp_path)])
    monkeypatch.setattr(bench, "measure_all", lambda *a, **k: {})
    monkeypatch.setattr(bench, "judge", lambda *a: [])
    monkeypatch.setattr(bench, "base_rows", lambda args: ({}, set(), "0" * 40))
    monkeypatch.setattr(bench, "standing", lambda *a: [])
    monkeypatch.setattr(bench, "benchmarks", lambda selected: [])
    bench.main()
    seen = capsys.readouterr()
    assert [word for word in ("measuring", "measured", "base counts", "base 000000000") if word not in seen.err] == []
    assert "bench:" not in seen.out


def test_record_keeps_the_heads_counts_without_measuring_a_base(monkeypatch, capsys, tmp_path):
    """The counts were recorded after the base was measured: a main push saved them 40 minutes in, and five pull requests measured the base alone."""
    def no_base(args):
        raise AssertionError("record measures no base")

    monkeypatch.setattr(bench.basecounts, "CACHE", tmp_path / "cache")
    monkeypatch.setattr(bench, "base_rows", no_base)
    code, out = _main(monkeypatch, capsys, ["--record"], [], tmp_path)
    assert code == 0 and list((tmp_path / "cache").glob("*-own.json")) and "problems" not in out


@pytest.fixture(autouse=True)
def one_program_per_slice(request, monkeypatch):
    """The merge tests' slices measure program p<I>: the split's real names would make every fixture file 16 names long."""
    if "merge" in request.function.__name__:
        monkeypatch.setattr(bench.shards, "of", lambda index, count: [f"p{index}"])


def shard_file(folder, index, measured=None, programs=None):
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"shard-{index}.json").write_text(json.dumps({"measured": measured or {}, "programs": [f"p{index}"] if programs is None else programs}))


def base_file(folder):
    folder.mkdir(parents=True, exist_ok=True)
    (folder / "base.json").write_text(json.dumps({"base": {}, "same": [], "base_sha": "a" * 40}))


def test_the_merge_names_a_shard_that_left_no_result_and_fails(tmp_path, capsys):
    """A shard that died before writing its file would otherwise leave its rows unjudged and the run green."""
    shard_file(tmp_path, 1)
    shard_file(tmp_path, 3)
    base_file(tmp_path)
    assert bench.merge(tmp_path, 3, ["O2"], False) == 1
    assert "bench shard 2 of 3" in capsys.readouterr().out


def test_the_merge_names_a_missing_base_and_fails_instead_of_measuring_one(tmp_path, capsys, monkeypatch):
    """Every shard built the base compiler and measured its slice of the base when the cache missed (gate run 2: bench-3 cancelled at 60 minutes, no output). The base is the bench-base leg's: without its file the merge fails, and measures nothing."""
    shard_file(tmp_path, 1)
    monkeypatch.setattr(bench, "base_rows", lambda args: (_ for _ in ()).throw(AssertionError("the merge measures no base")))
    assert bench.merge(tmp_path, 1, ["O2"], False) == 1
    assert "no result from bench-base" in capsys.readouterr().out


def base_slice(folder, index, base=None, sha="a" * 40):
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"base-{index}.json").write_text(json.dumps({"base": base or {}, "same": [f"p{index}"], "base_sha": sha, "programs": [f"p{index}"]}))


def test_the_merge_judges_against_the_union_of_the_base_slices_as_it_does_against_the_whole_base(tmp_path, capsys, monkeypatch):
    """The base leg took over 73 minutes on a hosted runner and was cut by the job timeout (gate run 7): three jobs measure a third each, and
    the merge must judge exactly the rows one leg would have: 424 of them."""
    rows = {f"p{i}/c/O2": {"instructions": 10 * i} for i in (1, 2, 3)}
    seen = {}
    monkeypatch.setattr(bench, "judge", lambda measured, selected, opts, base, same: seen.update(base=base, same=same) or [])
    monkeypatch.setattr(bench, "standing", lambda *a: [])
    for i in (1, 2, 3):
        shard_file(tmp_path / "sliced", i)
        base_slice(tmp_path / "sliced", i, {k: v for k, v in rows.items() if k.startswith(f"p{i}/")})
    assert bench.merge(tmp_path / "sliced", 3, ["O2"], False) == 0
    sliced = dict(seen)
    for i in (1, 2, 3):
        shard_file(tmp_path / "whole", i)
    (tmp_path / "whole").mkdir(exist_ok=True)
    (tmp_path / "whole/base.json").write_text(json.dumps({"base": rows, "same": ["p1", "p2", "p3"], "base_sha": "a" * 40}))
    assert bench.merge(tmp_path / "whole", 3, ["O2"], False) == 0
    assert sliced == seen and len(sliced["base"]) == 3 and sliced["same"] == {"p1", "p2", "p3"}


def test_the_merge_names_a_base_slice_that_left_no_result_and_fails(tmp_path, capsys):
    """A base slice that was cancelled leaves its programs with no base: they would be skipped, and the run green."""
    for i in (1, 2, 3):
        shard_file(tmp_path, i)
    base_slice(tmp_path, 1)
    base_slice(tmp_path, 3)
    assert bench.merge(tmp_path, 3, ["O2"], False) == 1
    assert "bench-base slice 2 of 3" in capsys.readouterr().out


def test_the_merge_fails_when_the_base_slices_measured_different_bases(tmp_path, capsys):
    for i in (1, 2):
        shard_file(tmp_path, i)
    base_slice(tmp_path, 1)
    base_slice(tmp_path, 2, sha="b" * 40)
    assert bench.merge(tmp_path, 2, ["O2"], False) == 1
    assert "different bases" in capsys.readouterr().out


def test_a_base_slice_measures_its_share_of_the_programs_and_writes_base_i(monkeypatch, capsys, tmp_path):
    monkeypatch.setattr(bench.shards, "of", lambda index, count: ["fib"] if (index, count) == (2, 3) else [])
    monkeypatch.setattr(sys, "argv", ["bench.py", "--shard", "base:2/3", "--json", str(tmp_path / "out"), "--work", str(tmp_path)])
    monkeypatch.setattr(bench, "measure_all", lambda *a, **k: (_ for _ in ()).throw(AssertionError("the base leg measures no head")))
    monkeypatch.setattr(bench, "base_rows", lambda args, names=None: ({("fib", "c", "O2"): {"instructions": 4}}, {"fib"}, "b" * 40) if names == ["fib"] else (_ for _ in ()).throw(AssertionError(names)))
    assert bench.main() == 0
    assert json.loads((tmp_path / "out/base-2.json").read_text()) == {"base": {"fib/c/O2": {"instructions": 4}}, "same": ["fib"], "base_sha": "b" * 40, "programs": ["fib"]}
    assert not (tmp_path / "out/base.json").exists()


def test_a_base_slice_measures_only_programs_the_base_has_and_judges_only_its_own(monkeypatch, tmp_path):
    """A program the head added is in the head's slice and not in the base's tree: its bench.py rejects the name and the slice would die."""
    import measure

    asked = {}

    def counts(sha, opts, tree_of, build, measure_with, timed=False, cache=None, only=None):
        asked["only"] = only
        return {("old", "c", "O2"): {"instructions": 1}}, {"old": "h1", "other": "h9"}

    monkeypatch.setattr(measure, "git", lambda *a: "h" * 40)
    monkeypatch.setattr(measure, "base_of", lambda *a: "b" * 40)
    monkeypatch.setattr(measure, "tree_of", lambda sha: "t")
    monkeypatch.setattr(bench.basecounts, "programs_at", lambda sha: {"old": "h1", "other": "h9"})
    monkeypatch.setattr(bench.basecounts, "programs", lambda root=bench.ROOT: {"old": "h1", "new": "h2", "other": "h9"})
    monkeypatch.setattr(bench.basecounts, "base_counts", counts)
    base, same, sha = bench.base_rows(bench.argparse.Namespace(opt=["O2"], time=False, work=tmp_path), ["old", "new"])
    assert asked["only"] == ["old"] and same == {"old"}, "the head's new program is not asked of the base, and the other slice's program is not this slice's"


def test_the_slices_cover_every_program_the_judge_reads_exactly_once():
    """The split lists benchmark directories (benchlist) and the judge's programs() lists bench.toml: if they differ a program is in no slice, no
    base row is measured for it, and it is judged against nothing."""
    names = bench.shards.names()
    assert set(names) == set(bench.basecounts.programs()), "the slices and the judge name different programs"
    cut = [name for i in (1, 2, 3) for name in bench.shards.of(i, 3)]
    assert sorted(cut) == sorted(names)


def test_the_merge_prints_every_problem_last_and_fails_on_one(tmp_path, capsys, monkeypatch):
    shard_file(tmp_path, 1)
    shard_file(tmp_path, 2)
    base_file(tmp_path)
    monkeypatch.setattr(bench, "judge", lambda *a: [WORSE])
    monkeypatch.setattr(bench, "standing", lambda *a: [])
    assert bench.merge(tmp_path, 2, ["O2"], False) == 1
    lines = capsys.readouterr().out.splitlines()
    assert lines[-2] == f"FAIL {WORSE}" and lines[-1].endswith("1 problems")


def test_a_shard_measures_and_writes_only_its_own_slice_and_never_touches_the_base(monkeypatch, capsys, tmp_path):
    monkeypatch.setattr(bench.shards, "of", lambda index, count: ["fib"])
    monkeypatch.setattr(sys, "argv", ["bench.py", "--shard", "2/3", "--json", str(tmp_path / "out"), "--work", str(tmp_path)])
    monkeypatch.setattr(bench, "measure_all", lambda select, *a, **k: {("fib", "c", "O2"): {"instructions": 5}} if select == ["fib"] else {})
    monkeypatch.setattr(bench, "base_rows", lambda args: (_ for _ in ()).throw(AssertionError("a slice measures no base")))
    assert bench.main() == 0
    assert json.loads((tmp_path / "out/shard-2.json").read_text()) == {"measured": {"fib/c/O2": {"instructions": 5}}, "programs": ["fib"]}


def test_the_base_leg_measures_the_base_once_and_writes_it_for_the_merge(monkeypatch, capsys, tmp_path):
    monkeypatch.setattr(sys, "argv", ["bench.py", "--shard", "base", "--json", str(tmp_path / "out"), "--work", str(tmp_path)])
    monkeypatch.setattr(bench, "measure_all", lambda *a, **k: (_ for _ in ()).throw(AssertionError("the base leg measures no head")))
    monkeypatch.setattr(bench, "base_rows", lambda args: ({("fib", "c", "O2"): {"instructions": 4}}, {"fib"}, "b" * 40))
    assert bench.main() == 0
    assert json.loads((tmp_path / "out/base.json").read_text()) == {"base": {"fib/c/O2": {"instructions": 4}}, "same": ["fib"], "base_sha": "b" * 40}
    assert capsys.readouterr().out.splitlines()[-1].endswith(" 0 problems")


def test_a_bless_records_references_only_and_needs_a_reason():
    import subprocess

    for argv in (["--bless"], ["--bless", "--references"], ["--bless", "--reason", "r"]):
        done = subprocess.run([sys.executable, str(Path(bench.__file__)), *argv], capture_output=True, text=True)
        assert done.returncode == 2 and "--reason" in done.stderr, (argv, done.stderr)


def test_the_gate_fails_with_the_reason_when_the_base_cannot_be_measured(monkeypatch, capsys, tmp_path):
    def broken(args):
        raise SystemExit("measure: the base abc does not build")

    monkeypatch.setattr(bench, "base_rows", broken)
    monkeypatch.setattr(sys, "argv", ["bench.py", "--work", str(tmp_path)])
    monkeypatch.setattr(bench, "measure_all", lambda *a, **k: {})
    assert bench.main() == 1
    assert "FAIL BASE: the base could not be measured: SystemExit: measure: the base abc does not build" in capsys.readouterr().out


def test_two_prs_that_each_change_one_rows_count_are_judged_each_on_its_own_delta(tmp_path):
    """Every PR that moved a count re-blessed bench/NAME/expected.toml, so the second PR to touch a benchmark conflicted with the first (all
    five of a train did, on jpeg_fixed). Now no file holds the count: each PR is measured against the base it branched from."""
    fib = bench.BENCH / "fib"

    def counts(instructions):
        return {("fib", one.language, "O2"): {"instructions": instructions, "memory_operands": 40, "code_bytes": 50} if one.language == "c" else {"skip": "no"} for one in bench.variants(fib)}

    base_a, base_b = counts(100), counts(90)  # base_b: after the first PR landed, 100 -> 90
    first, second = counts(90), counts(95)  # the second branched from the old base: 100 -> 95
    judged = lambda measured, base: bench.judge(measured, ["fib"], ["O2"], {key: row for key, row in base.items() if "skip" not in row}, {"fib"})
    assert judged(first, base_a) == [] and judged(second, base_a) == []
    assert "instructions 95 > 90 (worse)" in judged(second, base_b)[0]  # rebased onto the first, it is judged on that base


def _c_build_commands(monkeypatch, tmp_path, name):
    """The llrm-cc commands `bench.build` runs for the C benchmark `name` at -O2."""
    variant = next(one for directory in bench.benchmarks([name]) for one in bench.variants(directory) if one.language == "c")
    seen = []

    def run(command, *args, **kwargs):
        seen.append(command)
        Path(command[command.index("-o") + 1]).write_bytes(b"")
        return type("Done", (), {"returncode": 0, "stdout": "", "stderr": ""})()

    monkeypatch.setattr(bench.cpulimit, "run", run)
    monkeypatch.setattr(bench.dosbatch, "link_c", lambda *a, **k: None)
    bench.build(variant, "O2", tmp_path, "x")
    return seen


def test_a_c_kernel_is_built_with_the_inlining_the_m32_table_and_gcc_have(monkeypatch, tmp_path):
    """-fno-inline-functions kept the kernel a call and also kept `rectwo` from inlining itself, as gcc and clang do: its m16 row was
    4.2x gcc's clocks, 2.6x with the inlining on. The run's build calls the kernel through a volatile pointer (vsgcc's wrap.py)."""
    sized, counted = _c_build_commands(monkeypatch, tmp_path, "rectwo")
    assert "-fno-inline-functions" not in sized and "-fno-inline-functions" not in counted
    assert "(*volatile bench_rectwo_via)" in Path(counted[1]).read_text()


def test_the_object_that_is_sized_has_no_pointer_in_it(monkeypatch, tmp_path):
    """The pointer is 18 bytes of code and 4 of data in every C row's object: the sizes are of the kernel `noinline` and `main` as written."""
    sized, counted = _c_build_commands(monkeypatch, tmp_path, "rectwo")
    text = Path(sized[1]).read_text()
    assert "__attribute__((noinline)) long bench_rectwo(" in text and "volatile" not in text
    assert sized[sized.index("-o") + 1].endswith("x.obj") and counted[counted.index("-o") + 1].endswith("x.counted.obj")


def test_the_m32_table_builds_llrm_with_no_inlining_flag_either():
    """The two targets' tables compare the same inlining: build.sh passes llrm no -fno-inline-functions."""
    text = (bench.ROOT / "crates/target/llrm-x86-m32/vsgcc/build.sh").read_text()
    assert [line for line in text.splitlines() if "$LLRM" in line and "-fno-inline-functions" in line] == []


def test_a_pr_that_makes_a_row_worse_than_its_base_fails_and_only_a_waiver_for_that_count_excuses_it(monkeypatch):
    """With no count file left, the base is the only thing a regression can be judged against: it must still fail the step."""
    fib = bench.BENCH / "fib"

    def rows(instructions):
        return {("fib", one.language, "O2"): {"instructions": instructions, "memory_operands": 40, "code_bytes": 50} if one.language == "c" else {"skip": "no"} for one in bench.variants(fib)}

    base = {key: row for key, row in rows(100).items() if "skip" not in row}
    monkeypatch.setattr(bench.basecounts, "waivers", lambda root=None: [])
    own = lambda problems: [one for one in problems if "instructions 10" in one and "> 100 (worse)" in one]  # the ratio to a reference is judged too
    assert own(bench.judge(rows(101), ["fib"], ["O2"], base, {"fib"})) == ["fib c -O2: instructions 101 > 100 (worse)"]
    waiver = [{"label": "fib c -O2", "counter": "instructions", "to": 101, "reason": "r", "file": "w.toml"}]
    monkeypatch.setattr(bench.basecounts, "waivers", lambda root=None: waiver)
    assert own(bench.judge(rows(101), ["fib"], ["O2"], base, {"fib"})) == []
    assert own(bench.judge(rows(102), ["fib"], ["O2"], base, {"fib"})) == ["fib c -O2: instructions 102 > 100 (worse)"]


def test_a_waived_count_is_excused_in_the_ratio_to_each_reference_too():
    """#1816 waived matmul c -O2 and still failed `instructions vs ow 0.258x > blessed 0.255x`: the ratio is the count over a constant, so a
    waived count always moved it and a waiver on a row with references could not pass."""
    want, ref = {"instructions": 100}, {"instructions": 400}
    waiver = [{"label": "matmul c -O2", "counter": "instructions", "to": 103, "reason": "r", "file": "w.toml"}]
    assert bench.ratio_problems("matmul c -O2", "ow", {"instructions": 103}, want, ref, level="O2")
    assert bench.ratio_problems("matmul c -O2", "ow", {"instructions": 103}, want, ref, waiver, level="O2") == []
    assert bench.ratio_problems("matmul c -O2", "ow", {"instructions": 104}, want, ref, waiver, level="O2"), "another count"
    assert bench.ratio_problems("matmul bas -O2", "ow", {"instructions": 103}, want, ref, waiver, level="O2", language="bas"), "another row"


def test_lang_keeps_the_other_languages_out_of_the_run(monkeypatch):
    """A BASIC build failing on the head (#2672) stopped the whole bench: the m16 clocks of a C change could not be taken."""
    monkeypatch.setattr(bench, "ONLY", ["c"])
    assert {one.language for one in bench.variants(bench.BENCH / "fib")} == {"c"}
    monkeypatch.setattr(bench, "ONLY", None)
    assert {"c", "bas"} <= {one.language for one in bench.variants(bench.BENCH / "fib")}


def test_a_row_whose_kernel_the_compiler_folded_away_is_marked_and_out_of_the_geomeans(tmp_path, monkeypatch):
    """parity branch, loop, qlight and qmove at bq32 -Os ran, printed the right text and counted 0 instructions: the kernel is a constant. A zero
    is no ratio and no clocks, and the row was silently absent from the table."""
    root = tmp_path
    for name, instructions in (("kept", 10), ("gone", 0)):
        (root / name).mkdir()
        (root / name / "bench.toml").write_text('[region]\nc = "f"\n')
        bench.write_expected(root / name, {(name, "bcc", "O2"): {"instructions": 20, "memory_operands": 4, "code_bytes": 40, "data_bytes": 0, "bss_bytes": 0}}, name, "t")
    measured = {(n, "c", "O2"): {"instructions": i, "memory_operands": 2, "code_bytes": 20, "data_bytes": 0, "bss_bytes": 0} for n, i in (("kept", 10), ("gone", 0))}
    monkeypatch.setattr(bench, "BENCH", root)
    text = "\n".join(bench.standing(measured, [], ["O2"]))
    assert "instructions -50.0% (n=1)" in text and "folded, out of the geomeans: gone" in text, text
    assert bench.clock_lines({("gone", "c", "O2"): {"instructions": 0}}, ["gone"]) == ["gone c -O2: folded (the kernel is never entered)"]
    assert not bench.folded({"error": "run: timeout", "instructions": 0}) and not bench.folded({"instructions": 3})


def test_a_function_marked_by_name_stays_a_call_while_the_runtime_helpers_inline():
    """`-fno-inline=NAME` (DEVIATE 1 of driver/flags.rs): without `-fno-inline-functions`, fib's and frames' kernels inline into main, and the harness
    has no kernel to enter ("region never entered", 112 of 287 rows of the flag table). Marked by name, the kernel is a call and crc's helpers
    (B$FMID, B$FASC) still inline into it."""
    import re
    import subprocess
    import tempfile

    def asm(program: str, *extra: str) -> str:
        with tempfile.TemporaryDirectory() as where:
            out = Path(where) / "p.s"
            done = subprocess.run(
                [str(bench.BIN / "llrm-qb"), str(bench.BENCH / program / f"{program}.bas"), "--dialect", "qb45", "-fqb-runtime=llrm", "-O2", "-finline-functions", "-fno-inline-functions-called-once", *extra, "-S", "-o", str(out)],
                capture_output=True,
                text=True,
            )
            assert done.returncode == 0, done.stderr
            return out.read_text()

    def calls(text: str, name: str) -> int:
        return len(re.findall(rf"call.*\b{name}\b", text))

    assert calls(asm("fib"), "BENCHFIB") == 0, "unmarked, the kernel inlines into main"
    assert calls(asm("fib", "-fno-inline=BenchFib"), "BENCHFIB") == 1
    crc = asm("crc", "-fno-inline=BenchCrc")
    kernel = crc.split("BENCHCRC proc")[1].split("BENCHCRC endp")[0]
    assert calls(crc, "BENCHCRC") == 1 and calls(kernel, r"B\$FMID") + calls(kernel, r"B\$FASC") == 0


def test_a_basic_row_is_built_as_the_whole_program_with_only_its_kernel_public():
    """Every BASIC SUB was public, so fib's recursion stayed far, by reference and in memory: 2.55x the C clocks (908,496 against 356,059), hanoi 4,487x.
    The harness builds the program as one module (C's helpers are `static`) and exports the kernel, which the map is searched for."""
    import subprocess
    import tempfile

    fib = next(v for v in bench.variants(bench.BENCH / "fib") if v.language == "bq16")
    with tempfile.TemporaryDirectory() as where:
        out = Path(where) / "p.s"
        done = subprocess.run(
            [str(bench.BIN / "llrm-qb"), str(fib.source), "--dialect", "qb45", "-fqb-runtime=llrm", *bench.compile_flags(fib, "O2"), "-S", "-o", str(out)],
            capture_output=True,
            text=True,
        )
        assert done.returncode == 0, done.stderr
        text = out.read_text()
    assert "public BENCHFIB" in text and "public FIB" not in text
    assert "FIB proc near" in text and "call far ptr FIB" not in text
    # The flat target's calls are near already: queens read +6% instructions and four more cells worse with the flag.
    flat = next(v for v in bench.variants(bench.BENCH / "fib") if v.language == "bq32")
    assert "--whole-program" not in bench.compile_flags(flat, "O2")


def test_a_name_no_function_has_is_an_error_not_a_flag_that_did_nothing():
    import subprocess

    done = subprocess.run(
        [str(bench.BIN / "llrm-qb"), str(bench.BENCH / "fib" / "fib.bas"), "--dialect", "qb45", "-fqb-runtime=llrm", "-fno-inline=NoSuchKernel", "-o", "/dev/null"],
        capture_output=True,
        text=True,
    )
    assert done.returncode != 0 and "defines no function of that name" in done.stderr


def test_a_nib_helper_called_once_inlines_as_it_does_in_c(tmp_path):
    """Nib was built with -fno-inline-functions and -fno-inline-functions-called-once, so dot's helper stayed a call that C inlines: 269 bytes at -Os against 153 for C,
    a gap of the harness's flags. Only the kernel is kept a call: dot has no object segment of its own, `bench_dot` and `main` have."""
    import subprocess

    dot = next(v for v in bench.variants(bench.BENCH / "dot") if v.language == "nib")
    _, arguments, obj = bench.compiles(dot, "Os", tmp_path, "dot")[0]
    done = subprocess.run([str(bench.BIN / "llrm-nib"), *arguments], capture_output=True, text=True)
    assert done.returncode == 0, done.stderr
    assert len([one for one in bench.sizes.segments(obj) if one.name.endswith("_TEXT")]) == 2


def test_a_float_nib_row_is_compiled_in_fast_mode_as_main_measured_it():
    """ed700f10ce built float Nib rows with -fexcess-precision=standard: against main's rows (compiled fast; the flag recorded in them did nothing there) fpbench read 203869 clocks against 156348,
    a "regression" of the flag. The rows are measured fast, like main's."""
    float_nib = next(v for v in bench.variants(bench.BENCH / "nbody_single") if v.language == "nib")
    assert not any("excess-precision" in one for one in bench.nib_flags(float_nib))
    assert not any("excess-precision" in one for one in bench.compiles(float_nib, "Os", Path("w"), "nbody_single")[0][1])


def test_the_parity_kernels_that_folded_to_a_constant_read_their_inputs_at_run_time():
    """branch, loop, qlight, qmove and algebra took literal arguments: the optimiser returned the constant (0 to 2 instructions, a 0.03x "gain" at m16 -Os and
    six "region never entered" rows). Their C inputs are volatile reads and their BASIC inputs READ from DATA, so every build runs the body."""
    # Instrument config (owner w9, 2026-11-06): the parity kernels that once folded to constants, named because each had its own fold.
    for name in ("branch", "loop", "qlight", "qmove", "control", "algebra"):  # control, algebra: bas/bq16 -Os ran 0 kernel instructions on the tip (UNMEASURED rows)
        if name != "control":  # its C passes the inputs through pointers to statics, which the kernel reads
            assert "volatile" in (bench.BENCH / "parity" / name / f"{name}.c").read_text()
        assert re.search(r"^read ", (bench.BENCH / "parity" / name / f"{name}.bas").read_text(), re.M)


def test_a_c_bench_row_builds_and_links(tmp_path):
    """llrm-cc built C benches that dosbatch then linked for llrm-cc's `main_` (6524193a71): all 48 `c` rows failed with `main_` undefined in start.asm."""
    if not (bench.BIN / "llrm-cc").is_file():
        pytest.skip("no llrm-cc in the dist")
    variant = next(one for one in bench.variants(bench.BENCH / "bintree") if one.language == "c")
    built = bench.build(variant, "Os", tmp_path, "bintree")
    assert not isinstance(built, str), built


def test_a_row_whose_clocks_exceed_the_bases_fails_the_gate():
    """tile c -Os ran 10300 clocks against main's 10169 and nothing in the gate said so: only counts and sizes were judged."""
    base = {"instructions": 1, "memory_operands": 1, "code_bytes": 1, "data_bytes": 0, "bss_bytes": 0, "clocks": 10224}
    assert bench.against("tile c -Os", {**base, "clocks": 10225}, base, level="Os") == ["tile c -Os: clocks 10225 > 10224 (worse)"]
    assert bench.against("tile c -Os", base, base, level="Os") == []
    assert bench.against("tile c -Os", {**base, "clocks": 10223}, base, level="Os") == []


def test_the_merge_fails_when_a_shard_or_base_slice_measured_fewer_programs_than_its_share(tmp_path, capsys):
    """A slice that died after a few programs and still wrote its file would leave the rest with no row, judged against nothing: zero regressions."""
    for i in (1, 2):
        shard_file(tmp_path, i)
        base_slice(tmp_path, i)
    shard_file(tmp_path, 2, programs=[])
    assert bench.merge(tmp_path, 2, ["O2"], False) == 1
    assert "bench shard 2 of 2 measured 0 programs, the split gives it 1; lacks p2" in capsys.readouterr().out


def test_the_merge_fails_when_a_program_is_measured_twice(tmp_path, capsys):
    for i in (1, 2):
        shard_file(tmp_path, i, programs=["p1", "p2"])
        base_slice(tmp_path, i)
    assert bench.merge(tmp_path, 2, ["O2"], False) == 1
    assert "measured p1 2 times" in capsys.readouterr().out


def test_the_first_stage_line_says_how_many_programs_and_how_many_cores(monkeypatch, capsys, tmp_path):
    """Run 7 was "3x slower than local" by inference: its stage lines were lost, and nothing said a hosted runner has 4 cores to a local host's 32."""
    monkeypatch.setattr(bench.shards, "of", lambda index, count: ["fib", "dhry"])
    monkeypatch.setattr(sys, "argv", ["bench.py", "--shard", "1/3", "--work", str(tmp_path)])
    monkeypatch.setattr(bench, "measure_all", lambda *a, **k: {})
    bench.main()
    assert f"measuring 2 benchmarks at O2 Os, {len(os.sched_getaffinity(0))} usable of {os.cpu_count()} cores" in capsys.readouterr().err


def test_compare_baselines_refuses_two_runs_that_differ_and_names_the_cells(tmp_path, capsys):
    """A baseline that a second run does not reproduce (main's qlight c: 78 instructions in one run, 2 in another) must stop the comparison."""
    one, two = tmp_path / "one.json", tmp_path / "two.json"
    one.write_text(json.dumps({"q/c/Os": {"instructions": 78, "code_bytes": 154}, "q/nib/Os": {"instructions": 9}}))
    two.write_text(json.dumps({"q/c/Os": {"instructions": 2, "code_bytes": 63}, "q/nib/Os": {"instructions": 9}}))
    assert bench.compare_baselines(one, two) == 1
    assert "UNSTABLE q c -Os: code_bytes 154 vs 63, instructions 78 vs 2" in capsys.readouterr().out
    assert bench.compare_baselines(one, one) == 0


def test_a_row_whose_kernel_never_ran_is_invalid_not_a_win_over_a_base_that_ran_it():
    """With a size-guard candidate parity/control bas and bq16 read 0 instructions (the kernel inlined into the harness) and passed the gate as
    -100%. A kernel that executes nothing measures nothing; a base that also folded it is no base: the cell is flagged, not compared (oversight, 11-02)."""
    import bench

    out = bench.against("control bas -Os", {"instructions": 0, "code_bytes": 100}, {"instructions": 156, "code_bytes": 246}, level="Os", language="bas")
    assert len(out) == 1 and "INVALID" in out[0], out
    assert any("INVALID BASE" in one for one in bench.against("control bas -Os", {"instructions": 0}, {"instructions": 0}, level="Os", language="bas")), "a base that ran nothing is no base, even when the head ran nothing too"
    assert bench.against("control bas -Os", {"instructions": 150, "code_bytes": 9}, {"instructions": 156, "code_bytes": 9}, level="Os", language="bas") == []


def test_a_kernel_folded_to_a_constant_is_an_error_not_a_row(tmp_path, monkeypatch):
    """parity/control, algebra and memory in C ran 2 instructions each (`mov eax, 15007; retf`): the sources set constants and called the kernel,
    so clang folded it. The rows read 8x to 70x better than bq16, which ran the work, and the gap was taken for a compiler's."""
    exe = tmp_path / "V0.exe"
    exe.write_bytes(b"")

    def run(instructions):
        region = types.SimpleNamespace(instructions=instructions, memory_operands=0, clocks=15, layout_clocks=15, priced_clocks=15, pad_nops=0, misaligned=0, misaligned_p5=0)
        return lambda *a, **k: types.SimpleNamespace(output=b"15007\n", error="", region=region)

    monkeypatch.setattr(bench.maps, "locate", lambda *_: 0)
    monkeypatch.setattr(bench.run_tests, "lines", lambda text: ["15007"])
    monkeypatch.setattr(bench.sizes, "data_bytes", lambda obj, *image: (0, 0))
    monkeypatch.setattr(bench.sizes, "code_size", lambda obj: bench.sizes.CodeSize(0, 0))
    monkeypatch.setattr(bench.sizes, "is_elf", lambda obj: False)  # the stubbed object is never written
    monkeypatch.setattr(bench.sizes, "externs", lambda obj: [])
    job = ("V0", exe, tmp_path / "x.map", "bench_control", ["15007"], tmp_path / "x.obj")
    monkeypatch.setattr(bench.icount, "run", run(2))
    assert "kernel folded away" in bench.measure(job)["error"]
    monkeypatch.setattr(bench.icount, "run", run(bench.FOLDED_BELOW))
    assert bench.measure(job)["instructions"] == bench.FOLDED_BELOW


def test_no_c_parity_source_hands_its_kernel_constants():
    """The same fault at the source: every parity C file that calls its kernel must read the inputs through volatile, as branch, loop, qlight and qmove do."""
    for source in sorted((bench.BENCH / "parity").glob("*/*.c")):
        text = source.read_text()
        if "demo_" in text:
            assert "volatile" in text, f"{source.name} sets its kernel's inputs from constants: clang folds the call"


def test_a_nib_parity_kernel_with_constant_inputs_is_not_left_for_the_compiler_to_fold():
    """parity/qmove/nib read 1 instruction (kernel and helper folded to a constant: no @noipa) and the row was unmeasured. The Nib files that fold the same way, control and qmove, mark kernel and helper @noipa."""
    for name, functions in (("control", ("parity_control", "bench_control")), ("qmove", ("pl_ground_accel", "bench_qmove"))):
        lines = (bench.BENCH / "parity" / name / f"{name}.nib").read_text().splitlines()
        for function in functions:
            at = next(i for i, line in enumerate(lines) if line.startswith(f"fn {function}("))
            assert lines[at - 1].strip() == "@noipa", f"{name}.nib: {function} is not @noipa"


def test_a_file_program_is_counted_with_its_declared_files_in_a_folder_of_its_own(tmp_path, monkeypatch):
    """jpeg_fixed, jpeg_single, stft_fixed and stft_single were timed only: 40 m16 rows had no instructions or clocks. Counted with no
    input file, stft_fixed printed -1 for 30825279; the emulator now gets the files the source's `data:` header names."""
    for name in ("jpeg_fixed", "jpeg_single", "stft_fixed", "stft_single"):
        for variant in bench.variants(bench.BENCH / name):
            # a cut corpus (stft_fixed: ci_bytes since #10685) is checked against the .ci.out made from it
            assert variant.emulated and (not variant.ci_bytes or (bench.BENCH / name / f"{name}.ci.out").exists()), (name, variant.language)
    exe = tmp_path / "V0.exe"
    exe.write_bytes(b"")
    data = tmp_path / "PHOTO.JPG"
    data.write_bytes(b"x")
    seen = {}

    def fake_run(exe_, entry, cwd, **_):
        seen["files"] = sorted(p.name for p in Path(cwd).iterdir())
        return types.SimpleNamespace(output=b"1\n", error="", region=None)

    monkeypatch.setattr(bench.maps, "locate", lambda *_: 0)
    monkeypatch.setattr(bench.icount, "run", fake_run)
    monkeypatch.setattr(bench.run_tests, "lines", lambda text: ["1"])
    monkeypatch.setattr(bench.sizes, "data_bytes", lambda obj, *image: (0, 0))
    monkeypatch.setattr(bench.sizes, "code_size", lambda obj: bench.sizes.CodeSize(0, 0))
    monkeypatch.setattr(bench.sizes, "is_elf", lambda obj: False)  # the stubbed object is never written
    monkeypatch.setattr(bench.sizes, "externs", lambda obj: [])
    bench.measure(("V0", exe, tmp_path / "x.map", "BenchX", ["1"], tmp_path / "x.obj", (data,)))
    assert seen["files"] == ["PHOTO.JPG"], seen


def test_grep_is_counted_on_the_cut_of_dickens_the_default_bench_times(tmp_path):
    """grep (8 m16 rows) had no instructions or clocks: it was timed only. Its m16 rows are 22 to 35 M instructions on the 1 MiB cut; the 10 MB corpus would be ~10x that."""
    variants = bench.variants(bench.BENCH / "grep")
    assert variants and all(v.emulated and v.ci_bytes == 1048576 for v in variants)
    fed = bench.timing_input(variants[0], bench.BENCH / "grep", tmp_path / "ci")
    if "files" in fed:  # else the corpus is not cached here
        assert [f.stat().st_size for f in fed["files"]] == [1048576] and fed["want"] == ["115", "494962839"]


def test_an_x86_64_row_above_the_base_fails_and_one_that_could_not_run_says_why():
    """Larger executable sections or more user instructions than the base fail like any count; a host without perf skips the row and an error fails."""
    base = {"instructions": 1000, "code_bytes": 100, "data_bytes": 0, "bss_bytes": 0}
    assert bench.native_problems("fib c64 -O2", {**base, "code_bytes": 101}, base, [], "Os") == ["fib c64 -O2: code_bytes 101 > 100 (worse)"]
    assert bench.native_problems("fib c64 -O2", {**base, "instructions": 999}, base, [], "Os") == []
    assert bench.native_problems("fib c64 -O2", {**base, "instructions": 1001}, base, [], "Os") == []  # the rounding of the mean
    assert bench.native_problems("fib c64 -O2", {**base, "instructions": 1002}, base, [], "Os") == ["fib c64 -O2: instructions 1002 > 1001 (worse)"]
    assert bench.native_problems("fib c64 -O2", {"skip": "no perf"}, base, [], "Os") == []
    assert bench.native_problems("fib c64 -O2", {"error": "compile: x"}, base, [], "Os") == ["fib c64 -O2: compile: x"]
def test_the_gate_counts_cells_that_hold_code_it_could_not_read_and_names_padding_at_a_size_level():
    """Counting code without alignment padding must not hide records it could not read, nor padding where none is expected (-Os)."""
    got = {
        ("a", "c", "O2"): {"code_bytes": 5, "align_bytes": 9},
        ("a", "c", "Os"): {"code_bytes": 50, "align_bytes": 3, "align_unread": 4},
        ("b", "c", "Os"): {"code_bytes": 7, "align_bytes": 0, "align_unread": 7},
    }
    assert bench.align_lines(got) == [
        "ALIGN-UNREAD 2 cells count 11 bytes whole (data inside code: not decoded for padding)",
        "ALIGN-UNREAD b c -Os: 7 of 7 bytes are counted with their padding",
        "ALIGN a c -Os: 3 bytes of alignment padding at a size level",
    ]


def test_a_nib_cell_that_ran_under_half_of_its_c_twins_instructions_is_named():
    """lru's Nib kernel read 39 instructions against C's 133 once its helpers inlined, and only reading the table showed it."""
    got = {
        ("lru", "c", "O2"): {"instructions": 133},
        ("lru", "nib", "O2"): {"instructions": 39},
        ("dot", "c", "O2"): {"instructions": 100},
        ("dot", "nib", "O2"): {"instructions": 50},
        ("fib", "nib", "O2"): {"instructions": 1},
    }
    assert bench.fold_lines(got) == ["SUSPECT-FOLD lru nib -O2: 39 instructions against C's 133"]


def test_the_lru_nib_kernel_keeps_the_stores_its_c_twin_makes(tmp_path):
    """lru's kernel was an internal function with a constant argument and a local cache, so with its helpers inlined every store to bord, bstamp, bprev
    and bnext folded away: 39 instructions against C's 133, a row that measured nothing. It is exported, as C's is extern."""
    import subprocess

    lru = next(v for v in bench.variants(bench.BENCH / "lru") if v.language == "nib")
    _, arguments, _ = bench.compiles(lru, "O2", tmp_path, "lru")[0]
    out = tmp_path / "lru.s"
    done = subprocess.run([str(bench.BIN / "llrm-nib"), *arguments, "-S", "-o", str(out)], capture_output=True, text=True)
    assert done.returncode == 0, done.stderr
    kernel = out.read_text().split("bench_lru proc")[1].split("bench_lru endp")[0]
    assert all(name in kernel for name in ("$var_bord", "$var_bstamp", "$var_bprev", "$var_bnext"))


def test_native_sources_exist_when_only_the_x86_64_language_is_selected(tmp_path, monkeypatch):
    """`--lang c64` left no C variant, so no c64 row got the call-keeping pair: crc read 21 instructions, and -fno-inline-functions crashed llc on parity/qmove -Os."""
    monkeypatch.setattr(bench, "ONLY", ["c64"])
    directory = next(one for one in bench.benchmarks(["crc"]))
    assert bench.native_sources("crc", directory, tmp_path) is not None


def test_at_a_speed_level_clocks_alone_decide_and_data_stays_strict():
    """The m16 byte price (500 milliclocks) is gone: bytes within the 5% cap do not fail a speed level, clocks do, and data still does."""
    base = {"instructions": 10, "memory_operands": 4, "code_bytes": 100, "data_bytes": 0, "bss_bytes": 0, "clocks": 50}
    more = {**base, "instructions": 11, "code_bytes": 113}
    assert bench.against("a c -O2", {**base, "instructions": 11, "code_bytes": 105, "clocks": 45}, base, level="O2") == []
    assert bench.against("a c -O2", {**more, "clocks": 51}, base, level="O2") == ["a c -O2: clocks 51 > 50 (worse)", "a c -O2: code_bytes 113 > 100: over the 5% growth cap"]
    assert bench.against("a c -Os", {**more, "clocks": 38}, base, level="Os") == ["a c -Os: code_bytes 113 > 100 (worse)"]
    assert bench.against("a c -O2", {**base, "data_bytes": 1}, base, level="O2") == ["a c -O2: data_bytes 1 > 0 (worse)", "a c -O2: static_bytes 1 > 0 (worse)"]


def test_the_flat_target_prices_a_byte_by_the_486s_line_fill_at_o2_and_o3_only(tmp_path, monkeypatch):
    """Rate 5 clocks per 16 bytes = 312 milliclocks/byte, read from the tune file the compiler reads; -Os and the other targets have none."""
    tune = tmp_path / "i486.toml"
    tune.write_text("cache_line = 16\nline_fill_clocks = 5\n")
    monkeypatch.setattr(bench, "TUNE_486", tune)
    assert [bench.rate_for("bq32", opt) for opt in ("O2", "O3", "Os")] == [312, 312, 0]
    assert bench.rate_for("bas", "O2") == bench.m16_rate()  # the m16 sheet's own row, not the flat target's
    tune.write_text("cache_line = 16\n")
    assert bench.rate_for("bq32", "O2") == 0


def test_the_m16_targets_price_a_byte_by_the_sheets_row_at_o2_and_o3(tmp_path, monkeypatch):
    """500 milliclocks/byte on every CPU column: the policy row, read where the compiler reads it; a sheet whose columns disagree prices nothing. -O3 is a speed level too: bq16 O3 read strict (0) and showed 11 FAILs the rate clears."""
    sheet = tmp_path / "timings.times"
    sheet.write_text("cache_line - = =\nspeed_milliclocks_per_byte 500 500 500\n")
    monkeypatch.setattr(bench, "M16_TIMINGS", sheet)
    assert [bench.rate_for(language, opt) for language, opt in (("c", "O2"), ("bq16", "O2"), ("c", "Os"), ("c", "O3"), ("bq16", "O3"))] == [500, 500, 0, 500, 500]
    sheet.write_text("speed_milliclocks_per_byte 500 250\n")
    assert bench.rate_for("c", "O2") == 0
    sheet.write_text("cache_line - =\n")
    assert bench.rate_for("c", "O2") == 0


def test_a_base_without_memory_operands_is_flagged_not_passed():
    """The base file lacked memory_operands, so the -Os strict memory check never ran and every row passed it: the gate compared one metric of two."""
    problems = bench.against("queens c -Os", {"instructions": 100, "memory_operands": 90}, {"instructions": 100}, level="Os")
    assert any("base has no memory_operands" in one for one in problems)


def test_the_emulation_cap_can_be_raised_for_cells_the_default_cannot_reach(monkeypatch, tmp_path):
    """grep bq32 runs 642M instructions: above the cap's half, so its clocks were missing on both sides and the cell was judged on the rest. LLRM_FLAT_LIMIT raises the cap for one run and the row says which."""
    from types import SimpleNamespace

    ran = SimpleNamespace(error=None, region=SimpleNamespace(instructions=642_000_000, clocks=1234, layout_clocks=1234, pad_nops=0), rep_iterations=0)
    monkeypatch.setattr(bench.flatcount, "run", lambda image, region, cwd, limit=bench.flatcount.LIMIT: ran)
    monkeypatch.setattr(bench.flatcount, "agrees", lambda *a: True)
    monkeypatch.delenv("LLRM_FLAT_LIMIT", raising=False)
    assert bench.flat_clocks(("grep", "bq32", "Os"), tmp_path, "BENCH_GREP", 642_000_000, tmp_path) == {}
    monkeypatch.setenv("LLRM_FLAT_LIMIT", "2000000000")
    assert bench.flat_clocks(("grep", "bq32", "Os"), tmp_path, "BENCH_GREP", 642_000_000, tmp_path) == {"clocks": 1234, "emu_limit": 2000000000}


def test_a_base_that_executed_zero_instructions_is_no_base():
    """parity/control Os read 0 instructions on main (the kernel folded away) and its 158 B was handed to the compare as the base: the head's +108 B looked like a regression of a program that never ran."""
    problems = bench.against("parity/control bq16 -Os", {"instructions": 147, "code_bytes": 285}, {"instructions": 0, "code_bytes": 157}, level="Os", language="bq16")
    assert any("INVALID BASE" in one for one in problems)


def test_a_leg_with_cells_that_did_not_build_exits_nonzero_and_names_them(tmp_path, capsys):
    """w9's dist had no jwasm: all 4 cells were 'build: jwasm: not found', the leg wrote a JSON of errors and exited 0, and the corpus driver logged rc=0."""
    from unittest import mock

    measured = {("p", "c", "O2"): {"error": "build: jwasm: sh: 1: exec: /d/jwasm: not found"}, ("p", "c", "Os"): {"code_bytes": 9, "data_bytes": 0, "bss_bytes": 0}}
    with mock.patch.object(bench, "measure_all", return_value=measured), mock.patch("sys.argv", ["bench", "--no-judge", "--lang", "c", "--opt", "O2", "Os", "--json", str(tmp_path / "leg.json"), "p"]):
        assert bench.main() == 1
    out = capsys.readouterr().out
    assert "NOHEAD 1 cells did not build:" in out and "p/c/O2: build: jwasm" in out
    with mock.patch.object(bench, "measure_all", return_value={("p", "c", "Os"): measured[("p", "c", "Os")]}), mock.patch("sys.argv", ["bench", "--no-judge", "--lang", "c", "--opt", "Os", "--json", str(tmp_path / "ok.json"), "p"]):
        assert bench.main() == 0


def test_at_a_size_level_bytes_and_clocks_gate_and_the_counts_only_on_a_tie():
    """qmove Os memops +1 failed a cell that was 8 B smaller and 13 clocks faster. Now: (1) -8 B, -13 clocks, memops +1 passes; (2) +1 B fails; (3) bytes and clocks equal, memops +1 fails; (4) a cell without clocks is strict on every metric."""
    base = {"instructions": 10, "memory_operands": 4, "code_bytes": 100, "data_bytes": 0, "bss_bytes": 0, "clocks": 50}
    assert bench.against("a c -Os", {**base, "memory_operands": 5, "code_bytes": 92, "clocks": 37}, base, level="Os") == []
    assert bench.against("a c -Os", {**base, "code_bytes": 101, "clocks": 37}, base, level="Os") == ["a c -Os: code_bytes 101 > 100 (worse)"]
    assert bench.against("a c -Os", {**base, "memory_operands": 5}, base, level="Os") == ["a c -Os: memory_operands 5 > 4 (worse)"]
    untimed = {k: v for k, v in base.items() if k != "clocks"}
    assert bench.against("a c -Os", {**untimed, "memory_operands": 5, "code_bytes": 92}, untimed, level="Os") == ["a c -Os: memory_operands 5 > 4 (worse)"]


def test_bss_is_judged_through_the_footprint_not_alone():
    """Moving a zero table from data to bss (Nib's statics) lowered data_bytes and raised bss_bytes by the same amount: bss alone failed it.
    data is strict, data+bss (static_bytes) is strict, bss alone is not judged."""
    base = {"instructions": 10, "code_bytes": 100, "data_bytes": 30, "bss_bytes": 4}
    move = {**base, "data_bytes": 10, "bss_bytes": 24}
    assert bench.against("n nib -O2", move, base, level="O2", language="nib") == []  # pure DATA -> BSS: data down, footprint equal
    assert bench.against("n nib -O2", {**base, "bss_bytes": 5}, base, level="O2", language="nib") == ["n nib -O2: static_bytes 35 > 34 (worse)"]  # bss growth grows the footprint
    assert bench.against("n nib -O2", {**base, "data_bytes": 31, "bss_bytes": 3}, base, level="O2", language="nib") == ["n nib -O2: data_bytes 31 > 30 (worse)"]  # data growth, footprint equal
    assert bench.against("n nib -O2", {**base, "data_bytes": 20, "bss_bytes": 24}, base, level="O2", language="nib") == ["n nib -O2: static_bytes 44 > 34 (worse)"]  # data down 10, bss up 20


def test_compare_runs_refuses_sides_measured_from_different_sources(tmp_path, capsys):
    """An A/B read stft_single from an i32 source on one side and the i16 source on the other: 8 against 0 wide register lines, blamed on a compiler pass that did not exist."""
    one, two = tmp_path / "one.json", tmp_path / "two.json"
    for path, digest in ((one, "a"), (two, "b")):
        path.with_name(path.name + ".sources").write_text(json.dumps({"stft_single": digest, "fib": "same"}))
    assert bench.compare_runs(one, two) == 1
    assert "REFUSED: 1 programs measured from different sources: stft_single" in capsys.readouterr().out
    assert bench.compare_runs(one, two, allow_source_diff=True) == 0
    assert bench.compare_runs(one, one) == 0
    two.with_name("two.json.sources").unlink()
    assert bench.compare_runs(one, two) == 1


def test_source_digests_change_with_the_program_source():
    assert bench.source_digests(["fib"])["fib"] != bench.source_digests(["queens"])["queens"]


def test_a_reference_that_did_not_build_is_named_in_the_standing(tmp_path, monkeypatch):
    """tcpp failed to link (`_isatty`) on every program and the standing printed no tcpp line at all: a broken column read as a missing one."""
    (tmp_path / "x").mkdir()
    (tmp_path / "x" / "bench.toml").write_text('[region]\nc = "f"\n')
    monkeypatch.setattr(bench, "BENCH", tmp_path)
    measured = {("x", "c", "O2"): dict(SIZED), ("x", "tcpp", "O2"): {"error": "link: E2028 _isatty"}}
    text = "\n".join(bench.standing(measured, [], ["O2"]))
    assert "REFERENCE BROKEN tcpp" in text and "E2028" in text, text


def test_references_blessed_from_other_sources_are_refused(tmp_path, monkeypatch):
    """textfill and the parity kernels were edited after the 10-15 bless: bcc, tc, ow and tcpp all drifted on those rows and it read as four
    compilers moving. A program's sources are recorded when its references are blessed, and judging refuses a mismatch."""
    (tmp_path / "x").mkdir()
    (tmp_path / "x" / "bench.toml").write_text('[region]\nc = "f"\n')
    (tmp_path / "x" / "x.c").write_text("int f(void){return 1;}\n")
    monkeypatch.setattr(bench, "BENCH", tmp_path)
    bench.write_expected(tmp_path / "x", {("x", "bcc", "O2"): SIZED}, "x", "t")
    assert bench.stale_corpus(tmp_path / "x") is None
    (tmp_path / "x" / "x.c").write_text("int f(void){return 2;}\n")
    assert "sources changed since the references were blessed" in bench.stale_corpus(tmp_path / "x")
    assert any("sources changed" in one for one in bench.judge({("x", "c", "O2"): dict(SIZED), ("x", "bcc", "O2"): dict(SIZED)}, ["x"], ["O2"]))
    assert bench.write_expected(tmp_path / "x", {("x", "bcc", "O2"): SIZED}, "x", "again")  # a bless records the new sources
    assert bench.stale_corpus(tmp_path / "x") is None


def test_a_program_that_is_not_a_reference_program_is_left_out_loudly(tmp_path, monkeypatch, capsys):
    """The nine sfm16_* programs use C99 `for (int i...)`: every reference compiler failed them, four REFERENCE BROKEN lines each."""
    for name, extra in (("kept", ""), ("c99", "references = false\n")):
        (tmp_path / name).mkdir()
        (tmp_path / name / "bench.toml").write_text(f'{extra}[region]\nc = "f"\n')
    monkeypatch.setattr(bench, "BENCH", tmp_path)
    one = lambda name: (tmp_path / name, bench.Variant(name, "c", tmp_path / name / f"{name}.c", "f", None))
    assert bench.reference_programs([one("kept"), one("c99")]) == [one("kept")]
    assert "not a reference program: c99" in capsys.readouterr().out


def test_an_emulated_reference_program_is_fed_its_corpus_cut(tmp_path, monkeypatch):
    """grep and jpeg/stft under ow, bcc, tc and tcpp ran with no input file and printed `0 0` / `PHOTO.JPG not found`: the reference jobs
    carried no files, while ours were fed the ci_bytes cut."""
    folder = tmp_path / "grep"
    folder.mkdir()
    (folder / "in.dat").write_bytes(b"x" * 100)
    (folder / "grep.out").write_text("full\n")
    (folder / "grep.ci.out").write_text("cut\n")
    monkeypatch.setattr(bench, "BENCH", tmp_path)
    variant = bench.Variant("grep", "c", folder / "grep.c", "f", None, "qb45", True, ("in.dat",), 10, True)
    files, want, counted = bench.counting_input(variant, folder, tmp_path / "ci")
    assert [one.read_bytes() for one in files] == [b"x" * 10] and want == ["cut"] and counted
    plain = bench.Variant("grep", "c", folder / "grep.c", "f", None, "qb45", True, ("in.dat",), 10, False)
    assert bench.counting_input(plain, folder, tmp_path / "ci2") == ((), ["full"], False)


def test_skipped_rows_are_counted_in_the_header_by_reason():
    """sfm16_* had no native column and nothing said so. Each skip reason prints once with the number of programs it left without a row."""
    measured = {("a", "gcc64", "O2"): {"skip": "why"}, ("a", "clang64", "O2"): {"skip": "why"}, ("b", "gcc64", "O2"): {"skip": "why"}, ("b", "c64", "O2"): {"instructions": 1}}
    assert bench.skip_lines(measured) == ["SKIP why (2 programs)"]


def test_a_noted_row_is_counted_in_the_header_by_its_note():
    """parity/*/clang64 Os rows carry "pc-rel vs abs data refs": kept, not errors, and counted as NOTE lines."""
    measured = {("a", "clang64", "Os"): {"instructions": 1, "note": "n"}, ("b", "clang64", "Os"): {"instructions": 2, "note": "n"}, ("b", "c64", "Os"): {"instructions": 3}}
    assert bench.note_lines(measured) == ["NOTE n (2 cells)"]


def test_watcom_links_a_far_error086_when_the_library_has_no_doserror(tmp_path, monkeypatch):
    """stft_single's Watcom build died at jwlink E2028 `__doserror_` undefined (clibm.lib's creatdos and opendos want it; the shipped dictionary has no definition): the Watcom column had no row. The link is retried with error086 assembled for the medium model (far return: the tree's object returns near and the library calls it far)."""
    asm = tmp_path / "error086.asm"
    asm.write_text("xdefp __doserror_\ndefn __doserror_\nret\nxrefn __set_errno_dos\n")
    monkeypatch.setattr(bench, "DOSERROR_ASM", asm)
    assembled = []

    def run(command, *a, **k):
        if "bwasm" in command[0]:
            assembled.append(Path(next(word for word in command if word.endswith(".asm"))).read_text())
            Path(next(word for word in command if word.startswith("-fo="))[4:]).write_bytes(b"")
        return types.SimpleNamespace(returncode=0, stderr="", stdout="")

    links = []

    def host(command, *a, **k):
        links.append(command)
        if len(links) == 1:
            raise bench.dosbatch.BuildError("jwlink: Error! E2028: __doserror_ is an undefined reference")

    monkeypatch.setattr(bench.dosbatch, "_host", host)
    monkeypatch.setattr(bench.dosbatch, "c_support", lambda *a, **k: [])
    monkeypatch.setattr(bench.cpulimit, "run", run)
    variant = next(one for one in bench.variants(bench.BENCH / "hanoi") if one.language == "c")
    work = tmp_path / "w"
    work.mkdir()
    (work / "F000.obj").write_bytes(b"")
    built = bench.build_watcom(variant, "O2", work, "F000")
    assert not isinstance(built, str), built
    assert str(work / "error086.obj") not in links[0] and str(work / "error086.obj") in links[1]
    assert "defp" in assembled[0] and "defn" not in assembled[0] and "xrefp" in assembled[0], assembled
    assert "ret" in assembled[0]


def test_references_skip_levels_they_are_not_built_at(tmp_path, monkeypatch):
    """`bench.py --opt O1 O2 O3 Os --references` raised KeyError 'O1' in build_borland after 35 minutes and lost the whole run's JSON."""
    (tmp_path / "lib").mkdir()
    (tmp_path / "lib" / "C0M.OBJ").write_bytes(b"")
    asked = []
    monkeypatch.setattr(bench, "BORLAND", {"bcc": (tmp_path, "bcc", {"O1": "-O1", "O2": "", "Os": "-O1"})})
    monkeypatch.setattr(bench, "reference_programs", lambda selected: [])
    monkeypatch.setattr(bench, "with_startup", lambda selected, timing: selected)
    monkeypatch.setattr(bench, "build_borland", lambda language, variants, opt, folder: asked.append(opt) or {})
    monkeypatch.setattr(bench, "BASIC_REFERENCES", {})
    bench.measure_references([], ["O1", "O2", "O3", "Os"], tmp_path)
    assert asked == ["O1", "O2", "Os"]


def test_a_c_build_gets_the_pinned_m16_clang_when_the_environment_names_none(monkeypatch):
    """test_a_c_bench_row_builds_and_links failed "regparm (an `inreg` parameter) is not translated yet": LLRM_CLANG_M16 unset, llrm-cc ran the pin's clang on a real-mode C bench."""
    monkeypatch.delenv("LLRM_CLANG_M16", raising=False)
    monkeypatch.setattr(bench.llrmbin, "cc_environment", lambda: {"LLRM_CLANG_M16": "/pinned/clang"})
    assert bench.c_environment(types.SimpleNamespace(language="c"))["LLRM_CLANG_M16"] == "/pinned/clang"
    monkeypatch.setenv("LLRM_CLANG_M16", "/mine/clang")
    assert bench.c_environment(types.SimpleNamespace(language="c"))["LLRM_CLANG_M16"] == "/mine/clang"


def test_bcc_sh_without_any_dosbox_says_so_not_exit_127(tmp_path):
    """tools/callconv/bcc.sh defaulted DOSRUN to a scratch build that was deleted: exit 127, stderr dropped, and every Borland cell of the 2026-11-22 table read "no object" (c.sh falls back to the dist's dosbox-x; bcc.sh did not)."""
    dist = tmp_path / "dist"
    dist.mkdir()
    done = subprocess.run(["bash", str(bench.ROOT / "tools/callconv/bcc.sh"), str(tmp_path / "out"), "a.c"], capture_output=True, text=True,
                          env={**os.environ, "HOME": str(tmp_path), "LLRM_BIN": str(dist), "DOSRUN": str(tmp_path / "none")})
    assert done.returncode == 2 and "no DOSBox" in done.stderr, (done.returncode, done.stderr)


def test_a_borland_level_with_no_c_program_runs_no_job_and_cries_no_failure(tmp_path, monkeypatch, capsys):
    """A Nib + BASIC run printed "BORLAND JOB FAILED (bcc O1): the job exited 0 and built no object" for each of bcc, tc and tcpp at each level: it had no C program to build."""
    (tmp_path / "lib").mkdir()
    monkeypatch.setattr(bench, "BORLAND", {"bcc": (tmp_path, "bcc", {"O1": "-O1"})})
    monkeypatch.setattr(bench.native, "run_limited", lambda *a, **k: (_ for _ in ()).throw(AssertionError("a job ran")))
    assert bench.build_borland("bcc", [], "O1", tmp_path / "work") == {}
    assert "BORLAND JOB FAILED" not in capsys.readouterr().err


def test_each_counted_cell_prints_a_stage_line_with_its_place_in_the_level(monkeypatch, capsys):
    """The 3 h C run printed one line per level and nothing while 3 workers each counted a heavy program for over an hour: slow or stuck could not be told, and no ETA read."""
    monkeypatch.setattr(bench, "measure", lambda job: {"clocks": job})
    jobs = [(("a", "c", "O1"), 1), (("b", "c", "O1"), 2), (("c", "c", "O1"), 3)]
    with bench.ThreadPoolExecutor(max_workers=2) as pool:
        got = bench.count_cells(pool, jobs, "O1")
    assert list(got) == [key for key, _ in jobs] and got[("c", "c", "O1")] == {"clocks": 3}
    lines = [line for line in capsys.readouterr().err.splitlines() if "counted" in line]
    assert len(lines) == 3 and lines[-1].endswith("O1: counted 3/3 (" + lines[-1].split("(")[1]) and "/3 (" in lines[0], lines


def test_a_source_touched_mid_run_refuses_the_next_reference_level_not_the_end(tmp_path, monkeypatch):
    """The m16 C run of 2026-11-22 measured for 3 h, then died at its end ("stale binaries": a checkout in its source tree) and wrote nothing.
    The check now runs before each reference level: a stale tree stops the run at the next one."""
    (tmp_path / "lib").mkdir()
    (tmp_path / "lib" / "C0M.OBJ").write_bytes(b"")
    asked, calls = [], []

    def bin_dir():
        calls.append(1)
        if len(calls) > 1:
            raise SystemExit("stale binaries in /x")

    monkeypatch.setattr(bench.llrmbin, "bin_dir", bin_dir)
    monkeypatch.setattr(bench, "BORLAND", {"bcc": (tmp_path, "bcc", {"O1": "-O1", "O2": "", "Os": "-O1"})})
    monkeypatch.setattr(bench, "reference_programs", lambda selected: [])
    monkeypatch.setattr(bench, "with_startup", lambda selected, timing: selected)
    monkeypatch.setattr(bench, "build_borland", lambda language, variants, opt, folder: asked.append(opt) or {})
    monkeypatch.setattr(bench, "BASIC_REFERENCES", {})
    with pytest.raises(SystemExit):
        bench.measure_references([], ["O1", "O2", "Os"], tmp_path)
    assert asked == ["O1"]


def test_the_compilers_own_rows_are_kept_when_the_references_fail(tmp_path, monkeypatch, capsys):
    """The same run lost its 204 measured rows with the references that failed after them: they are written, as `.partial`, before the references start."""
    out = tmp_path / "c.json"
    monkeypatch.setattr(sys, "argv", ["bench.py", "--references", "--no-judge", "--json", str(out), "--work", str(tmp_path)])
    monkeypatch.setattr(bench, "measure_all", lambda *a, **k: {("p", "c", "O1"): {"code_bytes": 9, "clocks": 3}})
    monkeypatch.setattr(bench, "measure_references", lambda *a, **k: (_ for _ in ()).throw(SystemExit("stale binaries")))
    monkeypatch.setattr(bench, "benchmarks", lambda selected: [])
    monkeypatch.setitem(sys.modules, "flag_parity", types.SimpleNamespace(check=lambda: None))
    with pytest.raises(SystemExit):
        bench.main()
    assert json.loads(out.with_name("c.json.partial").read_text()) == {"p/c/O1": {"code_bytes": 9, "clocks": 3}}
    assert not out.exists()


def test_a_timed_out_borland_job_says_so_not_no_object(tmp_path, monkeypatch):
    """bcc -Os read "bcc: no object" for all 31 programs: the one DOSBox job outlived run_limited's wall limit (the guard had stopped it), its "timed out" text was dropped."""
    home = tmp_path / "home"
    (home / "lib").mkdir(parents=True)
    source = tmp_path / "p.c"
    source.write_bytes(b"int main(void){return 0;}\n")
    monkeypatch.setattr(bench, "BORLAND", {"bcc": (home, "bcc", {"Os": "-O1"})})
    monkeypatch.setattr(bench.native, "run_limited", lambda command, **kwargs: "timed out after 1800 s: bcc.sh")
    monkeypatch.setattr(bench.dosbatch, "c_support", lambda mode, folder: [])
    built = bench.build_borland("bcc", [(types.SimpleNamespace(source=source), "R000")], "Os", tmp_path / "work")
    assert built["R000"].startswith("bcc: timed out after 1800 s"), built


def test_the_module_keeps_bench_main_from_re_running_under_load_guard():
    """bench.main waits at the load guard unless LG_GUARDED=1; at load above its limit the whole file hung 70 minutes at its first test that calls main."""
    assert os.environ.get("LG_GUARDED") == "1"


def _twin_program(tmp_path, semantics=("init",)):
    """A benchmark directory `p` with a plain C source, a Nib one and a C twin for each of `semantics`."""
    directory = tmp_path / "p"
    (directory / "twin").mkdir(parents=True)
    (directory / "bench.toml").write_text('[region]\nc = "bench_p"\nnib = "bench_p"\n')
    (directory / "p.c").write_text("int bench_p(void) { return 1; }\n")
    (directory / "p.nib").write_text("fn bench_p() -> i16:\n    return 1\n")
    (directory / "p.out").write_text("1\n")
    for semantic in semantics:
        (directory / "twin" / f"{semantic}.c").write_text("int bench_p(void) { return 1; }\n")
    return directory


def test_a_twin_source_is_a_c_variant_of_its_own_program(tmp_path):
    """The init twin of matmul (the Nib program zero-initialises what the C source does not) was a column no table could hold: the C
    compilers had only the uninitialised source, and Nib was judged 41 B over a bar (bcc 298) that never saw the init (bcc 352 with it)."""
    found = {one.name: one for one in bench.variants(_twin_program(tmp_path))}
    assert sorted(found) == ["p", "p~init"], sorted(found)
    twin = found["p~init"]
    assert (twin.language, twin.source.name, twin.region) == ("c", "init.c", "bench_p")


def test_a_twin_is_measured_and_not_judged(tmp_path, monkeypatch):
    """A twin has no expected.toml rows: judged, it would be compared with its program's."""
    directory = _twin_program(tmp_path)
    labels = []
    monkeypatch.setattr(bench, "BENCH", tmp_path)
    monkeypatch.setattr(bench, "ONLY", None)  # an earlier test's `--lang` leaves it set
    monkeypatch.setattr(bench, "benchmarks", lambda selected: [directory])
    monkeypatch.setattr(bench, "against", lambda label, *rest, **named: labels.append(label) or [])
    monkeypatch.setattr(bench, "read_expected", lambda one: {})
    monkeypatch.setattr(bench, "stale_corpus", lambda one: None)
    monkeypatch.setattr(bench.basecounts, "waivers", lambda root: [])
    counts = {"instructions": 1}
    measured = {(name, language, "O1"): counts for name in ("p", "p~init") for language in ("c", "nib")}
    bench.judge(measured, [], ["O1"])
    assert sorted(labels) == ["p c -O1", "p nib -O1"], labels


def test_the_nib_bar_is_its_c_twin_with_the_nib_semantics():
    present = {"m", "m~init", "g", "g~bounds", "b", "b~init", "b~bounds"}
    assert bench.bar_program("m", "nib", present) == "m~init"
    assert bench.bar_program("g", "nib", present) == "g~bounds"
    assert bench.bar_program("b", "nib", present) == "b~init", "init before bounds"
    assert bench.bar_program("x", "nib", present) == "x", "no twin: the plain C source"
    assert bench.bar_program("m", "c", present) == "m", "the twin is a bar for Nib only"


def test_every_twin_in_the_tree_prints_what_its_program_prints():
    """A twin is a variant like any other: it runs and its output is compared with NAME.out. A directory with a twin has that file."""
    for directory in bench.benchlist.directories(bench.BENCH):
        for twin in (directory / "twin").glob("*.c"):
            assert twin.stem in bench.TWINS, f"{twin}: not a semantic of TWINS"
            assert (directory / f"{directory.name}.out").exists(), directory
            assert (directory / f"{directory.name}.nib").exists(), f"{twin}: a twin is the bar of a Nib program"


def test_a_m16_file_programs_counted_source_keeps_the_dos_file_api(tmp_path):
    """#9040 pasted vsgcc's `vs_*` externs into every wrapped file program: the m16 build of jpeg and stft (12 cells) failed to link, E2028 `_vs_close@3`."""
    variant = next(one for one in bench.variants(bench.BENCH / "stft_fixed") if one.language == "c")
    _, (_, arguments, _) = bench.compiles(variant, "Os", tmp_path, "stft")
    text = Path(arguments[0]).read_text()
    assert '#include "../bench_io.h"' in text and "vs_open_read" not in text
    assert "vs_open_read" in bench.kept_a_call(variant, tmp_path, "stft")[0].read_text()


def test_a_nib_cell_that_does_file_io_reports_the_std_io_skeleton_and_stays_gross():
    """Subtracting the skeleton from the Nib cell would let our own setup bloat flatter our score (a skeleton that grows makes every cell look better): `code_bytes` stays
    the object's gross, and the skeleton is on the cell and in an IO-SKELETON line, so a growing skeleton is seen."""
    rows = {
        ("stft_fixed", "nib", "O1"): {"code_bytes": 1675},
        ("stft_fixed", "c", "O1"): {"code_bytes": 1182},
        ("stft_single", "nib", "O1"): {"code_bytes": 1285},
        ("fib", "nib", "O1"): {"code_bytes": 90},
    }
    bench.note_io_skeleton(rows, {"stft_fixed"}, 424)
    assert rows[("stft_fixed", "nib", "O1")] == {"code_bytes": 1675, "io_skeleton_bytes": 424}
    assert rows[("stft_fixed", "c", "O1")] == {"code_bytes": 1182}
    assert rows[("stft_single", "nib", "O1")] == {"code_bytes": 1285}, "a program that did not ask for it"
    assert rows[("fib", "nib", "O1")] == {"code_bytes": 90}
    assert bench.io_lines(rows) == ["IO-SKELETON O1: 424 B of std.io file calls in each of 1 Nib cells (code_bytes is gross; the twin's object holds its own I/O)"]


def test_the_io_programs_are_the_ones_whose_bench_toml_asks():
    assert bench.io_programs([]) >= {"jpeg_fixed", "jpeg_single", "stft_fixed", "stft_single"}
    assert "fib" not in bench.io_programs([])


@pytest.mark.skipif(not (bench.BIN / "llrm-nib").exists(), reason="no llrm-nib in the binaries directory")
def test_the_std_io_skeleton_prices_the_io_and_adds_nothing_else(tmp_path):
    """The empty program nets to itself (its `main`), and one added statement nets to that statement's bytes: the skeleton's cost is std.io's, not an
    arbitrary constant, and does not move with what else the program holds."""
    import subprocess

    skeleton, empty = bench.io_variants()
    plus = tmp_path / "plus.nib"
    plus.write_text(skeleton.source.read_text().replace("    print(bench_io_skeleton())\n", "    print(bench_io_skeleton())\n    print(7)\n"))
    more = tmp_path / "more.nib"
    more.write_text(empty.source.read_text().replace("    print(0)\n", "    print(0)\n    print(7)\n"))

    def code(source: Path, region: str, name: str) -> int:
        obj = tmp_path / f"{name}.obj"
        done = subprocess.run([str(bench.BIN / "llrm-nib"), str(source), "-o", str(obj), "-O1", "--procedure-segments", f"-fno-inline={region}"], capture_output=True, text=True)
        assert done.returncode == 0, done.stderr
        return bench.sizes.code_size(obj).code

    cost = code(skeleton.source, "bench_io_skeleton", "s") - code(empty.source, "main", "e")
    assert code(skeleton.source, "bench_io_skeleton", "s") - cost == code(empty.source, "main", "e")
    statement = code(more, "main", "m") - code(empty.source, "main", "e")
    assert statement > 0
    assert code(plus, "bench_io_skeleton", "p") - cost == code(empty.source, "main", "e") + statement


def test_a_twin_that_asks_for_bench_io_functions_pays_for_the_five_calls_in_its_own_object(tmp_path):
    """The C twin of a file-reading Nib program linked its I/O from bench_io.h's macros, outside its object, while the Nib object held std.io's calls: the byte cells compared
    different work (stft_fixed read +42%). With BENCH_IO_FUNCTIONS the five calls are functions of the object, so each compiler's bytes include them."""
    if not (bench.BIN / "llrm-cc").is_file():
        pytest.skip("no llrm-cc in the dist")
    variant = next(one for one in bench.variants(bench.BENCH / "stft_fixed") if one.language == "c")
    (_, arguments, _), *_ = bench.compiles(variant, "Os", tmp_path, "t")
    source = tmp_path / "use.c"
    source.write_text(
        '#include "bench_io.h"\nint use(char *b)\n{\n    int h = bench_open_read("A");\n    bench_read(h, b, 4);\n    bench_write(bench_create("B"), b, 4);\n    bench_close(h);\n    return h;\n}\n'
    )

    flags = arguments[1 : arguments.index("-o")] if "-o" in arguments else arguments[1:]

    def code(*define: str) -> tuple[int, int]:
        obj = tmp_path / f"use{len(define)}.o"
        done = subprocess.run([str(bench.BIN / "llrm-cc"), str(source), *flags, "-I", str(bench.BENCH), "-ffunction-sections", *define, "-o", str(obj)], env=bench.c_environment(variant), capture_output=True, text=True)
        assert done.returncode == 0, done.stderr
        parts = [one.size for one in bench.sizes.segments(obj) if one.klass == "CODE"]
        return sum(parts), len(parts)

    macros, macro_functions = code()
    functions, function_count = code("-DBENCH_IO_FUNCTIONS")
    assert function_count >= macro_functions + 5, (macro_functions, function_count)
    assert functions > macros


def test_far_zero_data_is_counted_once_where_the_linked_start_up_zeroes_it(tmp_path):
    """bench compiled C with the Watcom row's -mfar-bss-init (for Open Watcom's cstart) and linked llrm's start-up, which zeroes FAR_BSS
    itself (os.toml `far_bss`): huge/c carried a 12-byte XI table and two zeroing routines, static 80,412 against bcc's 80,400."""
    sys.path.insert(0, str(bench.BENCH.parent / "tools"))
    import sizes

    variant = next(one for one in bench.variants(bench.BENCH / "huge") if one.language == "c")
    built = bench.build(variant, "Os", tmp_path, "V000")
    assert not isinstance(built, str), built
    exe, listing = built
    obj = tmp_path / "V000.obj"
    assert "XI" not in [one.name for one in sizes.segments(obj)]
    assert sizes.data_bytes(obj, exe, listing) == (0, 80400)
