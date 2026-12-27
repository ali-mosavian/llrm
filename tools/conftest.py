"""The landing runner's own settings (runner.env) must not reach the tools' tests: the batch ran them under LAND_FAST=1 and BATCH_CAP, which changed what four tests of
parity_squash.py assert, and #5681 was refused at the tool-tests stage for a test that passes in a plain shell."""

import os
import shutil
from pathlib import Path

import pytest

RUNNER_ENV = (
    "HEAD_MIN_AGE",
    "ALONE_JOBS",
    "ALONE_CAP",
    "LAND_SKIP_LINK",
    "LAND_SKIP_ALONE",
    "LAND_SKIP_RESCAN",
    "LAND_FAST",
    "LAND_FAST_TESTS",
    "BATCH_MAX_SECONDS",
    "HEAD_RED_HOURS",
    "OVERLAP_MAX_LOAD",
    "PRIORITY",
    "WAITS",
    "BATCH_CAP",
    "LLRM_OW",  # runner.env: the Watcom tree and the measure ref; ab_env refuses both as pipeline switches
    "LLRM_MEASURE_REF",
    "BUILDSLOT_LANDING",  # parity_squash runs the whole batch inside buildslot.landing(); its tool tests inherit it
)

# and every key runner.env set (runner_env_load lists them in RUNNER_ENV_KEYS): GRACE=0 reached test-build-queue.sh, which no name above covered
# except the tool variables (tool_env.TOOL_VARS): they are the machine's, not the runner's settings, and a test that needs a clang reads them
import tool_env  # noqa: E402

for name in (*RUNNER_ENV, *os.environ.get("RUNNER_ENV_KEYS", "").split(), "RUNNER_ENV_KEYS"):
    if name not in tool_env.TOOL_VARS:
        os.environ.pop(name, None)


def _stub(directory, name, body):
    path = directory / name
    path.write_text("#!/bin/sh\n" + body)
    path.chmod(0o755)


@pytest.fixture(autouse=True)
def _host_tools(tmp_path_factory, monkeypatch):
    """A host without buildslot or rustc (the hosted gate image) failed 5 xfail and 4 buildslot tests: stubs stand in for the ones the tests only need to find."""
    stubs = tmp_path_factory.mktemp("stubs")
    if not (shutil.which("buildslot") or (Path.home() / ".local/bin/buildslot").exists()):
        _stub(stubs, "buildslot", 'exec "$@"\n')
    if not shutil.which("rustc"):
        _stub(stubs, "rustc", "echo 'host: x86_64-unknown-linux-gnu'\n")
    monkeypatch.setenv("PATH", f"{stubs}{os.pathsep}{os.environ['PATH']}")
    for who in ("AUTHOR", "COMMITTER"):  # a merge commit needs an identity; a bare host has none: parity_squash tests read "does not merge"
        monkeypatch.setenv(f"GIT_{who}_NAME", "t")
        monkeypatch.setenv(f"GIT_{who}_EMAIL", "t@t")


@pytest.fixture(autouse=True)
def _no_stray_llrm_env(monkeypatch):
    """The runner's tool-tests stage exports LLRM_VERIFY=1; llrmbin and difftest refuse a run with a stray pipeline switch (envguard), so their tests failed there (#11876 refused)."""
    import envguard

    for entry in envguard.stray():
        monkeypatch.delenv(entry.split("=", 1)[0])

