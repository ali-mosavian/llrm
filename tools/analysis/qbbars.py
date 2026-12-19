#!/usr/bin/env python3
"""QB_TREE=<QB checkout> qbbars.py ARCH LEVEL DIST (ARCH: m64 m32 arm64 m68k-68000 m68k-68020): per-module bytes (code = every executable section, and whole = code+.rodata*+.data*) of every module the QB product build compiles, ours (DIST/llrm-cc) vs gcc-15 vs the pin's clang (m68k: gcc only).
The module set and each module's own -D/-I/-isystem are read from `make -n -B $QB_MAKE_TARGET` (default build/hostperf/basic, the perf build: no EXEC_COUNT) in QB_TREE; the shared external flags, -march=i486 at m32 and the level are appended for all three."""
import sys,os,re,shlex,subprocess,tempfile,shutil
from concurrent.futures import ThreadPoolExecutor
A,L,D=sys.argv[1:4]; T=os.environ['QB_TREE']; b=os.environ.get('QB_SCRATCH',tempfile.gettempdir())
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'..'))
import qbrow
import stamp
import symbolset
from external_flags import flags as bar_flags, gcc_float  # the one flag set every external bar is built with
# One row per arch. cc: -m/-march words every column gets; gcc: the baseline compiler (gcc 15.2; the distro's plain `gcc` is 13.4);
# gcc_cc: gcc-only words (float mode, excess precision, CPU); clang: the pin's clang target words, None = no clang bar; llc: the
# sysroot: the env var naming the target's glibc root (QB is a hosted program: arm64-glibc, not the freestanding arm64-linux row); llrm-*-llc in DIST that LLRM_LLC names, None = the one beside llrm-cc; std: gcc's dialect.
ARCHES={
 'm64':{'tgt':'x86_64-linux','family':'x86','cc':['-m64'],'reloc':('-fPIE',),'gcc':'gcc-15','gcc_cc':[],'extra':[],'clang':[],'llc':'llrm-llc','std':'c2x'},
 # ours is a 486 (no SSE): a bar left at the distro's i686 default builds SSE. A QB module's constexpr doubles do not compile for gcc -m32 under x87 excess precision.
 'm32':{'tgt':'x86_32-linux','family':'x86','cc':['-m32','-march=i486'],'reloc':('-fno-pic','-fno-pie'),'gcc':'gcc-15','gcc_cc':['-fexcess-precision=fast'],'extra':['-isystem','/usr/include/x86_64-linux-gnu'],'clang':[],'llc':'llrm-llc','std':'c2x'},
 'arm64':{'tgt':'arm64-glibc','sysroot':'LLRM_ARM64_SYSROOT','family':'arm64','cc':[],'reloc':('-fPIE',),'gcc':'aarch64-linux-gnu-gcc-15','gcc_cc':[],'extra':[],'clang':['--target=aarch64-linux-gnu'],'llc':'llrm-arm64-llc','std':'c2x'},
}
for cpu in ('68000','68020'):  # gcc-only bar: no clang for m68k
    ARCHES['m68k-'+cpu]={'tgt':'m68k-'+cpu,'family':'none','cc':[],'reloc':(),'gcc':'m68k-linux-gnu-gcc','objdump':'m68k-linux-gnu-objdump','gcc_cc':[f'-m{cpu}',*gcc_float('m68k')],'extra':[],'clang':None,'llc':None,'std':'gnu2x',
        'label':'module objects, unlinked; gcc -msoft-float'+('; its 68020 float returns are in d0/d1, ours in fp0 (by design): return-site bytes differ' if cpu=='68020' else '')}
if A not in ARCHES: sys.exit(f'qbbars: ARCH is one of {", ".join(ARCHES)}')
R=ARCHES[A]; tgt=R['tgt']
SYSROOT=os.environ.get(R['sysroot']) if R.get('sysroot') else None
if R.get('sysroot') and not SYSROOT: sys.exit(f"qbbars: set {R['sysroot']} to the unpacked {A} cross packages (usr/aarch64-linux-gnu/include under it; / for a system install)")
GCC=os.environ.get('QB_GCC',R['gcc'])
if R['clang'] is None: CLANG=None
else:
    PIN_BIN=(os.environ.get('PIN_BIN_'+A.upper()) or os.environ.get('PIN_BIN')) or sys.exit(f'qbbars: set PIN_BIN to the pin build bin directory (clang; PIN_BIN_{A.upper()} for a pin built for {A})')
    CLANG=os.path.join(PIN_BIN,'clang')
