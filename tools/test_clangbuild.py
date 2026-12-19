"""toolchain/clangbuild.sh names each clang tree for the sha it is built from."""

import hashlib
import os
import subprocess
from pathlib import Path

import llrmbin

ROOT = Path(__file__).resolve().parent.parent
SCRIPT = ROOT / "toolchain/clangbuild.sh"


def where(kind: str, pin: Path | None = None, *flags: str) -> subprocess.CompletedProcess:
    env = {**os.environ, "XDG_CACHE_HOME": "/cache"}
    if pin:
        env["TOOLCHAIN_PIN"] = str(pin)
    return subprocess.run(["sh", str(SCRIPT), "--print", kind, *flags], capture_output=True, text=True, env=env)


def test_the_trees_are_named_for_the_pins_shas():
    """The m16 and pin trees were `~/scratch/llvm-build*` by hand: nothing said which sha a tree was, and a stale one passed silently."""
    lines = (ROOT / "toolchain/clang/pin").read_text().splitlines()
    assert where("pin").stdout.strip() == f"/cache/llrm/clang-{lines[0][:12]}"
    assert where("m16").stdout.strip() == f"/cache/llrm/clang-m16-{lines[1].split()[0][:12]}"


def test_a_bumped_pin_names_a_new_tree(tmp_path):
    pin = tmp_path / "pin"
    pin.write_text("0123456789abcdef0123456789abcdef01234567\n89abcdef0123456789abcdef0123456789abcdef # m16\n")
    assert where("pin", pin).stdout.strip() == "/cache/llrm/clang-0123456789ab"
    assert where("m16", pin).stdout.strip() == "/cache/llrm/clang-m16-89abcdef0123"


def test_a_line_that_is_not_a_sha_is_refused(tmp_path):
    pin = tmp_path / "pin"
    pin.write_text("not a sha\n")
    done = where("pin", pin)
    assert done.returncode == 2 and "not a commit sha" in done.stderr


OW_SCRIPTS = ("toolchain/owclib.sh", "tools/build-ow-clib.sh", "tools/ow-clib-make.py")


def test_the_open_watcom_tree_is_named_for_the_commit_and_the_scripts_that_build_it(monkeypatch):
    """Named for the commit alone, a fixed build script never rebuilt a cached tree: its clib kept no `stricmp_` and C programs calling it did not link."""
    commit = (ROOT / "toolchain/owshim/ow-commit").read_text().strip()
    recipe = hashlib.sha256(b"".join((ROOT / script).read_bytes() for script in OW_SCRIPTS)).hexdigest()[:12]
    assert (ROOT / "toolchain/ow-clib-recipe").read_text().strip() == recipe, f"write {recipe} to toolchain/ow-clib-recipe"
    monkeypatch.setenv("XDG_CACHE_HOME", "/cache")
    done = subprocess.run(["sh", str(ROOT / "toolchain/owclib.sh"), "--print"], capture_output=True, text=True)
    assert done.stdout.strip() == str(llrmbin.ow_tree()) == f"/cache/llrm/ow-src-{commit}-{recipe}"


def test_the_setup_action_keys_the_forks_cache_on_the_scripts_that_build_the_library():
    action = (ROOT / ".github/actions/setup/action.yml").read_text()
    for script in (*OW_SCRIPTS, "toolchain/ow-clib-recipe"):
        assert action.count(script) >= 2, script


def test_a_producer_that_sets_the_callers_names_still_completes(tmp_path):
    """clangbuild.sh's m68k `build` sets `made` to the patched commit, which was `cached`'s own status variable: the first
    build of every m68k clang ended in `return: Illegal number` (exit 2) after installing it."""
    script = f""". {ROOT}/toolchain/cache.sh
build() {{ made=2a4703efb5955495181054738caa53a3729fe193; dir=/nowhere; lock=/nowhere; touch "$1/bin"; }}
cached {tmp_path}/tree build"""
    done = subprocess.run(["sh", "-c", script], capture_output=True, text=True)
    assert done.returncode == 0, done.stderr
    assert (tmp_path / "tree/.complete").is_file() and not (tmp_path / "tree.lock").exists()


def lld_flag(tmp_path: Path, accepts_lld: bool) -> str:
    cc = tmp_path / "cc"
    cc.write_text("#!/bin/sh\n" + ('' if accepts_lld else 'for a; do [ "$a" = -fuse-ld=lld ] && exit 1; done\n') + "exit 0\n")
    cc.chmod(0o755)
    env = {**os.environ, "CC": str(cc)}
    done = subprocess.run(["sh", str(SCRIPT), "--print", "lld"], capture_output=True, text=True, env=env)
    assert done.returncode == 0, done.stderr
    return done.stdout.strip()


def test_lld_is_used_only_where_the_host_compiler_links_with_it(tmp_path):
    """On macOS `command -v ld.lld` found Homebrew's ELF lld, the script passed -DLLVM_USE_LINKER=lld, and Apple clang refused -fuse-ld=lld: cmake configure failed."""
    assert lld_flag(tmp_path, accepts_lld=False) == ""
    assert lld_flag(tmp_path, accepts_lld=True) == "-DLLVM_USE_LINKER=lld"
