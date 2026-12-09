"""The arm64 bench harness (tools/arm64) runs from the repo, not from a scratch directory."""

import glob
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "arm64")
LLVM_BIN = os.environ.get("LLVM_BIN", os.path.expanduser("~/scratch/llvm-build-aarch64/bin"))


class PinIr(unittest.TestCase):
    """ptour.sh runs the pin's llc on our IR: the IR must carry nothing the pin does not know."""

    def setUp(self):
        sys.path.insert(0, HERE)
        import ptour_ir

        self.ir = ptour_ir

    def test_llrm_only_attributes_are_removed_from_a_define(self):
        text = 'define i64 @f() nounwind "no-builtins" memory(none) llrm-end-biased llrm-self-copied {\n  ret i64 0\n}\n'
        got = self.ir.stripped(text)
        self.assertEqual(self.ir.left_over(got), [])
        self.assertIn("nounwind", got)

    def test_ir_with_an_llrm_attribute_left_is_refused_not_passed_on(self):
        # A declaration keeps its attribute under `stripped` (only a `define` is rewritten): the harness must
        # stop rather than hand the pin an IR ours reads differently.
        text = 'declare void @g() llrm-promoted-in-walk\n'
        self.assertEqual(self.ir.left_over(self.ir.stripped(text)), ["llrm-promoted-in-walk"])
        with tempfile.TemporaryDirectory() as out:
            src = os.path.join(out, "a.ll")
            open(src, "w").write(text)
            done = subprocess.run([sys.executable, os.path.join(HERE, "ptour_ir.py"), src, os.path.join(out, "b.ll")],
                                  capture_output=True, text=True)
            self.assertNotEqual(done.returncode, 0)
            self.assertIn("REFUSED", done.stderr)
            self.assertFalse(os.path.exists(os.path.join(out, "b.ll")))


