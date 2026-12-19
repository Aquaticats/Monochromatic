# `cargo-shadow` removes a damaged Cargo last-use database

## The decision

Before each cargo command,
`cargo-shadow` checks Cargo's last-use database (`.global-cache` in the Cargo home) with a read-only SQLite check,
and removes it when SQLite reports it damaged,
so Cargo makes a fresh one.
The check lives in `cargo-shadow` (`package/cargo-shadow/cli`),
not in a package of its own;
its README,
section "The last-use database check",
says what it does now.

## In the owner's words

On 2026-12-19 every cargo command on this machine warned
"failed to save last-use data ... database disk image is malformed".
Asked in the question tool what to do with the damaged `~/.cargo/.global-cache`,
the owner answered:
"Delete it,
and setup a cron (or something) to auto delete it every time this happens."
Claude Code deleted it at 2026-12-19T04:46Z,
and Cargo made a healthy one.

A first attempt built the automatic part as a TypeScript package of its own
(`1dd9902e072` on `feat/cargo-home-global-cache-repair`,
since deleted).
The owner:
"What?
NO!
It shouldn't be its own package!"
then "Sorry I didn't catch it earlier."
and "We have cargo shadow."

## What was built and who checked it

- The check itself,
  merged as `b9f869c7062`:
  written by a Pi writer on the virtual writer pool,
  held by three gate reviews on Claude Sonnet,
  merged by Claude Code after 1,720 `cargo-shadow` tests,
  `clippy` and `rustfmt` passed on the merged tree.
  It deletes only under Cargo's `.package-cache` lock and only the file it assessed,
  and a record per Cargo home makes an unchanged database cost three system calls.
- A cause inside `cargo-shadow`,
  reproduced on disposable Cargo homes
  (`package/cargo-shadow/cli/doc/the-private-cargo-namespace-writes-its-global-cache-journal-into-the-shared-cargo-home-2026-12-19.md`):
  an agent run's private Cargo namespace kept the database private but not its journal,
  so the journal landed in the shared Cargo home.
  Whether this caused the damage of 2026-12-19 is not proven.
  The fix,
  a private tmpfs Cargo home for each namespaced build,
  merged as `43549d4ae5d` after three gate reviews,
  by the same route.
- The removal line names the first damage row SQLite printed and counts the rest (`760b39ddc44`).
- `cargo-shadow` `0.1.5-alpha.57` (published 2026-12-19T08:21Z) carried the first two,
  and `0.1.5-alpha.58` (published 2026-12-19T09:55Z) the shorter line;
  an alpha goes to this repository's GitHub release only.
  Both were installed here with `mise run chromapm:update -- cargo:monochromatic-cargo-shadow`.
  On a scratch Cargo home holding a copy of the damaged database,
  the installed `0.1.5-alpha.57` removed it with one line,
  Cargo made a fresh database that passes `quick_check`,
  and the next run printed nothing.

Each gate review on Claude Sonnet is kept whole in
[`cargo-shadow-removes-a-damaged-cargo-last-use-database-gate-reviews-2026-12-19/`](cargo-shadow-removes-a-damaged-cargo-last-use-database-gate-reviews-2026-12-19/),
with the review of the per-build cost change made the same day.

No owner acceptance of the built check is on record yet.
