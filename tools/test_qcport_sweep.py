"""The corpus sweep: a failure is grouped by its kind, only a kind no known entry covers is new, and the bisection finds the first bad squash."""
from __future__ import annotations

import subprocess
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import qcport_sweep as q  # noqa: E402

KNOWN = [{"match": "with no instruction choosing", "issue": 2454}]


def test_kinds_drop_the_ids_that_differ_per_module():
    """menu (block 139) and triggers (block 73) are one bug: their messages differ in function suffixes and ids only."""
    a = q.kind("llrm-cc: @_menu_key@3: _menu_key@3: block 139 leaves for (133, 150, 156) with no instruction choosing")
    b = q.kind("llrm-cc: @_ent_lightning@3: _ent_lightning@3: block 73 leaves for (20, 77, 75) with no instruction choosing\n")
    assert a == b and a.endswith("with no instruction choosing")
    assert q.kind("llrm-cc: a jump to L1_125, which is nowhere") == q.kind("llrm-cc: a jump to L2_7, which is nowhere") == "llrm-cc: a jump to L, which is nowhere"


def test_only_a_kind_no_known_entry_covers_is_new():
    groups = q.grouped([("menu", "-O2", q.kind("x: block 1 leaves for (2) with no instruction choosing")), ("vid", "-Os", "llrm-cc: a byte division")])
    assert list(q.new_kinds(groups, KNOWN)) == ["llrm-cc: a byte division"]
    assert q.new_kinds(groups, KNOWN + [{"match": "a byte division", "issue": 2456}]) == {}


def test_the_first_bad_commit_of_a_single_flip_is_found_in_log_steps():
    commits = [f"c{i}" for i in range(100)]
    asked = []

    def bad(c):
        asked.append(c)
        return int(c[1:]) >= 37

    assert q.first_bad(commits, bad) == "c37" and len(asked) <= 7


def test_the_issue_names_the_repro_the_head_and_the_first_bad_squash():
    title, body = q.issue_text("llrm-cc: a byte division", [("vid", "-O2"), ("vid", "-Os")], "a" * 40, ("b" * 40, "feat(x): y (#1)"))
    assert "vid -O2" in title and "aaaaaaaaa" in body and "-I $QCPORT" in body and "bbbbbbbbb feat(x): y (#1)" in body


def test_the_known_file_parses_and_names_issue_numbers():
    import tomllib

    assert all(isinstance(e["issue"], int) and e["match"] for e in tomllib.loads(q.KNOWN.read_text()).get("known", []))


def test_the_front_end_compiles_cover_nib_and_basic_at_both_machines_and_all_levels():
    """The smoke's `programs` step caught a Nib -m32 panic (#2531) that no corpus module compiles."""
    benches = [j for j in q.extra_jobs() if j[1].parent.name == "bintree"]
    assert len(benches) == 2 * 2 * len(q.LEVELS) and {t for t, *_ in benches} == {"llrm-nib", "llrm-qb"} and {m for _, _, m, _ in benches} == {"-m16", "-m32"}


def test_a_panic_is_keyed_by_its_place_and_message_not_by_rusts_backtrace_note():
    text = "thread 'main' (3957823) panicked at crates/opt/llrm-transforms/src/widen.rs:142:39:\nan instruction with a value\nnote: run with `RUST_BACKTRACE=1` environment variable to display a backtrace\n"
    assert q.kind(text) == "panic crates/opt/llrm-transforms/src/widen.rs:N:N: an instruction with a value"


def test_a_commit_that_does_not_build_is_passed_over_not_a_crash():
    """The bisection of the 48-compile BitCast failure died on `CalledProcessError`: release/next did not build for three hours (#2544 with #2564), so the
    middle commit of the window had no llrm-cc. The first bad commit that builds is the answer."""
    commits = [f"c{i}" for i in range(20)]
    unbuildable = {f"c{i}" for i in range(8, 13)}

    def bad(commit):
        if commit in unbuildable:
            return None
        return int(commit[1:]) >= 15

    assert q.first_bad(commits, bad) == "c15"
    assert q.first_bad(commits, lambda c: None if c in unbuildable else int(c[1:]) >= 10) == "c13"