class Harness(unittest.TestCase):
    def test_no_file_reads_from_a_personal_scratch_directory(self):
        # The harness lived in ~/scratch/w15-bar: a judge table whose instrument sits there cannot be re-run.
        bad = []
        for path in glob.glob(os.path.join(HERE, "*")):
            if os.path.isfile(path) and "scratch/w15" in open(path, errors="replace").read():
                bad.append(os.path.basename(path))
        self.assertEqual(bad, [])

    def test_one_cell_builds_and_has_kernel_bytes(self):
        tools = [os.path.join(LLVM_BIN, "clang"), os.path.join(LLVM_BIN, "ld.lld")]
        if not all(os.path.exists(t) for t in tools) or not shutil.which("aarch64-linux-gnu-nm"):
            self.skipTest("clang/ld.lld (LLVM_BIN) or aarch64 binutils missing")
        with tempfile.TemporaryDirectory() as out:
            done = subprocess.run(
                ["bash", os.path.join(HERE, "build2.sh"), "fib", "2", "clang"],
                env={**os.environ, "OUT": out, "LLVM_BIN": LLVM_BIN}, capture_output=True, text=True,
            )
            self.assertEqual(done.returncode, 0, done.stderr)
            sys.path.insert(0, HERE)
            import matrix_kb

            self.assertGreater(matrix_kb.kernel_bytes(os.path.join(out, "fib.2.clang.o")), 0)
            self.assertTrue(os.path.exists(os.path.join(out, "fib.2.clang.elf")))

    def test_the_n_columns_record_ffreestanding_in_their_flag_set(self):
        # 2026-11-16: -ffreestanding was on the command lines but not in $X.flags, so no table could see a column built without it.
        tools = [os.path.join(LLVM_BIN, "clang"), os.path.join(LLVM_BIN, "ld.lld")]
        if not all(os.path.exists(t) for t in tools) or not shutil.which("aarch64-linux-gnu-nm"):
            self.skipTest("clang/ld.lld (LLVM_BIN) or aarch64 binutils missing")
        with tempfile.TemporaryDirectory() as out:
            done = subprocess.run(
                ["bash", os.path.join(HERE, "build2.sh"), "fib", "2", "clangn"],
                env={**os.environ, "OUT": out, "LLVM_BIN": LLVM_BIN}, capture_output=True, text=True,
            )
            self.assertEqual(done.returncode, 0, done.stderr)
            with open(os.path.join(out, "fib.2.clangn.flags")) as recorded:
                self.assertIn("-ffreestanding", recorded.read().split())

    def test_kernel_bytes_counts_a_helper_that_has_no_symbol(self):
        # Release main's objects carry no symbol for a static helper (queens: bench_queens 44 B, the 220 B helper
        # after it uncovered): the table read main at 44 B and 8 Os cells as +36..+172 B worse on a smaller build.
        if not shutil.which("aarch64-linux-gnu-as") or not shutil.which("aarch64-linux-gnu-nm"):
            self.skipTest("aarch64 binutils missing")
        asm = (
            ".text\n.globl bench_x\n.type bench_x,%function\nbench_x:\n  mov x0, #1\n  ret\n.size bench_x, .-bench_x\n"
            "  mov x1, #2\n  mov x2, #3\n  ret\n"  # the helper: code after the symbol's size, no symbol of its own
            "  nop\n  nop\n"  # padding
            ".globl main\n.type main,%function\nmain:\n  mov w0, #0\n  ret\n.size main, .-main\n"
        )
        with tempfile.TemporaryDirectory() as out:
            src, obj = os.path.join(out, "k.s"), os.path.join(out, "k.o")
            open(src, "w").write(asm)
            subprocess.run(["aarch64-linux-gnu-as", src, "-o", obj], check=True)
            sys.path.insert(0, HERE)
            import matrix_kb

            self.assertEqual(matrix_kb.kernel_bytes(obj), 8 + 12)

    def test_kernel_bytes_counts_a_jump_table_in_rodata(self):
        # The table read only .rodata.cst*: a switch that one column keeps as code and the other turns into a
        # lookup table in .rodata (114 B in the x87 table) made the cell read +75% B on the smaller side.
        if not shutil.which("aarch64-linux-gnu-as") or not shutil.which("aarch64-linux-gnu-nm"):
            self.skipTest("aarch64 binutils missing")
        asm = (
            ".text\n.globl bench_x\n.type bench_x,%function\nbench_x:\n  mov x0, #1\n  ret\n.size bench_x, .-bench_x\n"
            ".section .rodata\n.byte 1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16\n"
            ".data\n.word 1\n"
        )
        with tempfile.TemporaryDirectory() as out:
            src, obj = os.path.join(out, "k.s"), os.path.join(out, "k.o")
            open(src, "w").write(asm)
            subprocess.run(["aarch64-linux-gnu-as", src, "-o", obj], check=True)
            sys.path.insert(0, HERE)
            import matrix_kb

            self.assertEqual(matrix_kb.kernel_bytes(obj), 8 + 16 + 4)

    def test_a_source_reads_bench_io_h_from_the_repo_not_from_a_shared_copy(self):
        # Parallel A/B jobs rewrote one copy of bench_io.h beside the output while others compiled: 2 builds
        # in 40 failed with "call to undeclared function 'bench_read'" (stft_fixed O1, jpeg_fixed O3).
        tools = [os.path.join(LLVM_BIN, "clang"), os.path.join(LLVM_BIN, "ld.lld")]
        if not all(os.path.exists(t) for t in tools) or not shutil.which("aarch64-linux-gnu-nm"):
            self.skipTest("clang/ld.lld (LLVM_BIN) or aarch64 binutils missing")
        with tempfile.TemporaryDirectory() as out:
            done = subprocess.run(
                ["bash", os.path.join(HERE, "build2.sh"), "jpeg_fixed", "2", "clang"],
                env={**os.environ, "OUT": out, "LLVM_BIN": LLVM_BIN}, capture_output=True, text=True,
            )
            self.assertEqual(done.returncode, 0, done.stderr)
            self.assertFalse(os.path.exists(os.path.join(out, "bench_io.h")), "a shared copy of the header")
            self.assertNotIn("../bench_io.h", open(os.path.join(out, "src", "jpeg_fixed.c")).read())


