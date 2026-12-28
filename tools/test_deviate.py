"""The DEVIATE reader and scan (tools/deviate.py): a deviation names an owner and an exit; the one with an owner nobody has, no exit, or an exit in the past is a problem."""

import datetime
import pathlib
import subprocess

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
    assert problems(found["SC1"]) == ["the id is also declared at b.rs:1 with another owner or exit: rename one (a.rs:1 (owner m68k, exit 2026-12-20); b.rs:1 (owner wasm, exit 2026-12-21))"] and problems(found["SC2"]) == []


def test_the_registry_names_targets_and_roles_never_sessions():
    names = deviate.owners()
    assert {"m68k", "x86-m32", "anyisa"} <= names
    assert not {n for n in names if n.startswith(("w", "llrm-")) and n[1:].isdigit() or n.startswith("llrm-")}, "a session id rots; a target or role does not"


def test_the_tree_has_no_new_deviation_without_an_owner_and_an_exit():
    """The scan itself, on the repository: a new comment-only deviation fails the gate."""
    new, stale = deviate.check(deviate.declarations(), datetime.date.today(), deviate.owners(), deviate.row_ids(), deviate.baseline(), deviate.baseline_marks(), deviate.baseline_untils())
    assert new == [] and stale == []


def test_the_runner_refuses_a_batch_that_adds_an_unowned_deviation():
    """The gate ran tools/test_deviate.py only for a diff in tools/: a new comment-only DEVIATE in crates/ was never scanned. The runner's own stage refuses it."""
    import parity_squash as ps

    bad = deviate.Deviation("NEW-DEMO-1", "crates/ir/llrm-mir/src/passes.rs:4096")
    refused = ps.pre_merge_deviate({"NEW-DEMO-1": bad}, TODAY)
    assert len(refused) == 1 and refused[0].startswith("NEW-DEMO-1 | crates/ir/llrm-mir/src/passes.rs:4096 | no owner; no exit")
    owned = deviate.Deviation("NEW-DEMO-2", "x.rs:1", "m68k", "2026-12-20")
    assert ps.pre_merge_deviate({"NEW-DEMO-2": owned}, TODAY) == []


def test_the_runner_refuses_a_baselined_marker_past_its_until(tmp_path, monkeypatch):
    """The landing runner, not only the scan, reads `until`: otherwise the date never refuses a batch."""
    import parity_squash as ps

    path = tmp_path / "baseline.txt"
    path.write_text("OLD-6 until 2026-12-04\n")
    monkeypatch.setattr(deviate, "BASELINE", path)
    found = {"OLD-6": deviate.Deviation("OLD-6", "crates/a.rs:6", "m68k", "2026-11-20")}
    assert ps.pre_merge_deviate(found, datetime.date(2026, 12, 4)) == []
    assert ps.pre_merge_deviate(found, datetime.date(2026, 12, 5)) == ["OLD-6 | crates/a.rs:6 | exit 2026-11-20 has passed; baselined until 2026-12-04"]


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


def test_a_baselined_id_with_no_until_is_refused_a_week_after_its_exit():
    """The baseline hid FO-1 and the wasm exits: 274 expired ids, baselined, were warned `convert or renew` and never refused. Like any id, a week of grace, then a refusal; an `until` still covers it."""
    found = {"GRACE-4": deviate.Deviation("GRACE-4", "crates/a.rs:9", "m68k", "2026-11-30")}
    today = datetime.date(2026, 12, 3)
    assert deviate.warnings(found, today, OWNERS, {"GRACE-4"}) == ["GRACE-4 | crates/a.rs:9 | owner m68k: exit 2026-11-30 passed 3 days ago; refused from 2026-12-08"]
    assert deviate.check(found, today, OWNERS, set(), {"GRACE-4"}) == ([], [])
    (late,) = deviate.check(found, datetime.date(2026, 12, 8), OWNERS, set(), {"GRACE-4"})[0]
    assert "exit 2026-11-30 has passed" in late
    assert deviate.check(found, datetime.date(2026, 12, 8), OWNERS, set(), {"GRACE-4"}, None, {"GRACE-4": "2027-01-14"}) == ([], [])


