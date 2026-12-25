import json

import pytest
from hypothesis import given
from hypothesis import strategies as st

from testbed.__main__ import ROOT
from testbed.label import LabelError, load_cases, parse

GOOD = json.loads((ROOT / "cases" / "auth-missing-direct" / "label.json").read_text())
MISS = json.loads((ROOT / "cases" / "arithmetic-truncating-cast" / "label.json").read_text())


def without(label, key):
    return {k: v for k, v in label.items() if k != key}


def test_every_case_in_the_repository_is_valid():
    assert load_cases(ROOT / "cases")


@pytest.mark.parametrize(
    ("label", "message"),
    [
        (without(GOOD, "schemaVersion"), "missing schemaVersion"),
        (without(GOOD, "incidental"), "missing incidental"),
        (GOOD | {"schemaVersion": 2}, "schemaVersion 2"),
        (GOOD | {"expectation": "maybe"}, "unknown expectation"),
        (GOOD | {"expected": []}, "expected is empty"),
        (GOOD | {"severty": "error"}, "unknown field severty"),
        (GOOD | {"rationale": " "}, "rationale must be a sentence"),
        (GOOD | {"id": "Auth Missing"}, "kebab-case"),
        (GOOD | {"miss_reason": "x"}, "only with it"),
        (without(MISS, "miss_reason"), "miss_reason goes with"),
        (GOOD | {"expectation": "expected-false-alarm"}, "fp_reason goes with"),
        (GOOD | {"expected": MISS["expected"]}, "has no rule"),
        (GOOD | {"expected": GOOD["expected"] * 2}, "listed twice"),
        (GOOD | {"expected": [GOOD["expected"][0] | {"line": 0}]}, "bad line"),
        (GOOD | {"expected": [GOOD["expected"][0] | {"line": True}]}, "bad line"),
        (GOOD | {"expected": [GOOD["expected"][0] | {"file": "fixed/a.rs"}]}, "into vulnerable"),
        (GOOD | {"incidental": [GOOD["expected"][0]]}, "exactly file, line, rule, why"),
    ],
)
def test_refuses(label, message):
    with pytest.raises(LabelError, match=message):
        parse(json.dumps(label))


def test_an_empty_incidental_list_is_allowed():
    assert parse(json.dumps(GOOD | {"incidental": []})).incidental == ()


@given(st.text() | st.sampled_from(sorted(GOOD)).flatmap(
    lambda k: st.recursive(
        st.none() | st.booleans() | st.integers() | st.text(),
        lambda x: st.lists(x) | st.dictionaries(st.text(), x),
    ).map(lambda v: json.dumps(GOOD | {k: v}))
))  # fmt: skip
def test_never_fails_with_anything_but_a_label_error(text):
    try:
        parse(text)
    except LabelError:
        return


@pytest.fixture
def case(tmp_path):
    def write(label, tests="fn anyone_can_replace_the_admin() {}"):
        d = tmp_path / "auth-missing-direct"
        for variant in ("vulnerable", "fixed"):
            (d / variant / "src").mkdir(parents=True)
            (d / variant / "src" / "lib.rs").write_text("\n" * 21 + "pub fn set_admin\n")
        (d / "vulnerable" / "src" / "test.rs").write_text(tests)
        (d / "label.json").write_text(json.dumps(label))
        return tmp_path

    return write


def test_a_label_is_checked_against_its_files(case):
    assert load_cases(case(GOOD))


@pytest.mark.parametrize(
    ("label", "tests", "message"),
    [
        (GOOD | {"id": "other-case"}, None, "does not match the directory"),
        (GOOD | {"expected": [GOOD["expected"][0] | {"line": 23}]}, None, "does not contain"),
        (GOOD | {"expected": [GOOD["expected"][0] | {"line": 21}]}, None, "does not contain"),
        (GOOD, "fn something_else() {}", "has no test"),
    ],
)
def test_a_label_that_does_not_fit_its_files(case, label, tests, message):
    root = case(label, tests) if tests else case(label)
    with pytest.raises(LabelError, match=message):
        load_cases(root)
