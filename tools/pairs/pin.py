#!/usr/bin/env python3
"""The one way a script runs the pin's `opt` or `llc` on llrm's IR.

    pin.py opt -m 32 --passes 'default<O2>' FILE.ll      # prints `target: ...`, then opt's output
    pin.py llc -m 32 FILE.ll

A module from llrm's dumps names no triple, CPU or features, so the pin's tools take the host's (x86-64, SSE): another inliner and TTI cost
model, another SLP, another datalayout (w-4 and w-5 each took numbers that way). Every run here is given a `Target` (`target("m32")`,
read from the target description: triple, CPU and datalayout; features and `optsize` stated here) and refuses without one; the module is
written to carry it (triple, datalayout where it has none, `target-cpu`, `target-features` and `optsize` on every function) and the
`target:` line says what was run. A number taken without the line is not quoted.
"""
from __future__ import annotations

import os
import re
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

HERE = Path(__file__).resolve().parent
# Where `ld` places the code of an ELF object linked against the pin's stub (the stub sits below it): any address above the stub.
LINK_TEXT_BASE = 1 << 16
sys.path.insert(0, str(HERE.parent))
import targetdesc  # noqa: E402
sys.path.insert(0, str(HERE))
import irguard  # noqa: E402

PINNED_BIN = Path(os.environ.get("LLVM_BIN") or Path.home() / "scratch/llvm-build/bin")  # LLVM d1106deb71cc
FEATURES = {"x86": "-sse,-sse2,-mmx"}  # what an i486 has not: stated, so no default of the tool's can add it
CPU_FEATURES = {"x86-64": "+sse,+sse2,+mmx"}  # what the x86-64 baseline has: floats go through SSE, as clang's do


class Refused(Exception):
    """A run asked for with no target, or a target missing a field."""


@dataclass(frozen=True)
class Target:
    triple: str
    cpu: str
    datalayout: str
    features: str
    optsize: bool = False
    c_convention: int = 0  # MIR's number for what LLVM's C convention is on the triple

    def __post_init__(self):
        for field in ("triple", "cpu", "datalayout", "features"):
            if not getattr(self, field):
                raise Refused(f"target has no {field}")


def target(mode: str, optsize: bool = False) -> Target:
    """llrm's `m<mode>` as the pin's tools are told it: the target description's triple, CPU and datalayout."""
    found = targetdesc.targets().get(mode)
    if found is None:
        raise Refused(f"no target `{mode}` in the target description: {sorted(targetdesc.targets())}")
    arch = found.get("tti", "X86").lower()
    features = CPU_FEATURES.get(found["llvm_cpu"]) or FEATURES.get(arch, "")
    return Target(found["llvm_triple"], found["llvm_cpu"], found["datalayout"], features, optsize, targetdesc.c_convention(mode))


def header(of: Target) -> str:
    return f"target: triple={of.triple} cpu={of.cpu} features={of.features} datalayout={of.datalayout} optsize={str(of.optsize).lower()}"


def stack_alignment(of: Target) -> int | None:
    """The stack alignment in bytes the target's datalayout states (`S32` is 4)."""
    found = re.search(r"-S(\d+)\b", "-" + of.datalayout)
    return int(found.group(1)) // 8 if found else None


def _with_stack_alignment(text: str, of: Target) -> str:
    """The module told our target's stack alignment (`override-stack-alignment`, as clang's -mstack-alignment): the pin takes 16 from a
    Linux triple whatever the datalayout says, and with 16 it keeps a reserved call frame where, at 4, it pushes (pair csr, 2026-10-25:
    push + add esp counted 197 + 206 against the pin's 71 + 146, none of it ours to fix)."""
    align = stack_alignment(of)
    if align is None or "override-stack-alignment" in text:
        return text
    node = f'!9999 = !{{i32 1, !"override-stack-alignment", i32 {align}}}'
    flags = re.search(r"^!llvm\.module\.flags = !\{([^}]*)\}$", text, re.M)
    if flags:
        joined = flags.group(1).strip()
        text = text.replace(flags.group(0), "!llvm.module.flags = !{" + (joined + ", " if joined else "") + "!9999}", 1)
        return text + "\n" + node + "\n"
    return text + "\n!llvm.module.flags = !{!9999}\n" + node + "\n"


