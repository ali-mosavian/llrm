"""A module with an empty .text is a measured 0, not a missing bar (qbbars once dropped it: 78 of 79 counted)."""
import re, subprocess, tempfile, os, shutil
src = open(os.path.join(os.path.dirname(__file__), 'qbbars.py')).read()
ns = {'subprocess': subprocess, 're': re}
exec(re.search(r'def sizes\(o,prefixes\):.*?\n(?=def one)', src, re.S).group(0), ns)

def obj(code):
    d = tempfile.mkdtemp(); o = d + '/o.o'
    subprocess.run(['gcc', '-c', '-x', 'c', '-', '-o', o], input=code, text=True, check=True)
    return o

def test_empty_text_is_zero():
    assert ns['text'](obj('int d = 1;')) == 0

def test_text_counts_function_bytes():
    assert ns['text'](obj('int f(int x){return x*3+1;}')) > 0

def test_zero_is_kept_by_the_filter():
    assert 'is not None' in src and 'if text(o) else' not in src and 'or None' not in src

import pytest


@pytest.fixture(autouse=True)
def stamped_dist(tmp_path, monkeypatch):
    """qbbars.py refuses a dist that is not the commit LLRM_EXPECT_SHA names (stamp.py): each test's dist is a stamped one."""
    for folder in (tmp_path, tmp_path / 'dist'):
        folder.mkdir(exist_ok=True)
        (folder / 'llrm-llc').write_text('#!/bin/sh\necho "llrm-llc aaaa1111"\n')
        (folder / 'llrm-llc').chmod(0o755)
    monkeypatch.setenv('LLRM_EXPECT_SHA', 'aaaa1111')


GCC = 'for a; do shift; case "$a" in -std=c23) a=-std=c2x;; esac; set -- "$@" "$a"; done\nexec gcc "$@"\n'


def stub_make(tmp_path, mods):
    """A `make` that prints the compile lines of `mods` [(source, own flags)], as `make -n -B` does, and builds nothing."""
    (tmp_path / 'bin').mkdir(exist_ok=True)
    body = ''.join(f'echo "cc -std=c23 -O1 -g -Wall {own} -MMD -MP -MF x.d -MT x.o -c {src} -o x.o"\n' for src, own in mods)
    (tmp_path / 'bin/make').write_text('#!/bin/sh\n' + body); (tmp_path / 'bin/make').chmod(0o755)
    return f'{tmp_path / "bin"}:' + os.environ['PATH']

def test_a_refused_module_is_listed_as_failed_not_compared(tmp_path):
    """A module llrm-cc refuses must read as failed, never as a (gcc-built or missing) bar compared against gcc: the QB wrapper once fell back to gcc and a refused module read 'unchanged'."""
    tree, dist, pin = tmp_path / 'tree', tmp_path / 'dist', tmp_path / 'pin'
    (tree / 'src/core').mkdir(parents=True); dist.mkdir(exist_ok=True); pin.mkdir()
    for n in ('a', 'b'): (tree / f'src/core/{n}.c').write_text(f'int {n}(int x){{return x*3+1;}}')
    (dist / 'llrm-cc').write_text('#!/bin/sh\n' + 'case "$*" in *a.c*) exit 1;; esac\n' + GCC)
    (pin / 'clang').write_text('#!/bin/sh\n' + GCC)
    for p in (dist / 'llrm-cc', pin / 'clang'): p.chmod(0o755)
    env = dict(os.environ, QB_TREE=str(tree), QB_SCRATCH=str(tmp_path), PIN_BIN=str(pin), PATH=stub_make(tmp_path, [('src/core/a.c', ''), ('src/core/b.c', '')]))
    out = subprocess.run(['python3', os.path.join(os.path.dirname(__file__), 'qbbars.py'), 'm64', 'Os', str(dist)], capture_output=True, text=True, env=env, cwd=tree).stdout
    assert '1/2 files with all three' in out and "failed: ['src/core/a.c']" in out, out


