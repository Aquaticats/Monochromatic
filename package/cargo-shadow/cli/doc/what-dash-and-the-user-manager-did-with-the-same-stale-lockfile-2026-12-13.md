# What dash and the user manager did with the same stale lockfile

On 2026-12-14 the installer moved to `package/chromapm/cli`.
The links follow that move.
The measurements and quoted commands retain their original names.

At 2026-12-13T06:53:08+00:00 Codex ran the [matched check][capture] for issue 6875.
This report is unapproved.
The same stale lockfile exposes the shell error and isolates the change that fixed it.
The cause of the original Ubuntu test failures is still unknown.

## What the old record can establish

The [original report][original] quotes the shadow's warning about a possible lock error.
The warning describes what Cargo does **if** it needs to change a lockfile.
The red invocation in issue 6875 actually ended with `duplicate key` and used a different fixture from the green one.
The copied control output cannot stand in for the missing capture.
The merge message for `d3b3e0d611` describes an install step that failed.
It does not quote Cargo's last error.
The diff against its first parent lists two Rust files,
`src/scope_start_mark.rs` and `src/scope_start_mark_tests.rs`,
the README and two reports.
The message's count of three source files is incorrect.

## How to reproduce the matched check

- Compare `fdd5066663` with `d3b3e0d611`.
  An OVHcloud Kubernetes worker ran `mise run //package/cargo-shadow/cli:build:debug` with
  `CARGO_PROFILE_DEV_DEBUG=0` for both.
  They declared `0.1.5-alpha.30` in their manifests.
  These are builds from those commits.
  Neither was downloaded as an alpha.30 release.
  Both builds used the same `Cargo.lock`.
  Its SHA-256 was `12cd087944bf06e835db878dfffc0f68b0a9b366ae2211f97b4508879d69abcb`.
- On the rented Ubuntu 26.04 guest,
  `/bin/sh` resolved to `/usr/bin/dash` from `0.5.12-12ubuntu3`.
  The kernel was `7.0.0-28-generic` and systemd was `259.5-0ubuntu3`.
  Put each binary on `PATH` as `cargo` ahead of the same Rust `nightly-2026-12-11` installation.
- In a disposable Git repository create an edition 2024 library called `dash-control`,
  version `0.1.0`,
  with no dependencies and an empty `[workspace]` in `package/sample/fixture/Cargo.toml`.
  Generate `Cargo.lock` with real Cargo offline.
  Commit the manifest,
  lockfile and library source.
  Change only the manifest version to `0.1.1`.
  Supply the repository's `rust-catalog.toml` from the fixed tree.
- Restore this same starting tree at the same path before each invocation.
  Run `cargo check --offline --manifest-path package/sample/fixture/Cargo.toml`.
  The [capture][capture] keeps the command,
  binary identity,
  input hashes,
  output,
  exit status and diff for each.
  The Git configuration warning is common to the runs.
  The starting commit was identical.
  Only the successful runs reached lockfile comparison.

## What changed under dash

The parent asked the shell to redirect to descriptor 200.
The shell printed `sh: 1: Syntax error: Bad fd number`.
The install failed,
the shadow added `--locked` and Cargo exited 101.
Its last line names `package/sample/fixture/Cargo.lock`.
It ends with `because --locked was passed to prevent this`.
The raw capture preserves the complete absolute path.
The stale lockfile stayed intact.

The change to descriptor 9 let the same command finish with exit 0.
Only the version in the lockfile changed,
to `0.1.1`.
The published `0.1.5-alpha.46`,
with the [subsequent descriptor choice][free],
produced the same bytes.
A separate direct check with real Cargo and `--offline --locked` on the stale input exited 101.

## Which process reads the deadline

The worker's nonprivileged pod had a read-only control group mount and no user manager.
Codex replayed its checksummed nextest archive under the guest's user manager,
then under the original report's `259.5-0ubuntu3.4` in a rootless Ubuntu container.
Both ran all eight selected mark tests,
filtering out 1,369 others.
The dash control ran in both.
Neither run reproduced the two reported test failures.

Both managers accepted a scope with `RuntimeMaxSec=30s`.
On the patch release a separate scope limited to 500 ms ended `sleep 10` with status 143.
The user manager reported `Scope reached runtime time limit`.
A bogus assignment produced `Unknown assignment: BogusProp=1` from `systemd-run`.
Sending the bogus property over the bus instead produced
`Call failed: Cannot set property BogusProp, or unknown property.`

The Ubuntu source for `259.5-0ubuntu3.4` explains the distinction.
`src/shared/bus-unit-util.c:2641` maps the scope assignment to `RuntimeMaxUSec`.
Line 2904 reports an unknown assignment in the launcher.
`src/core/dbus-scope.c:79` accepts the bus property.
`src/core/dbus-unit.c:2688` reports an unknown property at the manager.
`man/systemd.scope.xml:117` documents the scope setting.