def test_the_sweep_compiles_the_basic_corpus_at_m16_and_m32_and_never_a_64_bit_machine(tmp_path):
    """ownf_local_pds71 and ownf_local_vbdos failed at -m32 with `@TOP: ptrtoint` (140 compiles in a full-corpus run) while tests/run, BASIC on m16 only, reported 0 fail."""
    corpus = tmp_path / "tests/run/qb"
    corpus.mkdir(parents=True)
    for crate, mode in (("a", 16), ("b", 32)):
        (tmp_path / f"crates/target/{crate}/src/machines").mkdir(parents=True)
        (tmp_path / f"crates/target/{crate}/src/machines/datalayout.toml").write_text(f"mode = {mode}\n")
    (corpus / "flat.bas").write_text("PRINT 1\n")
    (corpus / "huge.bas").write_text("' targets: x86-m16\nPRINT 2\n")
    jobs = q.extra_jobs(tmp_path)
    assert sorted((s.name, m, l) for t, s, m, l in jobs if s.parent == corpus) == [("flat.bas", m, l) for m in ("-m16", "-m32") for l in ("-O1", "-O2")]
    assert {t for t, *_ in jobs} == {"llrm-nib", "llrm-qb"}


def test_a_64_bit_machine_is_never_swept(tmp_path):
    """The 64-bit targets have no Nib runtime and OMF has no 64-bit records: 238 of a sweep's failed compiles were `-m64`, none a finding."""
    for crate, mode in (("a", 16), ("b", 32), ("c", 64), ("d", 64)):
        (tmp_path / f"crates/target/{crate}/src/machines").mkdir(parents=True)
        (tmp_path / f"crates/target/{crate}/src/machines/datalayout.toml").write_text(f"mode = {mode}\n")
    (tmp_path / "tests/run/qb").mkdir(parents=True)
    (tmp_path / "tests/run/qb/flat.bas").write_text("PRINT 1\n")
    assert {m for _, _, m, _ in q.extra_jobs(tmp_path)} == {"-m16", "-m32"}


def test_a_program_is_swept_with_its_own_header_flags_and_a_by_design_refusal_is_not_a_failure(tmp_path):
    """hugelp and hugerg (`--huge-arrays`, pds71) were swept bare and failed with a backend selection error, and the m16-only far_* programs failed at -m32 with the policy
    refusal: both read as new compile failures. Seven kinds, none a finding, two of them stop-the-line rows."""
    for crate, mode in (("a", 16), ("b", 32)):
        (tmp_path / f"crates/target/{crate}/src/machines").mkdir(parents=True)
        (tmp_path / f"crates/target/{crate}/src/machines/datalayout.toml").write_text(f"mode = {mode}\n")
    corpus = tmp_path / "tests/run/qb"
    corpus.mkdir(parents=True)
    (corpus / "hugelp.bas").write_text("' dialect: pds71\n' flags: -O2 --huge-arrays\nPRINT 1\n")
    (corpus / "far_poke.bas").write_text("PRINT 2\n")
    (corpus / "broken.bas").write_text("PRINT 3\n")
    bins = tmp_path / "bins"
    bins.mkdir()
    fake = bins / "llrm-qb"
    fake.write_text(
        "#!/bin/sh\n"
        'case "$1" in\n'
        '  *hugelp*) case "$*" in *--huge-arrays*) exit 0;; *) echo "Semantics(op=MOVE) failed to select" >&2; exit 1;; esac;;\n'
        '  *far_poke*) case "$*" in *-m32*) echo "DEF SEG with a non-constant segment is not supported at one address space" >&2; exit 1;; *) exit 0;; esac;;\n'
        '  *broken*) echo "internal error" >&2; exit 1;;\n'
        "esac\nexit 0\n"
    )
    fake.chmod(0o755)
    (bins / "llrm-nib").write_text("#!/bin/sh\nexit 0\n")
    (bins / "llrm-nib").chmod(0o755)
    failed = q.sweep_extra(bins, root=tmp_path)
    assert sorted({program for program, _, _ in failed}) == ["broken.bas"], failed


