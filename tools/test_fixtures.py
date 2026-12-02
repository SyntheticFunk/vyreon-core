"""tools/fixtures.py's own test (run: python3 -m pytest tools/test_fixtures.py)."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fixtures  # noqa: E402

REPO = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


# Origin (real failure, fix list X21, 2026-12-01): `fixtures.py add crates/test-support/fixtures` put core's two
# git-tracked scorecard projections into its FIXTURES manifest; a tracked file is in git already and is no fixture
def test_a_tracked_file_is_no_fixture():
    d = os.path.join(REPO, "crates/test-support/fixtures")
    tracked = {"scorecard-projection-1134003a-2024-07-23.json.gz",
               "scorecard-projection-760a8760-2024-07-15-17-11-27-2025-09-23.json.gz"}
    assert tracked <= fixtures.tracked(d)
    assert all(os.path.isfile(os.path.join(d, t)) for t in tracked)
    assert not tracked & {r for _, rels in fixtures.entries(d) for r in rels}


# Origin (real failure, fix list X86, found by S12 2026-12-02): `fixtures.py add` on an unfetched directory rewrote its
# manifest from the files present and dropped every fixture not fetched; core's own manifest, none of its files present
def test_add_on_an_unfetched_directory_keeps_every_entry(tmp_path, monkeypatch):
    src = os.path.join(REPO, "crates/test-support/fixtures", fixtures.MANIFEST)
    with open(src, encoding="utf-8") as f:
        text = f.read()
    (tmp_path / fixtures.MANIFEST).write_text(text, encoding="utf-8")
    monkeypatch.setattr(fixtures, "settings", lambda: {"unused": True})
    assert fixtures.add(str(tmp_path)) == 0
    assert (tmp_path / fixtures.MANIFEST).read_text(encoding="utf-8") == text
