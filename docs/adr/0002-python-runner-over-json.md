# ADR 0002: the runner is Python and reads Plumbline's JSON

Status: accepted, 2026-12-25

The runner uses Plumbline only as a program: its JSON output, exit code and flags. It
imports none of its code, so it cannot share a bug with it, and sees what a user sees.

Go is needed only to build Plumbline itself. The runner uses the Python standard library
at run time.

Plumbline's output for each case is recorded with the commit that made it and a hash of
each file, so a contributor can score without Go. CI also builds the pinned commit and
scores it live, so a wrong recording does not survive.
