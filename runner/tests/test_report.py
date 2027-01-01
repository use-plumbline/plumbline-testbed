from pathlib import Path

from testbed.__main__ import REPORT, ROOT, RULES, main
from testbed.label import Label, Place
from testbed.report import render
from testbed.score import Result

FILE = "vulnerable/src/lib.rs"


def scored(id, expectation, rule, outcome, reason=""):
    place = Place(rule, FILE, 5)
    return Label(id, expectation, (place,), (), "t", f"Title of {id}", reason), Result(outcome)


def row(page, start):
    return next(line for line in page.splitlines() if line.startswith(f"| {start}"))


def test_counts_each_rule_and_gives_every_reason():
    page = render(
        [
            scored("a-hit", "detect", "missing-auth", "caught"),
            scored(
                "a-miss", "expected-miss", "missing-auth", "expected-miss-confirmed", "Too far."
            ),
            scored(
                "an-alarm",
                "expected-false-alarm",
                "missing-auth",
                "expected-false-alarm-confirmed",
                "Cannot see it.",
            ),
            scored("no-rule", "expected-miss", "", "expected-miss-confirmed", "Nobody looks."),
            scored("new-rule", "detect", "brand-new", "caught"),
        ],
        "a" * 40,
        ["missing-auth", "quiet-rule"],
    )
    assert row(page, "`missing-auth`") == "| `missing-auth` | 2 | 1 | 1 |"
    assert row(page, "`quiet-rule`") == "| `quiet-rule` | 0 | 0 | 0 |"
    assert row(page, "`brand-new`") == "| `brand-new` | 1 | 1 | 0 |"
    assert row(page, "no rule for it") == "| no rule for it | 1 | 0 | 0 |"
    assert "[a-miss](../cases/a-miss): Too far." in page
    assert "[an-alarm](../cases/an-alarm): Cannot see it." in page
    assert "**2 of 4 defects caught" in page


def test_the_published_page_and_readme_match_the_recording(monkeypatch, capsys):
    written = {}
    monkeypatch.setattr(Path, "write_text", lambda p, text, **_: written.update({p: text}))
    assert main(["report"]) == 0
    assert written == {ROOT / REPORT: (ROOT / REPORT).read_text(encoding="utf-8")}
    count = capsys.readouterr().out.splitlines()[-1]
    readme = (ROOT / "README.md").read_text(encoding="utf-8")
    assert f"{count}." in readme
    assert f"{len(list((ROOT / 'cases').iterdir()))} cases" in readme


def test_the_known_rules_are_spelled_as_plumbline_spells_them():
    recorded = "".join(p.read_text() for p in (ROOT / "testdata" / "plumbline-json").glob("*.json"))
    assert [r for r in RULES if f'"{r}"' not in recorded] == []
