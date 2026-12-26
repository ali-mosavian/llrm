"""`uv run --project tools python -m unittest discover -s tools/dosbatch`"""

import dataclasses
import sys
import tempfile
import unittest
from unittest import mock
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).parent))

import dosbatch  # noqa: E402
import run_tests  # noqa: E402


class HeaderTests(unittest.TestCase):
    def read(self, text: str):
        with tempfile.TemporaryDirectory() as where:
            source = Path(where) / "p.bas"
            source.write_text(text)
            return run_tests.header(source)

    def test_flags_and_known_come_from_the_leading_comment(self):
        self.assertEqual(self.read("' flags: -Os -march=pentium\n' known: #123\nPRINT 1\n"), {"flags": "-Os -march=pentium", "known": "#123"})

    def test_dialect_picks_the_compiler_dialect(self):
        """hugerg and hugelp need PDS /Ah: built as QB 4.5 they died in the lowering with a Python repr."""
        self.assertEqual(self.read("' dialect: pds71\nPRINT 1\n"), {"dialect": "pds71"})

    def test_a_comment_after_the_code_is_not_a_header(self):
        """A `known:` in the body would mark a program known by accident."""
        self.assertEqual(self.read("PRINT 1\n' known: #9\n"), {})


class ConfigurationTests(unittest.TestCase):
    def test_one_header_is_each_configuration_it_names(self):
        """idioms.bas was fifteen copies of a file that differed in its header line."""
        got = run_tests.configurations({"flags": "-O2 -march=i486 | -Os", "dialect": "qb45 pds71"})
        self.assertEqual([(label, flags, dialect) for label, flags, dialect in got], [
            (" [-O2 -march=i486, qb45]", ["-O2", "-march=i486"], "qb45"),
            (" [-O2 -march=i486, pds71]", ["-O2", "-march=i486"], "pds71"),
            (" [-Os, qb45]", ["-Os"], "qb45"),
            (" [-Os, pds71]", ["-Os"], "pds71"),
        ])

    def test_a_header_with_one_of_each_is_one_unlabelled_configuration(self):
        self.assertEqual(run_tests.configurations({"flags": "-Os"}), [("", ["-Os"], "qb45")])
        self.assertEqual(run_tests.configurations({}), [("", run_tests.DEFAULT_FLAGS, "qb45")])

    def test_each_configuration_is_a_program_of_its_own(self):
        """A second configuration that breaks must be reported by name, not hidden behind the first."""
        source = Path("t/p.c")
        found = [run_tests.Program(source, flags, None, dialect, label=label) for label, flags, dialect in run_tests.configurations({"flags": "-O2 | -O2 -fbroken"})]
        self.assertEqual([one.name for one in found], ["t/p.c [-O2]", "t/p.c [-O2 -fbroken]"])
        self.assertEqual(found[1].flags, ["-O2", "-fbroken"])


class ExampleTests(unittest.TestCase):
    def test_a_mask_hides_only_what_varies(self):
        """ticker prints its busy-loop count, a machine speed: 2483958 spins one run, another the next."""
        got = run_tests.masked(["tick 9: 2483958 spins", "36 ticks"], r"\d+(?= spins)")
        self.assertEqual(got, ["tick 9: N spins", "36 ticks"])

    def test_without_a_mask_the_output_is_untouched(self):
        self.assertEqual(run_tests.masked(["12 spins"], ""), ["12 spins"])


class DiffTests(unittest.TestCase):
    def test_a_program_that_printed_nothing_is_a_difference(self):
        """A run that produced no output must not read as a pass."""
        self.assertNotEqual(run_tests.first_difference(run_tests.lines("T= 1\n"), run_tests.lines("")), "")

    def test_line_endings_and_trailing_blanks_are_not(self):
        self.assertEqual(run_tests.first_difference(run_tests.lines("A \r\nB\n\n"), run_tests.lines("A\nB")), "")


if __name__ == "__main__":
    unittest.main()


