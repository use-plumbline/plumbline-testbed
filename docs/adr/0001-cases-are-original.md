# ADR 0001: every case is written for this repository

Status: accepted, 2026-12-25

Cases are not copied from live protocols, audit reports or Plumbline's fixtures.

- A copied live contract could point an attacker at deployed code.
- Plumbline's fixtures shaped its rules. Scoring against them would be circular.
- A real contract is long, and its other flaws would have to be labelled too.

The cost: the cases are tidier than real code, and they are the defects their authors
thought of. A result here is about this suite and nothing else.