def test_unset_pin_bin_is_a_message_not_a_home_path(tmp_path):
    """qbbars and pinfn32.sh defaulted to a build directory under the home folder: a path of one machine in the repo. Unset PIN_BIN must say so."""
    env = {k: v for k, v in os.environ.items() if k != 'PIN_BIN'}
    env.update(QB_TREE=str(tmp_path), D=str(tmp_path))
    d = os.path.dirname(__file__)
    q = subprocess.run(['python3', os.path.join(d, 'qbbars.py'), 'm64', 'Os', str(tmp_path)], capture_output=True, text=True, env=env)
    p = subprocess.run(['sh', os.path.join(d, 'pinfn32.sh'), 'x.c'], capture_output=True, text=True, env=env)
    for r in (q, p):
        assert r.returncode != 0 and 'PIN_BIN' in r.stderr and 'llvm-build' not in r.stderr, r.stderr
    for name in ('qbbars.py', 'pinfn32.sh', 'spillcensus.py'):
        assert not re.search('|'.join(['scr' + 'atch', '/ho' + 'me/', '/var/' + 'tmp', r'\$HO' + 'ME']), open(os.path.join(d, name)).read()), name


def test_a_table_in_data_ranks_equal_to_one_in_rodata():
    """Ours put jump tables in .data, gcc and clang in .rodata: `.text` alone ranked a module 462 B worse (exec.o m64) though the object was the same size."""
    asm = lambda sec: f'.text\nf: ret\n.section {sec},"aw",@progbits\nt: .zero 64\n'
    def build(sec):
        d = tempfile.mkdtemp(); o = d + '/o.o'
        subprocess.run(['gcc', '-c', '-x', 'assembler', '-', '-o', o], input=asm(sec), text=True, check=True); return o
    a, b = build('.data'), build('.rodata')
    assert ns['whole'](a) == ns['whole'](b) == ns['text'](a) + 64


def test_the_module_set_and_defines_come_from_the_product_build(tmp_path):
    """w11's and my censuses disagreed on the same 77 modules in all three columns: hand-written module lists and defines (mine had -DEXEC_COUNT, the perf build has none). The set and each file's own -D/-I come from `make -n -B`."""
    tree, dist, pin, log = tmp_path / 'tree', tmp_path / 'dist', tmp_path / 'pin', tmp_path / 'log'
    (tree / 'src/core').mkdir(parents=True); (tree / 'src/plat').mkdir(); dist.mkdir(exist_ok=True); pin.mkdir()
    for p in ('src/core/a.c', 'src/plat/b.c', 'src/core/c.c'): (tree / p).write_text('int f(int x){return x*3+1;}')
    real = shutil.which('gcc')
    spy = f'#!/bin/sh\ncase " $* " in *" -c "*) echo "$0 $*" >> {log};; esac\n' + GCC.replace('exec gcc', f'exec {real}')
    stub = stub_make(tmp_path, [('src/core/a.c', '-DFOO=1 -Iinc -isystem sys'), ('src/plat/b.c', '-DBAR')])
    (tmp_path / 'bin/gcc-15').write_text(spy); (dist / 'llrm-cc').write_text(spy); (pin / 'clang').write_text(spy)
    for p in (dist / 'llrm-cc', pin / 'clang', tmp_path / 'bin/gcc-15'): p.chmod(0o755)
    env = dict(os.environ, QB_TREE=str(tree), QB_SCRATCH=str(tmp_path), PIN_BIN=str(pin), PATH=stub)
    out = subprocess.run(['python3', os.path.join(os.path.dirname(__file__), 'qbbars.py'), 'm64', 'Os', str(dist)], capture_output=True, text=True, env=env, cwd=tree).stdout
    assert '2/2 files with all three' in out, out
    lines = log.read_text().splitlines()
    assert len(lines) == 6 and not any('c.c ' in l.split('-c')[1] for l in lines), lines
    for line in lines:
        words = line.split()
        if 'src/core/a.c' in words:
            assert '-DFOO=1' in words and '-Iinc' in words and ('-isystem sys' in line), line
            assert '-DBAR' not in words and '-DEXEC_COUNT' not in words, line
        else:
            assert '-DBAR' in words and '-DFOO=1' not in words, line


