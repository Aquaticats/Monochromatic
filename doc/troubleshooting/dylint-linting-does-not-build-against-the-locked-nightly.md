# `dylint_linting` 6.4.0 does not compile against the locked nightly, so `rust/avoidable-closure` reports a processing failure on every package

Note 2026-12-16T23:25:58-05:00:
`package/mpm-shadow/cli/src/main.rs` is now `package/chromapm/cli/src/main.rs`,
moved 2026-12-14 in `a0f1e99ce6`.

Recorded 2026-11-30T21:06:00-05:00.
Unapproved and non-final:
a round of issue 6766 met this while running the repository's linter,
found the cause and what the next release of the tool will do,
and could not build the rule.

Note 2026-12-15T18:56:48-05:00:
the file this record cites as `toolchain.lock.json` is now `chromapm.lock.json` (renamed on 2026-12-14 in `f6f0e0ef8b`),
and its line numbers stay as the record of the runs of 2026-11-30 and 2026-12-08.

## Symptom

`mise run lint:monochromatic-lint -- <path>` reports,
for every Rust package it selects,
an error-level finding whose code is `core/processing-failure` and whose message
begins `rust/avoidable-closure could not check this package: cargo dylint exited with 1`,
and the task exits 2 even when every other rule is clean.
The end of cargo's messages,
quoted from the run of 2026-11-30:

```text
error[E0603]: enum `ErrorOutputType` is private
   --> <cargo home>/registry/src/index.crates.io-1949cf8c6b5b557f/dylint_linting-6.4.0/src/lib.rs:794:66
    |
794 |         rustc_session::EarlyDiagCtxt::new(rustc_session::config::ErrorOutputType::default());
    |                                                                  ^^^^^^^^^^^^^^ private enum
```

Everything else the linter reports stays readable,
and the run exits 2 because one rule could not run at all.

## Root cause

The toolchain the run used is the one `toolchain.lock.json` pins
(`rust.version` is `nightly-2026-11-30`,
`toolchain.lock.json:496` to `:520`),
and the closure rule's library takes `dylint_linting` from the catalog's `>=6.4.0`
(`rust-catalog.toml:61`),
which the package's lock resolves to `6.4.0`
(`package/linter/monochromatic-lint-closure/Cargo.lock:236` to `:238`).

`dylint_linting` 6.4.0 builds its own driver against the running nightly,
and one function in it names the early diagnostic's output type:

```rust
// <cargo home>/registry/src/index.crates.io-1949cf8c6b5b557f/dylint_linting-6.4.0/src/lib.rs:792-796
#[rustversion::since(2024-03-05)]
fn early_error(msg: impl Into<rustc_errors::DiagMessage>) -> ! {
    let handler =
        rustc_session::EarlyDiagCtxt::new(rustc_session::config::ErrorOutputType::default());
    handler.early_fatal(msg)
}
```

In `nightly-2026-11-30` that type is no longer in `rustc_session::config`:
it is defined in `rustc_session::output`
(`.../rustc-session/src/output.rs:361`,
`pub enum ErrorOutputType`),
and `config.rs` only imports it privately
(`.../rustc-session/src/config.rs:44`,
`use crate::output::{ErrorOutputType, ...}`).
The private import is why the build fails instead of reading the type.
So the failure is not the repository's:
it is one release of a third-party tool against a nightly newer than the API it was written for.

Upstream has the fix,
and no release carries it yet.
The PR is `trailofbits/dylint` 2203,
"Infer early diagnostic output type across nightlies",
merged 2026-11-24,
whose body says it keeps the driver compatible with "nightly toolchains that moved `ErrorOutputType`
out of `rustc_session::config`".
The newest release on the same day is 6.4.0,
tagged 2026-11-10,
so the fix is on the default branch and in no tag this repository can require.

## Verification

Run on 2026-11-30,
from a worktree at `629b665a30`,
in a scope with `MemoryMax=8G`,
`CPUQuota=250%`,
`TasksMax=1024`,
`RuntimeMaxSec=2400`:

```sh
mise run lint:monochromatic-lint -- package/pnpm-shadow/cli/src/shadow_identity/arrival_marker.rs
```

- Without `RUSTUP_TOOLCHAIN` in the environment the run fails as quoted in section `Verification`.
  The linter's own warm step said so in its own words:
  `lint:monochromatic-lint: the Dylint driver warm step exited 1; the lint run continues, and the closure rule reports the gap it meets beside its findings`.
- The same failure holds when the run is given `RUSTUP_TOOLCHAIN=nightly-2026-11-30` directly,
  which is the value `toolchain.lock.json:512` declares,
  so it is not a missing variable that a person could set.
- What does work in the same run:
  every rule that does not need the driver.
  On that 2026-11-30 run,
  `markdown/semantic-line-breaks` and its `-at-no-boundary` class reported,
  as did `rust/max-lines` and `rust/require-rustdoc`,
  all on the file the run was given,
  which is what made the round's own findings readable despite the missing rule.

## Verified workarounds

None that a round may apply:
the fix is a newer `dylint_linting`,
and installing or upgrading a tool on this machine is the coordinating session's step
(`AGENTS.md` rules `CM7` and `UPN`),
not a run's.

The one that needs no change here is a lock refresh once a release carries PR 2203:
the catalog already asks for `>=6.4.0` (`rust-catalog.toml:61`),
so the next `cargo update` of that crate in `package/linter/monochromatic-lint-closure`
picks the fixed release up with nothing else to edit.
Its tradeoff:
the closure rule is checked against whatever nightly that release supports,
so the pinned nightly may have to move with it.