def test_a_baselined_id_expires_by_the_exit_its_prose_names():
    """D11 said `Owner w-6, exit 2026-11-30.` after its text: the scan read no exit, the baseline covers `no exit`, and 166 such ids passed their exits and reviews unseen."""
    text = "/// calls them). DEVIATE D11: llrm-cc states `strlen` for `-m32` only. Exit: a\n/// `Target::library` of each target. Owner w-6, exit 2026-11-30.\n"
    late = datetime.date(2026, 12, 28)
    refused, _ = deviate.check({"D11": one(text)}, late, OWNERS, set(), {"D11"})
    assert refused == ["D11 | x.rs:1 | exit 2026-11-30 in the text at x.rs:1 has passed"]
    assert deviate.check({"D11": one(text)}, late, OWNERS, set(), {"D11"}, untils={"D11": "2027-01-14"})[0] == [], "an `until` covers it"
    assert deviate.check({"D11": one(text)}, datetime.date(2026, 12, 7), OWNERS, set(), {"D11"})[0] == [], "a week of grace"


def test_a_baseline_line_names_who_is_told_where_the_comment_names_nobody(tmp_path, monkeypatch):
    """`sdag-b` is gone and 20 markers name no owner: their WARN was dropped, so the first anyone heard was the refusal."""
    path = tmp_path / "baseline.txt"
    path.write_text("OLD-1 until 2027-01-31 owner w9\nOLD-2\n")
    monkeypatch.setattr(deviate, "BASELINE", path)
    found = {"OLD-1": one("// DEVIATE OLD-1: x. Owner sdag-b, review 2026-11-13.\n")}
    told = deviate.warnings(found, datetime.date(2027, 1, 31), OWNERS, deviate.baseline(), deviate.baseline_untils(), deviate.baseline_holders())
    assert told == ["OLD-1 | x.rs:1 | owner w9: baselined until 2027-01-31; refused from 2027-02-01"]


def test_a_prose_exit_beside_a_good_field_in_another_file_warns_in_its_grace():
    """LU14: exit 2027-03-13 in one file, 2026-12-21 in the text of another. The warning read the field alone, so the first notice was the refusal, and its baseline line was called clean."""
    found = {"LU14": deviate.Deviation("LU14", "a.rs:1", "m32", "2027-03-13", prose=("2026-12-21", "exit", "b.rs:2"))}
    assert deviate.warnings(found, datetime.date(2026, 12, 28), OWNERS) == ["LU14 | a.rs:1 | owner m32: exit 2026-12-21 passed 7 days ago; refused from 2026-12-29"]
    assert deviate.check(found, datetime.date(2026, 12, 28), OWNERS, set(), {"LU14"}) == ([], [])


def test_the_prose_exit_is_the_newest_of_its_text_and_the_field_wins():
    assert one("// DEVIATE LU-1: x, exit 2026-11-13. Kept, exit 2026-12-20.\n").prose[0] == "2026-12-20"
    assert one("// DEVIATE LU-1 (owner m68k, exit 2027-01-14): x, was exit 2026-11-13\n").prose[0] == ""
    assert one("// DEVIATE LU-1: measured 2026-11-13, an early exit of the loop\n").prose[0] == ""


def test_a_baselined_id_with_a_future_dated_exit_is_clean_and_may_wait():
    found = {"FUT-1": deviate.Deviation("FUT-1", "crates/a.rs:9", "m68k", "2027-02-01")}
    new, _ = deviate.check(found, datetime.date(2026, 12, 20), OWNERS, set(), {"FUT-1"})
    assert new == []


