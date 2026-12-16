# Dylint 6.4.0 stops compiling on nightlies at or past 2026-11-24: `ErrorOutputType` is a private import

Note 2026-12-15T19:31:53-05:00:
Dylint 6.5.0 (2026-12-09) and 6.6.0 (2026-12-11) hold the fix this record waited for,
pull request 2203,
and `chromapm.lock.json` has named 6.6.0 since.
The crate stopped compiling again for another reason on `nightly-2026-12-15`.

Note 2026-12-15T18:55:05-05:00:
`toolchain.lock.json` is now `chromapm.lock.json`,
and `toolchain:update` is now `chromapm:update`,
renamed on 2026-12-14 in `f6f0e0ef8b` (`doc/decision/chromapm-adoption.md`).
Records of earlier moments keep the names of their time.

Evidence date 2026-11-29,
readings timed at 2026-11-29T20:46:42-05:00 through 2026-11-29T21:00:31-05:00,
host with `dylint_linting`,
`dylint_driver`,
`dylint_testing`,
`cargo-dylint` and `dylint-link` 6.4.0,
the four toolchains `rustup toolchain list` already held
(`nightly`,
`nightly-2026-11-16`,
`nightly-2026-11-28`,
`nightly-2026-11-29`),
and no `~/.dylint_drivers` directory at all.
Upstream tag `v6.4.0` is commit `703f588db3e50ca3519bc9abea2eac2a9308a70d`;
the compiler change is `rust-lang/rust` pull request 166270,
merge commit `3fe859e015449fa7ec5e9243a9bc51bee833f509`;
the fix is `trailofbits/dylint` pull request 2203,
commit `a7c307ff5d0efa930d0c653ff8258abfd16d86f7`.
Every citation of a source this repository does not own is pinned to one of those three commits.

## Symptom

Anything that compiles the Dylint library crate on a nightly at or past 2026-11-24 stops in that crate,
before any lint library or fixture is built.
The compiler prints this,
verbatim from the arm recorded under "Verification" (paths printed here as that run printed them):

```text
error[E0603]: enum `ErrorOutputType` is private
   --> /home/user/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/dylint_linting-6.4.0/src/lib.rs:794:66
    |
794 |         rustc_session::EarlyDiagCtxt::new(rustc_session::config::ErrorOutputType::default());
    |                                                                  ^^^^^^^^^^^^^^^ private enum
    |
note: the enum `ErrorOutputType` is defined here
   --> /home/user/.rustup/toolchains/nightly-2026-11-29-x86_64-unknown-linux-gnu/lib/rustlib/rustc-src/rust/compiler/rustc_session/src/config.rs:44:21
    |
 44 | use crate::output::{ErrorOutputType, OutputType, OutputTypes, ResolveDocLinks};
    |                     ^^^^^^^^^^^^^^^
help: consider importing this enum instead
    |
794 -         rustc_session::EarlyDiagCtxt::new(rustc_session::config::ErrorOutputType::default());
794 +         rustc_session::EarlyDiagCtxt::new(rustc_session::output::ErrorOutputType::default());
    |

For more information about this error, try `rustc --explain E0603`.
error: could not compile `dylint_linting` (lib) due to 1 previous error
```

The surfaces that reach it:

- A package that depends on `dylint_linting` 6.4.0 and is built with such a nightly,
  through its own `cargo build` or `cargo test`:
  measured,
  this is the arm above.
- `cargo dylint`,
  and so this repository's closure check.
  The linter keeps the end of cargo's messages,
  so its finding carries the tail of that diagnostic and not the `error[E0603]` header.
  The planning page's M12 arm A recorded the finding's message as beginning
  "rust/avoidable-closure could not check this package:
  `cargo dylint` exited with exit status:
  1" (`doc/planning/monochromatic-lint-who-provides-the-dylint-driver-and-what-a-skipped-rule-returns.md`,
  section "M12:
  Answer I on the channel's current compiler").
  That round did not re-run the linter;
  the skip and its status belong to another round.
- `dylint_driver` 6.4.0,
  the driver crate,
  holds the same construct at `driver/src/lib.rs:185` under the same version arm,
  so a from-scratch driver build on such a nightly should stop the same way.
  That is a source read,
  not a run:
  see "What does not work" for why the driver build was not run here.

One reading in the earlier record needs correcting.
`doc/troubleshooting/dylint-driver-build-needs-a-rustup-proxy-cargo.md`
quotes the location as `dylint_linting-6.4.0/src/lib.rs:794:59`,
and this round's run prints `794:66`.
The line is the same;
the column is where the error's span starts.
Column 59 is the `config` segment of the path,
column 66 the `ErrorOutputType` segment,
and this compiler underlines the second.
Anything keyed to the column should use the compiler's own output.

