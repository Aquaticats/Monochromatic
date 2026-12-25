# What the wrapper's release smoke step checks

Note 2026-12-15T19:07:00-05:00:
`toolchain.lock.json` is now `chromapm.lock.json`
(renamed on 2026-12-14 in `f6f0e0ef8b`).
This record keeps the names of its time.

Note 2026-12-24T19:45:00-05:00:
`cargo-publish.yml` has one `build-binary` job for every crate now,
and the step named here is the one it runs for an entry of `package/crate-release/cli/releasable-crates.json`
whose `githubRelease.smoke` is `git-policy-release-smoke`.

Recorded 2026-11-29T06:20:00-05:00,
unapproved and non-final.
Written by the round of 2026-11-29 that fixed issue 6706.
The owner declares completion.

## Why the step is a program and not a shell body

`.github/workflows/cargo-publish.yml`'s `gpc-build-binary` job builds the archive a release publishes,
and its `Smoke-run the binaries` step runs the built executable before anything is packaged,
so a build that links but cannot start fails there instead of becoming a release.
The step was eight code lines of shell whose three pipes composed programs with `grep`.
That file's ratchet in `.github/workflows/monochromatic-lint.config.jsonc` allows it two pipes,
so `monochromatic-lint .github/workflows/cargo-publish.yml` exited 1 on `main` with one finding of error severity,
`shell/no-pipe` at line 2722,
measured 2026-11-29 with the pinned linter `0.5.2-alpha.31`.

The rule's own message names the shape it asks for:
one command per step,
and the logic in a TypeScript program run by a `shell: node {0}` step or a repository task.
So the checks live in the `release_smoke` binary of `package/git-policy/cli.container-tests`
(`package/git-policy/cli.container-tests/src/bin/release_smoke.rs`),
its routes and refusals in `package/git-policy/cli.container-tests/src/release_smoke_checks.rs`,
the workflow step runs `cargo run --locked --quiet --manifest-path package/git-policy/cli.container-tests/Cargo.toml --bin release_smoke -- --binary ... --version "$VERSION"`,
and no ratchet number was raised.

## The three routes, and what each proves

The wrapper is one executable whose root modes are selected two ways
(`src/native/worktree_clone_mount_handler/root_mode_names.rs`:
the words are read before the start name,
and the start name is compared as the whole last path component).
A build that lost either selector answers `--version` wrongly
for every install and every root-mode unit that would use it,
so the step runs both selectors.

The help route runs `monochromatic-git-policy-cli --help`,
which must print a line starting `Usage: git monochromatic-git-policy-cli`.
It proves the executable starts and is the wrapper's own command.

The ZED history event's name route starts a link called `history_event-mount_git_worktree_clone_datasets`,
which must answer `--version` with a line starting `monochromatic-git-policy-cli zfs-root `.
That name is the only selector no argument can reach,
and it is the name the release's install links.

The root modes' words route runs `monochromatic-git-policy-cli zfs-root --version`,
which must print the same line.
That is what a unit's `ExecStart`,
an adoption and a person spell.

Each route must also run to a zero exit,
because the shell body failed on either:
`set -euo pipefail` stopped at a failing command substitution,
and `grep -q` refused an output missing its line.

Each required line is read from standard output and from standard error,
one stream at a time,
so a build that writes its answer on either stream passes and a line split across the two streams is not one line.
The stand-in writes its answer lines on the stream a control selects,
so the controls cover both.

Both root-mode routes are held to the whole line when the call names the release,
`monochromatic-git-policy-cli zfs-root <the release this job detected in Cargo.toml>`,
which is exactly the line `//package/git-policy/cli:native.install` compares
(`root_modes_version_line` in `package/git-policy/cli.container-tests/src/installation_release_version.rs`).
The prefix alone,
which is all the shell body checked,
would pass a build that kept both selectors and named another release;
the step therefore passes `--version "$VERSION"`,
and a control holds the workflow to passing it.
A run that names no release checks the mode words alone,
which is the older check and says so.

`--archive <path>` is the second way in.
It unpacks a release's own archive and checks the executable the archive holds,
which is how the step was proved against a real release.
The archive must hold exactly one file named `monochromatic-git-policy-cli`,
below whatever folder the archive's own name gives it.
That is what this check holds:
the folder around the executable is the packaging step's own promise
and is not checked here,
because a program that guessed the archive's name would fail an archive that is right.

