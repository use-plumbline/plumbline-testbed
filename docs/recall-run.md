# What Plumbline catches here, and what it misses

<!-- Written by `make report`. Edit the labels, not this page. -->

Plumbline [`b9b2334`](https://github.com/use-plumbline/plumbline/commit/b9b2334afa578f4482bfd0f803a045cc5d2d0b2d): **5 of 15 defects caught (33%), in this suite only.**

Each defect was written on purpose, and a test in its case performs the attack. Many were
chosen because Plumbline was expected to miss them, so the percentage describes this list
and not how Plumbline does on real contracts. Every case also has a corrected twin, and
Plumbline reports nothing on any of them.

## By rule

| Rule | Defects here | Caught | Known false alarms |
|---|---:|---:|---:|
| `contractmeta-missing` | 0 | 0 | 0 |
| `missing-auth` | 4 | 1 | 1 |
| `missing-reinit-guard` | 1 | 1 | 0 |
| `missing-ttl-extension` | 2 | 1 | 0 |
| `panic-in-contract` | 2 | 1 | 0 |
| `unchecked-arithmetic` | 2 | 1 | 0 |
| no rule for it | 4 | 0 | 0 |

A rule with no defects here has not been measured.

## Every case

| Case | What is wrong | Plumbline |
|---|---|---|
| [accounting-fee-credited](../cases/accounting-fee-credited) | Savers are credited with the fee they paid | **missed** |
| [arithmetic-in-helper](../cases/arithmetic-in-helper) | The same overflow, one function away | **missed** |
| [arithmetic-truncating-cast](../cases/arithmetic-truncating-cast) | A cast to u64 discards the high bits and the sign of a deposit | **missed** |
| [arithmetic-unchecked-add](../cases/arithmetic-unchecked-add) | One huge amount makes every later call fail | caught |
| [auth-claim-once](../cases/auth-claim-once) | Anyone can claim a prize before the winner does | **missed** |
| [auth-in-another-file](../cases/auth-in-another-file) | Correct code, with its check in another file | **false alarm** |
| [auth-missing-direct](../cases/auth-missing-direct) | Anyone can replace the admin | caught |
| [auth-missing-payout](../cases/auth-missing-payout) | Anyone can empty the contract's token balance | **missed** |
| [auth-missing-upgrade](../cases/auth-missing-upgrade) | Anyone can replace the contract's code | **missed** |
| [auth-on-one-path](../cases/auth-on-one-path) | Anyone can set the fee to zero | **missed** |
| [auth-wrong-party](../cases/auth-wrong-party) | A stranger's own signature is enough to replace the admin | **missed** |
| [init-runs-twice](../cases/init-runs-twice) | A second initialize replaces the admin | caught |
| [panic-in-helper](../cases/panic-in-helper) | A helper fails without a reason | **missed** |
| [panic-on-missing-entry](../cases/panic-on-missing-entry) | Asking for something unknown fails without a reason | caught |
| [ttl-never-extended](../cases/ttl-never-extended) | A stored entry is left to expire | caught |
| [ttl-one-entry-forgotten](../cases/ttl-one-entry-forgotten) | One of two stored entries is left to expire | **missed** |

## Why it missed them

- [accounting-fee-credited](../cases/accounting-fee-credited): No rule looks at amounts. Every call is authorized and every sum is checked, so nothing looks wrong one line at a time.
- [arithmetic-in-helper](../cases/arithmetic-in-helper): unchecked-arithmetic reads the body of each entry point and does not follow a call into a helper, even in the same file.
- [arithmetic-truncating-cast](../cases/arithmetic-truncating-cast): No rule looks at casts. unchecked-arithmetic covers + - * and their compound forms, and the addition here saturates.
- [auth-claim-once](../cases/auth-claim-once): missing-auth skips a function that stops when a key already exists, because that is how a contract is initialized once. Here the key holds the round, so the function runs once for every round.
- [auth-missing-payout](../cases/auth-missing-payout): missing-auth looks for storage writes. A token transfer writes nothing in this contract's own storage.
- [auth-missing-upgrade](../cases/auth-missing-upgrade): missing-auth looks for storage writes, and an upgrade is not one. Plumbline issue 3 proposes a rule for it.
- [auth-on-one-path](../cases/auth-on-one-path): missing-auth asks whether require_auth is called anywhere in the function. It does not ask whether every path to the write goes through it.
- [auth-wrong-party](../cases/auth-wrong-party): missing-auth asks whether anyone was asked to authorize, not whether it was the right party. The rule's own fix text warns about this shape.
- [panic-in-helper](../cases/panic-in-helper): panic-in-contract looks inside entry points only. This unwrap is in a function that an entry point calls.
- [ttl-one-entry-forgotten](../cases/ttl-one-entry-forgotten): missing-ttl-extension is satisfied by one extend_ttl on persistent storage anywhere in the file. Extending the name hides that the score is not extended.

## Why it was wrong to report

- [auth-in-another-file](../cases/auth-in-another-file): Plumbline reads one file at a time, so it cannot see that access::require_admin calls require_auth.
