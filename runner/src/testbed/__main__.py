"""python -m testbed check-labels | score | record | report"""

import argparse
import re
import sys
from pathlib import Path

from testbed import plumb
from testbed.label import Label, LabelError, load_cases
from testbed.report import render
from testbed.score import AS_LABELLED, Result, recall, score_fixed, score_vulnerable

ROOT = Path(__file__).resolve().parents[3]
VARIANTS = ("vulnerable", "fixed")
REPORT = Path("docs") / "recall-run.md"
# The rules Plumbline has, so that one with no case shows up as unmeasured.
RULES = (
    "contractmeta-missing",
    "missing-auth",
    "missing-reinit-guard",
    "missing-ttl-extension",
    "panic-in-contract",
    "unchecked-arithmetic",
)


def main(argv: list[str] | None = None) -> int:
    """Exits 0 when everything is as labelled, 1 when it is not, 2 when it could not tell."""
    parser = argparse.ArgumentParser(prog="testbed")
    parser.add_argument("command", choices=["check-labels", "score", "record", "report"])
    parser.add_argument("--plumbline", type=Path, help="binary to run; default: the recording")
    parser.add_argument("--root", type=Path, default=ROOT)
    args = parser.parse_args(argv)
    if args.command == "record" and not args.plumbline:
        parser.error("record needs --plumbline")
    recording = args.root / "testdata" / "plumbline-json"
    try:
        cases = load_cases(args.root / "cases")
        if args.command == "check-labels":
            print(f"{len(cases)} labels are valid")
            return 0
        pin = read_pin(args.root)
        if args.command == "record":
            for case, _ in cases:
                for variant in VARIANTS:
                    text = plumb.run(args.plumbline, case, variant)
                    (recording / plumb.name(case, variant)).write_text(text, encoding="utf-8")
            plumb.write_manifest(recording, pin)
            return 0
        if not args.plumbline:
            plumb.check_manifest(recording, pin)
        scored = score(cases, recording, args.plumbline)
        if scored is None:
            return 1
        if args.command == "report":
            page = render(scored, pin, RULES)
            (args.root / REPORT).write_text(page, encoding="utf-8")
        return 0
    except (LabelError, plumb.PlumblineError, OSError) as e:
        print(f"testbed: {e}", file=sys.stderr)
        return 2


def score(
    cases: list[tuple[Path, Label]], recording: Path, binary: Path | None
) -> list[tuple[Label, Result]] | None:
    """Prints every outcome. None if any of them is not as labelled."""
    as_labelled = True
    vulnerable: list[tuple[Label, Result]] = []
    for case, label in cases:
        for variant in VARIANTS:
            if binary:
                text = plumb.run(binary, case, variant)
            else:
                text = (recording / plumb.name(case, variant)).read_text(encoding="utf-8")
            output = plumb.parse(text)
            if variant == "vulnerable":
                result = score_vulnerable(label, output)
                vulnerable.append((label, result))
            else:
                result = score_fixed(output)
            print(f"{case.name} {variant}: {result.outcome}")
            for place in result.detail:
                print(f"  {place.file}:{place.line} {place.rule}")
            as_labelled &= result.outcome in AS_LABELLED
    if not as_labelled:
        # A false alarm hides whether the defect was caught, so a count would mislead.
        print("not as labelled; no count")
        return None
    print(recall(vulnerable))
    return vulnerable


def read_pin(root: Path) -> str:
    text = (root / "plumbline.pin").read_text(encoding="utf-8").strip()
    if not re.fullmatch(r"[0-9a-f]{40}", text):
        raise plumb.PlumblineError(f"plumbline.pin is not a commit: {text[:60]!r}")
    return text


if __name__ == "__main__":
    sys.exit(main())
