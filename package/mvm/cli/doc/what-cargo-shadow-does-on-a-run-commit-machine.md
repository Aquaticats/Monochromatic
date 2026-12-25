# What `cargo-shadow` does on a `run-commit` machine

Status:
unapproved and non-final.
A Pi run wrote this page on 2026-12-25,
and its report cites no owner acceptance.
What is done:
the dev-tools recipe installs the locked `cargo-shadow` release as a finished
program,
checks its archive against the lock's sha256,
and puts its own folder before the toolchain on `PATH`,
for a `run-commit` machine and for the baked dev-tools images.
The run-commit guest turns off the host's shared build folders and private
Cargo state.
The unit tests in
`src/dev-tools-recipe-cargo-shadow.unit.test.ts` run the install lines against
a stand-in `curl` for both failure cases and a matching archive.
What is checked:
the generated preparation script,
the package build,
`lint.types`,
`lint`
and the touched unit tests on a rented Beam machine.
The live control and the measured price are below.
What is open:
the live observations are described where they were run,
and whether a root account on every rented image lacks a user manager is not
assumed by this package.

## The locked program and its folder

`devToolsPinsOf` reads `tools['cargo:monochromatic-cargo-shadow']` from
`chromapm.lock.json`,
with its release,
archive address and sha256
(`src/dev-tools-recipe-cargo-shadow.ts`).
Nothing compiles it:
the archive is downloaded,
its sha256 is checked,
and its one top folder is
unpacked below `/opt/mvm-dev-tools/cargo-shadow`.

The folder `/opt/mvm-dev-tools/cargo-shadow-bin` holds a `cargo` symbolic link
to the installed `cargo-shadow`.
The recipe puts that folder before `/usr/local/bin` in two ways:
it writes `export PATH=/opt/mvm-dev-tools/cargo-shadow-bin:$PATH` into
`/etc/profile.d/mvm-dev-tools-cargo-shadow.sh`,
and it links `/usr/local/sbin/cargo` to the same program,
where a default `PATH` reaches `/usr/local/sbin` before `/usr/local/bin`.
The toolchain's own `cargo` stays in `/usr/local/bin/cargo`,
so the shadow's search for the real cargo skips the object of its own link and
finds the toolchain's program after it.
The `run-commit` preparation script exports the same folder first on its
`PATH` (`src/backend/run-commit/run-commit-toolchain.ts`).

## A failed download or checksum says so and starts nothing

The install lines wrap both the download and the checksum check.
A refused download or a digest different from `chromapm.lock.json` writes one
sentence to standard error naming `cargo-shadow` and saying that the command
is not started and no bare cargo runs,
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
user's `$CARGO_HOME/config.toml` names a `build.build-dir` template ending in
`{workspace-path-hash}`:
it then sets `CARGO_BUILD_BUILD_DIR` to a toolchain-keyed folder under that
base.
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
Its contained runner asks the user manager for a transient
`systemd-run --user --scope` around a child cargo command;
where no user manager,
cgroup v2 or scope deadline answers,
`README.md` says it falls back to a process group in the child's own group and
prints one notice naming the missing capability.
There is no option that selects the process-group fallback directly;
the machine's lack of a root user manager selects it.
This package does not install or start a user manager or any unit of
`cargo-shadow`.

## The control of a refused version and an allowed change

The control runs in a temporary copy of
`package/music-player/sound-output-recovery`
with the repository's `rust-catalog.toml` copied beside it and
`trustLockfile = false` so every locked version is judged.
One arm adds `tpt-axiom-ir = "0.1.0"` to the manifest and lock,
a release published on 2026-12-25T11:11:48Z,
within the catalog's one-day release age.
The other arm changes `ringbuf` from `0.6.0` to `0.6.1`,
published on 2026-12-24T06:38:59Z.
The refused arm is run at home and on the rented machine and their standard
error is compared word for word;
the allowed arm is run on the rented machine and its `cargo check` ends 0.
The results are recorded below after the runs.

## The price in seconds

The price measurement alternates a `cargo check` of the same small crate with
the shadow's `cargo` and with the plain toolchain `cargo`,
three times each on one prepared run-commit template.
The download of the `cargo-shadow` archive belongs to the first preparation of
the template only:
its program is installed below `/opt/mvm-dev-tools`,
which the kept template carries to every later run,
so a later run pays no download.
The measured seconds are added below after the run.