class Table(unittest.TestCase):
    ROWS = "a\tO2\tours\t10\t100\t{m}\tok\t-fomit-frame-pointer\na\tO2\tclang\t10\t90\t{m}\tok\t-fomit-frame-pointer\na\tO2\tgcc\t10\t120\t{m}\texception\t-fomit-frame-pointer\n"

    def run_table(self, rows_metric, flag):
        with tempfile.NamedTemporaryFile("w", suffix=".tsv", delete=False) as rows:
            rows.write(self.ROWS.format(m=rows_metric))
        try:
            return subprocess.run(
                [sys.executable, os.path.join(HERE, "table.py"), rows.name, "--metric", flag, "--count-commit", "abc123"], capture_output=True, text=True
            )
        finally:
            os.unlink(rows.name)

    def test_rows_counted_whole_are_refused_under_a_kernel_header(self):
        # A table headed "kernel" held whole-program counts (count.py without the kernel flag).
        done = self.run_table("whole", "kernel")
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("counted as 'whole'", done.stderr)

    def test_matching_metric_gives_verdicts_and_a_header_naming_it(self):
        done = self.run_table("kernel", "kernel")
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn("# instrs metric: kernel (count.py --kernel; range [first function, report) minus main); count.py commit abc123", done.stdout)
        self.assertIn("# value check: 2 of 3 measured cells value == .out; 1 of 3: value != .out on all columns", done.stdout)
        self.assertIn("a\tO2\tworse", done.stdout)  # 130 net against clang's 120
        self.assertIn("# O2: better 0, same 0, worse 1", done.stdout)


    def test_an_unmeasured_cell_is_a_hard_line_not_a_gap(self):
        # A build that failed once left its cell out of the table: no row, no verdict, no trace.
        rows = (
            "a\tO2\tours\t10\t100\tkernel\tok\tF\na\tO2\tclang\t10\t90\tkernel\tok\tF\na\tO2\tgcc\t\t\tkernel\tunmeasured:build failed\t\n"
            "b\tO2\tours\t10\t100\tkernel\tok\tF\nb\tO2\tclang\t10\t90\tkernel\tok\tF\nb\tO2\tgcc\t10\t120\tkernel\tok\tF\n"
        )
        with tempfile.NamedTemporaryFile("w", suffix=".tsv", delete=False) as handle:
            handle.write(rows)
        try:
            done = subprocess.run(
                [sys.executable, os.path.join(HERE, "table.py"), handle.name, "--metric", "kernel", "--count-commit", "abc"],
                capture_output=True, text=True,
            )
        finally:
            os.unlink(handle.name)
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn("# UNMEASURED: 1 of 6 cells (listed below", done.stdout)
        self.assertIn("a\tO2\tUNMEASURED\tgcc\tunmeasured:build failed", done.stdout)
        self.assertNotIn("a\tO2\tworse", done.stdout)
        self.assertIn("b\tO2\tworse", done.stdout)

    def table(self, rows):
        with tempfile.NamedTemporaryFile("w", suffix=".tsv", delete=False) as handle:
            handle.write(rows)
        try:
            return subprocess.run(
                [sys.executable, os.path.join(HERE, "table.py"), handle.name, "--metric", "kernel", "--count-commit", "abc"], capture_output=True, text=True
            )
        finally:
            os.unlink(handle.name)

    def test_at_os_bytes_decide_and_instrs_only_break_a_byte_tie(self):
        # A byte tie with more instructions read "same", and rows labelled `s` (cell.sh) were judged by the speed net:
        # a smaller program with more instructions read "worse".
        cells = {"smaller": (8, 900, "better"), "tiemore": (10, 101, "worse"), "tieless": (10, 99, "better"),
                 "tiesame": (10, 100, "same"), "bigger": (11, 1, "worse")}
        for level in ("Os", "s"):
            rows = "".join(
                f"{prog}\t{level}\t{comp}\t{b}\t{i}\tkernel\tok\tF\n"
                for prog, (nbytes, instrs, _) in cells.items()
                for comp, b, i in (("ours", nbytes, instrs), ("clang", 10, 100), ("gcc", 12, 50))
            )
            done = self.table(rows)
            self.assertEqual(done.returncode, 0, done.stderr)
            got = {f[0]: f[2] for f in (line.split("\t") for line in done.stdout.splitlines()) if len(f) == 3 and f[0] in cells}
            self.assertEqual(got, {prog: want for prog, (_, _, want) in cells.items()}, level)

    def test_wired_at_o2_instrs_alone_decide(self):
        # O2 added 0.3 x bytes to the instructions: fewer instructions in a bigger program read "worse".
        rows = "".join(f"a\tO2\t{comp}\t{b}\t{i}\tkernel\tok\tF\n" for comp, b, i in (("ours", 900, 90), ("clang", 10, 100), ("gcc", 12, 120)))
        done = self.table(rows)
        self.assertIn("a\tO2\tbetter", done.stdout)

    def test_ours_built_without_the_flags_the_bar_has_is_refused(self):
        # 2026-11-09: "ours" had no -fomit-frame-pointer, the bar had it: 24 of 72 cells read 4-16 B worse than they are.
        done = self.table(
            "a\tO2\tours\t10\t100\tkernel\tok\t-fno-pic\na\tO2\tclang\t10\t90\tkernel\tok\t-fno-pic -fomit-frame-pointer\n"
            "a\tO2\tgcc\t10\t120\tkernel\tok\t-fno-pic -fomit-frame-pointer\n"
        )
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("a O2: ours vs clang: -fomit-frame-pointer", done.stderr)

    def test_a_column_with_no_recorded_flag_set_is_refused(self):
        done = self.table("a\tO2\tours\t10\t100\tkernel\tok\tunknown\na\tO2\tclang\t10\t90\tkernel\tok\tunknown\n")
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("no recorded flag set", done.stderr)

    def test_a_row_without_the_flag_field_is_refused(self):
        done = self.table("a\tO2\tours\t10\t100\tkernel\tok\n")
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("a row has 8", done.stderr)


