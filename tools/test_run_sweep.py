"""tools/run_sweep.py reports a wrong binary and a refusal clang does not share. Without it x86-64 -O3 miscompiled three programs
past every gate (a specialised function returned garbage)."""
import stat
from pathlib import Path

import pytest

import run_sweep

PROGRAM = """#ifndef VALUE
#define VALUE 101
#endif
extern void report(long value);
int main(void) { report(VALUE); return 0; }
"""


def compiler(path: Path, extra: str = "") -> Path:
    """gcc standing in for a compiler: `--target=` dropped, EXTRA added."""
    path.parent.mkdir(exist_ok=True)
    path.write_text(f'#!/bin/sh\nfor a do shift; case $a in --target=*) ;; *) set -- "$@" "$a";; esac; done\nexec gcc {extra} "$@"\n')
    path.chmod(path.stat().st_mode | stat.S_IXUSR)
    return path


@pytest.fixture
def sweep(tmp_path, capsys):
    corpus = tmp_path / "corpus"
    corpus.mkdir()
    (corpus / "answer.c").write_text(PROGRAM)
    oracle = compiler(tmp_path / "oracle" / "clang")

    def run(extra: str):
        ours = compiler(tmp_path / "bin" / "llrm-cc", extra)
        code = run_sweep.main(["--bin", str(ours.parent), "--oracle", str(oracle), "--corpus", str(corpus), "--levels", "O2"])
        return code, capsys.readouterr().out

    return run


def test_the_same_answer_is_green(sweep):
    code, said = sweep("")
    assert code == 0 and "1 compared, 0 red" in said, said


def test_a_wrong_binary_is_reported(sweep):
    code, said = sweep("-DVALUE=999")
    assert code == 1 and "RED x86_64-linux -O2 answer" in said and "999" in said, said


def test_a_refusal_clang_does_not_share_is_reported(sweep):
    code, said = sweep("-no-such-flag")
    assert code == 1 and "answer: refused" in said, said


def test_a_sweep_that_compared_nothing_is_red(tmp_path):
    (tmp_path / "corpus").mkdir()
    ours = compiler(tmp_path / "bin" / "llrm-cc")
    assert run_sweep.main(["--bin", str(ours.parent), "--oracle", str(ours), "--corpus", str(tmp_path / "corpus"), "--levels", "O2"]) == 1


def test_a_programs_shaping_flags_are_not_passed(tmp_path):
    """With a program's `-fno-inline-functions` two of the miscompiled programs passed the sweep."""
    corpus = tmp_path / "corpus"
    corpus.mkdir()
    (corpus / "shaped.c").write_text("// flags: -O2 -fno-inline-functions -DVALUE=7\n" + PROGRAM)
    ours = compiler(tmp_path / "bin" / "llrm-cc", f'$(echo "$@" >> {tmp_path}/said)')
    assert run_sweep.main(["--bin", str(ours.parent), "--oracle", str(ours), "--corpus", str(corpus), "--levels", "O2"]) == 0
    said = (tmp_path / "said").read_text()
    assert "-DVALUE=7" in said and "-fno-inline" not in said, said