def test_an_exit_after_free_text_is_read_as_dated():
    """FO-1 and LO-1 were `(exit: <what ends it>, owner x, 2026-11-20)`: the scan read no exit, and the baseline kept them quiet past their date."""
    found = one("//! DEVIATE FO-X (exit: frame indices, owner m68k, 2026-11-20): nothing calls it yet.\n")
    assert (found.owner, found.exit) == ("m68k", "2026-11-20")
    assert problems(found) == ["exit 2026-11-20 has passed"]
    undated = one("//! DEVIATE FO-Y (exit: when the pin's pass lands, owner m68k): nothing calls it yet.\n")
    assert undated.exit == "" and problems(undated) == ["no exit"]
    review = one("//! DEVIATE FD-X (the pin has no CVP; exit: CVP at -O1, owner m68k, review 2026-11-20): x\n")
    assert problems(review) == ["no exit", "review 2026-11-20 in the text at x.rs:1 has passed"], "a passed review is refused like an exit"


def test_translate_is_a_role_and_owns_every_deviation_that_is_pin_code_not_yet_translated():
    """VSEL1, VSEL2, FS1, SXS1, SD213 and SC1 say "not translated": a measured win cannot close them, a translation can (oversight 11-30). Their owner is the role, with a dated exit."""
    assert "translate" in deviate.owners()
    found = deviate.declarations()
    mine = {ident: (found[ident].owner, found[ident].exit) for ident in ("VSEL1", "VSEL2", "FS1", "SXS1", "SD213", "SC1")}
    assert all(owner == "translate" and exit for owner, exit in mine.values()), mine


def test_prose_after_an_id_names_no_owner():
    """`owners the three x86 sessions` read owner "the", and `Exit and owner: https://...` read owner "https": a word of prose became an owner."""
    (carry,) = deviate.read("/// DEVIATE CARRY-SI (x86 m16, m32, m64: owners the three x86 sessions, exit 2026-11-21): x\n", "x.rs")
    (gvn,) = deviate.read("/// DEVIATE GV-1 (temporary): x. Exit and owner: https://github.com/a/b\n", "x.rs")
    assert (carry.owner, gvn.owner) == ("", "")
    assert carry.raw.startswith("DEVIATE CARRY-SI (x86 m16") and gvn.raw.startswith("DEVIATE GV-1 (temporary)")


def test_a_numeric_id_is_a_problem_and_a_numbered_prose_mention_is_no_record():
    """`DEVIATE 11`, `DEVIATE 12` are file-local numbers (gvn/table.rs, driver tests.rs): ids that collide across files and that prose reuses."""
    (numbered,) = deviate.read("// DEVIATE 5 (owner m32, exit 2026-12-20): x\n", "x.rs")
    assert "a numeric id is not unique across the tree: name it" in problems(numbered)
    assert deviate.read("// DEVIATE 11 converted it in every order\n", "x.rs") == []


def test_a_mention_of_an_id_is_not_a_marker():
    """`(DEVIATE SD220)`, `see DEVIATE SD13,` and `DEVIATE TA-11 on (...)` mention a deviation declared elsewhere; each was listed as one with no owner."""
    text = "// sunk (DEVIATE SD220) here, see DEVIATE SD13, and DEVIATE TA-11 on (`x`).\n"
    assert deviate.read(text, "x.rs") == []


def test_the_list_prints_an_unparsed_marker_with_its_text():
    (found,) = deviate.read("// DEVIATE AA2: a constant pool entry has no offset\n", "x.rs")
    assert "\tunparsed: DEVIATE AA2: a constant pool entry has no offset\t" in deviate.list_line(found, set())


