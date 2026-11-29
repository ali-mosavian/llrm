"""The dos32 object cache is keyed on sources and on the tools' builds: a changed tool, source or header misses it."""

from __future__ import annotations

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import qb32  # noqa: E402


def test_a_changed_compiler_build_misses_the_cache(tmp_path, monkeypatch):
    """A rebuilt llrm-qb must not be handed the object an older one made."""
    source = tmp_path / "a.bas"
    source.write_text("PRINT 1\n")
    monkeypatch.setattr(qb32, "_stamp", lambda *names: "build-1")
    before = qb32.basic_key(source, ("-O2",))
    assert qb32.basic_key(source, ("-O2",)) == before
    monkeypatch.setattr(qb32, "_stamp", lambda *names: "build-2")
    assert qb32.basic_key(source, ("-O2",)) != before


def test_a_changed_source_or_flag_misses_the_cache(tmp_path, monkeypatch):
    monkeypatch.setattr(qb32, "_stamp", lambda *names: "build")
    source = tmp_path / "a.bas"
    source.write_text("PRINT 1\n")
    key = qb32.basic_key(source, ("-O2",))
    assert qb32.basic_key(source, ("-O1",)) != key
    source.write_text("PRINT 2\n")
    assert qb32.basic_key(source, ("-O2",)) != key


def test_a_changed_header_or_tool_misses_the_runtime_cache():
    source = Path("runtime/qb/string.c")
    key = qb32.runtime_key(source, "tree-1", "tools-1")
    assert qb32.runtime_key(source, "tree-2", "tools-1") != key
    assert qb32.runtime_key(source, "tree-1", "tools-2") != key


def test_the_tools_stamp_follows_the_binary(tmp_path, monkeypatch):
    """The stamp is the size and time of the file: replacing the binary changes it."""
    monkeypatch.setattr(qb32.dosbatch, "BIN", tmp_path)
    tool = tmp_path / "llrm-qb"
    tool.write_bytes(b"one")
    first = qb32._stamp("llrm-qb")
    tool.write_bytes(b"two!")
    assert qb32._stamp("llrm-qb") != first


def test_a_cached_object_is_not_made_again(tmp_path, monkeypatch):
    monkeypatch.setattr(qb32, "OBJECTS", tmp_path / "kept")
    made = []

    def produce(obj: Path):
        made.append(1)
        obj.write_bytes(b"object")

    one, two = tmp_path / "one.obj", tmp_path / "two.obj"
    qb32.cached("k", one, lambda: produce(one))
    qb32.cached("k", two, lambda: produce(two))
    assert made == [1] and two.read_bytes() == b"object"
    qb32.cached("other", tmp_path / "three.obj", lambda: produce(tmp_path / "three.obj"))
    assert made == [1, 1]


def test_the_runtime_objects_a_program_links_come_in_the_same_order_whatever_the_hash_seed(tmp_path):
    """closure followed a set's iteration order, so the link order, the layout and a program's instruction count changed from
    one process to the next (fpbench on the flat target, 72548 or 74166 net instructions by PYTHONHASHSEED)."""
    import os
    import subprocess

    source = tmp_path / "T.BAS"
    source.write_text('a$ = "hello"\nMID$(a$, 2, 1) = "E"\nPRINT a$; LEN(SPACE$(3)); STR$(12)\nEND\n')
    script = (
        "import sys; sys.path.insert(0, %r)\n"
        "import qb32\n"
        "from pathlib import Path\n"
        "work = Path(%r)\n"
        "objects = qb32.build(work / 'rt')\n"
        "obj = work / 't.obj'\n"
        "assert qb32.compile_basic(Path(%r), obj) is None\n"
        "print([one.name for one in qb32.closure(obj, objects)])\n"
    ) % (str(Path(__file__).parent), str(tmp_path), str(source))
    seen = {
        subprocess.run([sys.executable, "-c", script], env={**os.environ, "PYTHONHASHSEED": str(seed)}, capture_output=True, text=True, check=True).stdout
        for seed in (1, 2, 3, 4)
    }
    assert len(seen) == 1, seen