def test_a_program_whose_header_makes_it_real_mode_only_is_not_compiled_at_m32(tmp_path):
    """farchk, hugelp, intrinsics_vbdos, stackdeep and their kin failed at -m32 with three messages (relocation overlaps, a far call in flat code) that were policy, not findings."""
    for crate, mode in (("a", 16), ("b", 32)):
        (tmp_path / f"crates/target/{crate}/src/machines").mkdir(parents=True)
        (tmp_path / f"crates/target/{crate}/src/machines/datalayout.toml").write_text(f"mode = {mode}\n")
    corpus = tmp_path / "tests/run/qb"
    corpus.mkdir(parents=True)
    (corpus / "flat.bas").write_text("PRINT 1\n")
    (corpus / "far.bas").write_text("' dialect: pds71\nPRINT 2\n")
    (corpus / "huge.bas").write_text("' flags: -O2 --huge-arrays\nPRINT 3\n")
    (corpus / "frames.bas").write_text("' flags: -O2 --own-frames -fsanitize=stack\nPRINT 4\n")
    (corpus / "vb.bas").write_text("' dialect: qb45 vbdos\nPRINT 5\n")
    (corpus / "ms_runtime.bas").write_text("' flags: -O1 | -O2\n' dialect: qb45\nPRINT 6\n")
    machines = {}
    for tool, source, machine, level in q.extra_jobs(tmp_path):
        if source.parent == corpus:
            machines.setdefault(source.name, set()).add(machine)
    assert machines == {"flat.bas": {"-m16", "-m32"}, "far.bas": {"-m16"}, "huge.bas": {"-m16"}, "frames.bas": {"-m16"}, "vb.bas": {"-m16"}, "ms_runtime.bas": {"-m16"}}, machines


def test_the_header_names_the_sha_the_binary_was_built_from_not_the_ref_at_print_time(tmp_path, monkeypatch, capsys):
    """origin/release/next moved during a sweep and the header named 864f2b3fa for a binary built from 50a88a94b."""
    binary = tmp_path / "llrm-cc"
    binary.write_text("#!/bin/sh\necho llrm-cc " + "a" * 40 + "\n")
    binary.chmod(0o755)
    (tmp_path / "llrm-llc").write_text("#!/bin/sh\necho llrm-llc " + "a" * 40 + "\n")
    (tmp_path / "llrm-llc").chmod(0o755)
    moved = "f" * 40
    real_run = q.subprocess.run

    def run(cmd, *args, **kwargs):
        if cmd[:2] == ["git", "rev-parse"]:
            return real_run(["echo", moved], *args, **kwargs)
        return real_run(cmd, *args, **kwargs)

    monkeypatch.setattr(q.subprocess, "run", run)
    monkeypatch.setattr(q, "sweep", lambda *a, **k: [])
    monkeypatch.setattr(q, "sweep_extra", lambda *a, **k: [])
    monkeypatch.setattr(sys, "argv", ["qcport_sweep.py", "--bin", str(tmp_path)])
    q.main()
    header = capsys.readouterr().out.splitlines()[0]
    assert "aaaaaaaaa" in header and "fffffffff" not in header


def test_a_binary_with_no_stamp_is_refused(tmp_path, monkeypatch):
    binary = tmp_path / "llrm-cc"
    binary.write_text("#!/bin/sh\necho usage: llrm-cc [-h] source\n")
    binary.chmod(0o755)
    monkeypatch.setattr(sys, "argv", ["qcport_sweep.py", "--bin", str(tmp_path)])
    try:
        q.main()
    except SystemExit as why:
        assert "no build stamp" in str(why)
    else:
        raise AssertionError("an unstamped binary was swept")


def test_the_callconv_c_fixtures_are_in_the_front_end_compile_set():
    """An interrupt handler with Borland's nine register parameters was refused from 10-19 to 10-23 (`a fact of no parameter`): no sweep compiled a C file of that kind."""
    jobs = q.extra_jobs()
    callconv = [job for job in jobs if job[0] == "llrm-cc"]
    assert {job[1].name for job in callconv} >= {"cfcallee.c", "cncallee.c"}
    assert {job[2:] for job in callconv} == {("-m16", "-O1"), ("-m16", "-O2")}


