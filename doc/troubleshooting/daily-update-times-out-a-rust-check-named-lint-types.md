# The daily update gives a Rust crate's `lint:types` the ten-minute TypeScript bound, and records a timeout without the error it saw

## Symptom

The daily update's check of `package/git-policy/cli.fuzz` reported a timeout where a compile error was expected at once:

```text
2026-11-28T17:34:18-05:00 cachyos-pc1 mise[2050749]: daily-update: check timed-out in 600.5 s: package/git-policy/cli.fuzz lint:types
```

That line is from `journalctl --user --unit toolchain-daily-update --since '2026-11-27' --lines 200000`,
and it was the only line the run printed for this package.
The tree at the time did not compile:

```text
error[E0063]: missing field `commit_correction` in initializer of `FindingEvent`
error[E0063]: missing field `common_directory_outside_a_worktree` in initializer of `RepositoryLocation`
```

(issue 6683;
both were reproduced in that round's worktree with
`cargo check --locked --offline --all-targets` in `package/git-policy/cli.fuzz`).

## Root cause

Three facts combine,
and none of them is the compile error.

### The bound a check gets is chosen by its task name

`package/monorepo-task/core-exec/src/daily-update-package-check-discovery.ts`
maps a task name to a kind and a bound:

- `RUST_CHECK_TASK = 'lint:clippy'` gets `RUST_CHECK_TIMEOUT_MS`,
  thirty minutes.
- `TYPESCRIPT_CHECK_TASK = 'lint:types'` gets `TYPESCRIPT_CHECK_TIMEOUT_MS`,
  ten minutes.

The task name decides,
never the package.
This Rust crate's compile task is `//package/git-policy/cli.fuzz:lint:types`,
so its check was given 600 s.
Every Rust crate whose compile task is named `lint:types` is in the same position:
with the same limit,
the journal of that run shows
`check passed in 256.1 s: package/browserslist/core-rust lint:types`
and
`check passed in 322.4 s: package/browserslist/core-rust lint:clippy`,
both cold at the same `CARGO_BUILD_JOBS=2`.

### The first command compiles the whole dependency graph before the crate's own errors exist

`package/git-policy/cli.fuzz/mise.toml`'s `lint:types` runs
`cargo check --all-targets --locked --offline` first.
That command resolves 335 packages
(`cargo metadata --locked --offline --format-version 1` in the package,
`.packages | length`),
and rustc reaches the sidecar's own sources only after the wrapper,
the linter and about three hundred crates
have compiled,
so a source error cannot be printed at once.
Measured on 2026-11-29 in the worktree of issue 6683,
with `commit_correction` taken out again and a build directory that did not exist
(`CARGO_BUILD_BUILD_DIR` and `CARGO_TARGET_DIR` pointed at an empty folder),
`CARGO_BUILD_JOBS=2`:

- `CPUQuota=200%`:
  213 s,
  then `error[E0063]: missing field 'commit_correction' in initializer of 'FindingEvent'`.
- `CPUQuota=66%`,
  the share one check of six gets from the update service's 400%:
  584 s,
  sixteen seconds inside the ten minutes the check is given,
  so a host a few percent busier reaches that bound with the compile still unfinished.
  The 600.5 s in the journal is that compile on such a host.

The daily update's service carries `CPUQuota=400%`,
starts two Rust and four TypeScript checks at once,
and gives every check `CARGO_BUILD_JOBS=2`
(`CHECK_ENVIRONMENT` in `daily-update-check-effects.ts`),
so one Rust check's two compiler processes share about 66% of a core between them unless the other checks are idle.

`doc/planning/catching-a-stale-fuzz-sidecar-lockfile.md`
measured the same command from an empty target directory at 400% CPU on 2026-11-10:
5 m 58 s.
A tree that has grown since then does not get cheaper.

### A timed-out check's record drops the first error it saw

`daily-update-check-run.ts` reads the first error only for a check whose status is `failed`:

```ts
const found = status === 'failed' ? outcome.firstError ?? NO_ERROR_IN_OUTPUT : NO_ERROR_IN_OUTPUT;
```

so the journal line of a `timed-out` check never carries the error line,
even when the compile printed one before the stop.
The comparison that follows an update treats `timed-out` as `unknown`,
and an unknown check never becomes an issue
(`doc/planning/toolchain-always-latest.md`,
"Before and after,
in the same checkout").

## What this does not say

Nothing here says the compile was slow in a way a person should accept.
A cold `cargo check --all-targets` of this sidecar costs minutes on this host,
which is why the bound matters,
and the fix below is about the bound and the record,
not about the compile's speed.

## What would fix it

- Choose the kind from the package rather than from the task name:
  a check whose package directory holds a `Cargo.toml` is a Rust check and takes the thirty-minute bound.
  `checksFromTaskNames` already derives each package directory from the task name,
  so the discovery can read that directory.
- Record the first error for a `timed-out` check as well as for a `failed` one,
  so the journal names what the check printed before its bound passed.

Neither is done yet:
the round that found this had no brief to change the daily update,
and the update is unattended automation whose own tests would have to change with it
(`package/monorepo-task/core-exec/src/daily-update-package-checks.unit.test.ts`).
Issue 6692 tracks it.
