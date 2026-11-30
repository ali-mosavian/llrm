"""The DEVIATE reader and scan (tools/deviate.py): a deviation names an owner and an exit; the one with an owner nobody has, no exit, or an exit in the past is a problem."""

import datetime

import deviate

TODAY = datetime.date(2026, 11, 30)
OWNERS = {"m68k", "m32", "w12", "greedy-anyisa"}


def one(text: str) -> deviate.Deviation:
    (found,) = deviate.read(text, "x.rs")
    return found


def problems(found: deviate.Deviation, rows: frozenset = frozenset()) -> list[str]:
    return found.problems(TODAY, OWNERS, set(rows))


def test_the_strict_grammar_names_id_owner_and_exit():
    found = one("// DEVIATE DIV-HOT m68k 2026-12-15 an i64 divide in a hot block\n")
    assert (found.id, found.owner, found.exit) == ("DIV-HOT", "m68k", "2026-12-15") and problems(found) == []


def test_the_older_parenthesis_spelling_reads_the_same():
    found = one("//! DEVIATE C16 (owner greedy-anyisa, exit 2026-12-01): `joinAllIntervals` takes\n//! the whole function.\n")
    assert (found.id, found.owner, found.exit) == ("C16", "greedy-anyisa", "2026-12-01") and problems(found) == []


def test_a_comment_with_no_owner_and_no_exit_is_two_problems():
    """DIV-HOT, D-RS2 and AA2: comment-only deviations nobody removes."""
    assert problems(one("// DEVIATE AA2: a constant pool entry has no offset\n")) == ["no owner", "no exit"]


def test_an_exit_in_the_past_is_a_problem_and_today_is_not():
    """REC-2 and REC-7 kept 11-20 and 11-27 exits for days."""
    assert problems(one("// DEVIATE REC-2 m32 2026-11-20 x\n")) == ["exit 2026-11-20 has passed"]
    assert problems(one("// DEVIATE REC-2 m32 2026-11-30 x\n")) == []


def test_an_owner_that_is_no_target_or_role_is_a_problem():
    assert problems(one("// DEVIATE ZEXT-AND x86-m32-b 2026-12-20 x\n")) == ["owner x86-m32-b is not a target or role in tools/deviate_owners.txt"]


def test_a_cost_with_no_row_is_refused_and_with_a_row_is_not():
    """M32-O2-BYTES: a measured cost on a judged cell recorded in a comment alone."""
    found = one("// DEVIATE M32-O2-BYTES m32 2026-12-20 cost +86 B O2 m32\n")
    assert found.cost == "+86 B O2 m32"
    assert problems(found) == ["a measured cost with no row"]
    assert problems(found, frozenset({"M32-O2-BYTES"})) == []


def test_a_block_that_lists_several_ids_gives_each_its_own_owner_and_exit():
    """A joined comment block was read as one line: the first id swallowed the rest (38 of m32-b's 370 ids were missing)."""
    text = "//! DEVIATE C0: nobody is named\n//! DEVIATE C1 (owner m68k, exit 2026-12-01): a\n//! DEVIATE C2 (owner w12, exit 2026-12-02): b\n"
    found = deviate.read(text, "x.rs")
    assert [(d.id, d.owner, d.exit) for d in found] == [("C0", "", ""), ("C1", "m68k", "2026-12-01"), ("C2", "w12", "2026-12-02")]


def test_prose_and_numbered_references_are_not_ids():
    assert deviate.read("// DEVIATE FROM the pin here\n// see numbered DEVIATE 1 below\n", "x.rs") == []


def test_a_declaration_elsewhere_is_the_record_and_a_reference_is_not(tmp_path, monkeypatch):
    (tmp_path / "a.rs").write_text("// DEVIATE SD13: see the owner below\n")
    (tmp_path / "b.rs").write_text("// DEVIATE SD13 m68k 2026-12-20 the declaration\n")
    monkeypatch.setattr(deviate, "ROOT", tmp_path)
    record = deviate.declarations(["a.rs", "b.rs"])["SD13"]
    assert (record.owner, record.exit, record.where) == ("m68k", "2026-12-20", "b.rs:1")


def test_a_new_deviation_with_a_problem_fails_and_a_baselined_one_only_shrinks():
    bad = deviate.Deviation("NEW-1", "x.rs:1")
    old = deviate.Deviation("OLD-1", "x.rs:2")
    clean = deviate.Deviation("OLD-2", "x.rs:3", "m68k", "2026-12-20")
    found = {d.id: d for d in (bad, old, clean)}
    new, stale = deviate.check(found, TODAY, OWNERS, set(), {"OLD-1", "OLD-2"})
    assert [line.split(" | ")[0] for line in new] == ["NEW-1"]
    assert stale == ["OLD-2"], "a clean id stays in the baseline otherwise, and the baseline never shrinks"