def gcc_major():
    try: return int(subprocess.run([GCC,'-dumpversion'],capture_output=True,text=True).stdout.split('.')[0])
    except (ValueError,OSError): return None
BASE=[f'-{L}',*R['cc'],*R['extra'],'-fno-unwind-tables','-w']
CF=['-std=c23',*BASE,*bar_flags(R['family'],R['reloc'])]
GCC_CF=[f"-std={R['std']}",'-D__cdecl=',*R['gcc_cc'],*BASE,*bar_flags(R['family'],R['reloc'],gcc_major())]
def product_modules():
    """(source, its own -D/-I/-isystem tokens) of every compile in the product's build, from `make -n -B`."""
    made=subprocess.run(['make','-n','-B',os.environ.get('QB_MAKE_TARGET','build/hostperf/basic')],cwd=T,capture_output=True,text=True).stdout
    mods=[]
    for line in made.splitlines():
        try: toks=shlex.split(line)
        except ValueError: continue
        if '-c' not in toks[:-1]: continue
        keep,i=[],1
        while i<len(toks):
            if toks[i] in ('-isystem','-I') and i+1<len(toks): keep+=toks[i:i+2]; i+=2; continue
            if toks[i].startswith(('-D','-I','-isystem')): keep.append(toks[i])
            i+=1
        mods.append((toks[toks.index('-c')+1],keep))
    return mods
def clang_headers():
    """The arm64-glibc row's header order for the pin's clang, as targets.toml has it: no host headers (x86 glibc), clang's own, the cross glibc last (`-idirafter`) so a project's `-isystem` dir wins: a plain `-isystem` glibc put its error.h ahead of the project's and qbrt.c read as refused (b_inonerr undeclared)."""
    if not SYSROOT: return []
    res=subprocess.run([CLANG,'-print-resource-dir'],capture_output=True,text=True).stdout.strip()
    return ['-nostdinc','-isystem',res+'/include','-idirafter',SYSROOT+'/usr/aarch64-linux-gnu/include']
BARS=('gcc','clang') if CLANG else ('gcc',)
def sizes(o,prefixes):
    r=subprocess.run(['size','-A',o],capture_output=True,text=True).stdout
    return sum(int(l.split()[1]) for l in r.splitlines() if l.split() and any(l.split()[0]==p or l.split()[0].startswith(p+'.') for p in prefixes))
def executable(o):
    """Bytes of every section the object marks executable (SHF_EXECINSTR): .text, .text.* (unlikely, startup, hot, exit), .init, .fini and any named one, the same on every side. A name prefix misses a section a compiler puts code in under another name."""
    r=subprocess.run(['readelf','-SW',o],capture_output=True,text=True).stdout
    total=0
    for l in r.splitlines():
        m=re.match(r'\s*\[\s*\d+\]\s+(\S+)\s+\S+\s+\S+\s+\S+\s+([0-9a-f]+)\s+\S+\s+(\S*)',l)
        if m and 'X' in m.group(3): total+=int(m.group(2),16)
    return total
def text(o): return executable(o)
def whole(o):
    """The executable sections plus the tables in .rodata*/.data* (no .bss): ours puts jump tables in .data, gcc and clang in .rodata, so code alone mis-ranks."""
    return executable(o)+sizes(o,('.rodata','.data'))
def insns(o,objdump):
    """Static instructions in the object's executable sections (not executed ones): the lines of `objdump -d` that carry a mnemonic; a long instruction's extra words print on lines without one."""
    n=0
    for l in subprocess.run([objdump,'-d',o],capture_output=True,text=True).stdout.splitlines():
        f=l.split('\t')
        if len(f)>=3 and re.fullmatch(r'\s*[0-9a-f]+:',f[0]) and f[2].strip(): n+=1
    return n