def test_every_bar_carries_the_shared_external_flags(tmp_path):
    """Bars were built with the distro's defaults (frame pointer, endbr64, canary, PIE, i686): the bar is the compiler's own code, so gcc and clang get
    tools/external_flags.py's set, `-fPIE` at m64, `-fno-pic -fno-pie` and `-march=i486` at m32."""
    tree, dist, pin, log = tmp_path / 'tree', tmp_path / 'dist', tmp_path / 'pin', tmp_path / 'log'
    (tree / 'src/core').mkdir(parents=True); dist.mkdir(exist_ok=True); pin.mkdir()
    (tree / 'src/core/a.c').write_text('int a(int x){return x*3+1;}')
    real = shutil.which('gcc')
    spy = f'#!/bin/sh\ncase " $* " in *" -c "*) echo "$0 $*" >> {log};; esac\n' + GCC.replace('exec gcc', f'exec {real}')
    (tmp_path / 'bin').mkdir(); (tmp_path / 'bin/gcc-15').write_text(spy)
    (dist / 'llrm-cc').write_text(spy); (pin / 'clang').write_text(spy)
    for p in (dist / 'llrm-cc', pin / 'clang', tmp_path / 'bin/gcc-15'): p.chmod(0o755)
    want = {'m64': ['-fomit-frame-pointer', '-fno-stack-protector', '-fcf-protection=none', '-fno-stack-clash-protection', '-fPIE'],
            'm32': ['-fomit-frame-pointer', '-fno-stack-protector', '-fcf-protection=none', '-fno-pic', '-fno-pie', '-march=i486']}
    for arch, flags in want.items():
        log.write_text('')
        env = dict(os.environ, QB_TREE=str(tree), QB_SCRATCH=str(tmp_path), PIN_BIN=str(pin), PATH=stub_make(tmp_path, [('src/core/a.c', '')]))
        subprocess.run(['python3', os.path.join(os.path.dirname(__file__), 'qbbars.py'), arch, 'Os', str(dist)], capture_output=True, text=True, env=env, cwd=tree)
        lines = log.read_text().splitlines()
        assert len(lines) == 3, lines
        for line in lines:
            for flag in flags:
                assert flag in line.split(), f'{arch}: {flag} missing in {line}'
        assert (arch != 'm32') or any('-fexcess-precision=fast' in l.split() for l in lines), 'gcc -m32 cannot compile a QB module without it (the module was dropped)'
        assert any('-D__cdecl=' in l.split() for l in lines), 'gcc cannot compile qbrt.c without -D__cdecl= (the column dropped the module)'


def test_code_in_any_executable_section_is_counted():
    """A bar of `.text*` names misses code a compiler puts elsewhere (a named hot section, .init): one side then reads smaller than it is. Every SHF_EXECINSTR section counts, a data section does not."""
    def build(asm):
        d = tempfile.mkdtemp(); o = d + '/o.o'
        subprocess.run(['gcc', '-c', '-x', 'assembler', '-', '-o', o], input=asm, text=True, check=True)
        return o
    plain = build('.text\nf: ret\n')
    split = build('.text\nf: ret\n.section .text.unlikely,"ax",@progbits\ng: .zero 16\n.section .myhot,"ax",@progbits\nh: .zero 32\n.section .data.tbl,"aw",@progbits\nd: .zero 64\n')
    assert ns['text'](split) - ns['text'](plain) == 48, (ns['text'](split), ns['text'](plain))
    assert ns['whole'](split) - ns['whole'](plain) == 48 + 64


