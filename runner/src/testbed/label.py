"""Read and check a case's label.json."""

import json
import re
from dataclasses import dataclass, field
from pathlib import Path

EXPECTATIONS = ("detect", "expected-miss", "expected-false-alarm")
REQUIRED = (
    "schemaVersion", "id", "class", "title", "expectation", "expected", "incidental",
    "rationale", "impact", "fix", "test", "authored_on",
)  # fmt: skip
OPTIONAL = ("miss_reason", "fp_reason", "limits")
REASON_FOR = {"expected-miss": "miss_reason", "expected-false-alarm": "fp_reason"}
_ID = re.compile(r"[a-z0-9]+(-[a-z0-9]+)+")


class LabelError(Exception):
    """A label that cannot be scored."""


@dataclass(frozen=True, order=True)
class Place:
    """Where a finding is, and which rule makes it. rule is "" when none exists."""

    rule: str
    file: str
    line: int
    # Quoted from the line, so that a label cannot drift off its defect unseen.
    code: str = field(default="", compare=False)


@dataclass(frozen=True)
class Label:
    id: str
    expectation: str
    expected: tuple[Place, ...]
    incidental: tuple[Place, ...]
    test: str
    title: str
    # Why Plumbline is expected to be wrong. "" when it is not.
    reason: str = ""


def parse(text: str) -> Label:
    try:
        data = json.loads(text)
    except ValueError as e:
        raise LabelError(f"not JSON: {e}") from None
    if not isinstance(data, dict):
        raise LabelError("not a JSON object")
    # Absent and empty mean different things for `incidental`: an empty list says
    # someone looked and found nothing else.
    if missing := [k for k in REQUIRED if k not in data]:
        raise LabelError(f"missing {', '.join(missing)}")
    if unknown := sorted(set(data) - set(REQUIRED) - set(OPTIONAL)):
        raise LabelError(f"unknown field {', '.join(unknown)}")
    if data["schemaVersion"] != 1:
        raise LabelError(f"unknown schemaVersion {data['schemaVersion']!r}")
    for key in (*REQUIRED, *OPTIONAL):
        if key in ("schemaVersion", "expected", "incidental") or key not in data:
            continue
        if not isinstance(data[key], str) or not data[key].strip():
            raise LabelError(f"{key} must be a sentence")
    if not _ID.fullmatch(data["id"]):
        raise LabelError(f"id {data['id']!r} is not kebab-case")
    expectation = data["expectation"]
    if expectation not in EXPECTATIONS:
        raise LabelError(f"unknown expectation {expectation!r}")
    for name, reason in REASON_FOR.items():
        if (expectation == name) != (reason in data):
            raise LabelError(f"{reason} goes with {name}, and only with it")
    expected = _places(data["expected"], "expected", rule_optional=expectation == "expected-miss")
    incidental = _places(data["incidental"], "incidental", says="why")
    if not expected:
        raise LabelError("expected is empty: say where the defect is")
    if len({*expected, *incidental}) != len(expected) + len(incidental):
        raise LabelError("the same finding is listed twice")
    reason = data.get(REASON_FOR.get(expectation, ""), "")
    return Label(data["id"], expectation, expected, incidental, data["test"], data["title"], reason)


def _places(items, name, *, rule_optional=False, says="code") -> tuple[Place, ...]:
    if not isinstance(items, list):
        raise LabelError(f"{name} is not a list")
    keys = {"rule", "file", "line", says}
    out = []
    for item in items:
        if not isinstance(item, dict) or set(item) != keys:
            raise LabelError(f"each entry of {name} needs exactly {', '.join(sorted(keys))}")
        rule, line = item["rule"], item["line"]
        if rule is None and rule_optional:
            rule = ""
        elif not isinstance(rule, str) or not rule:
            raise LabelError(f"{name} has no rule")
        if type(line) is not int or line < 1:
            raise LabelError(f"{name} has a bad line {line!r}")
        if not isinstance(item["file"], str) or not item["file"].startswith("vulnerable/"):
            raise LabelError(f"{name} must point into vulnerable/")
        if not isinstance(item[says], str) or not item[says].strip():
            raise LabelError(f"{name} has an empty {says}")
        out.append(Place(rule, item["file"], line, item.get("code", "")))
    return tuple(out)


def load_case(directory: Path) -> Label:
    """Parse a case's label and check it against the files beside it."""
    try:
        label = parse((directory / "label.json").read_text(encoding="utf-8"))
        if label.id != directory.name:
            raise LabelError(f"id {label.id!r} does not match the directory")
        for place in (*label.expected, *label.incidental):
            lines = (directory / place.file).read_text(encoding="utf-8").splitlines()
            if place.line > len(lines) or place.code not in lines[place.line - 1]:
                raise LabelError(f"{place.file}:{place.line} does not contain {place.code!r}")
        for variant in ("vulnerable", "fixed"):
            if not (directory / variant / "src" / "lib.rs").is_file():
                raise LabelError(f"no {variant}/src/lib.rs")
        tests = (directory / "vulnerable" / "src" / "test.rs").read_text(encoding="utf-8")
        if f"fn {label.test}(" not in tests:
            raise LabelError(f"vulnerable/src/test.rs has no test {label.test!r}")
    except (OSError, UnicodeDecodeError) as e:
        raise LabelError(f"{directory.name}: {e}") from None
    except LabelError as e:
        raise LabelError(f"{directory.name}: {e}") from None
    return label


def load_cases(root: Path) -> list[tuple[Path, Label]]:
    found = [(d, load_case(d)) for d in sorted(root.iterdir()) if d.is_dir()]
    if not found:
        raise LabelError(f"{root}: no cases")
    return found