The test `a_command_that_prints_the_launchers_words_runs_once` deliberately runs a command that prints
`Unknown assignment: RuntimeMaxSec=30s`.
In `a_start_whose_mark_cannot_be_read_runs_once_and_says_so`,
a stand-in launcher emits
`Failed to start transient scope unit: Cannot set property RuntimeMaxUSec, or unknown property.`
and keeps the pipe open.
Both lines appear even when both tests pass.
There is no preserved trace identifying who emitted the old lines.

## Where the released program supplies settings

- For a bounded command,
  `src/bounded_run_start.rs` calls the launcher in `src/control_group.rs`.
  It sets the slice,
  requests delegation,
  forwards available limits from `src/inherited_limits.rs`,
  and adds the command deadline with its cleanup allowance.
  The Ubuntu edition of `systemd.resource-control(5)` dates `Slice=` to 208,
  `CPUQuota=` to 213,
  `Delegate=` to 218,
  `TasksMax=` to 227,
  `IOWeight=` to 230 and `MemoryMax=` to 231.
  `systemd.scope(5)` dates the scope's `RuntimeMaxSec=` to 244.
  Both tested versions accepted these settings together.
  The manager reported `app.slice`,
  delegation,
  one CPU second per second,
  weight 5,
  512 MiB and 76 tasks.
- The `0.1.5-alpha.46` trace on the patch release showed four real calls with `RuntimeMaxSec=1810s`.
  These were a locked workspace update,
  an unlocked update and two locked metadata reads.
  The user's final Cargo check ran separately.
- For cleanup,
  `src/lean_command.rs` installs the service rendered by `src/lean_service_units.rs`.
  `systemd.service(5)` dates **service** `RuntimeMaxSec=` to 229.
  `systemd.unit(5)` dates `StartLimitIntervalSec=` to 229.
  It lists `Description=`,
  `Documentation=` and `WantedBy=` from 201.
  The resource settings have the same dates as for the scope.
  Both tested managers loaded the generated unit after `cargo-shadow lean service-install --no-enable`.
  It stayed disabled and inactive,
  with the start limit off,
  runtime 5 h 30 min,
  quota 200%,
  memory 4 GiB,
  512 tasks and I/O weight 5.
  These versions also accepted `Type=simple`,
  the working directory,
  environment and executable,
  `Restart=always`,
  a one minute restart delay,
  `Nice=15` and `IOSchedulingClass=idle`.
  Their manuals give no first version for this last group.
  The checks leave kernel enforcement and untested versions open.

## What a real refusal looks like

