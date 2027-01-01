# Adding a case

A case is one defect, small enough to read in a minute.

1. Copy an existing directory under `cases/`. The name is kebab-case and starts with the
   kind of defect, such as `auth-` or `arithmetic-`. Rename both packages to
   `<case>-vulnerable` and `<case>-fixed`.
2. Write `vulnerable/src/lib.rs`, and a test that **performs the attack and passes**. A
   defect without that test is an opinion.
3. Write `fixed/src/lib.rs`, and tests that the attack now fails and honest use still
   works. Plumbline must report nothing at all on it, so it needs a `contractmeta!`.
4. Run Plumbline on `vulnerable` and read every finding. Write `label.json`.
5. Run `make record PLUMBLINE=...` with a build of the commit in `plumbline.pin`, then
   `make report lint test`. The report rewrites [the results page](recall-run.md). Update the
   count in the README too: a test compares them.

Write the contract yourself. Do not copy one from a live protocol, an audit report or
Plumbline's own fixtures. Those fixtures were used to build the rules, so passing them
shows nothing new.

## label.json

| Field | |
|---|---|
| `expectation` | `detect`; `expected-miss` for a real defect Plumbline does not report; `expected-false-alarm` for correct code it reports anyway |
| `expected` | Rule, file and line of the defect, and `code` quoted from that line. In an `expected-miss`, `rule` is `null` if no rule exists. |
| `incidental` | Every other finding on the vulnerable contract, each with a `why`. Required even when empty: that says someone looked. |
| `miss_reason`, `fp_reason` | Required for `expected-miss` and `expected-false-alarm` |
| `rationale`, `impact`, `fix` | A sentence or two each |
| `test` | The test in `vulnerable/src/test.rs` that performs the attack |
| `authored_on` | Date |
| `limits` | Optional: what the case leaves out |

An `expected-miss` is not a failure of the case. It is the most useful kind there is.

## Outcomes

| Outcome | Run |
|---|---|
| `caught`, `clean`, `expected-miss-confirmed`, `expected-false-alarm-confirmed` | passes |
| `missed`: a labelled finding is absent | fails |
| `false-alarm`: a finding no label mentions | fails |
| `unexpected-catch`: a known miss is now reported | fails until the label is updated |
| `unable-to-analyse`: a file was skipped, or none was read | fails |

For a miss with a `null` rule, any finding on the defect's line that is not listed as
incidental counts as a catch.
