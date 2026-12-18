"""qbhang.py: the hang bar's set is the perf build joined with the unit-test build, and a unit that hangs, runs out of memory or crashes is not a pass."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import qbhang  # noqa: E402

PERF = [("src/core/a.c", ["-DX"]), ("src/core/b.c", [])]
UNIT = [("src/core/a.c", ["-DX"]), ("src/core/ui/unit_only.c", ["-DAC=1"]), ("src/core/b.c", ["-DEXEC_COUNT"])]


def test_a_unit_only_the_unit_test_build_compiles_is_in_the_set():
    """The 126-module set had no unit-test-only UI module: a combiner hang there was invisible to every byte bar."""
    merged = qbhang.units([PERF, UNIT])
    assert ("src/core/ui/unit_only.c", ["-DAC=1"]) in merged


def test_a_unit_both_builds_compile_with_the_same_flags_is_one_unit():
    assert len(qbhang.units([PERF, UNIT])) == 4


def test_a_source_built_with_other_flags_is_another_unit():
    merged = qbhang.units([PERF, UNIT])
    assert [flags for source, flags in merged if source == "src/core/b.c"] == [[], ["-DEXEC_COUNT"]]


def test_the_footnote_counts_each_build_and_the_distinct_sources():
    line = qbhang.footnote([PERF, UNIT], qbhang.units([PERF, UNIT]))
    assert line == "units: 2 in build/hostperf/basic, 3 in build/host/unit_tests; 4 compiles of 3 sources over both", line


def test_a_compile_past_the_time_cap_is_a_hang_not_a_slow_pass():
    code, seconds, _ = qbhang.compile_capped(["sleep", "30"], os.environ, ".", 0.5, 2**30)
    assert qbhang.classify(code, seconds, 10) == "hang" and seconds < 5


def test_the_time_cap_kills_the_children_too():
    code, _, _ = qbhang.compile_capped(["sh", "-c", "sleep 30 & sleep 30"], os.environ, ".", 0.5, 2**30)
    assert code is None


def test_a_native_abort_is_a_crash():
    code, seconds, _ = qbhang.compile_capped(["sh", "-c", "kill -ABRT $$"], os.environ, ".", 30, 2**30)
    assert qbhang.classify(code, seconds, 10) == "crash"


def test_a_refusal_and_a_pass_and_a_slow_pass_are_told_apart():
    assert qbhang.classify(1, 0.1, 10) == "refused"
    assert qbhang.classify(0, 0.1, 10) == "ok"
    assert qbhang.classify(0, 11.0, 10) == "slow"


def test_a_child_that_aborts_under_the_driver_is_a_crash_not_a_refusal():
    """`llrm-cc` exits 1 when its `llc` aborts on a failed allocation: the first run of this bar read the hanging module as `1 refused`."""
    code, seconds, errors = qbhang.compile_capped(["sh", "-c", "echo 'memory allocation of 1543766016 bytes failed' >&2; exit 1"], os.environ, ".", 30, 2**30)
    assert qbhang.classify(code, seconds, 10, errors) == "crash"


def test_a_refusal_with_a_message_is_still_a_refusal():
    code, seconds, errors = qbhang.compile_capped(["sh", "-c", "echo 'error: unknown type name' >&2; exit 1"], os.environ, ".", 30, 2**30)
    assert qbhang.classify(code, seconds, 10, errors) == "refused"
