# plumbline-testbed

Small Soroban contracts with a known defect and a fixed twin, used to measure what
[Plumbline](https://github.com/use-plumbline/plumbline) catches and what it misses.

**Status: pre-alpha. Ten cases: Plumbline catches five and misses five.**

| Case | Defect | Plumbline |
|---|---|---|
| [auth-missing-direct](cases/auth-missing-direct) | Anyone can replace the admin | caught |
| [auth-wrong-party](cases/auth-wrong-party) | A stranger's own signature is enough to replace the admin | **missed** |
| [auth-missing-payout](cases/auth-missing-payout) | Anyone can empty the contract's token balance | **missed** |
| [auth-missing-upgrade](cases/auth-missing-upgrade) | Anyone can replace the contract's code | **missed** |
| [init-runs-twice](cases/init-runs-twice) | A second initialize replaces the admin | caught |
| [arithmetic-unchecked-add](cases/arithmetic-unchecked-add) | One huge amount makes every later call fail | caught |
| [arithmetic-in-helper](cases/arithmetic-in-helper) | The same overflow, one function away | **missed** |
| [arithmetic-truncating-cast](cases/arithmetic-truncating-cast) | A deposit of -1 is credited as 18446744073709551615 | **missed** |
| [panic-on-missing-entry](cases/panic-on-missing-entry) | Asking for something unknown fails without a reason | caught |
| [ttl-never-extended](cases/ttl-never-extended) | A stored entry is left to expire | caught |

Five of ten is a description of this list, not a detection rate. The misses were chosen
because Plumbline was expected to miss them. Each label says why.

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