## The program needs nothing the release job does not install

The release build's job installs no dependency:
it checks out,
adds the Rust target and builds the crate.
The checks are the `release_smoke` binary of `package/git-policy/cli.container-tests`,
which the job runs with `cargo run --locked --quiet --manifest-path package/git-policy/cli.container-tests/Cargo.toml --bin release_smoke`,
and its one shared runner is `package/git-policy/cli.container-tests/src/release_smoke_running_a_command.rs`.
Its one command runner starts no shell,
and every route is read from standard output and standard error as text.

Measured 2026-11-29 on the TypeScript program of that time:
the program and its sibling sources were copied to a folder under `${HOME}/temp/agent`
holding no `node_modules` anywhere above it,
and it answered every route of the released `0.6.1-alpha.55` x86-64 archive with exit 0 on `node v26.13.1`,
the version this repository pinned then.

## Evidence against release 0.6.1-alpha.55

The release's two archives were downloaded with `gh release download` on 2026-11-29
and checked against the two records that exist for them.
The release itself has no checksums file:
the step that writes one landed in `8e6c6abaef` (2026-11-29T03:17:18Z),
after this release was published (2026-11-28T22:09:40Z),
which is the gap issue 6704 filed.
So the two records are `toolchain.lock.json`'s own `sha256` for the tool's `linux-x64` and `linux-arm64` rows
and the digest GitHub records for each asset,
and the two agree.

The x86-64 archive is `6391357326b859fb3b4ff15543df7af808e34d4e91324952becfea33675a8577`.
The aarch64 archive is `d87525e6f6ab2269333279017272e5dd46f1f325a6336df440a0aeb91b6b04d0`.

Run over the x86-64 archive with `--version 0.6.1-alpha.55`,
the program answered all three routes and exited 0.
Run over that same archive with `--version 0.0.0-not-the-release`,
it refused both root-mode routes for a line equal to `monochromatic-git-policy-cli zfs-root 0.0.0-not-the-release`
and quoted the line the archive printed,
which is the case the prefix alone passes.
Run over a copy of that archive with no executable in it,
it refused with one sentence naming the archive and the file it wanted,
and exited 1.
Run over a copy whose executable answered both root-mode routes with the wrapper's own `--version` line
(`monochromatic-git-policy-cli 0.6.1-alpha.55, shadowing git at /usr/bin/git`),
it refused both root-mode routes,
kept the help route's pass,
and exited 1.

The aarch64 archive was unpacked and its one file of the executable's name was found,
and that executable cannot run on this x86-64 machine:
every route reported exit status 126 and `cannot execute binary file`.
That is this machine's architecture and no finding about the archive,
whose own runner is `ubuntu-24.04-arm`.

## The controls

`package/git-policy/cli.container-tests/src/release_smoke_checks_tests.rs`
and `package/git-policy/cli.container-tests/src/release_smoke_checks_verdict_tests.rs`
pass a build that answers as the release did,
and refuse one route at a time:
a help line without `git`,
a help route that exits nonzero after printing the line,
the ZED name answering the wrapper's own version,
and the root modes' words answering the mode word with no version after it.
They also pass a build that names the release the call expects,
refuse a build whose root-mode routes carry another release's version after the mode word,
pass a build unpacked from a staged release archive,
refuse a path where no executable is,
and hold the workflow's own step to running this program with `--version`.
They read the ZED name out of the wrapper's `ZEDLET_START_NAME`,
so a rename on either side fails there.

`package/git-policy/cli.container-tests/src/release_smoke_archive_tests.rs` refuses an archive holding no executable,
one holding two,
and a file that is no archive.
`package/git-policy/cli.container-tests/src/release_smoke_arguments_tests.rs` refuses a call that names neither way in,
both of them,
an unknown option or a bare word.

The stand-in those controls run is
`package/git-policy/cli.container-tests/src/bin/smoke_execution_recorded_answers.rs`:
it answers from the JSON a control hands it,
it says it is a stand-in,
and every line it answers for the passing case is copied from the release named above.