def test_an_id_declared_twice_with_other_owners_is_a_clash(tmp_path, monkeypatch):
    """SC1 named two deviations (6502 halves, wasm stack coloring): ids are unique across the tree, so a second declaration with another owner or exit fails."""
    (tmp_path / "a.rs").write_text("// DEVIATE SC1 m68k 2026-12-20 x\n")
    (tmp_path / "b.rs").write_text("// DEVIATE SC1 wasm 2026-12-21 y\n")
    (tmp_path / "c.rs").write_text("// DEVIATE SC2 m68k 2026-12-20 x\n")
    (tmp_path / "d.rs").write_text("// DEVIATE SC2 m68k 2026-12-20 same record repeated\n")
    monkeypatch.setattr(deviate, "ROOT", tmp_path)
    found = deviate.declarations(["a.rs", "b.rs", "c.rs", "d.rs"])
    assert found["SC1"].clash == "b.rs:1" and found["SC2"].clash == ""
    assert problems(found["SC1"]) == ["the id is also declared at b.rs:1 with another owner or exit: rename one"] and problems(found["SC2"]) == []


def test_the_registry_names_targets_and_roles_never_sessions():
    names = deviate.owners()
    assert {"m68k", "x86-m32", "anyisa"} <= names
    assert not {n for n in names if n.startswith(("w", "llrm-")) and n[1:].isdigit() or n.startswith("llrm-")}, "a session id rots; a target or role does not"


def test_the_tree_has_no_new_deviation_without_an_owner_and_an_exit():
    """The scan itself, on the repository: a new comment-only deviation fails the gate."""
    new, stale = deviate.check(deviate.declarations(), datetime.date.today(), deviate.owners(), deviate.row_ids(), deviate.baseline(), deviate.baseline_marks())
    assert new == [] and stale == []


def test_the_runner_refuses_a_batch_that_adds_an_unowned_deviation():
    """The gate ran tools/test_deviate.py only for a diff in tools/: a new comment-only DEVIATE in crates/ was never scanned. The runner's own stage refuses it."""
    import parity_squash as ps

    bad = deviate.Deviation("NEW-DEMO-1", "crates/ir/llrm-mir/src/passes.rs:4096")
    refused = ps.pre_merge_deviate({"NEW-DEMO-1": bad}, TODAY)
    assert len(refused) == 1 and refused[0].startswith("NEW-DEMO-1 | crates/ir/llrm-mir/src/passes.rs:4096 | no owner; no exit")
    owned = deviate.Deviation("NEW-DEMO-2", "x.rs:1", "m68k", "2026-12-20")
    assert ps.pre_merge_deviate({"NEW-DEMO-2": owned}, TODAY) == []


def test_the_runners_test_stage_calls_the_deviate_stage():
    """Wiring: tests_pass of the batch gate calls pre_merge_deviate under its own stage name, whatever the diff touches."""
    import ast
    from pathlib import Path

    tree = ast.parse((Path(__file__).resolve().parent / "parity_squash.py").read_text())
    tests_pass = next(node for node in ast.walk(tree) if isinstance(node, ast.FunctionDef) and node.name == "tests_pass")
    called = {call.func.id for call in ast.walk(tests_pass) if isinstance(call, ast.Call) and isinstance(call.func, ast.Name)}
    names = {call.args[0].value for call in ast.walk(tests_pass) if isinstance(call, ast.Call) and getattr(call.func, "id", "") == "stage" and call.args and isinstance(call.args[0], ast.Constant)}
    assert "pre_merge_deviate" in called and "deviate" in names


def test_an_exit_that_passed_a_week_ago_or_less_warns_the_owner_and_does_not_refuse():
    """Exit 11-30 reached 21 owners' comments at once: a stale date in someone else's comment must not stop every landing overnight. 7 days of grace, then a refusal."""
    found = {"GRACE-1": deviate.Deviation("GRACE-1", "x.rs:1", "m68k", "2026-11-30")}
    for today, refused, warned in ((datetime.date(2026, 11, 30), 0, 0), (datetime.date(2026, 12, 1), 0, 1), (datetime.date(2026, 12, 7), 0, 1), (datetime.date(2026, 12, 8), 1, 0)):
        new, stale = deviate.check(found, today, OWNERS, set(), set())
        assert (len(new), len(deviate.warnings(found, today, OWNERS))) == (refused, warned), today
        assert stale == []


