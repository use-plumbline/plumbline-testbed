"""Get Plumbline's output, live or from a recording, and parse it."""

import hashlib
import json
import subprocess
from dataclasses import dataclass
from pathlib import Path

from testbed.label import Place

MANIFEST = "MANIFEST.json"


class PlumblineError(Exception):
    """Plumbline's output could not be obtained or understood."""


@dataclass(frozen=True)
class Output:
    findings: tuple[Place, ...]
    # True when a file was skipped or none was read. Silence then means nothing.
    incomplete: bool


def parse(text: str) -> Output:
    try:
        data = json.loads(text)
        if data["schemaVersion"] != 1:
            raise PlumblineError(f"unknown schemaVersion {data['schemaVersion']!r}")
        findings = tuple(Place(f["rule"], f["file"], f["line"]) for f in data["findings"])
        return Output(findings, bool(data["skipped"]) or data["summary"]["filesLinted"] < 1)
    except (ValueError, KeyError, TypeError) as e:
        raise PlumblineError(f"unexpected output: {type(e).__name__} {e}") from None


def run(binary: Path, case: Path, variant: str) -> str:
    command = [str(binary.resolve()), "--format", "json", "--fail-on", "never", variant]
    done = subprocess.run(command, cwd=case, capture_output=True, text=True, timeout=60)
    if done.returncode != 0:
        raise PlumblineError(f"exit {done.returncode} on {case.name}/{variant}: {done.stderr}")
    return done.stdout


def name(case: Path, variant: str) -> str:
    return f"{case.name}.{variant}.json"


def write_manifest(directory: Path, pin: str) -> None:
    files = {p.name: _sha256(p) for p in sorted(directory.glob("*.json")) if p.name != MANIFEST}
    text = json.dumps({"plumbline_commit": pin, "sha256": files}, indent=2)
    (directory / MANIFEST).write_text(text + "\n", encoding="utf-8")


def check_manifest(directory: Path, pin: str) -> None:
    """Refuse recordings that were edited, added, removed, or made by another version."""
    try:
        manifest = json.loads((directory / MANIFEST).read_text(encoding="utf-8"))
    except (OSError, ValueError) as e:
        raise PlumblineError(f"{directory / MANIFEST}: {e}") from None
    if manifest["plumbline_commit"] != pin:
        raise PlumblineError(f"recorded with {manifest['plumbline_commit']}, pin is {pin}")
    present = {p.name: _sha256(p) for p in directory.glob("*.json") if p.name != MANIFEST}
    if wrong := sorted(
        n for n in present.keys() | manifest["sha256"].keys()
        if present.get(n) != manifest["sha256"].get(n)
    ):  # fmt: skip
        raise PlumblineError(f"recording does not match its manifest: {', '.join(wrong)}")


def _sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()
