#!/usr/bin/env python3
"""The root run's preflight: its tool variables are set and exist, and `LLRM_LLC` was built from this tree.

    tools/root_env.py [--build] [--head SHA]

Every failure is one `environment fault:` line (the prefix the tests and the runner read as "not a code failure"); exit 2 if any, else `root_env: ok`.
`--build` first runs `cargo build --workspace --bins`: the llcs a root test shells out to are not rebuilt by `cargo test`, and a stale one
gave 9 red tests that all passed fresh (m64-b 6, m32-b 3). The stamp is read by tools/stamp.py, the one reader.
"""
from __future__ import annotations

import argparse
import os
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import parity_smoke  # noqa: E402
import stamp  # noqa: E402

# The tools the root tests need besides the tree's own binaries (a variable naming a file or directory that must exist).
REQUIRED = ("LLRM_PIN_CLANG", "LLRM_CLANG_M16", "LLRM_CLANG_M68K", "LLRM_CLANG_WASM", "LLRM_ARM64_SYSROOT", "GCC_M68K", "LLRM_BORLAND_INC")


def faults(env: dict[str, str], head: str, read_stamp=stamp.check) -> list[str]:
    """One line per fault: a required variable unset or naming nothing, and an LLRM_LLC missing, unstamped or built from another commit."""
    prefix = parity_smoke.env_fault_prefix()
    found = []
    for name in REQUIRED:
        value = env.get(name)
        if not value:
            found.append(f"{prefix} {name} is unset")
        elif not Path(value).exists():
            found.append(f"{prefix} {name}={value} does not exist")
    llc = env.get("LLRM_LLC")
    if not llc:
        found.append(f"{prefix} LLRM_LLC is unset")
    elif not Path(llc).is_file():
        found.append(f"{prefix} LLRM_LLC={llc} does not exist: run `cargo build --workspace --bins`")
    else:
        try:
            read_stamp(llc, expect_sha=head)
        except SystemExit as why:
            found.append(f"{prefix} LLRM_LLC: {why}: run `cargo build --workspace --bins`")
    return found


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--build", action="store_true")
    parser.add_argument("--head", help="the commit LLRM_LLC must be built from (default: HEAD of the current tree)")
    args = parser.parse_args(argv)
    if args.build:
        built = subprocess.run(["cargo", "build", "--workspace", "--bins", "-q"])
        if built.returncode:
            print(f"root_env: cargo build --workspace --bins failed (exit {built.returncode})")
            return 1
    head = args.head or subprocess.run(["git", "rev-parse", "--short=10", "HEAD"], capture_output=True, text=True, check=True).stdout.strip()
    found = faults(dict(os.environ), head)
    print("\n".join(found) if found else "root_env: ok")
    return 2 if found else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