class FlagSet(unittest.TestCase):
    def test_the_neutral_set_is_the_same_for_gcc_clang_and_ours_whatever_the_spelling(self):
        sys.path.insert(0, HERE)
        import flagset

        neutral = "-fno-pic -fno-pie -mbranch-protection=none -fomit-frame-pointer -fno-stack-protector"
        gcc = neutral.split() + ["-fzero-init-padding-bits=standard", "-fno-tree-vectorize", "-O2", "-I", "x", "-DX=1", "-ffreestanding"]
        ours = neutral.split() + ["-target", "aarch64-unknown-linux-gnu", "-O2", "-ffreestanding"]
        self.assertEqual(flagset.canonical(gcc), flagset.canonical(ours + ["-fno-vectorize"]))

    def test_the_omitted_frame_pointer_is_a_difference(self):
        sys.path.insert(0, HERE)
        import flagset

        self.assertNotEqual(flagset.canonical(["-fno-pic"]), flagset.canonical(["-fno-pic", "-fomit-frame-pointer"]))

    def check_gcc(self, flags):
        with tempfile.NamedTemporaryFile("w", suffix=".flags", delete=False) as handle:
            handle.write(flags)
        try:
            return subprocess.run([sys.executable, os.path.join(HERE, "flagset.py"), "--check-gcc", handle.name], capture_output=True, text=True)
        finally:
            os.unlink(handle.name)

    def test_the_gcc_column_flags_are_the_neutral_set_by_membership(self):
        # check_gcc_flags (#8711): the gcc column takes exactly the neutral set, plus its vectorizer switch on a no-vector column.
        sys.path.insert(0, os.path.dirname(HERE))
        import external_flags

        neutral = " ".join(external_flags.flags("arm64", ["-fPIE"], 15)) + " -ffreestanding"
        self.assertEqual(self.check_gcc(neutral).returncode, 0)
        self.assertEqual(self.check_gcc(neutral + " -fno-tree-vectorize").returncode, 0)

    def test_a_gcc_column_built_without_ffreestanding_is_refused(self):
        sys.path.insert(0, os.path.dirname(HERE))
        import external_flags

        done = self.check_gcc(" ".join(external_flags.flags("arm64", ["-fPIE"], 15)))
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("missing ['-ffreestanding']", done.stderr)

    def test_a_gcc_column_with_a_flag_the_neutral_set_lacks_is_refused(self):
        sys.path.insert(0, os.path.dirname(HERE))
        import external_flags

        neutral = " ".join(external_flags.flags("arm64", ["-fPIE"], 15)) + " -ffreestanding"
        done = self.check_gcc(neutral.replace("-fPIE", "-fno-pic -fno-pie"))
        self.assertNotEqual(done.returncode, 0)  # ours emits PIE unflagged: a static bar moved textfill O2 by 4 B
        self.assertIn("missing ['-fPIE']", done.stderr)
        done = self.check_gcc(neutral + " -fno-inline")
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("extra ['-fno-inline']", done.stderr)
        done = self.check_gcc(neutral.replace("-fomit-frame-pointer", ""))
        self.assertIn("missing ['-fomit-frame-pointer']", done.stderr)


if __name__ == "__main__":
    unittest.main()
