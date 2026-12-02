import json
"""The clock instrument's parts: perf's report and the pair comparison."""

import clockpair
import runsweep


def test_a_perf_report_gives_the_user_instructions():
    """`perf stat -x,` writes `count,unit,event,...`; a run that never started prints `<not counted>`."""
    assert runsweep.retired("123456,,instructions:u,1000,100.00,,\n") == 123456
    assert runsweep.retired("<not counted>,,instructions:u,0,0.00,,\n") is None
    assert runsweep.retired("") is None


def test_a_pair_is_compared_over_the_cells_both_counted():
    """A cell one side lacks must not read as a saving: the comparison covers the common cells only."""
    base = {"a@-Os": 100, "b@-Os": 50, "c@-Os": 7}
    new = {"a@-Os": 90, "b@-Os": 60, "d@-Os": 1}
    before, after, deltas = clockpair.compare(base, new)
    assert (before, after) == (150, 150)
    assert deltas == [(-10, "a@-Os"), (10, "b@-Os")]


def test_count_files_with_different_setups_are_refused(tmp_path):
    """A file without the setup it was counted in, or with another one, may not judge a pair."""
    setup = runsweep.setup()
    base, new = tmp_path / "b.json", tmp_path / "n.json"
    base.write_text(json.dumps({"n": {"x": 1}, "setup": setup}))
    new.write_text(json.dumps({"n": {"x": 1}}))
    assert clockpair.main([str(base), str(new)]) == 2
    new.write_text(json.dumps({"n": {"x": 1}, "setup": {**setup, "aslr": "on"}}))
    assert clockpair.main([str(base), str(new)]) == 2
    new.write_text(json.dumps({"n": {"x": 1}, "setup": setup}))
    assert clockpair.main([str(base), str(new)]) == 0