def test_a_c_fixture_is_compiled_with_the_header_directory(tmp_path):
    """The callconv harnesses include <stdio.h>: swept without `-I`, five files at two levels failed (10 failed compiles, one new kind) at 526f94a61. Since #8011 the
    stand-in also needs the m16 row and Borland's line: `-m16` names no target to llrm-cc, and all 42 callconv jobs failed on the host default."""
    for crate, mode in (("a", 16), ("b", 32)):
        (tmp_path / f"crates/target/{crate}/src/machines").mkdir(parents=True)
        (tmp_path / f"crates/target/{crate}/src/machines/datalayout.toml").write_text(f"mode = {mode}\n")
    fixtures = tmp_path / "tests/fixtures/callconv/c"
    fixtures.mkdir(parents=True)
    (fixtures / "harness.c").write_text('#include <stdio.h>\nint main(void) { return 0; }\n')
    (tmp_path / "tests/run/qb").mkdir(parents=True)
    bins = tmp_path / "bins"
    bins.mkdir()
    for tool in ("llrm-cc", "llrm-qb", "llrm-nib"):
        (bins / tool).write_text('#!/bin/sh\ncase "$LLRM_CC_TARGET $*" in x86_16*"-c "*"-isystem /inc"*) exit 0;; esac\necho "Error! E1055: Unable to open stdio.h" >&2\nexit 1\n')
        (bins / tool).chmod(0o755)
    failed = q.sweep_extra(bins, root=tmp_path, include=Path("/inc"))
    assert "harness.c" not in {program for program, _, _ in failed}, failed


def test_a_failure_is_keyed_by_its_error_not_by_a_warning_printed_after_it():
    """The 22:00 sweep keyed `Unable to open 'stdio.h'` as `Warning! WN: No prototype found for function 'printf'`: the last line was a warning."""
    text = "wccq failed:\nx.c(3): Error! E1055: Unable to open 'stdio.h'\nx.c(36): Warning! W131: No prototype found for function 'printf'\n"
    assert q.kind(text) == "x.c(...): Error! EN: Unable to open 'stdio.h'"


def test_a_module_that_dies_only_at_emit_is_a_failed_compile(tmp_path):
    """The sweep compiled to /dev/null, where llrm-cc writes assembly text and never encodes the object: ui/console.c died in the encoder on m16 -O1..-O3
    while the sweep read 0 failed of 768. The stand-in compiler dies when its output is an object, as llrm-cc's encoder does."""
    compiler = tmp_path / "llrm-cc"
    compiler.write_text(
        "#!/usr/bin/env python3\nimport sys\nout = sys.argv[sys.argv.index('-o') + 1]\n"
        "if out.endswith(('.o', '.obj')):\n    sys.exit('llrm-cc: Semantics(op=BINARY, name=sub)')\n"
    )
    compiler.chmod(0o755)
    qcport = tmp_path / "qcport"
    for part in q.MODULES:
        (qcport / part).mkdir(parents=True)
    (qcport / "ui" / "console.c").write_text("int x;\n")
    (qcport / "ui" / "menu.c").write_text("int y;\n")
    compiler.write_text(compiler.read_text().replace("if out.endswith(('.o', '.obj')):", "if out.endswith(('.o', '.obj')) and 'console' in sys.argv[-3]:"))
    failed = q.sweep(compiler, qcport, tmp_path, levels=("-O1",), jobs=1)
    assert [(module, level) for module, level, _ in failed] == [("console", "-O1")]


def test_qcport_console_encodes_at_every_level():
    """ui/console.c at m16 -O1..-Os died in the encoder on `sub dx, edi` (optLEAALU added dword registers under a word destination, #3955), found only once the sweep compiled to an object."""
    import os

    import pytest

    qcport = Path(os.environ.get("QCPORT", Path.home() / "scratch/qcport/src")).expanduser()
    include = Path(os.environ.get("QCPORT_INC", Path.home() / "scratch/qctc/inc")).expanduser()
    source = qcport / "ui" / "console.c"
    if not source.is_file() or not include.is_dir():
        pytest.skip("corpus is not on this host")
    compiler = q.llrmbin.bin_dir() / "llrm-cc"
    if not compiler.exists():
        pytest.skip("llrm-cc is not built (debt skip-qcport-console)")
    flags = q.oracle_qcport.flags(qcport, include)
    failed = {}
    for level in q.LEVELS:
        with q.object_file() as out:
            done = subprocess.run([str(compiler), level, *flags, str(source), "-o", out], capture_output=True, text=True, env=q.cc_env())
            if done.returncode:
                failed[level] = done.stderr[-200:]
    assert not failed, failed


def _recording_compiler(tmp_path, body: str) -> Path:
    compiler = tmp_path / "llrm-cc"
    compiler.write_text(f"#!/usr/bin/env python3\nimport os, sys\n{body}")
    compiler.chmod(0o755)
    return compiler


def _qcport_tree(tmp_path) -> Path:
    qcport = tmp_path / "qcport"
    for part in q.MODULES:
        (qcport / part).mkdir(parents=True)
    (qcport / "ui" / "console.c").write_text("int x;\n")
    return qcport