def run_arch(tmp_path, arch, gcc_name, with_clang=True, env_extra=None):
    """qbbars on one module with every compiler a logging stub; returns (stdout, stderr, logged compile lines)."""
    tree, dist, pin, log = tmp_path / 'tree', tmp_path / 'dist', tmp_path / 'pin', tmp_path / 'log'
    (tree / 'src/core').mkdir(parents=True, exist_ok=True); dist.mkdir(exist_ok=True); pin.mkdir(exist_ok=True)
    (tree / 'src/core/a.c').write_text('int a(int x){return x*3+1;}'); log.write_text('')
    spy = f'#!/bin/sh\ncase " $* " in *" -c "*) echo "$0 $*" >> {log};; esac\n' + GCC.replace('exec gcc', f'exec {shutil.which("gcc")}')
    stub = stub_make(tmp_path, [('src/core/a.c', '')])
    (tmp_path / 'bin' / gcc_name).write_text(spy)
    (dist / 'llrm-cc').write_text(spy); (pin / 'clang').write_text(spy)
    for p in (dist / 'llrm-cc', pin / 'clang', tmp_path / 'bin' / gcc_name): p.chmod(0o755)
    env = dict(os.environ, QB_TREE=str(tree), QB_SCRATCH=str(tmp_path), PATH=stub, **(env_extra or {}))
    if with_clang: env['PIN_BIN'] = str(pin)
    else: env.pop('PIN_BIN', None)
    r = subprocess.run(['python3', os.path.join(os.path.dirname(__file__), 'qbbars.py'), arch, 'Os', str(dist)], capture_output=True, text=True, env=env, cwd=tree)
    return r.stdout, r.stderr, log.read_text().splitlines()


def test_arm64_bars_are_the_arm64_compilers_with_the_arm64_flags(tmp_path):
    """The arm64 table row: aarch64 gcc, clang told its target, no x86 words (-m64, -fcf-protection) and PAC/BTI off."""
    out, err, lines = run_arch(tmp_path, 'arm64', 'aarch64-linux-gnu-gcc-15', env_extra={'LLRM_ARM64_SYSROOT': '/sys/root'})
    assert len(lines) == 3, (lines, err)
    ours, gcc, clang = lines
    assert 'aarch64-linux-gnu-gcc-15' in gcc and '--target=aarch64-linux-gnu' in clang.split() and '--target=aarch64-linux-gnu' not in gcc.split()
    w = clang.split()
    assert '-nostdinc' in w and w[w.index('-idirafter') + 1] == '/sys/root/usr/aarch64-linux-gnu/include' and '-isystem' not in w[w.index('-idirafter') - 1:w.index('-idirafter')] and '/sys/root/usr/aarch64-linux-gnu/include' not in ours, clang
    for line in lines:
        w = line.split()
        assert '-mbranch-protection=none' in w and '-fPIE' in w, line
        assert not {'-m64', '-m32', '-fcf-protection=none', '-march=i486'} & set(w), line


def test_arm64_needs_its_glibc_root_not_a_guessed_path(tmp_path):
    """QB is hosted: arm64 builds on the arm64-glibc row, whose headers come from $LLRM_ARM64_SYSROOT. Unset must say so (the freestanding row once measured QB against the host's x86 headers)."""
    out, err, lines = run_arch(tmp_path, 'arm64', 'aarch64-linux-gnu-gcc-15', env_extra={'LLRM_ARM64_SYSROOT': ''})
    assert 'LLRM_ARM64_SYSROOT' in err and not lines, err


def test_m68k_is_a_gcc_only_bar_at_the_named_cpu_with_soft_float(tmp_path):
    """m68k: no clang column (no pin clang is needed, PIN_BIN unset is fine); gcc gets -m<cpu> -msoft-float (gcc's 68020 default is the FPU, which ours does not use: a 332 B low bar); ours is told the target."""
    for cpu in ('68000', '68020'):
        out, err, lines = run_arch(tmp_path, 'm68k-' + cpu, 'm68k-linux-gnu-gcc', with_clang=False)
        assert len(lines) == 2, (lines, err)
        ours, gcc = lines
        assert f'-m{cpu}' in gcc.split() and '-msoft-float' in gcc.split() and '-std=gnu2x' in gcc.split(), gcc
        assert '-msoft-float' not in ours.split() and 'm68k-linux-gnu-gcc' not in ours
        assert 'total .text ours' in out and 'clang' not in out, out


def test_an_unknown_arch_lists_the_known_ones(tmp_path):
    out, err, _ = run_arch(tmp_path, 'riscv', 'gcc-15')
    assert 'm64' in err and 'arm64' in err and 'm68k-68020' in err, err


