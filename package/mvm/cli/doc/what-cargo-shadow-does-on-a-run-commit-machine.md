# What `cargo-shadow` does on a `run-commit` machine

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-25,
and its report cites no owner acceptance.
What is done:
the dev-tools recipe installs the locked `cargo-shadow` release as a finished program,
checks its archive against the lock's sha256,
and puts its own folder before the toolchain on `PATH`,
for a `run-commit` machine and for the baked dev-tools images.
The run-commit guest turns off the host's shared build folders and private Cargo state.
The unit tests in `src/dev-tools-recipe-cargo-shadow.unit.test.ts` run the install lines against
a stand-in `curl` for both failure cases and a matching archive.
What is checked:
the package build and `lint.types` passed on a rented Beam machine,
the touched unit tests `dev-tools-recipe-cargo-shadow.unit.test.ts`,
`dev-tools-recipe.unit.test.ts`,
`dev-tools-recipe-pins.unit.test.ts`
and `run-commit-gradle-mirror.unit.test.ts` passed there,
and the live control and the measured price are below.
`run-commit.unit.test.ts` was run on that machine and its toolchain section passed,
but the whole file did not finish there.
What is open:
the live observations are described where they were run,
and whether a root account on every rented image lacks a user manager is not assumed by this package.

## The locked program and its folder

`devToolsPinsOf` reads `tools['cargo:monochromatic-cargo-shadow']` from `chromapm.lock.json`,
with its release,
archive address and sha256
(`src/dev-tools-recipe-cargo-shadow.ts`).
A `run-commit` preparation compiles nothing:
the archive is downloaded,
its sha256 is checked,
and its one top folder is unpacked below `/opt/mvm-dev-tools/cargo-shadow`.
A baked dev-tools image installs that release,
then builds the `main` branch at the moment the bake fetches it (the recipe names no commit)
and points the `cargo` and `cargo-shadow` links at that build
(`cargoShadowBuildFromMainLinesOf` and `cargoShadowUseMainLinesOf`).
The build fetches `main` with a sparse checkout of those folders
and runs the recipe toolchain's `cargo` with its `bin` folder first on `PATH`,
so `rustc` is found.
It records the built commit in `/opt/mvm-dev-tools/cargo-shadow-main/main-commit`.
The recipe is the same from a full checkout,
a shallow one and a folder without Git,
so one stored image serves every caller until it expires after a day;
its `cargo-shadow` is then at most a day behind `main`.
When a step fails its output is printed
and one line names the reason beside the release that runs instead.
On a plain Ubuntu 26.04 Google Cloud machine with 8 vCPUs on 2027-01-01,
the mended recipe's cargo-shadow step took 108 s in all
(about 3 s for the fetch and checkout and about 100 s for the build),
left 9.2 MB in `/opt/mvm-dev-tools/cargo-shadow-main`,
and removed its source and build folders;
a second run of the same recipe exited with no build.
That run's `/usr/local/bin/cargo-shadow --version` printed `cargo-shadow 0.1.5-alpha.74`,
the release string without the commit;
the commit is in `main-commit`.
The practice-repository test
`builds cargo-shadow from main from a fetched practice repository with the recipe toolchain on PATH`
was red before the fix and green after it,
and a second test checks the failure line names the reason.

The folder `/opt/mvm-dev-tools/cargo-shadow-bin` holds a `cargo` symbolic link to the installed `cargo-shadow`.
The recipe puts that folder before `/usr/local/bin` in two ways:
it writes `export PATH=/opt/mvm-dev-tools/cargo-shadow-bin:$PATH` into `/etc/profile.d/mvm-dev-tools-cargo-shadow.sh`,
and it links `/usr/local/sbin/cargo` to the same program,
where a default `PATH` reaches `/usr/local/sbin` before `/usr/local/bin`.
The toolchain's own `cargo` stays in `/usr/local/bin/cargo`,
so the shadow's search for the real cargo skips the object of its own link and finds the toolchain's program after it.
The `run-commit` preparation script exports the same folder first on its
`PATH` (`src/backend/run-commit/run-commit-toolchain.ts`).