SYMDIFF={}  # source -> why its columns are not summed: a column built from an object that lost (or gained) a global function reads as failed
def one(mod):
    f,own=mod
    out={}
    t=tempfile.mkdtemp(dir=b)
    try:
        ours_env=dict(os.environ,LLRM_CC_TARGET=tgt)
        if R['llc']: ours_env['LLRM_LLC']=f"{D}/{R['llc']}"
        made_objs={}
        cmds=[('ours',[f'{D}/llrm-cc',*own,*CF,'-c',f,'-o',f'{t}/o.o'],ours_env),('gcc',[GCC,*own,*GCC_CF,'-c',f,'-o',f'{t}/g.o'],os.environ)]
        if CLANG: cmds.append(('clang',[CLANG,*R['clang'],*clang_headers(),*own,*CF,'-c',f,'-o',f'{t}/c.o'],os.environ))
        for v,cmd,env in cmds:
            r=subprocess.run(cmd,cwd=T,env=env,capture_output=True)
            o=cmd[-1]
            made=r.returncode==0 and os.path.exists(o)
            out[v]=text(o) if made else None; out[v+'_whole']=whole(o) if made else None
            if R.get('objdump'): out[v+'_insns']=insns(o,R['objdump']) if made else None
            if made: made_objs[v]=o
        for v,o in made_objs.items():
            missing,extra=symbolset.differs(o,made_objs['ours']) if v!='ours' and 'ours' in made_objs else ([],[])
            if missing or extra:
                SYMDIFF[f]=symbolset.message(f'ours vs {v}',missing,extra)
                out={k:None for k in out}
                break
    finally: shutil.rmtree(t,ignore_errors=True)
    return f,out
def best(o,k=''): return min(o[v+k] for v in BARS)
def report(res,note=''):
    """The report lines for per-module results [(file, {column: bytes})]: totals per column, the worst modules, the worse count."""
    ok=[(n,o) for n,o in res if all(v is not None for v in o.values())]
    cols=('ours',*BARS)
    lines=[f'{A} -{L}: {len(ok)}/{len(res)} files with all {('one','two','three')[len(cols)-1]}; failed: {[n for n,o in res if not all(v is not None for v in o.values())]}'+f" | best = per-module min({', '.join(BARS)})"+(f" | bar: {R['label']}" if R.get('label') else '')+('' if os.environ.get('QB_LINKED_IMAGES') else ' | linked: not measured')+(f' | {note}' if note else '')]
    lines+=[f'{m} ({n})' for n,m in sorted(SYMDIFF.items())]  # reported, never summed
    rows=sorted(((o['ours_whole']-best(o,'_whole'),n,o) for n,o in ok),reverse=True)
    for k,label in (('','.text'),('_whole','whole')):
        lines.append(f'total {label} '+' '.join(f'{c} {sum(o[c+k] for _,o in ok)}' for c in cols)+f' sum(best) {sum(best(o,k) for _,o in ok)}')
    for d,n,o in rows[:14]:
        lines.append(f'{d:+5d} whole ({o["ours"]-best(o):+5d} text) {n} '+' '.join(f'{c} {o[c]}/{o[c+"_whole"]}' for c in cols)+'  (text/whole)')
    lines.append(f'worse {sum(1 for d,_,_ in rows if d>0)} of {len(rows)} sum worse {sum(d for d,_,_ in rows if d>0)}')
    return lines
