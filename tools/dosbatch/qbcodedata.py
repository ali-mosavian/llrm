"""Code and data of each bench program as linked, from the linker maps: Microsoft's BC with BCOM45.LIB; llrm-qb with
BCOM45.LIB (our compiler, Microsoft's runtime); the llrm runtime in real mode (jwlink); and flat (jwlink, LE
under DOS/32A).

    python tools/dosbatch/qbcodedata.py [--work DIR] [SOURCE.BAS ...]
"""

from __future__ import annotations

import argparse
import re
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))

import dosbatch  # noqa: E402
import qb32  # noqa: E402
import qbbuild  # noqa: E402
import qbruntime  # noqa: E402


def classify(name: str, cls: str) -> str:
    """code, stack, or data (initialised, constants, bss: all that is not code)."""
    if cls.upper().endswith("CODE") or name.upper().endswith("_TEXT"):
        return "code"
    return "stack" if cls.upper() == "STACK" else "data"


def ms_map(path: Path) -> dict[str, int]:
    """Segment sizes of an MS LINK map by kind."""
    totals = {"code": 0, "data": 0, "stack": 0}
    for line in path.read_text(errors="replace").splitlines():
        match = re.match(r"\s*([0-9A-F]{5})H\s+([0-9A-F]{5})H\s+([0-9A-F]{5})H\s+(\S+)\s+(\S+)", line)
        if match:
            totals[classify(match.group(4), match.group(5))] += int(match.group(3), 16)
    return totals


def jw_map(path: Path) -> dict[str, int]:
    """Segment sizes of a jwlink map by kind; its offsets are 4 digits in real mode, 8 in flat."""
    totals = {"code": 0, "data": 0, "stack": 0}
    for line in path.read_text(errors="replace").splitlines():
        match = re.match(r"(\S+)\s+(\S+)\s+\S+\s+[0-9a-f]{4}:[0-9a-f]{4,8}\s+([0-9a-f]{8})\s*$", line)
        if match:
            totals[classify(match.group(1), match.group(2))] += int(match.group(3), 16)
    return totals


def real_mode(work: Path, sources: list[Path]) -> tuple[dict, dict]:
    """The maps of llrm-qb's object linked with BCOM45 by MS LINK, and of the llrm runtime's real-mode link."""
    jobs = []
    for at, source in enumerate(sources):
        obj, *libs = qbbuild.bcom45_objects(source, work)
        jobs.append(dosbatch.Job(f"R{at:03d}", "obj", obj, objects=tuple(libs), map=True, budget_ms=2000))
    dosbatch.run(jobs, work / "ref_run")
    runtime = {qbbuild.REAL: qbbuild.runtime16(work / "real")}
    ours = {}
    for source in sources:
        listing = work / f"{source.stem}.map16"
        qbbuild.one_target(source, work / f"b_{source.stem}", runtime, ("-O2",), qbbuild.REAL, listing=listing)
        ours[source.stem] = jw_map(listing)
    return {source.stem: ms_map(work / "ref_run" / f"{job.stem}.MAP") for source, job in zip(sources, jobs)}, ours


def bc(work: Path, sources: list[Path]) -> dict:
    """What BC.EXE itself makes of each source, linked with BCOM45.LIB: BC and LINK run in DOSBox on the BASIC source."""
    jobs = []
    for at, source in enumerate(sources):
        head = source.read_text(encoding="latin-1").splitlines()[:6]
        data = tuple(source.parent / one for line in head if (m := re.match(r"\s*'\s*data:\s*(.*?)\s*$", line)) for one in m.group(1).split() if not one.startswith("@"))
        huge = any("--huge-arrays" in line for line in head)
        text = source.read_text(encoding="latin-1").upper()
        errors = " /E /X" if "ON ERROR" in text else ""
        jobs.append(dosbatch.Job(f"B{at:03d}", "bas", source, map=True, budget_ms=2000, files=data, switches=("/O /FPi /Ah" if huge else "/O /FPi") + errors))
    dosbatch.run(jobs, work / "bc_run")
    return {source.stem: ms_map(work / "bc_run" / f"{job.stem.upper()}.MAP") for source, job in zip(sources, jobs)}


def flat(work: Path, sources: list[Path]) -> dict:
    runtime = qb32.build(work / "rt32")
    out = {}
    for source in sources:
        obj, exe, listing = work / f"{source.stem}.obj32", work / f"{source.stem}.exe", work / f"{source.stem}.map32"
        if reason := qb32.compile_basic(source, obj):
            raise SystemExit(f"{source}: {reason}")
        dosbatch.link_target(qb32.TARGET, obj, exe, work, listing=listing, runtime=(qb32.START_FILES, []), objects_after=tuple(qb32.closure(obj, runtime)), defines=dosbatch.os_defines(qb32.TARGET, "qb"))
        out[source.stem] = jw_map(listing)
    return out


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--work", type=Path, default=None)
    parser.add_argument("sources", nargs="*", type=Path, help="BASIC sources (the 25 bench programs by default)")
    args = parser.parse_args()
    work = args.work or Path(tempfile.mkdtemp(prefix="qbcodedata-"))
    work.mkdir(parents=True, exist_ok=True)
    sources = args.sources or qbruntime.milestone_sources()
    ref, cand = real_mode(work, sources)
    big = flat(work, sources)
    microsoft = bc(work, sources)
    heads = ("BC+BCOM45", "llrm-qb+BCOM45", "llrm real", "llrm flat")
    print(f"{'program':<13}| " + " | ".join(f"{h:^20}" for h in heads))
    print(f"{'':<13}| " + " | ".join(f"{'code':>6}{'data':>7}{'stack':>7}" for _ in heads))
    for source in sources:
        n = source.stem
        cells = [microsoft[n], ref[n], cand[n], big[n]]
        print(f"{n:<13}| " + " | ".join(f"{c['code']:>6}{c['data']:>7}{c['stack']:>7}" for c in cells))
    return 0


if __name__ == "__main__":
    sys.exit(main())
