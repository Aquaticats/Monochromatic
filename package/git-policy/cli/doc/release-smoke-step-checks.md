# What the wrapper's release smoke step checks

Recorded 2026-11-29T06:20:00-05:00,
unapproved and non-final.
Written by the round of 2026-11-29 that fixed issue 6706.
The owner declares completion.

## Why the step is a program and not a shell body

`.github/workflows/cargo-publish.yml`'s `gpc-build-binary` job builds the archive a release publishes,
and its `Smoke-run the binaries` step runs the built executable before anything is packaged,
so a build that links but cannot start fails there instead of becoming a release.
The step was eleven lines of shell whose three pipes composed programs with `grep`.
That file's ratchet in `.github/workflows/monochromatic-lint.config.jsonc` allows it two pipes,
so `monochromatic-lint .github/workflows/cargo-publish.yml` exited 1 on `main` with one finding of error severity,
`shell/no-pipe` at line 2722,
measured 2026-11-29 with the pinned linter `0.5.2-alpha.31`.

The rule's own message names the shape it asks for:
one command per step,
and the logic in a TypeScript program run by a `shell: node {0}` step or a repository task.
So the checks live in `bin/native-release-smoke.ts`,
the step names it once,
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
The trailing space in the root-mode prefix is the check:
the mode word alone is not an answer,
and `doctor` and `native:install` compare the line with the version after it.

`--archive <path>` is the second way in.
It unpacks a release's own archive and checks the executable the archive holds,
which is how the step was proved against a real release.
The archive must hold exactly one file named `monochromatic-git-policy-cli`,
below whatever folder the archive's own name gives it,
which is the layout the packaging step writes
and the one cargo-binstall requires.

## The program imports nothing but `node:` and its own sources

The release build's job installs no dependency:
it checks out,
adds the Rust target and builds the crate.
So the program may not import a workspace package,
and it does not.
Its one shared runner is `bin/native-release-smoke-run.ts`,
which says why it is a second runner beside the package's `bin/native-gate-run.ts`.
`catalog-specifiers.yml` runs a program the same way on `ubuntu-24.04` with no Node setup before it,
so the runner's own Node strips the types
(`.github/actions/repo-tools-setup/action.yml`:
type stripping needs Node 22.18 or later).

Measured 2026-11-29:
the program and its sibling sources were copied to a folder under `${HOME}/temp/agent`
holding no `node_modules` anywhere above it,
and it answered every route of the released `0.6.1-alpha.55` x86-64 archive with exit 0 on `node v26.13.1`,
the version this repository pins.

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

Run over the x86-64 archive,
the program answered all three routes and exited 0.
Run over a copy of that archive with no executable in it,
it refused with one sentence naming the archive and the file it wanted,
and exited 1.
Run over a copy whose executable answered both root-mode routes with the wrapper's own `--version` line
(`monochromatic-git-policy-cli 0.6.1-alpha.55, shadowing git at /usr/bin/git`),
it refused both root-mode routes,
kept the help route's pass,
and exited 1.

The aarch64 archive was unpacked and its layout was checked,
and its executable cannot run on this x86-64 machine:
every route reported exit status 126 and `cannot execute binary file`.
That is this machine's architecture and no finding about the archive,
whose own runner is `ubuntu-24.04-arm`.

## The controls

`bin/native-release-smoke-checks.unit.test.ts` passes a build that answers as the release did,
and refuses one route at a time:
a help line without `git`,
a help route that exits nonzero after printing the line,
the ZED name answering the wrapper's own version,
and the root modes' words answering the mode word with no version after it.
It also passes a build unpacked from a staged release archive,
refuses a path where no executable is,
and holds the workflow's own step to running this program.
It reads the ZED name out of the wrapper's `ZEDLET_START_NAME`,
so a rename on either side fails there.

`bin/native-release-smoke-archive.unit.test.ts` refuses an archive holding no executable,
one holding two,
and a file that is no archive.
`bin/native-release-smoke-arguments.unit.test.ts` refuses a call that names neither way in,
both of them,
an unknown option or a bare word.

The stand-in those controls run is `bin/stand-in-wrapper-for-release-smoke-tests.ts`:
it answers from the JSON a control hands it,
it says it is a stand-in,
and every line it answers for the passing case is copied from the release named above.