## Root cause

Five steps,
each cited.

### Step 1: the compiler moved `ErrorOutputType` out of `rustc_session::config`

`rust-lang/rust` pull request 166270,
"Output type refactors & change analysis query into required_analysis",
merged 2026-11-23T06:33:49Z as commit `3fe859e015449fa7ec5e9243a9bc51bee833f509`,
moved the type.
Its own description says:

> We split OutputType from `config.rs` to `output.rs`

and its file list shows `compiler/rustc_session/src/config.rs` losing 296 lines and gaining three,
with `compiler/rustc_session/src/output.rs` gaining 301.

At that commit the enum is declared in the new module,
at [output.rs:361][rust-output-361]:

```rust
// compiler/rustc_session/src/output.rs (commit 3fe859e0)
/// The type of diagnostics output to generate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ErrorOutputType {
```

and the module holding it is public,
at [lib.rs:29][rust-lib-29]:

```rust
// compiler/rustc_session/src/lib.rs (commit 3fe859e0)
pub mod output;
```

### Step 2: `config` keeps a private import of it, so the old path is an error a reader has to interpret

The same commit left one line importing the type into `config`,
at [config.rs:44][rust-config-44]:

```rust
// compiler/rustc_session/src/config.rs (commit 3fe859e0)
use crate::output::{ErrorOutputType, OutputType, OutputTypes, ResolveDocLinks};
```

`config` is a public module and that `use` is private,
so a path that goes through it names an item that exists but is not visible there.
That is E0603,
not an unresolved name,
and the compiler's own note points at exactly that line,
which is the `note:` and `help:` pair quoted under "Symptom".

Before the move the type was declared in `config` itself,
which is why the old path worked for Dylint:
at [config.rs:886][rust-config-886] of commit `5f4effd579500175af844241eb179e756190f1e7`,
the compiler the installed `nightly-2026-11-16` toolchain carries,
the line reads `pub enum ErrorOutputType {`.

### Step 3: Dylint 6.4.0 names the old path under an arm every modern nightly matches

At tag `v6.4.0` the library crate names the path five times,
at `utils/linting/src/lib.rs:762`,
`:773`,
`:780`,
`:787` and `:794`,
each inside its own `#[rustversion::…]` arm.
Only the last arm is compiled on any nightly since 2024-03-05,
and it is the one that fails,
at [utils/linting/src/lib.rs:791-796][dylint-6-4-0-linting-791]:

```rust
// utils/linting/src/lib.rs (tag v6.4.0)
#[rustversion::since(2024-03-05)]
fn early_error(msg: impl Into<rustc_errors::DiagMessage>) -> ! {
    let handler =
        rustc_session::EarlyDiagCtxt::new(rustc_session::config::ErrorOutputType::default());
    handler.early_fatal(msg)
}
```

The driver crate carries the same construct at `driver/src/lib.rs:153`,
`:164`,
`:171`,
`:178` and `:185`,
the last arm again the one that compiles,
at [driver/src/lib.rs:182-187][dylint-6-4-0-driver-182]:

```rust
// driver/src/lib.rs (tag v6.4.0)
#[rustversion::since(2024-03-05)]
fn early_error(msg: impl Into<rustc_errors::DiagMessage>) -> ! {
    let handler =
        rustc_session::EarlyDiagCtxt::new(rustc_session::config::ErrorOutputType::default());
    handler.early_fatal(msg)
}
```

The published crates are the tagged sources:
the registry's `dylint_linting-6.4.0` names the path at the same five lines,
and its `driver/src/lib.rs` at the same five.

### Step 4: the first nightly that carries the move is 2026-11-24

Each date's nightly names its compiler in the distribution's own record,
`channel-rust-nightly-git-commit-hash.txt`,
and GitHub answers whether the merge commit is an ancestor of that compiler:

- 2026-11-22,
  `bdf712ee87c22a2b5c60db2e1af8a63e3cfd1a2e`:
  the merge commit is ahead of it,
  so not carried.
- 2026-11-23,
  `137d1d49458b73b7b85d2c1599d8730886d65e47`:
  not carried.
- 2026-11-24,
  `20fe935d50367c0ff8872c2ebfa050c5c99d9201`:
  carried.
- 2026-11-25,
  2026-11-26,
  2026-11-28 and 2026-11-29:
  carried,
  each checked the same way.
  2026-11-27 has no nightly at all:
  the distribution serves no manifest for that date.

