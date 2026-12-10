"""The external columns of the x86_64 size matrix are built with one flag set, none of it the distro's."""
import os
import shutil
import subprocess

import pytest

import bar_compilers
import external_flags
import vs_external

PLAIN = "// flags: -fno-inline-functions\nint f(void) { return 1; }\n"
DISTRO_DEFAULTS = ("-fcf-protection=none", "-fno-stack-protector", "-fomit-frame-pointer")


def test_both_columns_drop_the_distro_defaults():
    """gcc -Os with the distro's canary and endbr64 read memory_expansion 24554 B against 21552 B: -2750 B stack protector, -252 B endbr64."""
    lines = vs_external.external_commands(PLAIN, "-Os")
    for name in ("gcc", "clang"):
        assert all(flag in lines[name] for flag in DISTRO_DEFAULTS), name
        assert "-fPIE" in lines[name], name


def test_gcc_takes_the_program_flags_in_its_own_spelling_and_clang_as_written():
    lines = vs_external.external_commands(PLAIN, "-Os")
    assert "-fno-inline" in lines["gcc"] and "-fno-inline-functions" not in lines["gcc"]
    assert "-fno-inline-functions" in lines["clang"]


def test_the_two_lines_differ_only_by_the_program_flag_translation():
    lines = vs_external.external_commands(PLAIN, "-Os")
    gcc = [flag for flag in lines["gcc"][1:] if flag != "-fno-inline"]
    clang = [flag for flag in lines["clang"][1:] if flag != "-fno-inline-functions"]
    assert gcc == clang


def test_a_program_that_splits_on_the_compiler_has_no_gcc_column():
    """variadic.c at -Os: 662 B against gcc's 168 B, gcc compiling a different program."""
    split = "#ifdef __clang__\nint a;\n#else\nint b;\n#endif\n"
    lines = vs_external.external_commands(split, "-Os")
    assert lines["gcc"] is None and lines["clang"] is not None


def test_a_flag_gcc_cannot_take_is_no_gcc_column_not_a_crash():
    """`-ffixed-point` raised out of the whole matrix and truncated it to 158 of 374 cells."""
    lines = vs_external.external_commands("// flags: -ffixed-point\nint f;\n", "-O1")
    assert lines["gcc"] is None
    assert external_flags.COMMON[0] in lines["clang"]


def test_the_helpers_an_object_calls_are_the_undefined_symbols_libgcc_defines():
    nm_u = "                 U __popcountdi2\n                 U report\n                 U __stack_chk_fail\n"
    libgcc = "libgcc.a:_popcountsi2.o:0000000000000000 T __popcountdi2\nlibgcc.a:_clzdi2.o:0000000000000000 T __clzdi2\n"
    helpers = vs_external.libgcc_members(libgcc)
    assert helpers == {"__popcountdi2": "_popcountsi2.o", "__clzdi2": "_clzdi2.o"}
    assert vs_external.undefined_helpers(nm_u, helpers) == ["__popcountdi2"]


def test_gcc_popcount_calls_libgcc_and_its_object_says_so(tmp_path):
    """bitcount_u64 -Os: gcc 245 B against ours 308 B, the 8 B `ones` a call of `__popcountdi2` whose code is not in the object."""
    source = tmp_path / "ones.c"
    source.write_text("int ones(unsigned long long x) { return __builtin_popcountll(x); }\n")
    obj = tmp_path / "ones.o"
    subprocess.run(["gcc", "-Os", "-c", str(source), "-o", str(obj)], check=True)
    calls = vs_external.library_calls(obj)
    assert calls.startswith("__popcountdi2:") and int(calls.split(":")[1]) > 8, calls