def test_the_report_has_no_clang_column_for_a_gcc_only_arch_and_ranks_by_gcc():
    """report() over fake per-module sizes: m68k has gcc alone, so `best` is gcc and a module larger than it is worse."""
    ns2 = {'__name__': 'qbbars_under_test', '__file__': os.path.join(os.path.dirname(__file__), 'qbbars.py')}
    import sys as _s
    old = _s.argv; _s.argv = ['qbbars.py', 'm68k-68020', 'Os', '.']
    os.environ.setdefault('QB_TREE', '.')
    try: exec(compile(src, 'qbbars.py', 'exec'), ns2)
    finally: _s.argv = old
    res = [('big.c', {'ours': 120, 'ours_whole': 130, 'gcc': 100, 'gcc_whole': 105}), ('small.c', {'ours': 50, 'ours_whole': 50, 'gcc': 60, 'gcc_whole': 60})]
    lines = ns2['report'](res)
    assert lines[0].startswith('m68k-68020 -Os: 2/2 files with all two')
    assert 'total whole ours 180 gcc 165 sum(best) 165' in lines[2], lines
    assert lines[3].startswith('  +25 whole (  +20 text) big.c ours 120/130 gcc 100/105') and 'clang' not in ' '.join(lines)
    assert lines[-1] == 'worse 1 of 2 sum worse 25', lines


def under_test(arch='m64'):
    """qbbars.py's functions, its argv set as the script reads it."""
    import sys as _s
    ns3 = {'__name__': 'qbbars_under_test', '__file__': os.path.join(os.path.dirname(__file__), 'qbbars.py')}
    old = _s.argv; _s.argv = ['qbbars.py', arch, 'Os', '.']
    os.environ.setdefault('QB_TREE', '.'); os.environ.setdefault('PIN_BIN', '/nonexistent')
    try: exec(compile(src, 'qbbars.py', 'exec'), ns3)
    finally: _s.argv = old
    return ns3


def test_a_failed_module_or_an_empty_run_is_a_failing_exit():
    """m68k read 0/126 with rc 0: a table of nothing is no table. One refused module is a failure too."""
    f = under_test()['exit_code']
    good = ('a.c', {'ours': 1, 'ours_whole': 1, 'gcc': 1, 'gcc_whole': 1, 'clang': 1, 'clang_whole': 1})
    bad = ('b.c', {'ours': None, 'ours_whole': None, 'gcc': 1, 'gcc_whole': 1, 'clang': 1, 'clang_whole': 1})
    assert f([good]) == 0 and f([good, bad]) == 1 and f([bad]) == 1 and f([]) == 1


def test_the_process_exits_nonzero_when_a_module_is_refused(tmp_path):
    tree, dist, pin = tmp_path / 'tree', tmp_path / 'dist', tmp_path / 'pin'
    (tree / 'src/core').mkdir(parents=True); dist.mkdir(exist_ok=True); pin.mkdir()
    (tree / 'src/core/a.c').write_text('int a(int x){return x*3+1;}')
    (dist / 'llrm-cc').write_text('#!/bin/sh\nexit 1\n'); (pin / 'clang').write_text('#!/bin/sh\n' + GCC)
    for p in (dist / 'llrm-cc', pin / 'clang'): p.chmod(0o755)
    env = dict(os.environ, QB_TREE=str(tree), QB_SCRATCH=str(tmp_path), PIN_BIN=str(pin), PATH=stub_make(tmp_path, [('src/core/a.c', '')]))
    done = subprocess.run(['python3', os.path.join(os.path.dirname(__file__), 'qbbars.py'), 'm64', 'Os', str(dist)], capture_output=True, text=True, env=env, cwd=tree)
    assert done.returncode != 0, done.stdout


def test_a_linked_image_that_disagrees_in_sign_with_the_object_sum_is_unresolved():
    """The 126-module object sum is not the product: ours can lose on objects and win linked. The two signs must agree before the table is a verdict."""
    ns3 = under_test()
    res = [('a.c', {'ours': 110, 'ours_whole': 110, 'gcc': 100, 'gcc_whole': 100, 'clang': 105, 'clang_whole': 105})]
    agree = ns3['linked_lines'](res, {'ours': 1100, 'gcc': 1000, 'clang': 1050})
    differ = ns3['linked_lines'](res, {'ours': 900, 'gcc': 1000, 'clang': 1050})
    assert 'UNRESOLVED' not in ' '.join(agree) and 'linked image ours 1100' in agree[0]
    assert 'UNRESOLVED (the two columns disagree in sign)' in differ[1]
    assert 'UNRESOLVED: a linked image is missing for gcc, clang' in ns3['linked_lines'](res, {'ours': 1})[1]


