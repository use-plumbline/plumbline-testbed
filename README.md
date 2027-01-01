# plumbline-testbed

Small Soroban contracts with a known defect and a fixed twin, used to measure what
[Plumbline](https://github.com/use-plumbline/plumbline) catches and what it misses.

**Status: pre-alpha.** 16 cases, and [what came of each](docs/recall-run.md). The current result:
5 of 15 defects caught (33%), in this suite only. The other case is correct code that Plumbline
reports anyway.

The percentage describes this list and is not a detection rate. Most of the misses were chosen
because Plumbline was expected to miss them, and each label says why.

## Why

Plumbline's own corpus runs it over real contracts and has a person read every finding.
That measures how often it is right when it speaks. It cannot measure what it failed to
say, because nobody knows every defect in a real contract. Here the defects are known,
so silence can be scored.

## How it works

Each case has a `vulnerable` contract whose test performs the attack, a `fixed` contract
whose test shows the attack failing, and a [label](docs/adding-a-case.md) naming the line
and the rule. The runner compares Plumbline's output with the label:

- a finding nobody listed fails the run, on either contract;
- a defect expected to be missed but now caught also fails, so the label gets updated;
- a file Plumbline skipped is "unable to analyse", never a pass.

## What it is not

- Not a coverage claim. The cases are defects someone chose to write, so a rate over
  them says nothing about real contracts. No percentage is shown below 5 cases.
- Not a comparison of tools.
- Not a collection of exploits. Every contract was written for this repository, and
  nothing here touches a network.

**Never deploy anything from `cases/`.**

## Quick start

Needs Rust (rustup installs the pinned version) and Python 3.12 or newer.

```sh
git clone https://github.com/use-plumbline/plumbline-testbed.git
cd plumbline-testbed
python -m pip install -r runner/requirements-dev.txt
make test
make score
```

`make score` reads recorded output. To run a real build of Plumbline, pass
`PLUMBLINE=path/to/plumbline`. [`plumbline.pin`](plumbline.pin) is the commit the labels
were written against.

## Contributing

One case is one pull request: see [docs/adding-a-case.md](docs/adding-a-case.md).

## Licence

Apache-2.0