def test_a_helper_the_external_object_calls_is_charged_to_its_column():
    """gcc -Os popcount of `bitcount_u64`: an 8 B call to `__popcountdi2` against 90 B inline was a 82 B gap; the routine (94 B
    with its table) is part of the program, so the gcc column is 8 + 94 and ours is not above it."""
    assert vs_external.charged(8, "__popcountdi2:94") == 102
    assert vs_external.charged(8, "-") == 8
    assert vs_external.charged(10, "__udivti3:300,__popcountdi2:94") == 404
    inline, call = 90, vs_external.charged(8, "__popcountdi2:94")
    assert inline <= call


def banner(compiler):
    return subprocess.run([compiler, "--version"], capture_output=True, text=True).stdout.splitlines()[0]


def test_the_columns_are_the_pin_clang_and_gcc_15_not_what_path_calls_them():
    """`clang` and `gcc` on PATH were Ubuntu clang 20.1.8 and gcc 13.4: every x86_64 "vs clang" and "vs gcc" gap of the size and
    clock matrices read against them, and a copyable-elements finding was retracted on exactly that."""
    lines = vs_external.external_commands(PLAIN, "-Os")
    assert bar_compilers.pin_clang.pin() in banner(lines["clang"][0]), banner(lines["clang"][0])
    assert " 15." in banner(lines["gcc"][0]), banner(lines["gcc"][0])
    assert "/15/" in str(vs_external.libgcc_path()), vs_external.libgcc_path()


def test_a_clang_or_gcc_first_on_path_is_not_a_column(tmp_path, monkeypatch):
    for name in ("clang", "gcc"):
        (tmp_path / name).write_text("#!/bin/sh\necho trap\n")
        (tmp_path / name).chmod(0o755)
    monkeypatch.setenv("PATH", f"{tmp_path}:{os.environ['PATH']}")
    lines = vs_external.external_commands(PLAIN, "-Os")
    assert all(not shutil.which(line[0]).startswith(str(tmp_path)) for line in lines.values()), lines


def test_a_clang_that_is_not_the_pin_is_an_environment_fault_not_a_column(monkeypatch):
    other = shutil.which("clang") or "/usr/bin/clang"
    bar_compilers.clang.cache_clear()
    monkeypatch.setenv("LLRM_PIN_CLANG", other)
    try:
        with pytest.raises(SystemExit) as fault:
            vs_external.external_commands(PLAIN, "-Os")
    finally:
        bar_compilers.clang.cache_clear()
    assert "is not the pin" in str(fault.value)


def test_a_gcc_that_is_not_15_is_an_environment_fault_not_a_column(monkeypatch):
    monkeypatch.setattr(bar_compilers, "GCC", "gcc")
    bar_compilers.gcc.cache_clear()
    try:
        with pytest.raises(SystemExit) as fault:
            bar_compilers.gcc()
    finally:
        bar_compilers.gcc.cache_clear()
    assert str(fault.value).startswith("environment fault:") and "is not gcc 15" in str(fault.value)


def test_the_report_header_stamps_each_columns_compiler():
    """A number reads against the compiler that made it: the stamp is two `# ` lines naming each path and version."""
    clang_line, gcc_line = bar_compilers.stamp().splitlines()
    assert clang_line.startswith("# clang: ") and bar_compilers.pin_clang.pin() in clang_line
    assert gcc_line.startswith("# gcc: ") and " 15." in gcc_line


def test_the_m32_columns_are_an_i486_without_the_pic_the_distro_defaults_to():
    """gcc -m32 defaults to i686 (cmov) and clang to pentium4 (SSE2): the QB m32 bars were built for an i486; ours emits no PIC."""
    lines = vs_external.external_commands(PLAIN, "-Os", arch="m32")
    for name in ("gcc", "clang"):
        assert all(flag in lines[name] for flag in ("-m32", "-march=i486", "-fno-pic", "-fno-pie")), name
        assert "-fPIE" not in lines[name], name


def test_the_default_columns_are_still_the_x86_64_ones():
    lines = vs_external.external_commands(PLAIN, "-Os")
    assert "-m32" not in lines["gcc"] and "-fPIE" in lines["gcc"]
