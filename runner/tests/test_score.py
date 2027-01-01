import pytest

from testbed.label import Label, Place
from testbed.plumb import Output
from testbed.score import Result, recall, score_fixed, score_vulnerable

FILE = "vulnerable/src/lib.rs"
DEFECT = Place("missing-auth", FILE, 22)
META = Place("contractmeta-missing", FILE, 10)
OTHER = Place("panic-in-contract", FILE, 22)


def label(expectation="detect", expected=(DEFECT,)):
    return Label("a-case", expectation, expected, (META,), "t", "A title")


def found(*places, incomplete=False):
    return Output(places, incomplete)


NO_RULE = label("expected-miss", (Place("", FILE, 22),))
KNOWN_MISS = label("expected-miss")
FALSE_ALARM = label("expected-false-alarm")


@pytest.mark.parametrize(
    ("case", "output", "outcome"),
    [
        (label(), found(DEFECT, META), "caught"),
        (label(), found(META), "missed"),
        (label(), found(DEFECT, META, OTHER), "false-alarm"),
        (label(), found(DEFECT, DEFECT), "false-alarm"),
        (label(), found(Place("missing-auth", FILE, 23)), "false-alarm"),
        # A finding the label calls incidental may stop being reported.
        (label(), found(DEFECT), "caught"),
        (NO_RULE, found(META), "expected-miss-confirmed"),
        (NO_RULE, found(META, OTHER), "unexpected-catch"),
        (KNOWN_MISS, found(META, DEFECT), "unexpected-catch"),
        (KNOWN_MISS, found(META, OTHER), "false-alarm"),
        (FALSE_ALARM, found(DEFECT), "expected-false-alarm-confirmed"),
        (FALSE_ALARM, found(), "missed"),
        # A partial read proves nothing, whatever it reported.
        (label(), found(DEFECT, incomplete=True), "unable-to-analyse"),
        (NO_RULE, found(incomplete=True), "unable-to-analyse"),
    ],
)
def test_vulnerable(case, output, outcome):
    assert score_vulnerable(case, output).outcome == outcome


def test_the_detail_names_what_was_missed():
    assert score_vulnerable(label(), found()).detail == (DEFECT,)


def test_fixed():
    assert score_fixed(found()).outcome == "clean"
    assert score_fixed(found(META)).outcome == "false-alarm"
    assert score_fixed(found(incomplete=True)).outcome == "unable-to-analyse"


def test_a_rate_needs_enough_cases_and_skips_what_was_not_analysed():
    caught, miss = (label(), Result("caught")), (NO_RULE, Result("expected-miss-confirmed"))
    unread = (label(), Result("unable-to-analyse"))
    assert recall([caught, miss, unread]).startswith("1 of 2 defects caught; too few")
    assert (
        recall([caught] * 4 + [miss, unread]) == "4 of 5 defects caught (80%), in this suite only"
    )


def test_known_false_alarms_are_not_defects():
    assert recall([(FALSE_ALARM, Result("expected-false-alarm-confirmed"))]).startswith("0 of 0")