So the break starts at the nightly dated 2026-11-24,
one day after the pull request merged at 06:33 UTC,
and every later nightly this round checked carries it.

### Step 5: upstream fixed it, and has released nothing since

`trailofbits/dylint` pull request 2203,
"Infer early diagnostic output type across nightlies",
merged 2026-11-24T14:24:59Z as commit `a7c307ff5d0efa930d0c653ff8258abfd16d86f7`,
changes four lines in two files and no more.
It stops naming the type at all,
at [utils/linting/src/lib.rs:789-794][dylint-fix-linting-789]:

```rust
// utils/linting/src/lib.rs (commit a7c307f)
#[rustversion::since(2024-03-05)]
fn early_error(msg: impl Into<rustc_errors::DiagMessage>) -> ! {
    #[allow(clippy::default_trait_access)]
    let handler = rustc_session::EarlyDiagCtxt::new(Default::default());
    handler.early_fatal(msg)
}
```

and the same edit at [driver/src/lib.rs:182-187][dylint-fix-driver-182].
Its description says why that is enough:

> Use the argument type of EarlyDiagCtxt::new to select the default error output type.

The newest release is still 6.4.0 of 2026-11-10 on crates.io and on the repository's release page,
and the repository's default branch is 54 commits past `v6.4.0` at 2026-11-29T21:00:31-05:00,
so no release holds the fix on the day this was written.

Re-read 2026-12-06T20:10Z (dated note;
the paragraph in section `Step 5: upstream fixed it, and has released nothing since` is the 2026-11-29 reading):
the newest release is still 6.4.0 on crates.io and on the release page,
`master` stands 62 commits past `v6.4.0` at `e028f6a` (2026-12-05T16:59:16Z),
and no issue on `trailofbits/dylint` asks for a release
(searched:
titles holding "release",
every open issue,
and "release ErrorOutputType").
`toolchain.lock.json` now names `nightly-2026-12-06` (`rustc 1.102.0-nightly (522d96a57 2026-12-05)`),
and the same harness built both on it:
`dylint_linting` from `master` at `e028f6a` in `utils/linting`
ended ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 8.42s``,
exit 0,
and the registry's 6.4.0 control ended ``error[E0603]: enum `ErrorOutputType` is private``,
exit 101.
So the break is still only the release's:
a release cut from `master` today would build on the lock's nightly.
Among `master`'s commits since the tag are two more moves of rustc internals the source follows
("Move rustc attribute APIs to rustc_attr_ir" and "Move lint declaration macros to rustc_lint"),
so a nightly past the next release can break it again in the same way.

Why patching the library alone does not make the rule run,
read 2026-12-06T20:12Z from the tagged source:
`cargo dylint` builds its driver as a package of its own that it generates,
whose manifest pins `dylint_driver = { version = "=6.4.0" }` from crates.io
(`dylint/src/driver_builder/mod.rs`,
lines 193 to 232 at `v6.4.0`),
so a `[patch.crates-io]` entry in the closure package never reaches it,
and the driver's 6.4.0 source holds the same construct (`driver/src/lib.rs:185`).
The driver comes from other source only when `cargo-dylint` itself was compiled from a Dylint clone outside the cargo home:
its build script then writes that clone's `driver` folder into the binary as `DYLINT_DRIVER_MANIFEST_DIR`
(`dylint/build.rs` at `v6.4.0`,
`write_dylint_driver_manifest_dir`).
`cargo install --git` checks out under the cargo home,
so it gets no such path.
`master`'s `dylint` crate still reads `version = "6.4.0"`,
so its driver would pass the version check.

Owner decisions of 2026-12-06T20:13Z,
asked after that reading:
to whether to keep such a clone,
build `cargo-dylint` and `dylint-link` from it off the lock,
and point the catalog's `dylint_linting` and `dylint_testing` at the fixed commit,
"No (Recommended)";
and to whether to open an issue on `trailofbits/dylint` asking for a release that includes pull request 2203,
"Don't".
So the repository waits for upstream's own release,
and the closure rule stays unrun until then.

## Verification

### Versions under test

