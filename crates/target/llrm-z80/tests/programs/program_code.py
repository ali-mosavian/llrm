#!/usr/bin/env python3
"""The code bytes of a program and of the runtime routines it reaches: program_code.py P.s OUT.

The object alone hides the price of a call: a multiply taken from `__mulsi3` into the loop grows the object and drops
the routine. The soft-float library is not counted. OUT holds one number."""
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "kernels")]
import measure  # noqa: E402
import run  # noqa: E402


def program_code(source, runtime=run.RUNTIME):
    text = Path(source).read_text()
    with tempfile.TemporaryDirectory(prefix="z80-code-") as scratch:
        work = Path(scratch)
        for stem, code in (("p", text), ("rt", Path(runtime).read_text())):
            (work / f"{stem}.s").write_text(code)
            done = run.sh(["sdasz80", "-g", "-o", f"{stem}.rel", f"{stem}.s"], work)
            if done.returncode:
                raise SystemExit(f"program_code: {done.stderr or done.stdout}")
        run.sh(["sdldz80", "-i", "-m", "-b", "_CODE=0x100", "x.ihx", "p.rel", "rt.rel"], work)
        graph = measure.runtime_calls(str(runtime))
        return measure.code_size(work / "p.rel") + measure.runtime_bytes(work, graph, text, set(graph))


if __name__ == "__main__":
    source, out = sys.argv[1:]
    Path(out).write_text(f"{program_code(source)}\n")
