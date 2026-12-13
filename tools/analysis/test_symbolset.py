"""A unit that lost a function must be reported, never summed: an 'OFF is smaller' byte table was a vanished function (the trial dropped it)."""
import os, subprocess, sys

import pytest

sys.path.insert(0, os.path.join(os.path.dirname(__file__), '..'))
sys.path.insert(0, os.path.dirname(__file__))
import symbolset
from test_qbbars import GCC, stub_make, stamped_dist  # noqa: F401  (the autouse fixture stamps each test's dist)


def obj(tmp_path, name, code):
    o = tmp_path / f'{name}.o'
    subprocess.run(['gcc', '-c', '-x', 'c', '-', '-o', str(o)], input=code, text=True, check=True)
    return str(o)


def test_a_lost_global_function_is_named(tmp_path):
    ref = obj(tmp_path, 'ref', 'int f(int x){return x+1;} int g(int x){return x*3;}')
    lost = obj(tmp_path, 'lost', 'int f(int x){return x+1;}')
    assert symbolset.differs(ref, lost) == (['g'], [])
    assert symbolset.differs(lost, ref) == ([], ['g'])


def test_a_static_helper_that_is_gone_is_not_a_difference(tmp_path):
    ref = obj(tmp_path, 'ref', 'static int h(int x){return x*7;} int f(int x){return h(x)+h(x+1);}')
    inlined = obj(tmp_path, 'inl', 'int f(int x){return x*7+(x+1)*7;}')
    assert symbolset.differs(ref, inlined) == ([], [])


def test_a_module_whose_symbol_set_differs_is_failed_and_named_not_summed(tmp_path):
    """llrm-cc here drops g: its bytes are smaller than gcc's, and used to be summed as a better compile."""
    tree, dist, pin = tmp_path / 'tree', tmp_path / 'dist', tmp_path / 'pin'
    (tree / 'src/core').mkdir(parents=True); dist.mkdir(exist_ok=True); pin.mkdir()
    (tree / 'src/core/a.c').write_text('int f(int x){return x+1;} int g(int x){return x*3;}')
    (tree / 'src/core/b.c').write_text('int b(int x){return x*3+1;}')
    lose_g = 'case "$*" in *a.c*) set -- "$@" -Dg=g_lost;; esac\n'  # the module's g is renamed: ours defines g_lost, not g
    (dist / 'llrm-cc').write_text('#!/bin/sh\n' + lose_g + GCC)
    (pin / 'clang').write_text('#!/bin/sh\n' + GCC)
    for p in (dist / 'llrm-cc', pin / 'clang'): p.chmod(0o755)
    env = dict(os.environ, QB_TREE=str(tree), QB_SCRATCH=str(tmp_path), PIN_BIN=str(pin), PATH=stub_make(tmp_path, [('src/core/a.c', ''), ('src/core/b.c', '')]))
    done = subprocess.run(['python3', os.path.join(os.path.dirname(__file__), 'qbbars.py'), 'm64', 'Os', str(dist)], capture_output=True, text=True, env=env, cwd=tree)
    assert '1/2 files with all three' in done.stdout and "failed: ['src/core/a.c']" in done.stdout, done.stdout
    assert "symbol set differs: ours vs gcc: lacks ['g'] extra ['g_lost'] (src/core/a.c)" in done.stdout, done.stdout
    assert done.returncode != 0


def test_symsets_names_the_unit_of_a_build_that_lost_a_function(tmp_path):
    for side, code in (('ref', 'int f(int x){return x+1;} int g(int x){return x*3;}'), ('var', 'int f(int x){return x+1;}')):
        d = tmp_path / side / 'build/hostperf/obj'; d.mkdir(parents=True)
        subprocess.run(['gcc', '-c', '-x', 'c', '-', '-o', str(d / 'a.o')], input=code, text=True, check=True)
    done = subprocess.run(['python3', os.path.join(os.path.dirname(__file__), 'qbclock.py'), 'symsets', str(tmp_path / 'ref'), str(tmp_path / 'var')], capture_output=True, text=True)
    assert done.returncode == 1 and "symbol set differs: build/hostperf/obj/a.o: lacks ['g'] extra []" in done.stdout, done.stdout