- `dylint_linting` 6.4.0,
  `dylint_driver` 6.4.0,
  `dylint_testing` 6.4.0,
  `cargo-dylint` 6.4.0 and `dylint-link` 6.4.0,
  all created 2026-11-10 between 13:51:37Z and 13:53:17Z,
  with the checksums crates.io publishes:
  `f3cde7791da9798baa682c1e5f4ab04b78c1618e2629806a96d15aba16ee8a44` (linting),
  `ba204ac50936277296512784d1dab8dda37289dfe5447f1a22366e3313c3589a` (driver),
  `9314748ac4d27b93dafd8bfb56666b88910f15c1755b306ad39944a7cfa2278d` (testing),
  `90dae909adb1048eb9a733b181b866a1b82aa1b7db04729b510050e92cd0c543` (cargo-dylint),
  `15bede36ea949ad4eff42e18445526a17bc2acb0b4973662e7276a9ec7d61a7e` (dylint-link).
  Two of those were checked against the files this host holds:
  `sha256sum` on `dylint_linting-6.4.0.crate` and `dylint_driver-6.4.0.crate` printed those two checksums,
  so the source this was run against is the published one.
- Tag `v6.4.0` at `703f588db3e50ca3519bc9abea2eac2a9308a70d`;
  the fix at `a7c307ff5d0efa930d0c653ff8258abfd16d86f7`.
- Toolchains,
  all of which `rustup toolchain list` already held,
  so no toolchain was installed:
  `nightly-2026-11-16` = `5f4effd57 2026-11-13`,
  `nightly-2026-11-28` = `c82ce1563 2026-11-27`,
  `nightly-2026-11-29` = `6181cc4f0 2026-11-28`,
  and the floating `nightly` channel,
  which carried `2be539647 2026-11-29` on the day of the runs.

### The harness

A throwaway package in a folder of your own,
`package-using-dylint-linting-6-4-0/`,
holding nothing but a dependency on the crate under test:

```toml
# package-using-dylint-linting-6-4-0/Cargo.toml
[package]
name = "probe-uses-dylint-linting-6-4-0"
version = "0.0.0"
edition = "2024"
publish = false

[dependencies]
dylint_linting = "=6.4.0"

[workspace]
```

and a library whose body is empty,
because compiling the dependency is the whole probe.
Each arm is one command,
run in its own capped scope,
with the compiler named twice and the build output kept out of the shared cargo build folder:

```sh
# SCRATCH is a folder of your own outside the repository; T is the toolchain name.
export SCRATCH="${HOME}/temp/agent/dylint-linting-6-4-0-probe"
export T=nightly-2026-11-29
mkdir --parents "$SCRATCH"

systemd-run --user --scope --slice=agent-work.slice \
  --property=MemoryMax=8G --property=CPUQuota=300% --property=TasksMax=1024 \
  --property=IOWeight=1 --property=RuntimeMaxSec=1500 --expand-environment=no \
  -- bash -c 'cd "$SCRATCH/package-using-dylint-linting-6-4-0" &&
    RUSTUP_TOOLCHAIN="$T" RUSTC="$HOME/.rustup/toolchains/$T-x86_64-unknown-linux-gnu/bin/rustc" \
    CARGO_TARGET_DIR="$SCRATCH/targets/arm-$T" CARGO_NET_OFFLINE=true \
    /usr/bin/cargo build --config "build.build-dir=\"$SCRATCH/arm-$T-build-dir\""'
```

Two notes on that harness,
both measured here:

- `RUSTC` has to be named.
  On this machine `PATH` puts `~/.cache/toolchain-bin` first,
  whose `rustc` is a symbolic link to the `nightly-2026-11-29` toolchain's `rustc`,
  and cargo invokes the bare name,
  which its verbose output shows in the compile line's first two words,
  `Running` and `rustc --crate-name dylint_linting`.
  The first attempt at the control arm set `RUSTUP_TOOLCHAIN=nightly-2026-11-16` and no `RUSTC`,
  and the diagnostic's `note:` line pointed into the `nightly-2026-11-29` toolchain's source,
  so that arm ran another compiler than the one it named.
  Every catalogue entry in section `The harness` was re-run with `RUSTC` set.
- The build has to be kept out of `~/.cargo/build`.
  This host's `~/.cargo/config.toml` sets `build-dir = "/home/user/.cargo/build/{workspace-path-hash}"`,
  so a plain build writes the artifacts there and leaves the target directory holding locks only.
  `--config build.build-dir=…` sends them to the arm's own folder;
  measured,
  42 MiB in the arm's folder and nothing in `~/.cargo/build` from these arms.

The fixed source is built the same way,
from a shallow clone of `trailofbits/dylint` at `a7c307ff`,
in its `utils/linting` directory,
which is its own cargo workspace.

### Catalog: nightlies that build the release