def retarget(text: str, of: Target) -> str:
    """`text` with the target written into the module: the triple, the datalayout when it has none, and one attribute group on every
    function; a module that already names a triple or a layout keeps its own (it is the claim the dump made). llrm's own words
    (`threeway`, `sysvcc`, `declare internal`) are written in the dialect LLVM reads first."""
    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "difftest"))
    from difftest import normalise  # noqa: PLC0415 (difftest guards its environment on import)

    text = normalise(text)
    if not re.search(r"^target datalayout", text, re.M):
        text = f'target datalayout = "{of.datalayout}"\n{text}'
    if not re.search(r"^target triple", text, re.M):
        text = re.sub(r"^(target datalayout = .*)$", rf'\1\ntarget triple = "{of.triple}"', text, count=1, flags=re.M)
    text = re.sub(r"^(define [^\n]*?)(?: llrm-[a-z][a-z-]*)+( \{)$", r"\1\2", text, flags=re.M)  # our words; the pin's parser stops at them
    text = re.sub(r"^(define [^\n]*?) \{$", r"\1 #9999 {", text, flags=re.M)
    # An intrinsic lives in address space 0 in LLVM; ours declares and calls it in the code space (m16 `addrspace(1)` after the
    # parameters of a declare and after `call cc N`). A pointer parameter in that space stays.
    text = re.sub(r"^(declare [^\n]*@llvm\.[^\n]*?\)) addrspace\(1\)(?= [a-z]|$)", r"\1", text, flags=re.M)
    text = re.sub(r"^(\s+(?:%\S+ = )?(?:(?:tail|musttail|notail) )?call(?: cc \d+)?) addrspace\(1\)( [^\n]*@llvm\.)", r"\1\2", text, flags=re.M)
    text = _with_stack_alignment(text, of)
    # A dump's own groups carry clang's `target-cpu` (pentium4 for -m32): one CPU per module, or which of two groups wins is LLVM's merge.
    text = re.sub(r' ?"(?:target-cpu|target-features|tune-cpu)"="[^"]*"', "", text)
    group = f'"target-cpu"="{of.cpu}" "target-features"="{of.features}"' + (" optsize" if of.optsize else "")
    return text + f"\nattributes #9999 = {{ {group} }}\n"


def _tool(name: str, bin_dir: Path | None) -> str:
    return str((bin_dir or PINNED_BIN) / name)


def _need(of) -> Target:
    if not isinstance(of, Target):
        raise Refused("the pin's tools run only with an explicit Target: pin.target('m32')")
    return of


def opt(passes: str, text: str, of: Target | None = None, extra: list[str] | None = None, bin_dir: Path | None = None) -> subprocess.CompletedProcess:
    """`opt -passes=PASSES -S` over `text` retargeted to `of`; `stdout` starts with the `target:` line as a comment."""
    of = _need(of)
    done = subprocess.run([_tool("opt", bin_dir), f"-passes={passes}", "-S", *(extra or []), "-"], input=retarget(text, of), capture_output=True, text=True)
    done.stdout = f"; {header(of)}\n; optimised: {passes}\n" + done.stdout
    return done


def backend_ir(dump: Path) -> Path | None:
    """The `switchconv` stage of a `--dump`, whatever number the pipeline gives it. Not the last stage: `globaldce` and `constmerge` follow, and the backend reads `constmerge`. Same pin counts on both (QB m32/m64 O2, 126 modules, 2026-12-06)."""
    found = sorted(dump.glob("*-switchconv.ll"))
    return found[-1] if found else None


def refuse_numbered_cc(text: str, of: Target) -> None:
    """The one place a script that runs the pin's llc itself asks first. `retarget` drops every number, so the pin compiles C's
    convention: right for the number that is C's on `of`, wrong for any other."""
    if bad := [one for one in irguard.numeric_cc(text) if int(one[1]) != of.c_convention]:
        raise Refused(f"the pin's llc reads cc {bad[0][1]} as the C convention: {len(bad)} functions on a numbered cc (first: {bad[0][0]}); use the pin's own clang IR, or rewrite the cc on both sides")


def llc(args: list[str], text: str, of: Target | None = None, bin_dir: Path | None = None) -> subprocess.CompletedProcess:
    """`llc` over `text` retargeted to `of`, told `-mtriple`, `-mcpu` and `-mattr` besides."""
    of = _need(of)
    if of.triple.startswith(("x86_64", "aarch64")) and (missing := irguard.missing_dso_local(text)):
        raise Refused(f"the pin's llc is PIC on this IR and ours is not: {len(missing)} symbols without dso_local (first: {missing[0]}); add dso_local before a same-IR compare")
    refuse_numbered_cc(text, of)
    cmd = [_tool("llc", bin_dir), f"-mtriple={of.triple}", f"-mcpu={of.cpu}", f"-mattr={of.features}", *args, "-"]
    done = subprocess.run(cmd, input=retarget(text, of), capture_output=True, text=True)
    done.stdout = f"; {header(of)}\n" + done.stdout
    return done


def main(argv: list[str]) -> int:
    if len(argv) < 2 or argv[0] not in ("opt", "llc") or "-m" not in argv:
        print(__doc__)
        return 2
    mode = "m" + argv[argv.index("-m") + 1]
    of = target(mode, optsize="--optsize" in argv)
    path = argv[-1]
    passes = argv[argv.index("--passes") + 1] if "--passes" in argv else "default<O2>"
    text = Path(path).read_text()
    done = opt(passes, text, of) if argv[0] == "opt" else llc(["-O2", "-filetype=asm", "-o", "-"], text, of)
    sys.stdout.write(done.stdout)
    sys.stderr.write(done.stderr)
    return done.returncode


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