def test_the_sweep_compiles_for_the_m16_target_and_not_llrm_ccs_host_default(tmp_path):
    """llrm-c defaulted to m16 and llrm-cc to x86_64-linux (#8011): the sweep kept passing no target, so every module parsed as a host program, died on
    A corpus unit and `interrupt`, and the table said nothing about the compiler. The stand-in compiler fails unless it is told the m16 row and the Borland line."""
    seen = tmp_path / "seen.txt"
    compiler = _recording_compiler(
        tmp_path,
        f"open({str(seen)!r}, 'w').write(os.environ.get('LLRM_CC_TARGET', '') + ' ' + ' '.join(sys.argv[1:]))\n"
        "sys.exit(0 if os.environ.get('LLRM_CC_TARGET', '').startswith('x86_16') and '-c' in sys.argv and '-nostdinc' in sys.argv else 1)\n",
    )
    failed = q.sweep(compiler, _qcport_tree(tmp_path), tmp_path, levels=("-O1",), jobs=1)
    assert failed == [], seen.read_text()
    assert seen.read_text().startswith("x86_16") and "-fasm-blocks" in seen.read_text()


def test_a_sweep_where_nothing_compiles_aborts_instead_of_printing_a_table(tmp_path):
    """260 of 260 compiles failed on the host default and the run still printed its table, all in one failure kind: nothing succeeding is a wrong invocation."""
    compiler = _recording_compiler(tmp_path, "sys.exit('llrm-cc: expected ; after top level declarator')\n")
    with pytest.raises(q.NothingCompiled, match="0 of 1 compiles succeeded"):
        q.sweep(compiler, _qcport_tree(tmp_path), tmp_path, levels=("-O1",), jobs=1)



def test_a_sweep_of_callconv_fixtures_where_no_c_job_compiles_aborts(tmp_path):
    """42 of 42 callconv jobs failed on llrm-cc's host default and were reported as failures of the fixtures: none compiling is a wrong invocation."""
    for crate, mode in (("a", 16), ("b", 32)):
        (tmp_path / f"crates/target/{crate}/src/machines").mkdir(parents=True)
        (tmp_path / f"crates/target/{crate}/src/machines/datalayout.toml").write_text(f"mode = {mode}\n")
    fixtures = tmp_path / "tests/fixtures/callconv/c"
    fixtures.mkdir(parents=True)
    (fixtures / "cfcallee.c").write_text("int f(void) { return 0; }\n")
    (tmp_path / "tests/run/qb").mkdir(parents=True)
    bins = tmp_path / "bins"
    bins.mkdir()
    for tool in ("llrm-cc", "llrm-qb", "llrm-nib"):
        (bins / tool).write_text("#!/bin/sh\necho 'llrm-cc: expected ; after top level declarator' >&2\nexit 1\n")
        (bins / tool).chmod(0o755)
    with pytest.raises(q.NothingCompiled, match="0 of 2 compiles succeeded"):
        q.sweep_extra(bins, root=tmp_path, include=Path("/inc"))


def test_the_header_mirror_follows_links_and_drops_the_dos_end_of_file_byte(tmp_path):
    """qctc/inc keeps Borland's headers once, as links (`find -type f` saw none), and dos.h ends in 0x1A, which clang reads as a stray token: dbg and corpus module failed at every level."""
    (tmp_path / "real").mkdir()
    (tmp_path / "real" / "DOS.H").write_bytes(b"#define X 1\n\x1a")
    (tmp_path / "raw").mkdir()
    (tmp_path / "raw" / "DOS.H").symlink_to(tmp_path / "real" / "DOS.H")
    mirrored = q.mirror_includes(tmp_path / "raw", tmp_path / "inc")
    assert (mirrored / "dos.h").read_bytes() == b"#define X 1\n"


def test_the_sweep_compiles_with_the_pass_checks_on(tmp_path):
    """render/sc.c -O2/-O3 on the x86_16-dos row die in the peephole's check (`value#N is read but never defined`) and compile without it: a sweep that did not set
    LLRM_VERIFY, as the gate's qcport-compile.sh does, read them as clean. The stand-in refuses a compile without it."""
    compiler = _recording_compiler(tmp_path, "sys.exit(0 if os.environ.get('LLRM_VERIFY') == '1' else 1)\n")
    assert q.sweep(compiler, _qcport_tree(tmp_path), tmp_path, levels=("-O1", "-O2"), jobs=1) == []