- `nightly-2026-11-16` (`5f4effd57 2026-11-13`):
  `Compiling dylint_linting v6.4.0`,
  then ``Finished `dev` profile [unoptimized + debuginfo] target(s) in 18.28s``,
  exit 0.
  This is the last-nightly-before-the-move control:
  the crate is sound and the compiler is the difference.

### Catalog: nightlies that do not build it

- `nightly-2026-11-28` (`c82ce1563 2026-11-27`):
  the E0603 above,
  with the `note:` pointing into that toolchain's `config.rs:44`,
  exit 101.
- `nightly-2026-11-29` (`6181cc4f0 2026-11-28`):
  the same,
  exit 101.
  This is the compiler `toolchain.lock.json` names
  (`"version": "nightly-2026-11-29"`,
  the `rust` entry) and the one the closure package's generated file names
  (`channel = "nightly-2026-11-29"`),
  so this is the state of the repository's linter today.

### Catalog: the fixed source

- `a7c307ff` on `nightly-2026-11-29`:
  `Compiling dylint_linting v6.4.0` from the clone,
  then ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 14.23s``,
  exit 0.
- `a7c307ff` on the floating `nightly` channel (`2be539647 2026-11-29`),
  which no dated toolchain here holds:
  ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 28.47s``,
  exit 0.

### Arms not run, and what decides them instead

- `nightly-2026-11-20`,
  `nightly-2026-11-22`,
  `nightly-2026-11-23`,
  `nightly-2026-11-24`,
  `nightly-2026-11-25` and `nightly-2026-11-26`:
  not installed,
  and installing a toolchain is a change to this machine that this round may not make.
  Their verdicts come from the distribution's commit record and GitHub's ancestry answer,
  as in step 4.
  In particular the first nightly that fails,
  2026-11-24,
  is read,
  not built.
- A from-scratch `dylint_driver` 6.4.0 build:
  see "What does not work".

## Verified workarounds

Each of these keeps the release's source and changes something around it.
None was wired into `package/linter/`;
the round that owns that package decides.

### Wait for a release, then update the lock

What it changes:
nothing today.
The closure package already asks for a floor rather than a pin,
which is what `rust-catalog.toml` holds beside the other Dylint line:
`dylint_linting = ">=6.4.0"` and `dylint_testing = ">=6.4.0"`,
so a 6.5.0 would satisfy it without an edit to the catalog,
and its lock would move on the next `cargo update` or `chromapm:update`.

What it gives up:
the closure rule stays unrun until then,
and there is no release schedule to wait on:
6.4.0 is the newest release and the fix has been merged and unreleased since 2026-11-24.
Waiting is what the repository does today anyway,
and the skip is recorded rather than silent.

### Take the library from the fixed commit instead of the registry

What it changes:
the closure package's dependency moves off crates.io to the fix commit,
for example a `[patch.crates-io]` entry naming `git = "https://github.com/trailofbits/dylint"`,
`rev = "a7c307ff5d0efa930d0c653ff8258abfd16d86f7"`,
and the lock then records a git source instead of a registry checksum.
Its build is the arm measured in section `Take the library from the fixed commit instead of the registry`:
the same crate version,
the four-line difference,
exit 0 on the lock's nightly.

What it gives up:
the lock's integrity check becomes a commit hash instead of a crates.io checksum,
the build needs the network or a cached git checkout,
`dylint_driver` would still be 6.4.0 from the registry unless it is patched too,
and this repository's toolchain rules keep repository tools on the lock,
so a `[patch]` block is a decision for the owner rather than a repair.

### Use an older nightly for the library alone

What it changes:
a `rust-toolchain.toml` in the closure package naming a date before 2026-11-24,
such as the installed `nightly-2026-11-16`.
The crate builds there,
measured.

What it gives up:
it is the pin the project has not approved.
The owner's rule is "Rust nightly should always be latest."
(`doc/planning/toolchain-always-latest.md`,
section "Owner's words"),
and the decision record lists a pin among what it did not approve:
`doc/decision/rust-closure-lint-dylint.md` says

> Still not approved:
> any other change to the root toolchain declaration,
> a pin of the nightly,
> an edit to the IDE package,
> a push,
> or a publish.

So this record states the arm and does not recommend it.
Its other cost is that the lint then runs on a compiler the rest of the repository does not use.

### Report the rule as skipped, which is what the linter does today