def test_a_session_name_maps_to_its_role_through_the_registry(tmp_path, monkeypatch):
    path = tmp_path / "owners.txt"
    path.write_text("m68k\nx86-m32\n# sessions\nx86-m32-b = x86-m32\n")
    monkeypatch.setattr(deviate, "OWNERS", path)
    assert deviate.owners() == {"m68k", "x86-m32"} and deviate.aliases() == {"x86-m32-b": "x86-m32"}
    (tmp_path / "a.rs").write_text("// DEVIATE ZEXT-AND x86-m32-b 2026-12-20 x\n")
    monkeypatch.setattr(deviate, "ROOT", tmp_path)
    assert deviate.declarations(["a.rs"])["ZEXT-AND"].owner == "x86-m32"


def test_a_baselined_id_with_an_unknown_owner_is_refused_not_warned():
    """94 markers named a session nickname (w15, w12, alloc-small, ...) and the baseline let each through with a WARN nobody acted on: a nickname outlives its session."""
    found = {"OLD-9": deviate.Deviation("OLD-9", "crates/a.rs:9", "x15", "2026-12-20")}
    new, _ = deviate.check(found, TODAY, OWNERS, set(), {"OLD-9"})
    assert new == ["OLD-9 | crates/a.rs:9 | owner x15 is not a target or role in tools/deviate_owners.txt"]
    assert deviate.warnings(found, TODAY, OWNERS, {"OLD-9"}) == []


def test_a_baselined_marker_past_its_until_is_refused_with_its_file_and_line():
    """An expired id sat in the baseline with no date: the scan never refused it, so nobody converted it (274 expired ids at 12-01)."""
    found = {"OLD-7": deviate.Deviation("OLD-7", "crates/a.rs:7", "m68k", "2026-11-20")}
    untils = {"OLD-7": "2026-12-04"}
    assert deviate.check(found, datetime.date(2026, 12, 4), OWNERS, set(), {"OLD-7"}, untils=untils)[0] == []
    new, _ = deviate.check(found, datetime.date(2026, 12, 5), OWNERS, set(), {"OLD-7"}, untils=untils)
    assert new == ["OLD-7 | crates/a.rs:7 | exit 2026-11-20 has passed; baselined until 2026-12-04"]


def test_a_baselined_marker_before_its_until_warns_the_day_it_is_refused_from():
    found = {"OLD-8": deviate.Deviation("OLD-8", "crates/a.rs:8", "m68k", "2026-11-20")}
    assert deviate.warnings(found, datetime.date(2026, 12, 3), OWNERS, {"OLD-8"}, {"OLD-8": "2026-12-04"}) == [
        "OLD-8 | crates/a.rs:8 | owner m68k: baselined until 2026-12-04; refused from 2026-12-05"
    ]


def test_a_baseline_id_no_marker_declares_must_leave(tmp_path, monkeypatch):
    """10, HLO1 and UJ3 sat in the baseline with no marker anywhere: a renewed or dropped marker left its line behind."""
    path = tmp_path / "baseline.txt"
    path.write_text("GONE-1\nOLD-1 until 2026-12-08\n")
    monkeypatch.setattr(deviate, "BASELINE", path)
    found = {"OLD-1": deviate.Deviation("OLD-1", "x.rs:1", "m68k", "2026-11-01")}
    assert deviate.baseline_untils() == {"OLD-1": "2026-12-08"}
    assert deviate.orphans(found, deviate.baseline()) == ["GONE-1"]


def test_a_list_of_ids_shares_its_declaration_and_a_leading_number_is_part_of_the_id():
    """`DEVIATE 6502-COMMUTE:` was read as id 6502, and `DEVIATE LG1, LG2:` or `SD215; owner w12` as a bare mention."""
    text = "// DEVIATE 6502-COMMUTE: a\n// DEVIATE LG1, LG2 (owner wasm, exit 2026-12-04): b\n// x (DEVIATE SD215; owner w12, exit 2026-12-10): c\n"
    assert [(d.id, d.owner, d.exit) for d in deviate.read(text, "x.rs")] == [("6502-COMMUTE", "", ""), ("LG1", "wasm", "2026-12-04"), ("LG2", "wasm", "2026-12-04"), ("SD215", "w12", "2026-12-10")]


