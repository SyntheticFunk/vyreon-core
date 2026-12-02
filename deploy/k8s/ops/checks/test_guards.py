"""checks/guards.py's own test (run: VYREON_ENGINE_TREE=<engine checkout> python3 -m pytest deploy/k8s/ops/checks)."""
import os
import sys

import pytest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guards  # noqa: E402

ENGINE = os.environ.get("VYREON_ENGINE_TREE")


# Origin (real failure, fix list X12, found by S6 2026-12-01): h5-company states NOT_REPORTED_BY_FILER as
# `reason_code: format!("{reason:?}")` of `Reason::NOT_REPORTED_BY_FILER` (science/mod.rs), with no string literal; the
# sweep saw no site and the table had marked it RETIRED
@pytest.mark.skipif(not ENGINE, reason="VYREON_ENGINE_TREE (an engine checkout) not set")
def test_a_reason_emitted_by_an_enums_name_is_swept():
    sites = guards.literals(ENGINE)
    assert any("h5-company/src/science/mod.rs" in s and "Reason::NOT_REPORTED_BY_FILER" in s
               for s in sites.get("NOT_REPORTED_BY_FILER", []))
