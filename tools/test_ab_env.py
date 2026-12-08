"""The A/B drivers refuse a pipeline-changing LLRM_* switch before doing any work."""

import os
import subprocess
import unittest

TOOLS = os.path.dirname(__file__)
DRIVERS = ["identity.sh", "ab/cells.sh", "wasm_identity.sh", "wasm_corpus.sh", "llc_backend_diff.sh", "llc_check.sh", "cc_check.sh"]
# The drivers that compare two builds; the others take one.
AB_DRIVERS = ["identity.sh", "ab/cells.sh", "wasm_identity.sh", "wasm_corpus.sh"]


def run(script, **extra):
    env = {k: v for k, v in os.environ.items() if not k.startswith(("LLRM_", "AB_ALLOW"))}
    env.update(extra)
    return subprocess.run(["bash", os.path.join(TOOLS, script), "x", "y", "z"], env=env, capture_output=True, text=True, cwd="/")


class DriversRefuseSwitches(unittest.TestCase):
    def test_every_driver_refuses_a_backend_only_switch(self):
        """LLRM_WASM_BACKEND_ONLY=1 skipped the mid-end on one side; a second cause was chased for 40 minutes."""
        for script in DRIVERS:
            done = run(script, LLRM_WASM_BACKEND_ONLY="1")
            self.assertEqual(done.returncode, 2, (script, done.stderr))
            self.assertIn("LLRM_WASM_BACKEND_ONLY", done.stderr, script)

    def test_the_stamps_cargo_exports_are_not_switches(self):
        """Every `cargo test` sets LLRM_BUILD_SHA and LLRM_ROOT: identity.sh stopped on them before it compared anything, and
        its own Rust test was red."""
        stamps = {name: "1" for name in ("LLRM_BUILD_DIRTY", "LLRM_BUILD_INCREMENTAL", "LLRM_BUILD_SHA", "LLRM_M68K_STAMP", "LLRM_ROOT")}
        clean = {k: v for k, v in os.environ.items() if not k.startswith("LLRM_")}
        script = f'. "{os.path.join(TOOLS, "ab_env.sh")}"; ab_env_check'
        done = subprocess.run(["bash", "-c", script], env={**clean, **stamps}, capture_output=True, text=True)
        self.assertEqual(done.returncode, 0, done.stderr)

    def test_a_tool_variable_of_the_runner_env_is_not_a_switch(self):
        """runner.env carries LLRM_ARM64_CLANG (a tool location): ab_env.sh refused it as a pipeline change in every owner's shell that had it."""
        for script in DRIVERS:
            done = run(script, LLRM_ARM64_CLANG="/usr/bin/clang", LLRM_BORLAND_INC="/inc")
            self.assertNotIn("changes the pipeline", done.stderr, script)

    def test_the_tool_list_is_read_from_the_emitter_not_the_source_text(self):
        """ab_env.sh cut TOOL_VARS out of tool_env.py with sed: a tuple written over two lines found none and every A/B refused."""
        import shutil
        import tempfile

        with tempfile.TemporaryDirectory() as tmp:
            for name in ("ab_env.sh", "tool_env.py"):
                shutil.copy(os.path.join(TOOLS, name), tmp)
            text = open(os.path.join(tmp, "tool_env.py")).read().replace('TOOL_VARS = ("LLRM_PIN_CLANG", ', 'TOOL_VARS = (\n    "LLRM_PIN_CLANG",\n    ')
            open(os.path.join(tmp, "tool_env.py"), "w").write(text)
            env = {k: v for k, v in os.environ.items() if not k.startswith(("LLRM_", "AB_ALLOW"))} | {"LLRM_ARM64_CLANG": "/usr/bin/clang"}
            done = subprocess.run(["bash", "-c", f'. "{tmp}/ab_env.sh"; ab_env_check'], env=env, capture_output=True, text=True)
            self.assertEqual(done.returncode, 0, done.stderr)

    def test_every_ab_driver_refuses_one_llc_for_both_sides(self):
        """llrm-cc runs LLRM_LLC instead of the llc beside it: exported over two dists it made both sides one backend, and a wrapper read
        240 of 240 objects SAME where 231 differ (2026-11-28). cells.sh checked only that the binaries differ, so it would have read
        "no change" with LLRM_LLC naming the other side's llc."""
        for script in AB_DRIVERS:
            done = run(script, LLRM_LLC="/other/side/llrm-llc")
            self.assertEqual(done.returncode, 2, (script, done.stderr))
            self.assertIn("LLRM_LLC=/other/side/llrm-llc changes the pipeline", done.stderr, script)

    def test_a_one_build_tool_still_takes_the_llc_under_test(self):
        for script in ("llc_backend_diff.sh", "llc_check.sh", "cc_check.sh"):
            done = run(script, LLRM_LLC="/one/llrm-llc")
            self.assertNotIn("changes the pipeline", done.stderr, script)

    def test_a_value_with_spaces_is_kept_whole(self):
        done = run("identity.sh", LLRM_NO_COMBINE="a b")
        self.assertIn("LLRM_NO_COMBINE=a b", done.stderr)

    def test_identity_does_not_refuse_the_verify_switch_it_sets_itself(self):
        """identity.sh exports LLRM_VERIFY=1 for both sides, then its own ab_env_check refused it: the script exited 2 before any compile (since #7506)."""
        done = run("identity.sh")
        self.assertNotIn("changes the pipeline", done.stderr)


if __name__ == "__main__":
    unittest.main()
