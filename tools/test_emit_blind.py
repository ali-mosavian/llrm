"""llrm-cc writes the object only for an `.o` or `.obj` output; `-o /dev/null` gets the assembly text and the encoder never runs. A tool that checks a compile
succeeded with `-o /dev/null` is blind past isel (QCport's ui/console.c died in the encoder for days under a sweep that read 0 failed)."""
from __future__ import annotations

import re
from pathlib import Path

TOOLS = Path(__file__).resolve().parent

# Tools that time or count the compiler's own work, not a verdict on whether it compiled. They leave out the encoder's cost too; moving them
# to an object moves their baselines, so each is listed with its owner's reason rather than silently.
MEASURING = {
    "test_compile_gap.py": "asserts the gap tool does not print to /dev/null",
    "parity_smoke.py": "compile_ok swaps the null device for an object (test_parity_smoke)",
    "analysis/test_combiner_trial_cost.py": "counts the instructions of one llrm-cc compile with and without the trial: a cost, not a verdict",
}
# Not llrm-cc: the pin's llc and clang, gcc's own `cc1`, or a front end that writes its object whatever the name (llrm-qb, llrm-nib).
OTHER_TOOLS = re.compile(r"LLC|llc|clang|gcc|cc1|llrm-qb|llrm-nib|\bll\b|perf|valgrind")


def devnull_compiles(path: Path) -> list[int]:
    """Lines that compile to the null device. A call wrapped over lines names its compiler on the line before: the other-tool check reads both."""
    text = path.read_text()
    lines = text.splitlines()
    return [
        number
        for number, line in enumerate(lines, 1)
        if re.search(r"os\.devnull|/dev/null", line)
        and '"-o"' in line
        and '"-S"' not in line
        and "2>" not in line
        and not OTHER_TOOLS.search(line + lines[number - 2] * (number > 1))
        and ("llrm-cc" in text or "compiler" in text)
    ]


def test_no_verdict_tool_compiles_to_the_null_device():
    found = {}
    for path in sorted(TOOLS.rglob("*.py")):
        name = path.relative_to(TOOLS).as_posix()
        if name in MEASURING or name == Path(__file__).name:
            continue
        if lines := devnull_compiles(path):
            found[name] = lines
    assert not found, f"compiled to /dev/null (an object path reaches the encoder): {found}"


def test_a_native_cc1_or_gcc_compile_to_the_null_device_is_not_a_finding(tmp_path):
    """The scan read a gcc `cc1` line as llrm-cc because its file said "compiler" elsewhere: the gcc columns and the combiner-trial cost test were reported, and the runner refused #11876."""
    gcc = tmp_path / "gcc_column.py"
    gcc.write_text('# the compiler under test\nr = sh([a.cc1, "-version", "-quiet", "empty.c", "-o", "/dev/null"], w)\n')
    assert devnull_compiles(gcc) == []


def test_an_llrm_cc_compile_to_the_null_device_is_still_a_finding(tmp_path):
    tool = tmp_path / "sweep.py"
    tool.write_text('run([f"{dist}/llrm-cc", "-c", src, "-o", "/dev/null"])\n')
    assert devnull_compiles(tool) == [1]


def test_a_wrapped_call_names_its_compiler_on_the_line_before(tmp_path):
    """gcc-columns/ice_corpus.py wraps `[cc1, ..., "-o", "/dev/null"]` over two lines: the scan saw only the second and called it llrm-cc."""
    tool = tmp_path / "ice.py"
    tool.write_text('# compiler\ncmd = [cc1, "-quiet", "-O2",\n       src, "-o", "/dev/null"]\n')
    assert devnull_compiles(tool) == []
