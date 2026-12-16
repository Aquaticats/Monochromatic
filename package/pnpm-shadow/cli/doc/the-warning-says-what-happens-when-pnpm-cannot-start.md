# A manifest warning leaves the pnpm launch undecided

## Symptom

A workspace with a literal dependency version prints a warning on `pnpm install`.
When only this shadow and an empty directory were on `PATH`,
the warning said `pnpm runs anyway` and `pnpm runs next with its own arguments and its own exit status`.
The same invocation then printed `pnpm-shadow: no real pnpm found on PATH`,
wrote nothing to standard output and exited with status 127.

## Cause

`warn_about_workspace` in `src/shim.rs` runs before the search for the real pnpm.
The scan can say it leaves the command alone.
It cannot tell whether pnpm will start.

## What the warning says

The first line names the workspace and counts the findings and notes.
The closing line includes this advice.

> This warning is advice only.
> It does not block pnpm.
> If pnpm starts,
> it receives your original arguments and returns its own exit status.

The search still names the shadow,
explains where to put the real pnpm and says why it omits empty directories.
A failure to find pnpm ends with 127.
A failure to start a selected program ends with 126.
The launch diagnostic describes the failure when it happens.
See [the search report](the-line-for-no-real-pnpm-names-each-entry-it-passed-over.md).

## Evidence at 2026-12-11T21:16:29-05:00

The Pi writer reproduced the contradiction in a private workspace with `left-pad` set to `1.3.0`.
It ran the report test and both executable cases in `tests/shim.rs` against the original program.
All three failed.
The first correction passed 220 tests with one helper skipped.
The writer's run reached its turn limit after the commits.

Codex shortened the advice so a successful run need not explain possible lookup failures.
The missing-program test requires a conditional warning and the real refusal.
The successful launch test checks that the stand-in receives `install --frozen-lockfile`
and that the caller receives the stand-in's distinct status.
All nine focused tests of the shortened advice passed.
Clippy and the Rust formatting check passed too.
Use `mise run //package/pnpm-shadow/cli:test` to check those cases together.

This account is unapproved.
It describes the source checkout.
It makes no claim about a published release.