## What does not work

- Setting `RUSTUP_TOOLCHAIN` was tried,
  for the reason the linter's own body names
  (`package/monorepo-task/core-exec/src/lint-monochromatic-lint.ts`,
  the comment above `rustToolchainChannelFromLock`):
  the value reaches `cargo` and the driver's build alike,
  and the build fails the same way.
- Reading the run's exit status as a finding about the code:
  a `core/processing-failure` names the rule that could not run,
  never a line a person wrote.
  A round that reads it as its own defect will hunt a defect in its own file that is not there.

## Upstream filing decision

Nothing to file.
The six constraints,
walked on 2026-11-30:

1. Is it upstream's fault?
   Yes:
   the failing line is `dylint_linting` 6.4.0's own,
   and the type moved in the compiler's public API
   (`rustc_session::output::ErrorOutputType`).
2. Can upstream fix it?
   Yes,
   and it has:
   PR 2203 is merged.
3. Are they supporting this use case?
   Yes:
   the PR's own description says the change is for nightlies that moved that type.
4. Would the repo welcome our contribution?
   Not asked,
   because nothing needs contributing:
   the fix is already merged.
5. Will they likely fix it?
   Already fixed,
   and unreleased.
6. Have we prototyped a minimal fix?
   Not needed:
   the fix exists on their default branch,
   and the only thing missing is a release.

The duplicate search was `gh search issues --repo trailofbits/dylint "ErrorOutputType"` and
`gh search prs --repo trailofbits/dylint "ErrorOutputType"` on 2026-11-30:
the issue search answered nothing,
the PR search answered 2203.

Its selection link (`https://github.com/trailofbits/dylint/pull/2203`) was not opened in a browser:
this round had no browser tool,
the local installed source in section `Upstream filing decision` is what the root cause rests on,
and the PR is named for the next reader to check.

## The same failure on `nightly-2026-12-08`

Measured 2026-12-08T04:45:29-05:00 to 2026-12-08T04:48:34-05:00,
from a worktree of the branch that wrote this section,
before its merge of `main` at `af4b5d9ebb`,
in scopes with `MemoryMax=8G`,
`CPUQuota=200%`,
`TasksMax=1024`,
`IOWeight=1` and `RuntimeMaxSec=1200`.

The pinned nightly has moved on
(`toolchain.lock.json:455` is `nightly-2026-12-08`)
and the closure library's lock still resolves `dylint_linting` to `6.4.0`
(`package/linter/monochromatic-lint-closure/Cargo.lock:236` to `:238`),
so the failure is unchanged in kind and changed in its own words.

```sh
mise exec -- .cache/toolchain-bin/monochromatic-lint <a file of the package>
```

Two shapes stand one behind the other.
With the repository's `cargo` wrapper first in `PATH` the driver's build stops before anything is compiled
(`doc/troubleshooting/dylint-driver-build-needs-a-rustup-proxy-cargo.md`),
and the end of cargo's messages says:

```text
error: linking with `dylint-link` failed: exit status: 1
 = note: Error: environment variable not found: RUSTUP_TOOLCHAIN
```

With `/usr/bin` first in `PATH` the rustup proxy `cargo` runs the driver's build,
so the driver is built and the rule's own library stops instead.
The linter quotes only the end of cargo's messages,
so the header of the compiler's error is not in what it printed;
what it printed is:

```text
    |
 44 | use crate::output::{ErrorOutputType, OutputType, OutputTypes, ResolveDocLinks};
    |                     ^^^^^^^^^^^^^^^
help: consider importing this enum instead
    |
794 -         rustc_session::EarlyDiagCtxt::new(rustc_session::config::ErrorOutputType::default());
794 +         rustc_session::EarlyDiagCtxt::new(rustc_session::output::ErrorOutputType::default());
    |

error: could not compile `dylint_linting` (lib) due to 1 previous error
```

So the type is once more not reachable at the path `6.4.0`'s line 794 names.
The path the compiler's own help suggests is the one the 2026-11-30 reading in section `The same failure on nightly-2026-12-08` found it in.
The help line is the one E0603 carries,
the error for a private item,
which the run of 2026-11-30 printed with its header:
the enum `ErrorOutputType` is private at the path line 794 names.
The caret stands on `rustc_session`'s own import of that enum
(`use crate::output::{...}`),
and the help names the path at which the enum is public.

What the linter reports either way is the same:
one `core/processing-failure` finding,
`rust/avoidable-closure could not check this package: cargo dylint exited with 1`,
naming the package's `Cargo.toml` and no line a person wrote,
and the run exits 2 even where every other rule is clean.
A control on an unchanged non-test source file of the same crate
(`package/mpm-shadow/cli/src/main.rs`) reports the same failure,
so it is no file's change that causes it;
the same control on a `*_tests.rs` file exits 0,
because the repository configuration turns `rust/avoidable-closure` off for those
(block `rust-exemptions` of `monochromatic-lint.config.jsonc`).
No workaround in section `The same failure on nightly-2026-12-08` was applied:
none of them is a round's to apply,
for the reason this page gives.

## What a later reader has to check

Whether a `dylint_linting` release newer than 6.4.0 carries PR 2203.
If one does and the closure rule still reports this failure,
the cause is somewhere else and this doc is stale.
