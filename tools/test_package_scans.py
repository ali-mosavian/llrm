"""The source scans that live in a crate's tests/ (llrm-support's no_uncached_env_checks) are runner scans, named once in tools/gate/tiers.toml `[[scan]]`.
no_uncached_env_checks was red on the tip (llrm-6502 select.rs, mulimage.rs) and passed no landing: the runner ran the root scanners' own list, which did not have it."""

import tomllib
from pathlib import Path

import parity_smoke
import parity_squash as ps

ROOT = Path(__file__).resolve().parent.parent
RED = "scan llrm-support::no_uncached_env_checks::no_uncached_env_checks"
OUTPUT = "     Running tests/no_uncached_env_checks.rs (target/release/deps/no_uncached_env_checks-1)\ntest no_uncached_env_checks ... FAILED\ntest result: FAILED. 0 passed; 1 failed\n"


def test_the_runner_takes_its_package_scans_from_the_gates_one_table():
    """A scan added to tiers.toml [[scan]] with a package and a test is a runner scan with no second edit."""
    table = tomllib.loads((ROOT / "tools/gate/tiers.toml").read_text())["scan"]
    wanted = {(scan["package"], scan["test"]) for scan in table if "package" in scan and "test" in scan}
    assert wanted and set(parity_smoke.package_scans(ROOT)) == wanted
    assert ("llrm-support", "no_uncached_env_checks") in wanted


def test_a_red_package_scan_is_named_with_its_package():
    done = type("Done", (), {"returncode": 101, "stdout": OUTPUT})()
    seen = []
    failed = parity_smoke.package_scan_failures([("llrm-support", "no_uncached_env_checks")], ROOT, run=lambda command, **kwargs: seen.append(command) or done)
    assert failed == {RED} and "llrm-support" in seen[0] and "no_uncached_env_checks" in seen[0]


def test_a_planted_uncached_env_read_in_the_diff_refuses_the_batch():
    """The scan is red on the merged tree and green on the head: the batch's new red."""
    assert ps.new_package_scan_failures(on_merged=lambda scans: {RED}, on_head=lambda scans: set(), root=ROOT) == {RED}


def test_a_package_scan_the_tip_already_fails_blames_no_batch():
    """The rule while 6502 fixes its two sites: no NEW reds against the parent."""
    assert ps.new_package_scan_failures(on_merged=lambda scans: {RED}, on_head=lambda scans: {RED}, root=ROOT) == set()


def test_the_scanner_stage_carries_the_package_scan_reds(monkeypatch):
    monkeypatch.setattr(ps, "own_test_targets", lambda files, root: set())
    new = ps.new_scanner_failures(["crates/x/src/a.rs"], on_merged=lambda targets: set(), on_head=lambda targets: set(), only=("no_todo",), on_package=lambda scans: {RED}, on_package_head=lambda scans: set())
    assert RED in new
