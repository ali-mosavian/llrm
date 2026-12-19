"""The runner's tool-tests stage exports LLRM_VERIFY=1; difftest refuses a run with stray LLRM_* set (envguard), so its tests failed there and #11876 was refused."""

import envguard
import pytest


@pytest.fixture(autouse=True)
def _no_stray_llrm_env(monkeypatch):
    for entry in envguard.stray():
        monkeypatch.delenv(entry.split("=", 1)[0])