## A failed download or checksum says so and starts nothing

The install lines wrap both the download and the checksum check.
A refused download or a digest different from `chromapm.lock.json` writes one
sentence to standard error naming `cargo-shadow` and saying that the command is not started and no bare cargo runs,
then ends the recipe with status 1.
The recipe runs under `set -eu`,
and the guest script sets `command_started=0` with an `EXIT` trap that turns a
preparation failure into status 125 and never runs the caller's command line
(`src/backend/run-commit/commit-checkout.ts`).
The control in `src/dev-tools-recipe-cargo-shadow.unit.test.ts` runs both
cases in a throwaway home against a stand-in `curl`,
and asserts the sentence and that no `cargo` link was made.

## What it does at home and what holds on a machine for one job

These observations rest on the producer's `package/cargo-shadow/cli/README.md`
unless a section names a real run.

### Shared build folders

At home,
the shadow changes the child cargo's build directory only when the
user's `$CARGO_HOME/config.toml` names a `build.build-dir` template ending in `{workspace-path-hash}`:
it then sets `CARGO_BUILD_BUILD_DIR` to a toolchain-keyed folder under that base.
The private Cargo namespace and its bind of the shared build folder hold only
when `CARGO_SHADOW_PRIVATE_CARGO_STATE` names a folder,
which the host's subagent driver sets for a Pi run.
A rented machine has no `/root/.cargo/config.toml` from this package,
and the `run-commit` preparation script explicitly unsets
`CARGO_SHADOW_PRIVATE_CARGO_STATE` and sets `CARGO_BUILD_BUILD_DIR=target`.
So the shadow's host cache never holds there,
and each crate builds in its own `target` folder in the checkout,
which the kept template keeps because the checkout reset keeps ignored files.

### Cleaning up after a time

`cargo-shadow lean` removes build folders,
units and run records by age only
when a person or a unit runs `cargo-shadow lean run` or `lean records`.
Nothing in the program starts itself:
`cargo-shadow lean service-install` writes and enables the user service only
when a person runs that command,
and `lean timer-install` is its old name.
A fresh image has no `cargo-shadow-lean.service` or `cargo-shadow-lean.timer`,
and this package neither installs one nor calls `lean`.
So no cleanup runs on a one-job machine,
and there is nothing to switch off beyond not installing it.

### Timers and services

The program starts no timer or persistent service on its own.
Its contained runner asks the user manager for a transient `systemd-run --user --scope` around a child cargo command;
where no user manager,
cgroup v2 or scope deadline answers,
`README.md` says it falls back to a process group in the child's own group and
prints one notice naming the missing capability.
There is no option that selects the process-group fallback directly;
the machine's lack of a root user manager selects it.
This package does not install or start a user manager or any unit of `cargo-shadow`.

## The control of a refused version and an allowed change

The control runs in a temporary copy of `package/music-player/sound-output-recovery`
with the repository's `rust-catalog.toml` copied beside it and
`trustLockfile = false` so every locked version is judged.
One arm adds `tpt-axiom-ir = "0.1.0"` to the manifest and lock,
a release published on 2026-12-25T11:11:48Z,
within the catalog's one-day release age.
The other arm changes `ringbuf` from `0.6.0` to `0.6.1`,
published on 2026-12-24T06:38:59Z.
The refused arm is run at home and on the rented machine and their standard error is compared word for word;
the allowed arm is run on the rented machine and its `cargo check` ends 0.
### What the two arms printed

On the home computer the fixture was a scratch Git repository whose committed
`Cargo.lock` held `ringbuf` 0.6.0 and whose working tree changed it to take `tpt-axiom-ir` 0.1.0;
the catalog is the repository's `rust-catalog.toml` with `trustLockfile = true`,
and the hand-run `cargo fetch` through the locked `cargo-shadow` exited 1 with:

```text
# home scratch repository, cargo fetch 2> refused-fetch.stderr
Install refused; no Cargo.lock was left changed: 1 finding(s).
- tpt-axiom-ir@0.1.0 was published 2026-12-25T11:11:48Z and passes minimumReleaseAge (1440 minutes) at 2026-12-26T11:11:48.000Z; wait until then or add "tpt-axiom-ir" to minimumReleaseAgeExclude in rust-catalog.toml
Settings live in rust-catalog.toml; see doc/decision/rust-dependency-catalog.md.
cargo-shadow: the command was not run: the install step stopped it, for the reason given above
```

On the Beam machine the same change was made in the checkout of commit
`83a739b36af` and `cargo fetch` exited 1 with the same finding lines,
its base line naming that checkout's `HEAD`:

```text
# Beam run-commit, cargo fetch 2> /root/control-refused.err
Install refused; no Cargo.lock was left changed: 1 finding(s).
- tpt-axiom-ir@0.1.0 was published 2026-12-25T11:11:48Z and passes minimumReleaseAge (1440 minutes) at 2026-12-26T11:11:48.000Z; wait until then or add "tpt-axiom-ir" to minimumReleaseAgeExclude in rust-catalog.toml
Settings live in rust-catalog.toml; see doc/decision/rust-dependency-catalog.md.
cargo-shadow: the command was not run: the install step stopped it, for the reason given above
```

The allowed arm changed `ringbuf` from 0.6.0 to 0.6.1,
published on 2026-12-24T06:38:59Z,
and the Beam machine's `cargo fetch` and `cargo check --locked` both exited 0,
the check compiling `ringbuf` 0.6.1 and `sound-output-recovery`.
The same script ran on Google Cloud in a first run from the Ubuntu image
(4 vCPUs,
`northamerica-northeast2` spot,
command words ending `cargo` so the preparation saw a toolchain need):
`cargo-path=/opt/mvm-dev-tools/cargo-shadow-bin/cargo`,
the refused arm exited 1 with the same finding line,
the allowed arm exited 0 and its `cargo check --locked` finished compiling `ringbuf` 0.6.1 in 0.63 s,
and the script ended `CONTROL-OK`.

## The price in seconds

The price measurement alternates a `cargo check --quiet` of
`package/music-player/sound-output-recovery` with the shadow's `cargo` and with the plain toolchain `cargo`,
three times each on one prepared Beam run-commit template
(4 vCPUs,
the template's `cargo-shadow` already installed below `/opt/mvm-dev-tools`).
The plain arm ran with `CARGO_BUILD_BUILD_DIR` unset and `PATH` without the shadow folder.
The first two lines are a warm-up of each arm before the three timed pairs.

```text
# Beam run-commit, 2026-12-25T12:00Z, same template
warmup with 0.303 s
warmup without 0.008 s
round 1 with 0.182 s
round 1 without 0.007 s
round 2 with 0.018 s
round 2 without 0.007 s
round 3 with 0.018 s
round 3 without 0.007 s
```

Round 1's 0.182 s followed the control's restore of the lockfile and includes
the shadow's policy and stamp work once more;
rounds 2 and 3 repeat at 0.018 s against 0.007 s.
The download is the `cargo-shadow` archive alone:
`curl --write-out` on the Beam machine measured 0.529473 s and 4,090,350 bytes
for the locked archive.
That download belongs to the first preparation of a worktree template only:
the program lives under `/opt/mvm-dev-tools`,
whose manifest digest the kept template carries,
so every later run with the same recipe digest starts without downloading or installing it.
The whole first template preparation (system packages,
Node,
Pants,
Git,
OpenSSH,
rustup,
the Android/JDK part when needed and this archive) is not a per-run price.