IDS = ("6502-FOO", "3b-1", "z80-lsr-drop", "THROUGHPUT")  # a digit first, a digit then a letter, lowercase, one bare word


def test_every_id_shape_the_tree_declares_is_read_and_its_exit_enforced():
    """6502-ASSERT and 6502-SAVE-DROP-TRIAL were read; 3b-1, z80-lsr-drop and THROUGHPUT (owner x86-m64, exit 2026-12-20) were not, so their exits were never enforced."""
    text = "".join(f"// DEVIATE {ident} (owner m32, exit 2026-11-01): a\n" for ident in IDS)
    found = deviate.read(text, "x.rs")
    assert [(d.id, d.owner, d.exit) for d in found] == [(ident, "m32", "2026-11-01") for ident in IDS]
    assert [problems(d) for d in found] == [["exit 2026-11-01 has passed"]] * len(IDS)


def test_a_bare_word_is_an_id_only_where_the_declaration_names_owner_and_exit():
    """`DEVIATE FROM the pin` and `DEVIATE with` are prose: a word with no digit and no hyphen needs its own owner and exit."""
    text = "// DEVIATE FROM the pin: a\n// DEVIATE with a\n// DEVIATE THROUGHPUT m32 2026-12-01 x\n// DEVIATE LSPLIT, owner m32, exit 2026-12-02: y\n"
    assert [(d.id, d.owner, d.exit) for d in deviate.read(text, "x.rs")] == [("THROUGHPUT", "m32", "2026-12-01"), ("LSPLIT", "m32", "2026-12-02")]


def test_a_clash_names_every_declaration_site_not_only_the_first_other(tmp_path, monkeypatch):
    """M1 was declared at four sites with three owners and exits; the record named one other site and the baseline line hid the rest."""
    for name, owner, day in (("a.rs", "m68k", "20"), ("b.rs", "wasm", "21"), ("c.rs", "w12", "22")):
        (tmp_path / name).write_text(f"// DEVIATE SC3 {owner} 2026-12-{day} x\n")
    monkeypatch.setattr(deviate, "ROOT", tmp_path)
    found = deviate.declarations(["a.rs", "b.rs", "c.rs"])
    assert found["SC3"].sites == ["a.rs:1 (owner m68k, exit 2026-12-20)", "b.rs:1 (owner wasm, exit 2026-12-21)", "c.rs:1 (owner w12, exit 2026-12-22)"]


def test_a_baselined_clash_is_told_with_every_site_and_does_not_fail_the_scan(tmp_path, monkeypatch, capsys):
    """A baseline line covers the problem (`check` refuses only an unknown owner there), so the clash was never printed: told as a WARN, the scan still passes."""
    (tmp_path / "a.rs").write_text("// DEVIATE SC4 m68k 2026-12-20 x\n")
    (tmp_path / "b.rs").write_text("// DEVIATE SC4 wasm 2026-12-21 y\n")
    (tmp_path / "baseline.txt").write_text("SC4\n")
    (tmp_path / "owners.txt").write_text("m68k\nwasm\n")
    monkeypatch.setattr(deviate, "ROOT", tmp_path)
    monkeypatch.setattr(deviate, "BASELINE", tmp_path / "baseline.txt")
    monkeypatch.setattr(deviate, "OWNERS", tmp_path / "owners.txt")
    monkeypatch.setattr(deviate, "files", lambda: ["a.rs", "b.rs"])
    monkeypatch.setattr(deviate, "row_ids", lambda: set())
    assert deviate.main(["--today", "2026-11-30"]) == 0
    assert "DEVIATE WARN: CLASH SC4 | 2 declarations disagree: a.rs:1 (owner m68k, exit 2026-12-20); b.rs:1 (owner wasm, exit 2026-12-21)" in capsys.readouterr().out


