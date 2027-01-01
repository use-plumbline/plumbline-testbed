"""Write docs/recall-run.md from the labels and the scored output."""

from collections.abc import Iterable, Sequence

from testbed.label import Label
from testbed.score import Result, recall

NO_RULE = "no rule for it"
SHOWN = {
    "caught": "caught",
    "expected-miss-confirmed": "**missed**",
    "expected-false-alarm-confirmed": "**false alarm**",
}


def render(scored: Sequence[tuple[Label, Result]], pin: str, rules: Iterable[str]) -> str:
    """Only for a run that came out as labelled: nothing else has a word in SHOWN."""
    commit = f"https://github.com/use-plumbline/plumbline/commit/{pin}"
    out = [
        "# What Plumbline catches here, and what it misses",
        "",
        "<!-- Written by `make report`. Edit the labels, not this page. -->",
        "",
        f"Plumbline [`{pin[:7]}`]({commit}): **{recall(scored)}.**",
        "",
        "Each defect was written on purpose, and a test in its case performs the attack. Many were",
        "chosen because Plumbline was expected to miss them, so the percentage describes this list",
        "and not how Plumbline does on real contracts. Every case also has a corrected twin, and",
        "Plumbline reports nothing on any of them.",
        "",
        "## By rule",
        "",
        "| Rule | Defects here | Caught | Known false alarms |",
        "|---|---:|---:|---:|",
    ]
    for rule in (*sorted({*rules, *map(_rule, (x for x, _ in scored))} - {NO_RULE}), NO_RULE):
        mine = [(x, r) for x, r in scored if _rule(x) == rule]
        alarms = sum(x.expectation == "expected-false-alarm" for x, _ in mine)
        caught = sum(r.outcome == "caught" for _, r in mine)
        name = rule if rule == NO_RULE else f"`{rule}`"
        out.append(f"| {name} | {len(mine) - alarms} | {caught} | {alarms} |")
    out += [
        "",
        "A rule with no defects here has not been measured.",
        "",
        "## Every case",
        "",
        "| Case | What is wrong | Plumbline |",
        "|---|---|---|",
    ]
    for label, result in scored:
        out.append(f"| {_link(label)} | {label.title} | {SHOWN[result.outcome]} |")
    for heading, expectation in (
        ("Why it missed them", "expected-miss"),
        ("Why it was wrong to report", "expected-false-alarm"),
    ):
        out += ["", f"## {heading}", ""]
        out += [f"- {_link(x)}: {x.reason}" for x, _ in scored if x.expectation == expectation]
    return "\n".join([*out, ""])


def _rule(label: Label) -> str:
    return label.expected[0].rule or NO_RULE


def _link(label: Label) -> str:
    return f"[{label.id}](../cases/{label.id})"
