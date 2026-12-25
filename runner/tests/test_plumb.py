import json
import shutil

import pytest

from testbed import plumb
from testbed.__main__ import ROOT, main, read_pin
from testbed.label import Place

RECORDING = ROOT / "testdata" / "plumbline-json"
EMPTY = {"schemaVersion": 1, "findings": [], "skipped": [], "summary": {"filesLinted": 1}}


def test_parses_a_recorded_run():
    out = plumb.parse((RECORDING / "auth-missing-direct.vulnerable.json").read_text())
    assert Place("missing-auth", "vulnerable/src/lib.rs", 22) in out.findings
    assert not out.incomplete


@pytest.mark.parametrize("change", [{"skipped": ["a.rs"]}, {"summary": {"filesLinted": 0}}])
def test_a_skipped_file_or_no_file_is_incomplete(change):
    assert plumb.parse(json.dumps(EMPTY | change)).incomplete


@pytest.mark.parametrize("text", ["", "[]", "{}", json.dumps(EMPTY | {"schemaVersion": 2})])
def test_refuses_output_it_does_not_know(text):
    with pytest.raises(plumb.PlumblineError):
        plumb.parse(text)


@pytest.fixture
def copy(tmp_path):
    shutil.copytree(RECORDING, tmp_path / "r")
    return tmp_path / "r"


def test_the_recording_matches_its_manifest(copy):
    plumb.check_manifest(copy, read_pin(ROOT))


def test_an_edited_added_or_removed_recording_is_refused(copy):
    target = copy / "auth-missing-direct.fixed.json"
    original = target.read_text()
    for damage in (lambda: target.write_text(original + " "), target.unlink):
        damage()
        with pytest.raises(plumb.PlumblineError, match="auth-missing-direct.fixed.json"):
            plumb.check_manifest(copy, read_pin(ROOT))
    target.write_text(original)
    (copy / "extra.json").write_text("{}")
    with pytest.raises(plumb.PlumblineError, match="extra.json"):
        plumb.check_manifest(copy, read_pin(ROOT))


def test_a_recording_from_another_version_is_refused(copy):
    with pytest.raises(plumb.PlumblineError, match="pin is"):
        plumb.check_manifest(copy, "0" * 40)


def test_the_repository_scores_as_labelled(capsys):
    assert main(["score"]) == 0
    out = capsys.readouterr().out
    assert "auth-missing-direct vulnerable: caught" in out
    assert "arithmetic-truncating-cast vulnerable: expected-miss-confirmed" in out


def test_a_run_that_is_not_as_labelled_gives_no_count(tmp_path, capsys):
    shutil.copytree(ROOT / "cases", tmp_path / "cases")
    shutil.copy(ROOT / "plumbline.pin", tmp_path)
    recording = tmp_path / "testdata" / "plumbline-json"
    shutil.copytree(RECORDING, recording)
    silent = (recording / "auth-missing-direct.fixed.json").read_text()
    (recording / "auth-missing-direct.vulnerable.json").write_text(silent)
    plumb.write_manifest(recording, read_pin(ROOT))
    assert main(["score", "--root", str(tmp_path)]) == 1
    out = capsys.readouterr().out
    assert "auth-missing-direct vulnerable: missed" in out
    assert "defects caught" not in out


def test_a_missing_binary_is_not_a_pass(capsys):
    assert main(["score", "--plumbline", "/nonexistent"]) == 2
