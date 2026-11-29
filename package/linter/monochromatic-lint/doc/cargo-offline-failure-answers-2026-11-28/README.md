# What cargo says when an offline resolution fails

Status:
unapproved and non-final.
Only the owner declares work complete.

What this folder holds:
the five failures a `cargo metadata --offline` gave in a throwaway cargo home on 2026-11-28,
the line of cargo's own source that builds each of them,
which of them the linter treats as a cold cache,
and which it treats as a check that could not be made.

## How each answer was produced

The clock read `2026-11-28T20:12:33-05:00` when the folder was written (`date --iso-8601=seconds`).
The cargo was 1.102.0-nightly (`ede6cefea 2026-11-11`),
the program of the nightly toolchain this machine runs,
and each run was a `systemd-run --user --scope --slice=agent-work.slice` scope,
with `MemoryMax=2G`,
`CPUQuota=100%`,
`TasksMax=64`,
`IOWeight=1`,
and `RuntimeMaxSec=120`.

Each run had its own `CARGO_HOME` in the round's scratch folder,
and each command was

```sh
cargo metadata --offline --locked --format-version 1 --manifest-path <manifest>
```

except the one whose lockfile had to exist first,
which ran `cargo generate-lockfile --offline --manifest-path <manifest>` before it.

- `no-matching-package.stderr`:
  a package depending on `libc = "0.2"`,
  with an empty `CARGO_HOME`,
  so the offline index holds no entry for the crate.
- `failed-to-select-a-version.stderr`:
  the same crate at `=0.0.0`,
  with the index entry for `libc` copied from this machine's cache and no version matching.
- `failed-to-download.stderr`:
  the same crate at `=1.0.0-alpha.5`,
  with the index entry copied and no `.crate` in the cache.
- `stale-lock-file.stderr`:
  a package whose lockfile was generated with no dependency,
  after a path dependency was added to its manifest.
- `manifest-parse-error.stderr`:
  a manifest whose `version` is `not-a-version`.

The paths inside the answers were the round's scratch folder.
They are part of the capture,
and no record cites them.

## Which of them a cold cache is

Cargo builds each line in its own source,
at the commit the installed version names,
downloaded as the source archive of `ede6cefea`:

- `no matching package named`,
  then the crate's name:
  `src/resolver/errors.rs:384`,
  `:432` and `:460`.
- `failed to select a version for the requirement`,
  then the name and the requirement:
  `src/resolver/errors.rs:256` and `:340`.
- `failed to download`,
  then the package id:
  `src/workspace/package.rs:420` and `:493`,
  whose cause is `attempting to make an HTTP request` followed by the offline flag that was specified
  (`src/util/network/http.rs:70` to `:74`).
- the word `cannot`,
  then `update the lock file` or `create the lock file`,
  the path,
  and `because` the locked flag `was passed to prevent this`:
  `src/ops/lockfile.rs:58` to `:68`.
- the manifest error with its own parse report:
  the TOML parser's message,
  which cargo prints after none of the phrases above.

The first three name a crate or an index entry the offline cache lacks,
which is what `cargo fetch` fills.
The last two name something fetching changes nothing about:
a lockfile the command was told not to write,
and a manifest cargo cannot read.

## What the linter does with each

`closure_cargo::answer_reports_a_cold_cache` reads the first `error` line of cargo's standard error,
as `cargo_error_line` selects it,
and tests the three phrases above.
A cold-cache answer is a missing prerequisite:
the package is skipped with `cargo fetch --locked` in its own directory,
the command that fills the cache.
Any other answer is a check that could not be made:

- in the dependency probe,
  `Dependencies::Unreadable` fails the package with status `2` at its `Cargo.toml`,
  quoting cargo's line and offering no fetch;
- in the driver check's resolve probe,
  `driver_unresolved` returns the failure,
  `DriverState::Unknown` records it,
  and a package the run then leaves unchecked fails with it at status `2`.

The constants the controls hold are the first lines of these captures,
each cited beside the control that holds it.

## What this folder does not hold

- A run with the network:
  every command was offline,
  and two copied one index entry from this machine's cache rather than fetching one.
- A `.crate` present but unreadable,
  a git source,
  a replaced source,
  and a vendored directory:
  none was produced,
  so no phrase for those is claimed.
- A real `cargo dylint` and a real rustup:
  the rules of the round forbid both,
  and every statement about them here is from their source or from the record beside this package.
