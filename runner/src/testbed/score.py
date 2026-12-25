"""Turn a label and Plumbline's output into one outcome."""

from collections import Counter
from collections.abc import Iterable
from dataclasses import dataclass

from testbed.label import Label, Place
from testbed.plumb import Output

# What the labels predict. Any other outcome fails the run.
AS_LABELLED = {"caught", "clean", "expected-miss-confirmed", "expected-false-alarm-confirmed"}

# Below this many cases a rate is noise, so only the counts are shown.
MIN_CASES_FOR_A_RATE = 5


@dataclass(frozen=True)
class Result:
    outcome: str
    # Findings that are missing or that no label mentions, for the reader.
    detail: tuple[Place, ...] = ()


def score_vulnerable(label: Label, output: Output) -> Result:
    if output.incomplete:
        return Result("unable-to-analyse")
    found = Counter(output.findings)
    unlisted = found - Counter(label.incidental) - Counter(label.expected)
    if label.expectation == "expected-miss":
        # With no rule to name, anything reported on the defect's line counts.
        caught = [f for f in found.elements() if _hits(f, label.expected)]
        if caught:
            return Result("unexpected-catch", tuple(caught))
    if unlisted:
        return Result("false-alarm", tuple(sorted(unlisted.elements())))
    if label.expectation == "expected-miss":
        return Result("expected-miss-confirmed")
    if missing := Counter(label.expected) - found:
        return Result("missed", tuple(sorted(missing.elements())))
    confirmed = "expected-false-alarm-confirmed"
    return Result("caught" if label.expectation == "detect" else confirmed)


def score_fixed(output: Output) -> Result:
    if output.incomplete:
        return Result("unable-to-analyse")
    if output.findings:
        return Result("false-alarm", output.findings)
    return Result("clean")


def _hits(finding: Place, expected: tuple[Place, ...]) -> bool:
    return any(
        (finding.file, finding.line) == (e.file, e.line) and e.rule in ("", finding.rule)
        for e in expected
    )


def recall(results: Iterable[tuple[Label, Result]]) -> str:
    """Defects caught out of defects present, over the cases that could be analysed."""
    outcomes = [
        r.outcome
        for label, r in results
        if label.expectation != "expected-false-alarm" and r.outcome != "unable-to-analyse"
    ]
    caught = sum(o in ("caught", "unexpected-catch") for o in outcomes)
    counts = f"{caught} of {len(outcomes)} defects caught"
    if len(outcomes) < MIN_CASES_FOR_A_RATE:
        return f"{counts}; too few cases for a rate"
    return f"{counts} ({100 * caught // len(outcomes)}%), in this suite only"