def test_a_baselined_id_inside_the_grace_is_not_reported_clean():
    """Its exit passed 2 days ago: it warns, so it must stay in the baseline until it is converted or re-dated."""
    found = {"GRACE-2": deviate.Deviation("GRACE-2", "x.rs:1", "m68k", "2026-11-30")}
    assert deviate.check(found, datetime.date(2026, 12, 2), OWNERS, set(), {"GRACE-2"}) == ([], [])


def test_the_warning_names_the_owner_the_id_and_the_days_since_the_exit():
    found = {"GRACE-3": deviate.Deviation("GRACE-3", "crates/a.rs:9", "m68k", "2026-11-30")}
    assert deviate.warnings(found, datetime.date(2026, 12, 3), OWNERS) == ["GRACE-3 | crates/a.rs:9 | owner m68k: exit 2026-11-30 passed 3 days ago; refused from 2026-12-08"]


def test_a_clean_id_whose_exit_has_not_come_may_wait_in_the_baseline_and_leaves_once_renewed():
    """The 34 exits of the week: baselined once with `ID @exit`, so the scan neither refuses them on the day nor calls them clean before it. After the exit passes, a renewed (clean) id must leave."""
    found = {"WEEK-1": deviate.Deviation("WEEK-1", "x.rs:1", "m68k", "2026-12-20")}
    marks = {"WEEK-1": "2026-12-01"}
    assert deviate.check(found, datetime.date(2026, 11, 30), OWNERS, set(), {"WEEK-1"}, marks) == ([], [])
    assert deviate.check(found, datetime.date(2026, 12, 1), OWNERS, set(), {"WEEK-1"}, marks) == ([], [])
    assert deviate.check(found, datetime.date(2026, 12, 2), OWNERS, set(), {"WEEK-1"}, marks)[1] == ["WEEK-1"], "renewed, and past its mark: it leaves"
    assert deviate.check(found, datetime.date(2026, 11, 30), OWNERS, set(), {"WEEK-1"})[1] == ["WEEK-1"], "no mark: a clean baselined id is stale"


def test_the_baseline_file_reads_an_exit_mark_after_the_id(tmp_path, monkeypatch):
    path = tmp_path / "baseline.txt"
    path.write_text("# header\nOLD-1\nWEEK-1 @2026-12-01  # exit of the week\n")
    monkeypatch.setattr(deviate, "BASELINE", path)
    assert deviate.baseline() == {"OLD-1", "WEEK-1"} and deviate.baseline_marks() == {"WEEK-1": "2026-12-01"}


def test_a_shared_x86_site_is_owned_by_the_x86_role_not_a_session():
    """12 sites in llrm-x86, llrm-x86-backend and llrm-x86-dagisel named sessions (llrm-target-x86-m64-b, x87-b, x87-cordic-2): each was a problem with no registry owner to move to."""
    assert "x86" in deviate.owners()
    shared = [d for d in deviate.declarations().values() if d.where.startswith(("crates/target/llrm-x86/", "crates/target/llrm-x86-backend/", "crates/target/llrm-x86-dagisel/"))]
    assert [d.id for d in shared if d.owner.startswith(("llrm-target", "x87-"))] == []


def test_a_baselined_id_is_told_to_convert_not_that_it_will_be_refused():
    """The grace WARN said `refused from <date>` for all 274 expired ids, which are baselined and never refused: owners read a refusal that could not come."""
    found = {"GRACE-4": deviate.Deviation("GRACE-4", "crates/a.rs:9", "m68k", "2026-11-30")}
    today = datetime.date(2026, 12, 3)
    assert deviate.warnings(found, today, OWNERS) == ["GRACE-4 | crates/a.rs:9 | owner m68k: exit 2026-11-30 passed 3 days ago; refused from 2026-12-08"]
    (line,) = deviate.warnings(found, today, OWNERS, {"GRACE-4"})
    assert "refused" not in line and "baselined" in line and "convert or renew" in line


def test_translate_is_a_role_and_owns_every_deviation_that_is_pin_code_not_yet_translated():
    """VSEL1, VSEL2, FS1, SXS1, SD213 and SC1 say "not translated": a measured win cannot close them, a translation can (oversight 11-30). Their owner is the role, with a dated exit."""
    assert "translate" in deviate.owners()
    found = deviate.declarations()
    mine = {ident: (found[ident].owner, found[ident].exit) for ident in ("VSEL1", "VSEL2", "FS1", "SXS1", "SD213", "SC1")}
    assert all(owner == "translate" and exit for owner, exit in mine.values()), mine