def test_a_compiler_switch_in_the_environment_misses_both_caches(tmp_path, monkeypatch):
    """A runtime object built under `LLRM_NOKNOB` served the runs without it: jpeg_fixed bq32 -Os read 84096413 once and 84096618 in
    every other run of the same binary (205 instructions, one timer-tick handler)."""
    source = tmp_path / "p.bas"
    source.write_text("PRINT 1\n")
    monkeypatch.setattr(qb32, "_stamp", lambda tool: "stamp")
    runtime = qb32.runtime_key(source, "tree", "tools")
    basic = qb32.basic_key(source, ("-O2",))
    monkeypatch.setenv("LLRM_NOKNOB", "lu2")
    assert qb32.runtime_key(source, "tree", "tools") != runtime
    assert qb32.basic_key(source, ("-O2",)) != basic


def _runtime16_keys(work: Path, monkeypatch) -> list[str]:
    """The cache keys the real-mode runtime asks for, nothing built."""
    import qbbuild

    keys: list[str] = []
    monkeypatch.setattr(qb32, "cached", lambda key, obj, produce: keys.append(key))
    monkeypatch.setattr(qbbuild.qbruntime, "c_build_key", lambda: "command")
    qbbuild.runtime16(work)
    return keys


def test_a_changed_real_mode_os_layer_misses_the_runtime16_cache(tmp_path, monkeypatch):
    """The tree digest hashed the flat target's OS layer only: an edit to runtime/shared/dos/m16 reused the objects built
    before it, so the bq16 runtime measured stale bytes."""
    import shutil

    real = Path(qb32.dosbatch.os_layer(qb32.dosbatch.REAL_MODE, "directory", "c"))
    layer = tmp_path / "shared" / real.parent.name / real.name
    shutil.copytree(real, layer)
    said = qb32.dosbatch.os_layer
    monkeypatch.setattr(
        qb32.dosbatch, "os_layer", lambda target, field, language: str(layer) if (target, field) == (qb32.dosbatch.REAL_MODE, "directory") else said(target, field, language)
    )
    before = _runtime16_keys(tmp_path / "one", monkeypatch)
    changed = sorted(path for path in layer.rglob("*") if path.is_file())[0]
    changed.write_bytes(changed.read_bytes() + b"\n")
    after = _runtime16_keys(tmp_path / "two", monkeypatch)
    assert before and not set(before) & set(after)


def test_a_rebuilt_backend_misses_the_runtime_cache(tmp_path, monkeypatch):
    """llrm-cc runs the llc beside it: a codegen-only change relinks llrm-llc, not llrm-cc, and the stamp of llrm-cc alone
    handed the runtime the objects the old backend made."""
    import shutil

    for name in ("llrm-cc", "jwasm", "jwlink"):
        shutil.copy2(qb32.dosbatch.BIN / name, tmp_path / name) if (qb32.dosbatch.BIN / name).exists() else (tmp_path / name).write_bytes(b"x")
    backend = tmp_path / "llrm-llc"
    backend.write_bytes(b"old")
    monkeypatch.setattr(qb32.dosbatch, "BIN", tmp_path)
    before = _runtime16_keys(tmp_path / "one", monkeypatch)
    backend.write_bytes(b"new backend")
    after = _runtime16_keys(tmp_path / "two", monkeypatch)
    assert before and not set(before) & set(after)


def test_another_open_watcom_tree_misses_the_runtime_cache(tmp_path, monkeypatch):
    """The m16 row reads its libc headers from the Open Watcom tree: a new pinned tree is a new runtime."""
    import llrmbin

    monkeypatch.setattr(llrmbin, "ow_tree", lambda: tmp_path / "ow-src-1")
    before = _runtime16_keys(tmp_path / "one", monkeypatch)
    monkeypatch.setattr(llrmbin, "ow_tree", lambda: tmp_path / "ow-src-2")
    after = _runtime16_keys(tmp_path / "two", monkeypatch)
    assert before and not set(before) & set(after)