def test_a_retired_id_named_with_a_comma_is_not_a_site_of_the_live_one(tmp_path, monkeypatch):
    """machinesink.rs reads `was DEVIATE M1, retired: ...`: the id followed by a comma and no owner or exit is no declaration, so it adds no site and no clash."""
    (tmp_path / "a.rs").write_text("// DEVIATE SC5 m68k 2026-12-20 x\n")
    (tmp_path / "b.rs").write_text("// DEVIATE SC5 wasm 2026-12-21 y\n")
    (tmp_path / "c.rs").write_text("// was DEVIATE SC5, retired: the old chain\n")
    (tmp_path / "d.rs").write_text("// DEVIATE SC6 m68k 2026-12-20 x\n")
    (tmp_path / "e.rs").write_text("// was DEVIATE SC6, retired: the old chain\n")
    monkeypatch.setattr(deviate, "ROOT", tmp_path)
    found = deviate.declarations(["a.rs", "b.rs", "c.rs", "d.rs", "e.rs"])
    assert found["SC5"].sites == ["a.rs:1 (owner m68k, exit 2026-12-20)", "b.rs:1 (owner wasm, exit 2026-12-21)"]
    assert found["SC6"].sites == [] and found["SC6"].clash == ""


def test_a_marker_in_any_tracked_file_is_read_not_only_in_listed_extensions(tmp_path, monkeypatch):
    """CMC3 sat in `timings.times` with its exit 17 days past and no report: the scan took a list of extensions and no `machine/`."""
    marked = ["crates/t/src/timings.times", "crates/t/src/registers.regs", "crates/t/src/family.isel", "machine/tune/x86/cpu.toml"]
    for at, name in enumerate(marked):
        path = tmp_path / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(f"# DEVIATE SCAN-{at} (owner m68k, exit 2026-11-20): x\n")
    subprocess.run(["git", "init", "-q"], cwd=tmp_path, check=True)
    subprocess.run(["git", "add", "-A"], cwd=tmp_path, check=True)
    monkeypatch.setattr(deviate, "ROOT", tmp_path)
    found = deviate.declarations()
    assert sorted(found) == ["SCAN-0", "SCAN-1", "SCAN-2", "SCAN-3"]
    assert problems(found["SCAN-0"]) == ["exit 2026-11-20 has passed"]


FIELD = "    /// Off: the pin has no such vector.\n    pub word_vectors: bool,\n"
CALL = "one.with_registers(4)\n    .with_word_vectors(true)\n"


def test_a_tti_switch_turned_on_with_no_marker_is_a_problem():
    """`word_vectors` (#10168) sat turned on for m32 for three weeks with no DEVIATE row: copy_swap +115 B vs the pin, unseen by the scan."""
    assert len(deviate.unmarked_switches({"crates/target/x/src/tti.rs": FIELD, "crates/target/x/src/lib.rs": CALL})) == 1


def test_a_marker_on_the_field_or_at_the_call_or_a_pin_citation_clears_it():
    marked = "    /// DEVIATE M32-WORD-VEC (owner x86-m32, exit 2026-12-31): gcc's pass.\n" + FIELD
    assert deviate.unmarked_switches({"a/tti.rs": marked, "b/lib.rs": CALL}) == []
    assert deviate.unmarked_switches({"a/tti.rs": FIELD, "b/lib.rs": "// DEVIATE X1 m32 2026-12-31\n" + CALL}) == []
    assert deviate.unmarked_switches({"a/tti.rs": "    /// llvm-project/blob/d1106deb71cc/X.cpp#L1\n" + FIELD, "b/lib.rs": CALL}) == []


def test_the_tree_has_no_unmarked_tti_switch():
    assert deviate.unmarked_switches(deviate.target_texts()) == []


IDLESS = "// DEVIATE (owner wasm, exit 2026-11-20), -O1 and -Og only: the write-through promote.\n"