def test_the_headers_say_which_best_they_compare_to():
    """`ours vs best: objects -38552, linked -38336` read as the per-module best but was ours against the lower of the bars' totals (gcc): -30939 against the per-module best. Each line now names its comparison."""
    ns3 = under_test()
    res = [('a.c', {'ours': 110, 'ours_whole': 110, 'gcc': 100, 'gcc_whole': 100, 'clang': 120, 'clang_whole': 120}), ('b.c', {'ours': 100, 'ours_whole': 100, 'gcc': 150, 'gcc_whole': 150, 'clang': 90, 'clang_whole': 90})]
    assert 'best = per-module min(' in ns3['report'](res)[0]
    line = ns3['linked_lines'](res, {'ours': 1100, 'gcc': 1000, 'clang': 1050})[1]
    assert line.startswith('ours vs the lower total (not the per-module best): objects ') and 'ours vs best:' not in line


def test_the_clock_binary_must_link_the_modules_the_bytes_compile():
    """m32-b, 11-30: bytes came from build/hostperf/basic and clocks from a binary linked by another line; neither read the other's set."""
    coverage = under_test()['coverage']
    assert coverage(['a.c', 'b.c'], ['a.c', 'b.c']) == ('clocks cover 2 of 2 modules', '')
    line, bad = coverage(['a.c', 'x.c'], ['a.c', 'b.c'])
    assert line == 'clocks cover 1 of 2 modules' and "only linked ['x.c']" in bad and "only compiled ['b.c']" in bad


def test_a_bar_build_line_without_the_shared_flags_is_named_and_the_override_carries_them():
    """The qbrt rule dropped HOST_CFLAGS, so one module of the linked bar was built on the distro's defaults."""
    ns3 = under_test()
    flags = ['-fomit-frame-pointer', '-fcf-protection=none']
    made = 'gcc -O1 -fomit-frame-pointer -fcf-protection=none -c a.c -o a.o\ngcc -O1 -c qbrt.c -o q.o\nld -o basic a.o q.o\n'
    assert ns3['lines_lacking_flags'](made, flags) == ['gcc -O1 -c qbrt.c -o q.o']
    assert ns3['bar_make_args']('gcc-15', flags) == ['HOST_CC=gcc-15 -fomit-frame-pointer -fcf-protection=none']


def test_the_m68k_bar_says_it_is_module_objects_unlinked():
    ns3 = under_test('m68k-68020')
    assert 'module objects, unlinked' in ns3['report']([('a.c', {'ours': 1, 'ours_whole': 1, 'gcc': 1, 'gcc_whole': 1})])[0]


def test_the_link_line_names_the_sources_of_its_objects_and_a_prebuilt_one_by_its_path():
    """The clock binary's module set is read from the link line of `make -n`: each object mapped to the source a compile line made it from."""
    made = 'cc -c src/a.c -o build/a.o\ncc -c src/b.c -o build/b.o\ncc -o build/basic build/b.o build/a.o lib/prebuilt.o -lm\n'
    assert under_test()['link_sources'](made) == ['lib/prebuilt.o', 'src/a.c', 'src/b.c']


def test_a_table_without_linked_images_says_linked_not_measured_in_its_header(monkeypatch):
    """Until the runner sets QB_LINKED_IMAGES every table must say its linked column is empty, not look complete."""
    res = [('a.c', {'ours': 1, 'ours_whole': 1, 'gcc': 1, 'gcc_whole': 1, 'clang': 1, 'clang_whole': 1})]
    monkeypatch.delenv('QB_LINKED_IMAGES', raising=False)
    assert under_test()['report'](res)[0].endswith('| linked: not measured')
    monkeypatch.setenv('QB_LINKED_IMAGES', 'ours=x')
    assert 'not measured' not in under_test()['report'](res)[0]


