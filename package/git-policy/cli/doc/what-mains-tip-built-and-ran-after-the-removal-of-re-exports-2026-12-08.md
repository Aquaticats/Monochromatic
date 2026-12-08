# What `main`'s tip built and ran after the removal of re-exports

Unapproved and non-final:
the owner declares completion.
This page states what one round ran on a rented machine against `main`'s tip
after `c1d16c93bf` removed the re-exports outside index files,
and what it left open.

## The commit of `main` this page is about

`5507aa97e98c3ab50ab5cd098f90a978a69a3961`
(2026-12-08T08:32:37-05:00),
which the round fetched and merged with plain `git merge origin/main` before its first run.
The tip holds:

- `c1d16c93bf`
  (2026-12-08T07:24:25-05:00),
  which removed the re-exports outside index files;
- `a2b433cd14`
  (2026-12-08T08:24:44-05:00),
  the merge of the round whose two-file loop between the slot identity's publication and its one winner is gone;
- `486d75fa38`
  (2026-12-08T08:30:59-05:00),
  the merge of the round whose two-file loop between the landing location and the repository read adapter is gone.

## The six runs

Each run was made once on one rented machine of the round's prefix `iv-`,
and each of its logs holds `git rev-parse HEAD` as its first line
and the run's exit status as its last.
The machine's name is left out of this page:
the round's rule keeps a machine's label out of every file of its branch.

### `cargo check`, every target

Green, exit 0.
The crate's own line, `cargo check --locked --offline --all-targets`,
ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 54s``,
and the fuzz sidecar's line beside it
ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 50.85s``.
No `error[` line and no crate warning stands in either line's output.
The call printed
`RENTED-MACHINE: sources changed since the last unpack: every file, because this machine holds no tree from an earlier call`,
which is what a machine's first call prints,
and its highest memory in use was 6,143 MiB.
The whole call took 387 seconds,
of which the machine's own creation and preparation is the first part.
Its log is the round's kept `check-every-target-at-5507aa97e9.log`.

### Clippy, every target, warnings denied

Not run yet.

### The format check

Not run yet.

### The whole library target

Not run yet.

### The whole `source_guard` module

Not run yet.

### The executable's test target

Not run yet.

## Every failing test, and whose it is

Not known yet.

## Mends

None yet.

## What this page does not state

It is one round's run of one commit,
not a gate's result,
and it leaves open what the coordinating session does with a failure it names.