class CorpusTests(unittest.TestCase):
    def test_a_program_whose_corpus_is_unavailable_is_skipped_with_the_reason(self):
        """tests/run would have failed grep on every machine without the 10 MB file and a network."""
        from unittest import mock

        with tempfile.TemporaryDirectory() as where:
            source = Path(where) / "g.c"
            source.write_text("// data: @dickens\nint main(void){return 0;}\n")
            program = run_tests.Program(source, [], None, data=("@dickens",))
            with mock.patch.object(run_tests.corpus, "path", side_effect=run_tests.corpus.Unavailable("dickens could not be fetched (offline?)")):
                self.assertIn("offline", run_tests.unavailable(program))
            with mock.patch.object(run_tests.corpus, "path", return_value=Path(where) / "dickens"):
                self.assertIsNone(run_tests.unavailable(program))
                self.assertEqual(run_tests.data_files(program), (Path(where) / "dickens",))


class PlaceTests(unittest.TestCase):
    def test_a_data_file_is_placed_once_and_linked_where_it_can_be(self):
        with tempfile.TemporaryDirectory() as where:
            source, a = Path(where) / "big", Path(where) / "A"
            source.write_bytes(b"x" * 100)
            run_tests.dosbatch.place(source, a)
            self.assertEqual(a.stat().st_ino, source.stat().st_ino)
            source.write_bytes(b"y" * 100)
            a2 = Path(where) / "A"
            run_tests.dosbatch.place(Path(where) / "other", a2)  # exists: nothing to do, not even a read of `other`
            self.assertTrue(a2.exists())


class PrivateWorkTests(unittest.TestCase):
    def test_two_runs_do_not_share_a_work_directory(self):
        """`run` clears its work directory: two runs given tests-run each deleted the other's files, and `cargo test --test run`
        beside another session's gate waited 18 minutes on a DOSBox whose directory was gone (#736)."""
        first, second = dosbatch.private_work("tests-run"), dosbatch.private_work("tests-run")
        self.assertNotEqual(first, second)
        self.assertEqual(first.parent, second.parent)

    def test_runs_in_two_processes_do_not_share_one(self):
        import subprocess

        code = "import sys; sys.path.insert(0, %r); import dosbatch; print(dosbatch.private_work('tests-run'))" % str(Path(__file__).parent)
        one, other = (subprocess.run([sys.executable, "-c", code], capture_output=True, text=True, check=True).stdout.strip() for _ in range(2))
        self.assertNotEqual(one, other)

    def test_a_passing_run_leaves_nothing_behind(self):
        work = dosbatch.private_work("tests-run-test")
        objs = work.with_name(work.name + "-obj")
        for path in (work, objs):
            path.mkdir(parents=True)
        dosbatch.discard(work)
        self.assertFalse(work.exists() or objs.exists())


def test_a_program_naming_a_data_file_that_exists_nowhere_does_not_build(tmp_path):
    """jpeg_fixed.nib named ../jpeg_fixed/photo.jpg (no such file) and passed for as long as another job had placed PHOTO.JPG first;
    split over launches, it failed with FileNotFoundError."""
    (tmp_path / "g.c").write_text("int main(void){return 0;}\n")
    program = run_tests.Program(tmp_path / "g.c", [], None, data=("../nowhere/photo.jpg",))
    assert "data file missing" in run_tests.build(program, tmp_path, "T000")


def test_a_c_program_the_runner_links_calls_no_libc():
    """The link brings `report` and no C library: rmw_store_is_the_root and strict_fptrunc_call_argument printed with printf and
    every configuration of both failed to link (`printf_` is an undefined reference), from 2026-12-19 on."""
    sources = {program.source for program in run_tests.discover(["c"])}
    assert len(sources) > 100
    assert [source.name for source in sorted(sources) if "#include <stdio.h>" in source.read_text()] == []


def test_jobs_are_dealt_round_robin_over_the_launches_with_none_lost_or_empty():
    import run_tests

    jobs = list(range(23))
    shares = run_tests.dealt(jobs, 8)
    assert sorted(sum(shares, [])) == jobs and all(shares) and len(shares) == 8
    assert run_tests.dealt([1, 2], 8) == [[1], [2]] and run_tests.dealt([], 8) == [[]]


class FrontEndTests(unittest.TestCase):
    def test_a_missing_front_end_is_refused_not_a_fail(self):
        """A bin dir without llrm-qb and llrm-nib read as 16 compile FAILs (2026-11-14, #9807's run): the programs never ran."""
        with tempfile.TemporaryDirectory() as where:
            was, run_tests.BIN = run_tests.BIN, Path(where)
            try:
                for suffix, tool in ((".bas", "llrm-qb"), (".nib", "llrm-nib"), (".c", "llrm-cc")):
                    program = run_tests.Program(Path(where) / f"p{suffix}", [], None)
                    self.assertIn(tool, run_tests.missing_frontend(program) or "")
            finally:
                run_tests.BIN = was