def test_a_missing_linked_image_fails_the_run_instead_of_reading_zero_bytes(tmp_path):
    """The real-input run: no image was built, and `linked image ours 0 gcc 0 clang 0` printed with rc 0."""
    tree, dist, pin = tmp_path / 'tree', tmp_path / 'dist', tmp_path / 'pin'
    (tree / 'src/core').mkdir(parents=True); dist.mkdir(exist_ok=True); pin.mkdir()
    (tree / 'src/core/a.c').write_text('int a(int x){return x*3+1;}')
    (dist / 'llrm-cc').write_text('#!/bin/sh\n' + GCC); (pin / 'clang').write_text('#!/bin/sh\n' + GCC)
    for p in (dist / 'llrm-cc', pin / 'clang'): p.chmod(0o755)
    env = dict(os.environ, QB_TREE=str(tree), QB_SCRATCH=str(tmp_path), PIN_BIN=str(pin), PATH=stub_make(tmp_path, [('src/core/a.c', '')]),
               QB_LINKED_IMAGES=f'ours={tmp_path}/none,gcc={tmp_path}/none,clang={tmp_path}/none')
    done = subprocess.run(['python3', os.path.join(os.path.dirname(__file__), 'qbbars.py'), 'm64', 'Os', str(dist)], capture_output=True, text=True, env=env, cwd=tree)
    assert done.returncode != 0 and 'no linked image for' in done.stderr, (done.stdout, done.stderr)


def test_a_trial_cost_over_the_bar_prints_fail_in_the_table_header():
    """COMBINER-OS-TRIAL's bar (comp.c and the aggregate each <= +1.0% compile cost) was enforced by no tier: a synthetic +1.5% on comp.c must say FAIL in the header and in the cost line."""
    qb = under_test()
    times = {'src/core/comp/comp.c': ([101.5, 101.6, 101.4], [100.0, 100.1, 99.9]), 'src/other.c': ([100.0], [100.0])}
    lines, failed = qb['trial_cost'](times, 4.0)
    assert failed and 'FAIL' in lines[0] and 'comp.c +1.5%' in lines[0] and 'spread' in lines[0] and 'load 4' in lines[0], lines
    head = qb['report']([('a.c', {'ours': 1, 'ours_whole': 1, 'gcc': 1, 'gcc_whole': 1, 'clang': 1, 'clang_whole': 1})], note='trial cost FAIL')[0]
    assert head.endswith('trial cost FAIL'), head


def test_a_trial_cost_inside_the_bar_passes_only_unloaded_and_an_unmeasured_one_is_not_a_pass():
    qb = under_test()
    times = {'src/core/comp/comp.c': ([100.5, 100.4, 100.6], [100.0, 100.0, 100.0]), 'b.c': ([100.0], [100.0])}
    lines, failed = qb['trial_cost'](times, 4.0)
    assert not failed and 'PASS' in lines[0], lines
    lines, failed = qb['trial_cost'](times, 45.0)
    assert not failed and 'PASS' not in lines[0] and 'NO VERDICT (load 45 > 30)' in lines[0], "a single loaded run is no pass"
    lines, failed = qb['trial_cost'](None)
    assert 'not measured' in lines[0] and 'PASS' not in lines[0], "a dist whose llc has no switch ran both sides the same: a vacuous pass"


def test_static_instructions_count_a_long_instruction_once(tmp_path):
    """A 10-byte `movel #imm,abs` prints on two objdump lines; counting lines read 3 instructions for a 2-instruction function, so a QB module's 'instrs' column was inflated by every long instruction."""
    c = tmp_path / 'f.c'; o = tmp_path / 'f.o'
    c.write_text('void f(void){*(volatile int*)0x12345678=100000;}')
    subprocess.run(['m68k-linux-gnu-gcc', '-m68020', '-O2', '-c', str(c), '-o', str(o)], check=True)
    ns2 = {'subprocess': subprocess, 're': re}
    exec(re.search(r'def insns\(o,objdump\):.*?\n(?=def one)', src, re.S).group(0), ns2)
    assert ns2['insns'](str(o), 'm68k-linux-gnu-objdump') == 2
