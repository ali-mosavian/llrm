"""Executed instructions per symbol of an aarch64 guest, from qemu's exec trace.

guestprof.py OUT EXE [ARGS...]: writes OUT only when complete; refuses (exit 2, reason on stderr)
when the guest fails or the trace has no instructions. OUT is written via a temporary file and
renamed, so a reader never sees a half-written table.
"""
import collections
import os
import subprocess
import sys
import threading
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from runsweep import GUEST_ENV  # noqa: E402



class Refused(Exception):
    pass


def profile(exe, args, launcher="qemu-aarch64", timeout=3000):
    """Counts the trace as it streams: a long run's trace is far larger than memory."""
    cmd = [launcher, "-one-insn-per-tb", "-d", "exec,nochain", "-D", "/dev/stderr", exe, *args]
    try:
        run = subprocess.Popen(cmd, env=GUEST_ENV, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    except FileNotFoundError as e:
        raise Refused(f"cannot launch: {e}")
    timer = threading.Timer(timeout, run.kill)
    timer.start()
    counts = collections.Counter()
    try:
        for line in run.stderr:
            if line.startswith(b"Trace "):
                counts[line.rsplit(None, 1)[-1]] += 1
        returncode = run.wait()
    finally:
        timed_out = not timer.is_alive()
        timer.cancel()
    if timed_out:
        raise Refused(f"guest timed out after {timeout}s")
    if returncode != 0:
        raise Refused(f"guest exited {returncode}")
    if not counts:
        raise Refused("trace held no instructions")
    return counts


def write(out, counts):
    tmp = f"{out}.tmp{os.getpid()}"
    with open(tmp, "w") as f:
        for key, n in counts.most_common():
            f.write(f"{n} {key.decode(errors='replace')}\n")
    os.replace(tmp, out)


def main(argv):
    out, exe, *args = argv
    try:
        write(out, profile(exe, args))
    except Refused as e:
        print(f"guestprof: refused {exe}: {e}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