A second launcher,
Ubuntu's `systemd-run` from `237-3ubuntu10`,
talked to the same `259.5-0ubuntu3.4` user manager.
A delegated scope with `/bin/true` exited 0 without the deadline.
Adding only `RuntimeMaxSec=30s` gave `Unknown assignment: RuntimeMaxSec=30s` and exit 1.
This is [the launcher's form of refusal][refusal].
No pre-244 manager ran here.

The released `0.1.5-alpha.46` met the same refusal during the offline check.
It made one launcher attempt.
It named the missing containment and quoted `Unknown assignment: RuntimeMaxSec=1810s`.
The warning ended with ``a recovery of this run waits for `cargo-shadow acknowledge` ``.
It used a process group for the remaining work,
updated the lock once and exited 0.
A process that leaves that group can escape cleanup.

In the two tests that intentionally supply these words,
the same release's warning text can wrongly say `this host refused it`.

## Checking the warning and the pipe at 2026-12-13T07:15:52+00:00

Codex ran 15 tests in the scope start and deadline refusal modules on `259.5-0ubuntu3.4`.
The filter excluded 1,491 others.
All three new checks in `2327f4f6f4` caught misleading attribution.
The diagnostic change in `102bb50bcd` passed those checks.
It names a refusal only if the pipe ended without a start byte.
Otherwise it quotes the matching line and distinguishes the command's words from a line of uncertain origin.
The first result still stands in both cases.

A fourth failure was in the dash test.
After dash closed descriptor 3,
`ls -l /proc/self/fd` reused it for `/proc/706/fd`.
The old assertion counted the directory as the pipe.
That left 11 of 15 passing before the message change and 14 of 15 afterwards.
The test in `dba039fa15` first detects the deliberately inherited pipe by its kernel link target,
then checks that the marker removes all copies in the command.
All 15 passed.
Removing only the close on the disposable worker made the dash test fail.
The listing showed `3 -> pipe:[189489453]` and `4 -> /proc/1114/fd`.
The worker restored the source and checked it against Git.

## Which library tests actually ran at 2026-12-13T07:22:09+00:00

Codex matched nextest names for the restored source at `dba039fa15`.
The debug build and release Clippy passed on the worker.
The library suite selected 1,476 tests and skipped 30.
Across the following runs every selected name has a passing result.

- In Kubernetes 1,283 passed and 193 failed.
  The pod had no delegated scope.
  Its image also lacked dash,
  strace and a machine identity.
- Under the Ubuntu user manager,
  163 of 171 scope tests passed.
  The eight others included five needing a C compiler.
- The workstation passed those eight tests and the other 22 failures from the pod.
  A disposable home,
  a private runtime directory and the real user manager supplied the required facilities.
  The Ubuntu and workstation runs consumed the same archive,
  SHA-256 `7101c59e0b752941ddf5eeb34c574945c78e572e73a009bae1c327c5624a0dc7`.

Two passing names also printed `cargo-shadow tests: not run` in the pod.
Ubuntu exercised the real dash control in the 15-test run.
The other control in `src/lean_proc_scan_tests.rs` deliberately withholds every usable directory.
Its `should_panic` assertion checks that exact message.
This count covers the selected library tests only.
It excludes the 30 skipped entries and separate integration binaries.

## Repeating the check with the published program at 2026-12-13T07:33:45+00:00

Codex verified GitHub release `monochromatic-cargo-shadow-v0.1.5-alpha.47`.
The release commit `2072189429` changed the version in the manifest and Cargo lock.
In GitHub Actions run `49081843254` both native Linux jobs ran the program,
verified the archive and attested the build.
The downloads for `aarch64` and `x86_64` matched the SHA-256 list.
For each archive,
`gh attestation verify` returned one statement naming its digest,
that commit and `cargo-publish.yml`.
The alpha went to GitHub Releases only.

The new lock row in `259c94007a` matches the clean checkout's `toolchain:update` output.
The local `rumdl` edit stayed outside that commit.
Even with a named tool,
[install checks every row](../../../chromapm/cli/README.md#adding-a-tool-with-install).
It installed two tools and left 67 unchanged.
That brought the shared `rumdl` to the working copy's `0.4.2`.
Both the `cargo-shadow` and `cargo` launchers named `0.1.5-alpha.47`.
The installed executable matched the extracted `x86_64` binary byte for byte.

The container ran that binary twice with the same stale lock and `259.5-0ubuntu3.4` user manager.
The `237-3ubuntu10` launcher refused the first deadline.
The single warning began with
`cargo-shadow: no delegated control group (systemd-run refused the scope deadline before the command started.`
It quoted `Unknown assignment: RuntimeMaxSec=1810s` and named `cargo-shadow acknowledge`.
The trace showed no command start through the scope.
The `259.5-0ubuntu3.4` launcher accepted all four deadlines,
passed through the shell marker each time and printed no such warning.

Both traces showed the same locked update,
unlocked update and two locked metadata reads.
Each started the requested offline check exactly once and exited 0.
The manifest already differed from Git before either run.
Of the manifest,
lockfile and source compared by checksum before and after each run,
only the lockfile changed.
Both lock patches had SHA-256 `3dda9cb59f99fc4b5c5feec7984130633af5e0919342ca3645ba9dff5086a60b`.
These checks still leave the original Ubuntu failure unexplained.

## Separating a journal's identity from the machine running the test at 2026-12-13T09:26:26+00:00

Codex ran the same timeout and lockfile selection in Kubernetes and traced two failures.
The pod had no `/etc/machine-id` and no user manager.
The kernel boot ID was readable.
On the workstation both failures passed using the checksummed test archive and the real user manager.

Seven of eight targeted identity tests failed in that pod.
The tests asked the real machine for the journal's original identity before simulating the next boot.
They could fail before reaching the recovery decision.
In `1a03571f6d` the simulated journal and the simulated readings share an initial identity on the test thread.
Dropping the fixture restores the previous reading.
The production reader still has to check the real files and mounts.

In the same pod all eight identity tests then passed,
as did all 30 selected timeout and lockfile tests that did not need the real service.
The excluded test checks direct child reaping after normal return and timeout.
Clippy passed on `d13487abb6`.
Codex verified the 13,374,822 byte nextest archive from that build by SHA-256 on both ends.
It ran against the workstation's own user manager with a disposable home and temporary directory.
Eleven selected tests passed and 1,495 were skipped.
They included the direct child test,
the live scope member that must keep recovery blocked and the boot ID replacement test in a private mount namespace.

This is test code only.
It leaves the released `0.1.5-alpha.47` executable unchanged.
The original Ubuntu incident remains unexplained and this record is unapproved.

[capture]: cargo-check-before-and-after-the-dash-fix-on-ubuntu-2026-12-13.json
[original]: the-scope-starts-mark-and-the-descriptor-a-posix-shell-can-name-2026-12-01.md
[free]: the-mark-takes-a-descriptor-the-process-does-not-hold-2026-12-02.md
[refusal]: the-words-a-refused-scope-deadline-is-answered-with-2026-12-01.md
