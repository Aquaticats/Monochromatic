# The daily update gives a Rust crate's `lint:types` the ten-minute TypeScript bound, and records a timeout without the error it saw

Note 2026-12-16T23:25:58-05:00:
the files under `package/mpm-shadow/cli` are now under `package/chromapm/cli`,
moved 2026-12-14 in `a0f1e99ce6`.

## Symptom

The daily update's check of `package/git-policy/cli.fuzz` reported a timeout where a compile error was expected at once:

```text
2026-11-28T17:34:18-05:00 <host name> mise[2050749]: daily-update: check timed-out in 600.5 s: package/git-policy/cli.fuzz lint:types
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

`package/monorepo-task/core-exec/src/daily-update-package-check-discovery.ts` maps a task name to a kind and a bound:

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
the journal of that run shows `check passed in 256.1 s: package/browserslist/core-rust lint:types`
and `check passed in 322.4 s: package/browserslist/core-rust lint:clippy`,
both cold at the same `CARGO_BUILD_JOBS=2`.

### The first command compiles the whole dependency graph before the crate's own errors exist

`package/git-policy/cli.fuzz/mise.toml`'s `lint:types` runs `cargo check --all-targets --locked --offline` first.
That command resolves 335 packages
(`cargo metadata --locked --offline --format-version 1` in the package,
`.packages | length`),
and rustc reaches the sidecar's own sources only after the wrapper,
the linter and about three hundred crates have compiled,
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

### A timed-out check's record dropped the first error it saw

`daily-update-check-run.ts` read the first error only for a check whose status was `failed`:

```ts
const found = status === 'failed' ? outcome.firstError ?? NO_ERROR_IN_OUTPUT : NO_ERROR_IN_OUTPUT;
```

so the journal line of a `timed-out` check never carried the error line,
even when the compile printed one before the stop.
The comparison that followed an update treated `timed-out` as `unknown`,
and an unknown check never became an issue
(`doc/planning/toolchain-always-latest.md`,
"Before and after,
in the same checkout").

## What this does not say

Nothing here says the compile was slow in a way a person should accept.
A cold `cargo check --all-targets` of this sidecar costs minutes on this host,
which is why the bound matters,
and the fix in section `What this does not say` is about the bound and the record,
not about the compile's speed.

## What the update does now

Fixed 2026-11-28T21:32:59-05:00 in `package/monorepo-task/core-exec` for issue 6692.
The two papers this record proposed are not the ones taken:
the kind comes from what a check's task runs,
and the record keeps a stopped check's first error.

### The kind comes from what the check's task runs

`checksFromTasks` (`src/daily-update-package-check-discovery.ts`)
reads what `mise tasks ls --all --json` prints for every task,
which is each task's `run` and the `shell` it runs them with,
and asks what a check runs before it asks what the check is called:

- A command that names the Rust toolchain
  (`cargo`,
  `clippy`,
  `nextest`,
  `rustc` or `rustup`) is a Rust check.
- A command that names only `tsc` or `tsrs` is a TypeScript check.
  `package/git-policy/cli`'s `lint:types` is the repository's `tsrs-filter` wrapper,
  so it keeps the ten-minute bound although its directory holds a `Cargo.toml`.
- A command that compiles Rust anywhere is a Rust check even when `tsc` or `tsrs` runs in the same task,
  because the compile is what the bound has to cover.
- A task a command runs through `mise run` is read too:
  `package/zfs/request-to-openzfs-kernel-device`'s `lint:types` names `lint:types:crate`
  (cargo check and clippy) and `lint:types:tooling` (`tsrs`),
  and it is a Rust check.
- A command that names neither tool takes the kind its task name gives it,
  as every check did before.
  On 2026-11-28 no check of the repository's 266 needed that answer.

The bounds keep their measured values
(`src/daily-update-check-bounds.ts`):
thirty minutes for a Rust check and ten for a TypeScript one.
The cold compile measured in section `The kind comes from what the check's task runs`,
584 s at the 66% CPU one check of six gets,
sits between the two,
which is why the thirty minutes stand and the ten did not.

The journal says how the pass split,
so a run shows which bound each check was given:

```text
daily-update: checking 266 package checks before the update: 47 rust and 219 typescript
```

### The checks this gives the Rust bound

Measured 2026-11-28T21:38:36-05:00 with the built discovery over the listing
`mise tasks ls --all --json` printed at 2026-11-28T21:24:28-05:00
(3338 tasks and 266 checks).
Before this change 32 checks were Rust,
all of them named `lint:clippy`;
after it 47 are,
and the 15 more are all named `lint:types`:

- `package/browserslist/core-rust`
- `package/catalog-specifier/core-rust`
- `package/codex-plugin/bash-limit`
- `package/cpu-temperature/cli`
- `package/dependency-catalog/core-native`
- `package/file-enforcer/cli`
- `package/file-enforcer/core-rust`
- `package/git-policy/cli.fuzz`
- `package/jsonc-edit/core-rust`
- `package/linter/monochromatic-lint`
- `package/linter/monochromatic-lint.fuzz`
- `package/mpm-shadow/cli`
- `package/xml-edit/core-rust`
- `package/zfs/request-to-openzfs-kernel-device`
- `package/zfs/request-to-openzfs-kernel-device.fuzz`

Six of those have no `lint:clippy` of their own,
so before this change the crate had no check at all under the Rust bound:
`package/codex-plugin/bash-limit`,
`package/cpu-temperature/cli`,
`package/git-policy/cli.fuzz`,
`package/linter/monochromatic-lint`,
`package/linter/monochromatic-lint.fuzz`
and `package/zfs/request-to-openzfs-kernel-device.fuzz`.

The other nine also run `lint:clippy`,
which was already a Rust check,
so their compile was bounded twice and only the `lint:types` half was short.

Ten packages carry both check tasks:
`package/browserslist/core-rust`,
`package/catalog-specifier/core-rust`,
`package/dependency-catalog/core-native`,
`package/file-enforcer/cli`,
`package/file-enforcer/core-rust`,
`package/git-policy/cli`,
`package/jsonc-edit/core-rust`,
`package/mpm-shadow/cli`,
`package/xml-edit/core-rust`
and `package/zfs/request-to-openzfs-kernel-device`.
Each of the two checks is read on its own,
which is the point:
`package/git-policy/cli`'s `lint:clippy` is Rust and its `lint:types` is TypeScript.

### Why not the package directory, and why not a declared kind

Three ways could tell a Rust check from a TypeScript one.
The first two were measured against every check the repository has today;
the third is the one that needs no reading of anything,
and it is rejected on what it costs.

#### What the package directory holds

A directory that holds a `Cargo.toml` is read as a Rust crate.
Wrong for two packages today.
`package/git-policy/cli` and `package/browserslist/core-rust` hold the same four files
(`Cargo.lock`,
`Cargo.toml`,
`package.json`,
`tsconfig.json`) and their `lint:types` are opposite kinds:
the first runs `tsc`,
the second runs cargo check and clippy.
The files cannot decide,
and this rule would give a `tsc` run the thirty-minute bound.
`package/music-player/android-app` is wrong the other way:
its crate is in a `rust` folder,
the package directory holds no `Cargo.toml`,
and its `lint:clippy` would be read as TypeScript and stopped at ten minutes
while `runAndroidClippy` compiles the crate for two ABIs.

#### What the task runs

The rule taken.
It reads what the update is about to run,
it is right for all 266 checks the repository has today,
and it stays right for a new package with no edit anywhere:
a Rust crate whose compile task is named `lint:types` is Rust because it runs cargo.

#### A declared kind

A field in each package's `mise.toml` saying which kind its check is.
Exact,
and the most expensive:
266 tasks carry it,
a new package's check silently gets the wrong bound until somebody writes the field,
and no test can tell a wrong declaration from a right one,
because the declaration is the only source.

### A stopped check keeps what it saw

`src/daily-update-check-run.ts` records the outcome's first error for a `timed-out` check
as well as for a `failed` one,
and the journal line carries it the same way.
The line the run in section `A stopped check keeps what it saw` would print now,
built from the format in that file and the run's own seconds and error code,
is this one;
no live timeout has printed it yet:

```text
daily-update: check timed-out in 600.5 s: package/git-policy/cli.fuzz lint:types (E0063)
```

`src/daily-update-check-comparison.ts` then reads that record as what it is:
a check stopped at its time bound after printing an error counts as a failure on that side.

- Passed before and stopped with an error after:
  newly red,
  and it gets an issue.
  The reason says "passed before the update and was stopped at its time bound after printing an error".
- Stopped with an error on both sides,
  or failed on one:
  already red,
  never reported again.
- Stopped with an error before and passing after:
  recovered.
- Stopped at its time bound without printing an error,
  or never run,
  on either side:
  still unknown,
  still named in the notification,
  and still without an issue,
  because nothing on that side says whether the package passes.

Before this change a check stopped at its time bound was unknown on either side whatever its output held,
so the run that printed `error[E0063]` and was stopped at 600.5 s opened no issue.

The tests are in `src/daily-update-package-checks.unit.test.ts`:
`checksFromTasks` reads the kinds above,
`runChecks` keeps a stopped check's error and names it on the journal line,
`compareChecks` reads that stop as a failure,
and one suite runs the whole update over the fixture and asserts the issue it opens.
