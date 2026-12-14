# Checking an explicit Cargo base without starting Git

On 2026-12-14 Codex measured `cargo-shadow` at `9d662e9498` against the published GNU x86-64 build of `0.1.5-alpha.51`.
A full SHA-1 supplied as `CARGO_SHADOW_TRUST_BASE` took one fewer Git start on a warm checkout.

## What the command did

The temporary repository contained one workspace with a satisfied lockfile,
no dependencies and `trustLockfile = true`.
The test set `CI=true` and supplied the full commit ID of the fixture.
The shadow ran as `cargo build --locked --offline` with its own home and Cargo cache.
A stand-in for Cargo printed its arguments and exited successfully.
Every run delivered the same arguments and left the tracked inputs unchanged.

The prior build and the candidate used the same installed Git wrapper.
An execution trace of each warm command counted two Git calls before the change and one after it.
Both asked `git check-ignore` about the crate folder.
Only the prior build asked `git rev-parse` about the commit.
Tracing was off for the timings.

## Elapsed time with a warm cache

Each environment had nine rounds.
The starting program rotated among the published binary,
the candidate and a byte-identical copy of the candidate.
The table gives median milliseconds per invocation.
It measures wrapper overhead and excludes compilation.

| User manager | Published | Candidate | Candidate copy |
| --- | ---: | ---: | ---: |
| Workstation session available | 51.19 | 8.82 | 8.99 |
| Private runtime directory with no session bus | 842.56 | 9.09 | 9.27 |

The second row includes the waits incurred when the extra process needs a scope and the user manager cannot answer.
Those waits depend on the session.
A cold lookup can still ask Git where it reads its system configuration.

## What still goes to Git

A complete spelling alone does not prove the object is a commit.
The same repository checks and object reader that verify a local reference must also verify the supplied commit.
`src/git_base_tests.rs` covers lowercase and uppercase IDs for loose and packed commits distinct from `HEAD`,
with the Git program unavailable during the lookup.
The other control passes a symbolic name,
an expression,
a short ID,
an annotated tag object,
a blob and an absent object.
Git verifies each of these once and the two invalid objects cannot select a different base.

Codex ran the commands and tests.
The release review checked the diff and source independently.
This report records no subsequent user acceptance or rejection.