class TargetsTests(unittest.TestCase):
    def test_a_program_runs_only_on_the_targets_its_targets_line_leaves(self):
        """run_tests read `targets:` only to stop the extra m32 run: bitcount_idioms (`targets: !int16`) ran on m16, 11 of the 32 C gate failures on tip."""
        with tempfile.TemporaryDirectory() as where:
            run = Path(where) / "run"
            (run / "c").mkdir(parents=True)
            for name, line in (("wide", "// targets: !int16"), ("flat", "// targets: x86-m32"), ("any", "")):
                (run / "c" / f"{name}.c").write_text(f"// flags: -O2 | -O2 -m32\n{line}\nint main(void) {{ return 0; }}\n")
                (run / "c" / f"{name}.out").write_text("")
            with mock.patch.object(run_tests, "RUN", run), mock.patch.object(run_tests, "EXAMPLES", Path(where) / "none"), mock.patch.object(run_tests, "BENCH", Path(where) / "none"):
                found = {(p.stem, dosbatch.target_of(p.flags, dosbatch.REAL_MODE)) for p in run_tests.discover([])}
        m16, m32 = dosbatch.linkrecipe.named(16), dosbatch.linkrecipe.named(32)
        self.assertEqual(found, {("wide", m32), ("flat", m32), ("any", m16), ("any", m32)})

    def test_a_program_for_x86_m32_alone_runs_on_m32(self):
        """accumulator_forms (`targets: x86-m32`, no -m32 flag) ran on m16 alone, with a 16-bit int: it printed 184653234 for 1567659442 since 11-11, read as a miscompile."""
        with tempfile.TemporaryDirectory() as where:
            run = Path(where) / "run"
            (run / "c").mkdir(parents=True)
            for name, line in (("flat", "// targets: x86-m32"), ("real", "// targets: x86-m16")):
                (run / "c" / f"{name}.c").write_text(f"// flags: -O1 | -O2\n{line}\nint main(void) {{ return 0; }}\n")
                (run / "c" / f"{name}.out").write_text("")
            with mock.patch.object(run_tests, "RUN", run), mock.patch.object(run_tests, "EXAMPLES", Path(where) / "none"), mock.patch.object(run_tests, "BENCH", Path(where) / "none"):
                found = sorted((p.stem, p.flags[0], dosbatch.target_of(p.flags, dosbatch.REAL_MODE)) for p in run_tests.discover([]))
        m16, m32 = dosbatch.linkrecipe.named(16), dosbatch.linkrecipe.named(32)
        self.assertEqual(found, [("flat", "-O1", m32), ("flat", "-O2", m32), ("real", "-O1", m16), ("real", "-O2", m16)])


def test_a_run_test_compiles_far_zero_data_for_the_start_up_it_links(tmp_path):
    """run_tests compiled C with the Watcom row's -mfar-bss-init and linked llrm's start-up, which zeroes FAR_BSS itself: c_huge_array
    carried an XI table and its zeroing routine, and os_bytes counted them."""
    import sizes

    program = next(one for one in run_tests.discover(["c"]) if one.source.name == "huge_array.c")
    obj = tmp_path / "x.obj"
    assert run_tests.compile_one(program, obj) is None
    assert "XI" not in [one.name for one in sizes.segments(obj)]


@pytest.mark.parametrize("target", ["x86-m16", "x86-m32"])
def test_the_c_objects_of_a_nib_program_define_the_names_it_imports(tmp_path, target):
    """interop/main.nib at -m32 linked with `checksum_` undefined: Nib's `"c"` is the target's default ABI (watcall32), llrm-cc's Watcom
    row builds cdecl, so geometry.c defined `_checksum`."""
    program = next(one for one in run_tests.discover(["interop"]) if one.source.name == "main.nib")
    program = dataclasses.replace(program, flags=["-O2", f"-m{dosbatch.target_modes()[target]}"])
    (obj,) = run_tests.build_foreign(program, target, tmp_path, "T")
    assert dosbatch.linkrecipe.symbol(target, "checksum", "omf").encode() in obj.read_bytes()