def test_a_marker_with_owner_and_exit_but_no_id_is_a_problem():
    """`write_through`'s marker had no id, so the scan read none of it and `deviate 0 new` held past its exit."""
    (found,) = deviate.read(IDLESS, "a.rs")
    assert found.id == "NOID:a.rs:wasm:2026-11-20" and problems(found)[0].startswith("no id")


def test_a_baselined_idless_marker_passes_and_a_new_one_fails():
    (old,) = deviate.read(IDLESS, "a.rs")
    (new,) = deviate.read(IDLESS, "b.rs")
    bad, _ = deviate.check({old.id: old, new.id: new}, TODAY, OWNERS, set(), {old.id})
    assert [line.split(" | ")[0] for line in bad] == [new.id]


def test_the_baseline_keeps_no_idless_marker_past_its_card_date():
    """Seven id-less markers sat in the baseline with no date; every one needs an id and a row or an `until`."""
    text = (pathlib.Path(deviate.__file__).parent / "deviate_baseline.txt").read_text()
    undated = [line for line in text.splitlines() if line.startswith(deviate.NO_ID) and " until " not in line]
    assert undated == []


def test_prose_around_a_marker_is_not_an_idless_marker():
    assert deviate.read("// An early exit (owner of the loop, see below) is taken.\n// DEVIATE FROM the pin, exit later.\n", "a.rs") == []


def test_two_idless_markers_of_one_owner_and_exit_stay_two_ids():
    ids = [one.id for one in deviate.read(IDLESS + "fn f() {}\n" + IDLESS, "a.rs")]
    assert ids == ["NOID:a.rs:wasm:2026-11-20", "NOID:a.rs:wasm:2026-11-20~2"]


TABLE = (
    "//! | # | DEVIATE |\n//! |---|---|\n"
    "//! | D1 | Done on MIR before isel. Owner m32; exit 2026-11-01. |\n"
    "//! | D2 | A structural note that names no owner and no exit. |\n"
)


def test_a_module_doc_table_row_with_an_owner_or_exit_is_a_problem_not_a_blind_spot():
    """ree.rs D1 (`Owner llrm-target-x86-m64-b; exit 2026-11-30`) sat in a table row the scan never read: its exit lapsed unseen for a week."""
    found = deviate.read(TABLE, "x.rs")
    assert [d.id for d in found] == ["TABLE:x.rs:D1", "TABLE:x.rs:D2"]
    assert all(problems(d)[0].startswith("table-form DEVIATE row") for d in found)


def test_a_dated_baseline_line_covers_a_table_row_until_its_day_then_is_refused():
    """The 32 rows of 13 modules name no owner and no exit: the scan reads them, and each is baselined with its own `until` date."""
    row = deviate.read(TABLE, "x.rs")[1]
    allowed = {row.id}
    assert deviate.check({row.id: row}, TODAY, OWNERS, set(), allowed, untils={row.id: "2026-12-01"})[0] == []
    late = datetime.date(2026, 12, 2)
    assert deviate.check({row.id: row}, late, OWNERS, set(), allowed, untils={row.id: "2026-12-01"})[0] != []


def test_the_deviations_of_a_marker_rewrite_are_dated_and_not_baselined():
    """FO-1 and FO-2 were `(exit: <text>, owner x, 2026-11-20)`: the scan read no exit, the baseline kept it quiet, and the date passed unseen for 27 days. Every deviation a file with a rewritten marker declares reads a dated exit and sits off the baseline; the general rule is the two tests above."""
    found, baselined = deviate.declarations(), deviate.baseline()
    ours = [one for one in found.values() if one.where.startswith("crates/codegen/llrm-codegen/src/backend/frameobjects.rs:")]
    assert ours, "the file declares no deviation"
    for one in ours:
        assert one.exit and one.id not in baselined, f"{one.id}: exit {one.exit!r}, baselined {one.id in baselined}"