TRIAL_BAR=1.0  # COMBINER-OS-TRIAL: the trial's compile cost, comp.c and the aggregate each, in percent over the same build with LLRM_NO_COMBINER_TRIAL
TRIAL_SWITCH='LLRM_NO_COMBINER_TRIAL'
TRIAL_LOAD=30  # CPU time of a compile moves with the host's load above this: no PASS from a loaded run
TRIAL_REPS=3  # comp.c is timed this often per side (the spread is printed); every other module once
def median(xs): xs=sorted(xs); return xs[len(xs)//2]
def trial_cost(times,load=0.0):
    """(lines, failed) for {source: ([cpu s with the trial per rep], [cpu s without])}: comp.c and the aggregate against TRIAL_BAR, the load and comp.c's spread beside them. None: the dist's llc has no switch, so both
    sides would be one build, and a pass read off it would be vacuous. Over the bar is FAIL; under it is PASS only at a load of TRIAL_LOAD or less, else no verdict."""
    if times is None: return [f'combiner trial cost: not measured (the dist\'s llc has no {TRIAL_SWITCH}); no bar checked'],False
    pct=lambda a,b: (a/b-1)*100 if b else 0.0
    comp=[v for k,v in times.items() if k.endswith('comp/comp.c')]
    c=pct(median(comp[0][0]),median(comp[0][1])) if comp else None
    spread=max((max(xs)-min(xs))/median(xs)*100 for xs in comp[0] if median(xs)) if comp else 0.0
    agg=pct(sum(median(a) for a,_ in times.values()),sum(median(b) for _,b in times.values()))
    failed=agg>TRIAL_BAR or (c is not None and c>TRIAL_BAR)
    verdict='FAIL' if failed else ('PASS' if load<=TRIAL_LOAD else f'NO VERDICT (load {load:.0f} > {TRIAL_LOAD})')
    return [f'combiner trial cost {verdict} (bar +{TRIAL_BAR:.1f}%): '+(f'comp.c {c:+.1f}% (spread {spread:.1f}% over {len(comp[0][0])} reps), ' if c is not None else 'comp.c not in the module set, ')+f'aggregate {agg:+.1f}%, with/without {TRIAL_SWITCH}, load {load:.0f}'],failed
def trial_times(mods):
    """{source: ([cpu s with the trial per rep], [without])} of the ours compile of each module, run one at a time (CPU time of the child); None when the dist's llc does not know TRIAL_SWITCH."""
    import resource
    llc=f"{D}/{R['llc']}" if R['llc'] else None
    if llc and TRIAL_SWITCH.encode() not in open(llc,'rb').read(): return None
    def cpu(f,own,off):
        env=dict(os.environ,LLRM_CC_TARGET=tgt,**({TRIAL_SWITCH:'1'} if off else {}))
        if R['llc']: env['LLRM_LLC']=llc
        t=tempfile.mkdtemp(dir=b)
        try:
            before=resource.getrusage(resource.RUSAGE_CHILDREN); subprocess.run([f'{D}/llrm-cc',*own,*CF,'-c',f,'-o',f'{t}/o.o'],cwd=T,env=env,capture_output=True); after=resource.getrusage(resource.RUSAGE_CHILDREN)
        finally: shutil.rmtree(t,ignore_errors=True)
        return after.ru_utime+after.ru_stime-before.ru_utime-before.ru_stime
    out={}
    for f,own in mods:
        reps=TRIAL_REPS if f.endswith('comp/comp.c') else 1
        out[f]=([cpu(f,own,False) for _ in range(reps)],[cpu(f,own,True) for _ in range(reps)])
    return out
def exit_code(res):
    """1 unless at least one module was measured and every module has every column: a refused module or an empty run (m68k read 0/126 with rc 0) is a failure, not a smaller table."""
    return 0 if res and all(all(v is not None for v in o.values()) for _,o in res) else 1
def sign(n): return (n>0)-(n<0)
def linked_lines(res,images):
    """The linked-image column beside the module-object sum. `images` {column: executable bytes of its linked image}. Ours against the best bar is read twice, on the object sum and on the linked images; when the two signs disagree the verdict is unresolved (the module sum is not the product)."""
    ok=[o for _,o in res if all(v is not None for v in o.values())]
    obj={c:sum(o[c] for o in ok) for c in ('ours',*BARS)}
    lines=['linked image '+' '.join(f'{c} {images[c]}' for c in ('ours',*BARS) if c in images)+' | objects '+' '.join(f'{c} {obj[c]}' for c in obj)]
    if all(c in images for c in ('ours',*BARS)):
        o_obj=obj['ours']-min(obj[c] for c in BARS); o_img=images['ours']-min(images[c] for c in BARS)
        lines.append(f'ours vs the lower total (not the per-module best): objects {o_obj:+d}, linked {o_img:+d}'+(': UNRESOLVED (the two columns disagree in sign)' if sign(o_obj)!=sign(o_img) else ''))
    else: lines.append('UNRESOLVED: a linked image is missing for '+', '.join(c for c in ('ours',*BARS) if c not in images))
    return lines
def coverage(linked,compiled):
    """(line, failure): `clocks cover N of M modules`, and why the sets are not one: a linked-only or compiled-only source reads a different program."""
    only_linked,only_compiled=sorted(set(linked)-set(compiled)),sorted(set(compiled)-set(linked))
    line=f'clocks cover {len(set(linked)&set(compiled))} of {len(set(compiled))} modules'
    bad=f'the clock binary links {len(linked)} sources, the byte set compiles {len(compiled)}: only linked {only_linked[:5]}, only compiled {only_compiled[:5]}' if only_linked or only_compiled else ''
    return line,bad
def link_sources(made):
    """The sources whose objects the link line of a `make -n` text names: the link line is the one with objects and no -c, each object mapped back to the source that a compile line (`-c SRC -o OBJ`) made it from. An object no compile line makes (a prebuilt one) is named by its own path."""
    source_of,linked=dict(),[]
    for line in made.splitlines():
        try: toks=shlex.split(line)
        except ValueError: continue
        if '-c' in toks[:-1] and '-o' in toks[:-1]: source_of[toks[toks.index('-o')+1]]=toks[toks.index('-c')+1]
        elif '-o' in toks[:-1] and any(t.endswith('.o') for t in toks): linked+=[t for t in toks if t.endswith('.o')]
    return sorted({source_of.get(o,o) for o in linked})
def lines_lacking_flags(made,flags):
    """The compile lines of a bar build (`make -n` text) that lack any shared external flag: the qbrt rule dropped HOST_CFLAGS, so one module of the bar was built on the distro's defaults."""
    out=[]
    for line in made.splitlines():
        try: toks=shlex.split(line)
        except ValueError: continue
        if '-c' in toks[:-1] and not set(flags)<=set(toks): out.append(line)
    return out
def bar_make_args(cc,flags):
    """The make-variable override that gives every compile line of a bar build the flags, whatever rule built it (a command-line variable beats the Makefile's)."""
    return [f'HOST_CC={cc} '+' '.join(flags)]
if __name__=='__main__':
    mods=product_modules()
    stamp.require_named(D)  # DIST is the commit LLRM_EXPECT_SHA names, built clean
    qbrow.require_hosted(f'{D}/llrm-cc',tgt,{'LLRM_LLC':f"{D}/{R['llc']}"} if R['llc'] else {})
    if not mods: sys.exit('qbbars: `make -n -B` named no compile in '+T)
    with ThreadPoolExecutor(6) as ex: res=list(ex.map(one,mods))
    cost,cost_failed=trial_cost(trial_times(mods),os.getloadavg()[0]) if os.environ.get('QB_TRIAL_COST') else ([],False)
    print('\n'.join(report(res,'trial cost FAIL' if cost_failed else '')+cost))
    rc=exit_code(res) or int(cost_failed)
    linked=None
    if os.environ.get('QB_LINK_SET'): linked=[l.strip() for l in open(os.environ['QB_LINK_SET']) if l.strip()]
    elif os.environ.get('QB_LINK_TARGET'): linked=link_sources(subprocess.run(['make','-n','-B',os.environ['QB_LINK_TARGET']],cwd=T,capture_output=True,text=True).stdout)
    if linked is not None:
        line,bad=coverage(linked,[f for f,_ in mods]); print(line)
        if bad: print('qbbars: '+bad,file=sys.stderr); rc=1
    if os.environ.get('QB_LINKED_IMAGES'):
        paths=dict(kv.split('=',1) for kv in os.environ['QB_LINKED_IMAGES'].split(','))
        missing=sorted(k for k,v in paths.items() if not os.path.isfile(v))
        if missing: sys.exit(f"qbbars: no linked image for {', '.join(missing)} ({', '.join(paths[k] for k in missing)}): a missing image read as 0 bytes")
        images={k:executable(v) for k,v in paths.items()}
        print('\n'.join(linked_lines(res,images)))
    if os.environ.get('QB_CLOCK_MAKE_TARGET'):
        want=bar_flags(R['family'],R['reloc'],gcc_major())
        made=subprocess.run(['make','-n','-B',os.environ['QB_CLOCK_MAKE_TARGET'],*bar_make_args(GCC,want)],cwd=T,capture_output=True,text=True).stdout
        lacking=lines_lacking_flags(made,want)
        if lacking: print(f'qbbars: {len(lacking)} compile lines of {os.environ["QB_CLOCK_MAKE_TARGET"]} lack the shared external flags, e.g. {lacking[0][:200]}',file=sys.stderr); rc=1
    import json
    if os.environ.get('QBJSON'): json.dump({n:o for n,o in res},open(os.environ['QBJSON'],'w'))
    sys.exit(rc)
