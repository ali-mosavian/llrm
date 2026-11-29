"""The -Os bytes gate: net growth, a grown program without a row, and a stale base cache are refused."""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import os_bytes  # noqa: E402

BASE = {"tests/run/c/a.c": 100, "tests/run/c/b.c": 200}


def row(program: str, level: str = "Os", metric: str = "bytes", owner: str = "w9") -> str:
    return f"+| OS-1 | {program} | {level} | {metric} | 100 | 110 | +10 | a cause | {owner} | 2026-12-31 | #1 |"


def test_net_growth_is_refused_though_a_row_names_every_grown_program():
    refusals, _ = os_bytes.judge(BASE, {"tests/run/c/a.c": 110, "tests/run/c/b.c": 200}, os_bytes.waived(row("`tests/run/c/a.c`")))
    assert refusals == ["net -Os bytes grow by 10 B over 2 programs"]


def test_a_grown_program_a_row_names_passes_when_the_net_does_not_grow():
    refusals, summary = os_bytes.judge(BASE, {"tests/run/c/a.c": 110, "tests/run/c/b.c": 180}, os_bytes.waived(row("`tests/run/c/a.c`")))
    assert refusals == [] and "net -10 B" in summary


def test_a_grown_program_no_row_names_is_refused():
    refusals, _ = os_bytes.judge(BASE, {"tests/run/c/a.c": 110, "tests/run/c/b.c": 180}, set())
    assert refusals == ["tests/run/c/a.c: 100 -> 110 B, no rows-file row excuses it"]


def test_a_row_that_is_not_an_os_bytes_row_with_an_owner_excuses_nothing():
    for line in (row("tests/run/c/a.c", level="O2"), row("tests/run/c/a.c", metric="clocks"), row("tests/run/c/a.c", owner="")):
        assert os_bytes.waived(line) == set()


def test_a_row_already_on_the_base_is_not_in_the_diff_and_excuses_nothing():
    unchanged = " " + row("tests/run/c/a.c")[1:]
    assert os_bytes.waived(unchanged) == set()


def test_a_program_the_base_built_and_the_head_does_not_is_refused():
    refusals, _ = os_bytes.judge(BASE, {"tests/run/c/a.c": "refused: link: x", "tests/run/c/b.c": 150}, set())
    assert refusals == ["tests/run/c/a.c: built on the base, not on the head (link: x)"]


def test_the_cache_key_is_the_exact_base_sha(tmp_path, monkeypatch):
    """Another landing in between (a new base) or a changed toolchain must measure the base again."""
    monkeypatch.setattr(os_bytes, "toolchain_identity", lambda bin_dir: "clang-1")
    key = os_bytes.cache_key("a" * 40, ["x86-m16"], tmp_path)
    assert os_bytes.cache_key("a" * 40, ["x86-m16"], tmp_path) == key
    assert os_bytes.cache_key("b" * 40, ["x86-m16"], tmp_path) != key
    assert os_bytes.cache_key("a" * 40, ["x86-m16", "x86-m32"], tmp_path) != key
    monkeypatch.setattr(os_bytes, "toolchain_identity", lambda bin_dir: "clang-2")
    assert os_bytes.cache_key("a" * 40, ["x86-m16"], tmp_path) != key


def test_the_targets_are_the_ones_whose_description_opts_in():
    assert "x86-m16" in os_bytes.gated_targets() and "arm64" not in os_bytes.gated_targets()


def _runner(monkeypatch, tmp_path):
    import parity_squash as ps

    monkeypatch.setenv("LAND_TMP", str(tmp_path))
    answers = {"merge-base": "a" * 40 + "\n", "rev-parse": "tree\n", "diff": ""}
    monkeypatch.setattr(ps, "git", lambda *args, cwd=None: answers[args[0]])
    monkeypatch.setattr(os_bytes, "toolchain_identity", lambda bin_dir: "clang")
    return ps, answers


def test_the_runner_refuses_a_batch_that_grows_net_bytes_and_skips_a_doc_change(tmp_path, monkeypatch):
    ps, _ = _runner(monkeypatch, tmp_path)
    grown = ps.pre_merge_os_bytes(["crates/x/src/a.rs"], build=lambda: None, base=lambda *args: BASE, measure=lambda *args: {"tests/run/c/a.c": 100, "tests/run/c/b.c": 201})
    assert grown == ["net -Os bytes grow by 1 B over 2 programs", "tests/run/c/b.c: 200 -> 201 B, no rows-file row excuses it"]
    assert ps.pre_merge_os_bytes(["docs/working/x.md"], build=lambda: None, base=lambda *args: BASE, measure=lambda *args: {}) == []


def test_the_base_cache_hits_on_the_same_base_and_misses_on_another(tmp_path, monkeypatch, capsys):
    """Keyed by the exact base sha: a landing in between, or a hand fix, is a new base and is measured again."""
    ps, _ = _runner(monkeypatch, tmp_path)
    measured = []
    measure = lambda tree, bin_dir, targets, work: measured.append(tree) or dict(BASE)  # noqa: E731
    for sha in ("a" * 40, "a" * 40, "b" * 40):
        assert ps.base_os_bytes(sha, ["x86-m16"], tmp_path, build=lambda tree, target: None, measure=measure) == BASE
    lines = [line for line in capsys.readouterr().out.splitlines() if line.startswith("os bytes:")]
    assert len(measured) == 2
    assert lines == [
        f"os bytes: base {'a' * 10} cache miss (last cached base none): measuring it",
        f"os bytes: base {'a' * 10} cache hit",
        f"os bytes: base {'b' * 10} cache miss (last cached base {'a' * 10}): measuring it",
    ]


def test_release_pass_runs_the_os_bytes_stage_after_behavioural_and_before_stale():
    import inspect

    import parity_squash as ps

    source = inspect.getsource(ps)
    body = source[source.index("def release_pass()") :]
    body = body[: body.index("if OVERLAP:")]
    assert body.index('stage("behavioural")') < body.index('stage("os bytes")') < body.index('stage("stale")')
    assert "pre_merge_os_bytes(files)" in body