What it changes:
nothing in the dependency graph;
the linter already treats a missing driver or a component it cannot build as a skip,
and says so for the package it skips
(`doc/planning/monochromatic-lint-who-provides-the-dylint-driver-and-what-a-skipped-rule-returns.md`,
"What is true today about the compiler and Dylint":
a package whose prerequisites are missing "is skipped,
and the linter says so").

What it gives up:
every closure in every Rust package goes unchecked,
and a skip has to be read as a skip.
A round started on 2026-11-29 gives that skip an exit status of its own;
that is its work,
not this record's.

## What does not work

- Exporting `RUSTUP_TOOLCHAIN` for the outer command:
  it does not reach the build that fails.
  Through `cargo dylint` the variable is removed before the driver's children start,
  which the sibling record measures;
  directly,
  the variable names a toolchain but does not choose the `rustc` cargo runs,
  as the failed control arm above shows.
- Naming the channel instead of a date in the package's `rust-toolchain.toml`
  (`channel = "nightly"`,
  which is what the upstream crate itself ships):
  rustup then resolves the channel to whatever it carries that day,
  which was `2be539647 2026-11-29` here,
  and the release's arm fails on it just as on the dated nightlies.
  It is also not a pin,
  and it needs the network on a machine that has not resolved the channel yet.
- Expecting a newer crate to fetch:
  there is none.
  `dylint_linting`,
  `dylint_driver`,
  `dylint_testing`,
  `cargo-dylint` and `dylint-link` all stop at 6.4.0,
  published 2026-11-10.
- Reusing a driver through `DYLINT_DRIVER_PATH`:
  there is no driver to point at for such a nightly.
  `~/.dylint_drivers` does not exist on this host,
  and the driver crate 6.4.0 has the same construct at `driver/src/lib.rs:185`,
  so building one by hand runs into the same refusal.
  That is a source read,
  not a run:
  the driver's build script checks out a Clippy revision with `git`
  (at `driver/build/extra_symbols.rs:87`,
  the line `let mut command = Command::new("git");`) into a cache folder outside this round's allowed paths,
  so the build was not started here.
  It is also why this record does not settle the sibling record's sentence that the driver build completes
  before the library fails;
  a from-scratch driver build on a nightly at or past 2026-11-24 is the arm that would settle it.
- `RUSTC_BOOTSTRAP`,
  feature gates,
  or `-Z` flags:
  the path is private,
  not unstable,
  so no unstable-options setting renames it back.

## Upstream filing decision

Nothing is filed,
and nothing is recommended for filing.
Filing is the poster's decision,
and this round opens no issue,
comment,
mail or pull request anywhere.

### `.out-of-scope/` first

Read on 2026-11-29 at the branch's merge base with `main`.
The folder holds eleven files,
none about Dylint,
rustc internals or nightly compiler churn:
`bun-install.md`,
`cargo-workspace.md`,
`claude-code-upstream-bugs.md`,
`codex-harness.md`,
`jsr.md`,
`lightningcss.md`,
`low-impact-typescript-formatting.md`,
`module-es-monolith.md`,
`pi-gpt55-long-context.md`,
`terminal-title-fork-parity-tests.md`,
`typescript-project-references.md`.
`cargo-workspace.md` is about not adding a root Cargo workspace and does not cover this.
No exemption matches,
so the rest of this section runs.

### The six constraints

1. Is it really upstream's fault?
   Yes,
   and it is already answered upstream.
   Dylint's own source named a compiler-internal path that moved,
   and the refusal is the compiler reporting a private import,
   not a configuration difference.
   Nothing about this host causes it.
2. Can upstream fix it?
   Yes,
   and upstream has:
   `a7c307ff` changes four lines and compiles on both the lock's nightly and the channel's.
   This constraint is satisfied by an existing commit rather than by a prototype of this round's making.
3. Do they support the use case?
   Yes.
   The crate is built for nightly compilers and carries version-armed code for exactly this class of churn,
   and its own `utils/linting/rust-toolchain.toml` names `channel = "nightly"`.
4. Would the repository welcome our contribution?
   A contribution is not needed,
   because the fix is merged.
   On what a report would meet:
   `CONTRIBUTING.md` at `master` is headed "WIP" and asks only that non-rustdoc comments carry the author's
   GitHub username;
   it says nothing about AI-assisted work and nothing about who may open issues.
   `.github/` holds `dependabot.yml` and four workflows (`ci.yml`,
   `coverage.yml`,
   `release.yml`,
   `upgrade_examples.yml`),
   and none of them mentions a trust,
   vouch or blocklist word.
   No ban was found.
5. Will they fix it?
   They already did,
   a day after the compiler change landed,
   and the newest release does not carry it.
   There is no public statement that a release is coming.
6. Have we prototyped a minimal fix compatible with their architecture?
   Yes,
   in the form the gate allows when the fix exists upstream:
   the prototype is the upstream commit itself,
   built here on `nightly-2026-11-29` and on the channel's `2be539647`,
   both exit 0,
   against the release's arm on the same compilers,
   exit 101.
   No patch of this round's own is kept,
   because an equivalent patch would be the commit that is already merged.

### Duplicate search, with each query and what it returned

Run on 2026-11-29 against the default branch `98e6dcd8`:

- `gh search issues --repo trailofbits/dylint "ErrorOutputType"`:
  no results.
- `gh search issues --repo trailofbits/dylint "ErrorOutputType is private"`:
  no results.
- `gh search issues --repo trailofbits/dylint "E0603"`:
  no results.
- `gh search issues --repo trailofbits/dylint "EarlyDiagCtxt"`:
  no results.
- `gh search issues --repo trailofbits/dylint "rustc_session"`:
  four hits,
  `#1970`,
  `#2078`,
  `#2010` and `#727`,
  none of them this refusal.
  `#1970`,
  "Failures building Dylint driver from crates.io",
  is about driver builds and does not report E0603.
- `gh search issues --repo trailofbits/dylint "nightly"`:
  ten hits,
  the nearest being `#2153`,
  "`Could not parse toolchain: …` when `RUSTUP_TOOLCHAIN` is the short channel name",
  and `#452`,
  "Dylint relies on rustup".
  Neither is this refusal.
- `gh search prs --repo trailofbits/dylint "output type"`:
  one hit,
  `#2203`,
  the fix.

No issue reports the failure,
so there is no thread to comment on and no duplicate to link.

### Work in progress

- Open pull requests on 2026-11-29:
  twelve,
  about examples,
  `impl`s in a lint,
  target directories,
  `cargo metadata`,
  a poisoned mutex,
  a skill,
  `--no-metadata`,
  a read-only Clippy checkout,
  a new lint and a migration.
  One of them,
  `#2208`,
  rewrites `driver/src/lib.rs` as an `impl`-ordering refactor,
  165 lines moved,
  and its hunks cover lines 31 to 54,
  255 to 291 and later ones,
  so they miss the `early_error` block that names the type;
  no open pull request changes either failing line.
- `gh api repos/trailofbits/dylint/commits?path=utils/linting/src/lib.rs`:
  the newest commit is `a7c307ff` itself;
  before it,
  `fb3d61264` of 2026-11-12.
- The same query for `driver/src/lib.rs`:
  the newest commit is `a7c307ff`;
  before it,
  `271f467ab` of 2026-10-06.
- `#2203` has no comments and no review submissions to read,
  so nobody claimed the work in the thread;
  the merge commit is the whole record of it.
- Branches on forks were not searched beyond the pull request list in section `Work in progress`;
  that is open,
  and a fork branch with no pull request would not be found by it.

### A trust or blocklist system in the target repository

Searched on 2026-11-29 at `98e6dcd8`:
the root listing holds no `VOUCHED` file and no equivalent list,
`CONTRIBUTING.md` holds no policy on who may file,
`.github/` holds no issue form,
no pull request template and no triage or trust workflow,
and each of the four workflows was read for `vouch`,
`blocklist`,
`trust`,
`allowlist` and `denounce`,
with no hit.
The filer should check the live repository again on the day of posting.

### Risk to the poster

Filing would put a real account in front of maintainers on a project with no trust list found.
The risk that remains is the ordinary one:
an agent-written report judged low-effort.
This one would carry a reproduction,
a source trace and a build of the merged fix,
which lowers that risk and does not remove it.

### Readiness check, item by item

1. Reproduce on the latest release and on the other maintained line:
   run on 6.4.0,
   the newest release,
   on two nightlies that carry the change and on one that does not.
   There is one maintained line (6.x);
   no other line was tested,
   and no earlier release was tested.
2. Read prior art in the code the bug touches:
   `#2203` is that prior art,
   and it is merged;
   `#2153` and `#1970` are the neighbouring reports and are different failures.
3. Fit the target's intake:
   the repository has no issue form and no pull request template;
   `CONTRIBUTING.md`'s one rule is the username comment prefix,
   which a comment or issue body does not carry.
   Nothing is required of a filing that this record cannot supply.
4. Read what automation does to a new filing:
   the four workflows act on pull requests and schedules,
   and none of them triages or closes an issue.
   `dependabot.yml` touches dependencies only.
5. Re-run the duplicate search,
   the work-in-progress check and the trust search on the day:
   done above,
   on 2026-11-29,
   with the queries written down,
   and the cited code was read at the commits named.
6. Run the draft's own reproduction exactly as written:
   not run as a separate artefact,
   because there is no draft to post;
   the harness under "Verification" is the reproduction,
   and it was run in the arms recorded.
7. Make the reproduction runnable by others:
   not done.
   There is no reproduction repository,
   and nothing here needs one while the fix is merged and unreleased,
   because the missing artefact is a release rather than a report.
8. Verdict:
   nothing to file as an issue,
   because the fix is merged.
   A release request is the only possible posting,
   and it is drafted below and marked do not file.

## Draft: a release request, do not file as-is

The thread `#2203` holds no comment,
so a release request would not repeat one.
It is drafted and not recommended:
the maintainers merged the fix themselves and know it is unreleased,
the version data it adds is the sort a maintainer already has,
and asking for a release spends the poster's standing for nothing this record can point to.
Should the owner want it filed,
the draft is here,
and the risk paragraph in section `Draft: a release request, do not file as-is` applies to it.

~~~md
Every `dylint` 6.4.0 crate on crates.io predates this fix, so any build of `dylint_linting` or
`dylint_driver` on a nightly at or past 2026-11-24 stops with `error[E0603]: enum ErrorOutputType is private`
at `utils/linting/src/lib.rs:794` or `driver/src/lib.rs:185`. `rust-lang/rust` moved the type out of
`rustc_session::config` in rust-lang/rust#166270 (merged 2026-11-23), and nothing has been released since
6.4.0 on 2026-11-10. Is a release with this fix planned, or is a workaround from the caller's side preferred
until then? Building `master` at a7c307ff works on both nightly-2026-11-29 and the current channel here.
~~~

## Related

- `doc/troubleshooting/dylint-driver-build-needs-a-rustup-proxy-cargo.md` is the other way the driver step fails,
  and the record that first saw this refusal.
- `doc/troubleshooting/cargo-dylint-driver-pin-offline-after-upgrade.md`
  is the offline registry failure of the same driver step.
- `doc/troubleshooting/dylint-library-tests-and-shared-build-dir.md`
  records the library and fixture-side setup of the same package's tests.
- `doc/planning/monochromatic-lint-who-provides-the-dylint-driver-and-what-a-skipped-rule-returns.md`
  measures the linter's answer to this refusal (its M12 and M16 arms),
  and what a skipped rule returns.
- `doc/decision/rust-closure-lint-dylint.md` holds the decision that the closure rule is a Dylint lint,
  and the list a pin of the nightly is absent from.

## Status

This record is unapproved and non-final;
the owner declares completion.
What it rests on,
arm by arm,
is written beside each claim:
the compiler's own output,
the two repositories' sources at the commits named,
the distribution's per-nightly commit record with GitHub's ancestry answer,
and the builds recorded in section `Status`.
Not run,
and named as such:
the driver build,
the nightlies that were not installed and 2026-11-27,
which no nightly exists for,
and the linter itself.

[rust-config-44]: https://github.com/rust-lang/rust/blob/3fe859e015449fa7ec5e9243a9bc51bee833f509/compiler/rustc_session/src/config.rs#L44
[rust-config-886]: https://github.com/rust-lang/rust/blob/5f4effd579500175af844241eb179e756190f1e7/compiler/rustc_session/src/config.rs#L886
[rust-lib-29]: https://github.com/rust-lang/rust/blob/3fe859e015449fa7ec5e9243a9bc51bee833f509/compiler/rustc_session/src/lib.rs#L29
[rust-output-361]: https://github.com/rust-lang/rust/blob/3fe859e015449fa7ec5e9243a9bc51bee833f509/compiler/rustc_session/src/output.rs#L361
[dylint-6-4-0-linting-791]: https://github.com/trailofbits/dylint/blob/703f588db3e50ca3519bc9abea2eac2a9308a70d/utils/linting/src/lib.rs#L791-L796
[dylint-6-4-0-driver-182]: https://github.com/trailofbits/dylint/blob/703f588db3e50ca3519bc9abea2eac2a9308a70d/driver/src/lib.rs#L182-L187
[dylint-fix-linting-789]: https://github.com/trailofbits/dylint/blob/a7c307ff5d0efa930d0c653ff8258abfd16d86f7/utils/linting/src/lib.rs#L789-L794
[dylint-fix-driver-182]: https://github.com/trailofbits/dylint/blob/a7c307ff5d0efa930d0c653ff8258abfd16d86f7/driver/src/lib.rs#L182-L187
