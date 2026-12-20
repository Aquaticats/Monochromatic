# Toolchain always latest

Status as of 2026-11-28T17:57:50-05:00,
written by the round that read the machine,
unapproved and non-final until the owner declares it:
the plan,
both locks and the container builds follow the newest versions;
the daily update is built,
rehearsed in a throwaway worktree,
and enabled as a timer since 2026-11-07T08:29:48-05:00;
its first real run ended at 2026-11-07T08:33:17-05:00 with result `success` (section "First run");
since 2026-11-07 the update also checks packages and opens a fix-forward issue for each package it newly breaks;
since 2026-12-20 it checks no package before the update,
only what its own commits moved plus the packages depending on those,
the failed packages recorded on this machine,
and the weekly full Rust pass
(section "Checks only for what the update moved",
and `doc/planning/a-daily-update-that-finishes-within-a-minute.md`).

The timer then stood disabled and the update did not run for twelve days:
the last daily update that moved the toolchain lock is `8b6e9c6a33`,
2026-11-16T12:05:09-05:00,
the units were written into this account's unit folder at 2026-11-17T12:32:28-05:00 and never enabled,
and the timer was enabled again at 2026-11-28T17:18:42-05:00,
when a first run also started.
Its result was not known when this line was written;
that run then landed `80bb7b1403` at 2026-11-28T18:02:21-05:00 as a daily update of the repository toolchain lock,
and the sentence as it then stood,
which read the timer and the lock's age only,
was silent when it was read after that commit.
Corrected 2026-11-28T18:27:27-05:00 by the coordinating session:
that first run did not end well.
After its repository group landed it failed at 2026-11-28T18:02:23-05:00 in the machine-wide group,
on a machine-wide lock that this installation did not hold,
so the dependency lock groups and the checks after the update never ran and no fix-forward issue was opened.
The service manager's own record of that failure is `ExecMainExitTimestamp=Sat 2026-11-28 18:02:22 EST`,
one second before the time written above,
caught at 2026-11-28T18:42:15-05:00;
the sentence prints the manager's time.
So the sentence read such a run as healthy;
that gap is closed by the round of 2026-11-28T18:57:25-05:00 (`c6c121ef79`),
whose sentence names the failed run,
when it ended,
the manager's result and main process status for it,
and the journal of that run bounded by its invocation
(section "Saying it where a person meets it").
That round is unapproved and non-final:
the owner declares completion.
The machine-wide plan and lock were restored at 2026-11-28T18:12:04-05:00 on the owner's answer
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`).
The cause is recorded as far as it is known in section "The twelve days the timer was off".
Since the round of 2026-11-28T17:57:50-05:00 a session start says a disabled timer or a lock older than the timer allows,
and since 2026-11-28T18:57:25-05:00 it also says a last run that failed
(section "Saying it where a person meets it"),
and a failed timer install says what it left behind (section "When the install fails").

## Owner's words

Recorded 2026-11-07,
verbatim,
in the order given:

- "Rust nightly should always be latest."
- "Move anyway,
  fix forward" (when a new nightly breaks a package).
- "Make the plan file always track latest and set up a systemd cronjob to update EVERYTHING (not just rust) daily."
- "Wait for Dylint" (the closure lint plugin `package/linter/monochromatic-lint-closure` stays as it is).
- "Everything also covers the pnpm and cargo dep locks,
  and the global toolchains too."
- Standing rules the update keeps:
  "nothing should ever wait forever or indefinitely";
  "never discard user data";
  "Commits should never fail.";
  the wrapper never starts itself at system startup or login (systemd units are fine);
  "Ignore Win and mac until I say so.";
  and the ban on synthetic host load.

This note follows [`doc/planning/rust-nightly-always-latest.md`](rust-nightly-always-latest.md),
which moved the Rust row to the newest nightly and proposed how to keep it there.
The owner's answers replace its open question:
move anyway,
fix forward,
and update everything,
daily,
on this machine.

## Former pins

Requests in `toolchain.plan.jsonc` (repository) and the machine-global `toolchain.plan.jsonc`
under `~/.config/monochromatic-dev/toolchain` that were not the latest form on 2026-11-07,
with the reason written beside each,
what the request is now,
and whether the reason suggests that latest breaks something.
`rust@nightly` was already the latest form (a floating channel) in both plans.

### Repository plan

- `bin`:
  `github:marcosnils/bin@0.29.4`.
  No reason beside it (the global plan calls it "the pinned `bin` CLI itself",
  the tool-managed bootstrap).
  Now `@latest`;
  the newest release is still 0.29.4,
  so nothing moved.
  Nothing suggests a break.
- `mpm`:
  `pipx:meta-package-manager@8.2.0`.
  No reason beside it ("the pinned `mpm` prerequisite itself").
  Now `@latest`;
  still 8.2.0.
  Nothing suggests a break.
- `bun`:
  `github:oven-sh/bun@bun-v1.3.14`.
  Reason:
  "Pinned to 1.3.14 because the Rust rewrite's robustness invites serious doubts."
Now `@latest`;
  the lock moved 1.3.14 to 1.4.4.
  **Fix-forward candidate**:
  the reason is a doubt about the newer line,
  and nothing here has run on 1.4.4 yet.
- `cargo:cargo-fuzz`:
  `cargo:cargo-fuzz@0.13.2`.
  Reason:
  "the --fuzzing-workspace and libfuzzer-sys integration shifted across point releases;
  this is the verified rollout version."
Now `@latest`;
  the newest release is still 0.13.2.
  **Fix-forward candidate**:
  the next point release may break the fuzz crates,
  which is what the reason says happened before.
- `zig`:
  `zig@0.15.2`.
  Reason:
  "to match the terminal Containerfile's ZIG_VERSION
  (`doc/decision/desktop-app-podman-build.md`);
  bump both together."
Now `@latest`;
  the lock moved 0.15.2 to 0.17.1.
  **Fixed forward** on 2026-11-07:
  the Containerfiles of `package/terminal/app` (two) and `package/music-player/desktop-app` no longer carry a Zig version,
  they take the archive and SHA-256 of the lock's row (section "Containers follow the lock"),
  and the vendored Ghostty that needs Zig 0.15 moved to a `libghostty-rs` revision that builds with 0.17.1
  (`doc/troubleshooting/ghostty-requirezig-rejects-zig-0-17.md`).
- `llama.cpp`:
  `github:ggml-org/llama.cpp@b9829`.
  Reason:
  "llama.cpp tags before the Linux build finishes uploading,
  so a floating install can miss the ubuntu-x64 asset entirely."
  **Still pinned:
  no latest form works.**
GitHub marks every `b`-numbered release a prerelease,
  which the `github:` resolver skips,
  so `@latest` resolves the unrelated `v0.9.0` release (one asset,
  no Linux build) and fails the whole `update` (probed 2026-11-07;
  a failed lookup then stopped the lock from being written at all,
  which a plain `update` no longer does:
  it holds the tool and moves the rest).
  The comment beside the pin now says so.
  Fix-forward:
  the resolver needs an option that takes prereleases.
- `java`:
  `java:temurin@21`.
  Reason:
  "Temurin 21:
  AGP 9 / Gradle 9 need a JDK in the 17 to 21 range."
  **Unchanged:
  the resolver takes a major line only** (`java:temurin@latest` is refused),
  and the newest release of major 21 is already what the lock holds.
  A newer major would break the Android build by the reason's own account.

### Machine-global plan

- `bin` and `mpm`:
  pinned like the repository plan,
  now `@latest`,
  nothing moved.
- `bun`:
  `bun-v1.3.14` for the same reason,
  now `@latest`,
  moved to 1.4.4.
  Same fix-forward candidate.
- `npm:@deepseek-ai/dsh`:
  `@next`,
  no reason beside it.
  Now `@latest`;
  both dist-tags were 0.2.2-rc.1 on 2026-11-07,
  so the lock moved 0.2.1-rc.5 to 0.2.2-rc.1 through either.
- `cargo:below`:
  `git:https://github.com/facebookincubator/below@6d62fc1f705385dfa71474e7c984b34c868ad089`.
  Reason:
  "Pin the release commit because this release has no prebuilt assets.
  Rebuild on clang 23."
  **Unchanged:
  a `git:` request takes a revision only**,
  so no latest form exists.
  A request that follows a branch needs the resolver to learn it.
- `cargo:https://github.com/slint-ui/slint` (slint-lsp):
  a pinned commit,
  no reason beside it.
  Unchanged for the same reason.
- `llama.cpp-cpu`:
  `@b9829`.
  Reason:
  b9829 was checked to load the community Xiaomi-OCR-0 GGUF files.
  Unchanged for the same prerelease reason as the repository pin.
  **Fix-forward candidate** twice over.

## What the update moved

Run in a throwaway worktree on 2026-11-07,
before the timer existed,
through the repository tasks.

- Repository lock (`mise run toolchain:update`,
  16 tools moved):
  bun 1.3.14 to 1.4.4,
  pnpm 12.16.1 to 12.18.0,
  fd-find 10.5.0 to 10.5.2,
  harper-cli 3.0.0 to 3.1.0,
  uv 0.13.6 to 0.13.7,
  caddy 2.11.7 to 2.11.9,
  cargo-nextest 0.9.150 to 0.9.151,
  zig 0.15.2 to 0.17.1,
  tombi 1.9.8 to 1.10.0,
  zizmor 1.31.1 to 1.32.0,
  opentofu 1.13.2 to 1.13.9,
  typescript-language-server 6.0.2 to 6.0.3,
  socket 1.12.2 to 1.14.1,
  wrangler 4.156.0 to 4.158.0,
  pagefind 1.5.2 to 1.6.0,
  betterleaks 1.9.0 to 1.10.0.
  The first run failed on the `llama.cpp` lookup and wrote nothing;
  a failed lookup then stopped the whole write.
- Machine-global lock (`mise run toolchain:update:global`,
  28 tools moved),
  among them rust nightly-2026-11-01 to nightly-2026-11-07,
  `cargo:monochromatic-git-policy-cli` 0.5.25 to 0.5.34,
  rclone,
  aws,
  codex,
  and the others listed by the task's own output.
- pnpm (`mise run deps:update`):
  `pnpm-lock.yaml`;
  then `catalog:tighten` raised catalog floors
  (oxlint 1.91.0,
  rolldown 1.3.0,
  playwright 1.65.0,
  and others) in `pnpm-workspace.yaml`.
- Cargo (`cargo-shadow update`):
  156 newly locked versions across the lock files,
  28 `Cargo.lock` files changed
  (among them `dylint_linting` and `dylint_testing` 6.3.2 in the closure lint,
  which stays as it is);
  `catalog:tighten` raised floors in `rust-catalog.toml`,
  and `sync:files` rewrote 20 manifests.

## Containers follow the lock

Seven places kept their own copy of the lock's nightly (`nightly-2026-10-29`).
None does now.

- The Containerfiles of `package/terminal/app` (two),
  `package/nested-wayland-session/cli`,
  `package/music-player/desktop-app` (two) and `package/forbidden-strings/core` (`mutants.Containerfile`)
  declare `ARG RUST_TOOLCHAIN` with no default and stop the build with a message when it is empty.
- Their callers pass it:
  `package/test-harness/core-matrix/src/bin/locked-rust-toolchain.ts` prints
  `RUST_TOOLCHAIN=<tools.rust.version of the nearest toolchain.lock.json>`,
  beside the existing `cachyos-image` command,
  and each image task (the `mise.toml` files and the translated `task.ts` files) adds it to `podman build`.
- `PINNED` in `package/cargo-shadow/cli/src/toolchain_tests.rs` is read from the repository lock.
- The same holds for Zig and `cargo-about`:
  the Containerfiles declare `ZIG_ARCHIVE_URL`,
  `ZIG_ARCHIVE_SHA256` and `CARGO_ABOUT_VERSION` with no default,
  and their callers read the values from `package/test-harness/core-matrix/src/bin/locked-tool-build-arguments.ts`
  (`zig` or `cargo-about`).
  The Zig install checks the SHA-256 and prints `zig version`.
- Images follow the lock after it changes:
  `package/test-harness/core-matrix/src/bin/container-image-build-if-inputs-changed.ts` labels each image with a digest of
  its build arguments (and the ids of the local images it starts from),
  and every task that built "only when missing" now builds when the label differs from the digest of the arguments it
  would pass now.
  The explicit `image` tasks always build and label.
  Limits:
  an image built before the label existed has none and rebuilds once;
  the digest covers build arguments and base images,
  not the contents of a Containerfile;
  the `image:windows-gnu` task and `package/nested-wayland-session/cli` still use the old exists check.
- Built on 2026-11-07 with the lock's nightly-2026-11-07:
  see "Images built".

## The daily update

### Where it is defined

- Source:
  `package/monorepo-task/core-exec`.
  The steps and the sequencing are TypeScript with injected effects
  (`src/daily-update-plan.ts`,
  `src/daily-update-run.ts`),
  run by `src/daily-update.ts`;
  the unit sources are `systemd/toolchain-daily-update.service` and `systemd/toolchain-daily-update.timer` beside it.
  `core-exec` already owns the `mpm-shadow` runner and the other root task helpers,
  so no new package was made.
- Tasks:
  `mise run toolchain:update:daily` runs one update now;
  `mise run toolchain:timer:install` renders the two unit files into `~/.config/systemd/user`,
  checks them with `systemd-analyze --user verify`,
  reloads systemd and enables the timer only (`-- --no-enable` leaves it off).
  It refuses a linked worktree,
  because the units name the checkout.
- The update runs the TypeScript source directly,
  never a built copy,
  so a stale build cannot be what the timer runs.

### Schedule and limits

- `OnCalendar=daily`,
  `Persistent=true` (a missed run starts at the next boot or wake),
  `RandomizedDelaySec=2h`.
- The service is `Type=oneshot` with no `[Install]` section:
  only the timer starts it,
  never a login or a boot.
- Caps,
  from the measured runs (see `Measured run` and issue 7117):
  `CPUQuota` is rendered from the installing machine's thread count less four (`2600%` on the 30-thread host of the
  2026-12-20 run),
  replacing the 2026-11-07 `200%`,
  `MemoryMax=8G`,
  `TasksMax=2048`,
  `IOWeight=10`,
  `Nice=10`,
  `TimeoutStartSec=4h` (2 hours until the package checks were added;
  section "Checking every package after the update" has the measurement).
  Every command inside also has its own time bound and its process group is stopped when the bound passes,
  so nothing waits forever.

### The order and why

Three groups,
run one after another.
Each group lands as a unit or not at all;
a failed group never stops the next one.

1.  Repository toolchain:
    `toolchain:update`,
    `toolchain:install`.
    Commits `toolchain.lock.json` (and the plan,
    if a person had changed it and left it dirty,
    the run refuses;
    see `Failure, dirty files and reporting`).
2.  Machine-global toolchain:
    `toolchain:update:global`,
    `toolchain:install:global`.
    The global lock lives outside the repository,
    so nothing is committed;
    on failure its text is written back.
3.  Dependency locks,
    in an order where each lock is consistent with the others when it lands:
    `deps:update` (pnpm lock,
    in range),
    `cargo-shadow update` (every `Cargo.lock`,
    under the release-age and trust policy),
    then one tail:
    `catalog:tighten` (pnpm and Rust catalog floors,
    after both updates so the floors see the new locks),
    `sync:files` (renders the Rust catalog into the manifests),
    `pnpm install` (the pnpm lock satisfies the new catalog),
    `pnpm install --frozen-lockfile` (the check the release workflows run,
    so a lock left out of step with the catalog fails this step and lands nothing),
    `cargo-shadow install` (each `Cargo.lock` satisfies the new manifests),
    `cargo-shadow install --frozen-lockfile` (the check the repository's CI gate runs on every push,
    so a lock left stale after the floor moved fails this step and lands nothing),
    `check:files` (nothing generated is stale).
    Then one more hard step,
    `fill the metadata mirror the offline lockfile regeneration reads, and prove the lock against it`:
    `pnpm install --lockfile-only` (the online regeneration,
    which writes the two pnpm metadata-mirror namespaces the offline read uses),
    then `pnpm install --lockfile-only --offline` (the command a merge owner runs,
    which is the group's own proof that the mirror and the lock are in step).
    Both carry `--config.optimisticRepeatInstall=false`,
    so neither answers "Already up to date" before it reaches the verifier,
    and a fixed `--config.referenceTime`,
    so neither answers from a verdict pnpm recorded for the same lockfile content;
    the proof's instant is one second earlier than the writer's,
    because a verdict recorded later than the reader's does not answer for it.
    The proof also carries `--reporter=ndjson`,
    the only reporter that prints whether the gate ran or a verdict answered it.
    Recorded 2026-12-06T12:37:32-05:00.
    The two updates are soft steps:
    if one fails,
    its own files are put back,
    the other still lands,
    and the owner is told.
    The tail is a hard step:
    if it fails,
    every dependency file is put back and nothing from the group lands.
    The mirror step is hard for the same reason:
    a night whose mirror cannot vouch for its own lock lands nothing,
    instead of landing a lock whose offline regeneration a merge owner cannot run.
    Section "Dependency locks:
    what the daily update changes and what usually breaks" says which namespace the night
    writes and which one the offline read reads;
    `doc/troubleshooting/pnpm-offline-lockfile-regeneration-tarball-url-mismatch.md` has the measurement.
    A pnpm command that fails with `ERR_PNPM_PEER_DEP_ISSUES` is retried once with the package it names put back to the version the lock's `catalogs.default` record holds,
    and the declared value is written back before the group's files are read for the commit;
    the tail's plain `pnpm install` then re-records the declarations and the frozen install proves the pair.
    The lock keeps the held version and no file the commit carries holds a pin,
    so the next night tries the move again.
    Section "A family that cannot move" has the words and the record.

### Failure, dirty files and reporting

- A step that fails or runs past its bound lands nothing from its group;
  the files it changed are written back from the text read before the group began (no `git checkout`,
  so no guard is crossed and nothing else is touched).
- A group whose files already have uncommitted changes is skipped and the notification names them,
  so the update never mixes with someone's work.
  For the dependency group that means any dirty `Cargo.toml`,
  `Cargo.lock`,
  `rust-catalog.toml`,
  `pnpm-lock.yaml` or `pnpm-workspace.yaml`.
- A changed file outside the group's ownership is left uncommitted and named.
- Landing is `git -C <repo> commit --message ... -- <exact paths>`;
  the Git wrapper serialises it and auto-push does the rest.
  A commit that fails is reported and the files stay in the working tree.
- Reporting:
  a desktop notification (`notify-send`,
  as `/etc/systemd/system/mount-860.service` does) and the same text in
  the journal (`journalctl --user --unit toolchain-daily-update`).
  A run sends at most one notification,
  which holds the groups' problems and the package checks' findings together;
  the notifier is bounded to 30 seconds and is never given a session bus address the process did not have.
  A failed group makes the service exit nonzero;
  nothing in the package checks or in `gh` changes the exit status.
- One run at a time:
  an exclusive lock file `.cache/toolchain-daily-update.lock` names its holder;
  a live holder makes a second run exit at once,
  a dead holder's lock is replaced.

### Saying it where a person meets it

The update's own notification exists only on a run,
so a timer that never fires is silent by construction,
and so is a run that lands one group and then fails,
because the lock the sentence watched had already moved:
the twelve days below were found by a person asking a question,
not by anything the repository said.
The state is now said where a session meets it without asking:

- `mise run toolchain:update:daily:status` prints one sentence,
  or nothing.
- The Claude Code session-start hook (`package/claude-code-plugin/session-start-housekeeping`)
  runs the same entry from source at every session start or resume,
  and hands the sentence to the session as `additionalContext`.

That hook was chosen because it is the only reporting place a session meets unconditionally:
`toolchain:list` answers only when asked,
the lint and check tasks run in CI where no user service manager exists,
and the update's notification needs a run.
The Pi harness is not covered yet:
its sessions do not start that hook,
and installing an equivalent extension needs the owner's Pi configuration,
which this round may not write.

The sentence is built from the program that owns each answer,
never from a typed number:

- the timer's state,
  `TimersCalendar` and `RandomizedDelayUSec` come from `systemctl --user show toolchain-daily-update.timer`,
  a read-only call;
- the unit's random delay is converted by `systemd-analyze timespan`,
  so no time span is parsed here;
- the allowed period is the calendar period systemd normalized plus that delay,
  and a schedule this check cannot read as one period is said instead of approximated;
- the lock's age is read from the history,
  the newest commit whose subject is `chore(toolchain): daily update of the repository toolchain lock`,
  because `toolchain.lock.json` carries no timestamp of its own.
  A daily run that moves nothing commits nothing,
  so an old reading can also mean a run that resolved nothing;
  on this machine the floating Rust nightly row moved every day,
  which is why the reading held for the twelve days;
- the service's last run comes from `systemctl --user show toolchain-daily-update.service`,
  the same kind of read-only call,
  for the service's `LoadState`,
  `ActiveState`,
  `Result`,
  `ExecMainStatus`,
  `ExecMainExitTimestamp` and `InvocationID`.
  The manager's own failed state is what makes a failure,
  because the installed `org.freedesktop.systemd1` manual says `Result`
  "encodes the execution result of the last run" and points to it for the reason
  a service failed when the unit is in the failed state,
  so a run in progress is never read as a failure from a result word
  that can still describe the run before it.

What the sentence says about the last run,
since 2026-11-28T18:57:25-05:00 (`c6c121ef79`):

- a failed run is named with the manager's own `Result` word,
  the main process status it recorded when it recorded one,
  and when it ended:
  `ExecMainExitTimestamp`,
  which the manual describes as when the service manager detected the main process exit,
  printed exactly as the manager printed it,
  so a reader finds the same time in `systemctl --user status`;
- the one command that shows why is
  `journalctl --user --unit toolchain-daily-update.service --invocation=<InvocationID>`,
  bounded to that run by the invocation the manager assigned it,
  so nobody opens the journal of every run;
- a service that has never run says that and is not called faulty;
- a run in progress is not a failed run and adds no line,
  whether the manager calls its state `activating` or `active`;
- a service unit that is not installed says that with `mise run toolchain:timer:install`;
- an answer the manager could not give,
  or one missing the result or the invocation a failure sentence needs,
  says what stopped it.

The failed-run lines are added to every state the timer leaves readable,
so a fresh lock,
a lock older than the timer allows,
and a timer that is off each still say a failed last run:
no combination hides another.
A timer that is not installed,
and a manager that cannot be read,
say what they already said,
because both leave the service unreadable in the same answer.

Silence means every state holds:
the timer runs,
the lock moved inside the period,
and the service's last run either succeeded or is still going.
A machine with no user service manager for the account,
or one where the units were never installed,
is told what could not be read and is not called faulty.

The entry runs at every session start and resume,
so the added read was measured against the entry as it stood
(the sources at `2d119ea4a2`),
interleaved with it in the same rounds on 2026-11-28T18:57:50-05:00 and 18:57:59-05:00:
the added `systemctl --user show` costs 4 to 6 ms alone,
and the timer's own read beside it cost 5 to 6 ms in those rounds;
the whole entry moved from 107 to 125 ms before the change to 115 to 126 ms after it,
a per-round ratio of 0.96 to 1.18 with a median of 1.03,
which is the size of the unchanged entry's own run-to-run spread.

The controls are scripted through a runner seam,
and every program answer they compare against is a capture of this machine's own,
kept in `package/monorepo-task/core-exec/src/daily-update-state-captures/`:
a disabled timer,
an enabled timer whose lock is older than its period,
both healthy (silence),
no manager answering,
units never installed,
a unit file that cannot be enabled,
a history without a daily update,
a calendar schedule this check refuses to read as one period,
this machine's own service answer while its last run had failed,
a succeeded run from `arch-update.service`,
a run still going from `at-spi-dbus-bus.service`,
a service that never ran from `app-ivpn-ui@autostart.service`,
and a service name that does not exist.
The states no unit of this machine held,
a oneshot whose start is still running and a failed answer missing its exit time,
its status,
its result or its invocation,
are assembled from property lines those captures hold,
and each control says so where it defines it.
The control for a fresh lock beside the failed run was red first,
against the sentence as it then stood (`expected ''`),
and is green with the change.
No control talks to this machine's service manager.

The reading has one limit this repository cannot measure here:
the unit carries no `Restart=`,
so the manager's `activating` is a start under way;
a unit that restarts itself passes through that state holding the previous run's exit time,
and this reading would say nothing about it until the manager reported the unit failed.

The command that bounds the journal has a version floor:
the installed `journalctl` manual marks `--invocation=` "Added in version 257",
and this machine runs systemd 262;
on an older `journalctl` a reader bounds the same run with `--since` and
`--until` from `ExecMainStartTimestamp` and `ExecMainExitTimestamp` instead,
which asks the manager for two more properties and depends on how that `journalctl` reads a second-precision boundary.
This sentence takes the invocation because the manager prints it for exactly this purpose
and because it cannot include a neighbouring run.

### When the install fails

`mise run toolchain:timer:install` renders both units,
writes them,
verifies them with `systemd-analyze --user verify`,
reloads systemd and enables the timer.
A failure after the write leaves the units in place and the timer off,
so the install now says exactly that:

```text
The daily update's units are written in <unit folder>, and the timer is not enabled, because the unit verification failed.
<the failure's own text>
Finish the install with: systemctl --user enable --now toolchain-daily-update.timer
```

The failure is rethrown,
so the exit status is the failing command's,
and `-- --no-enable` says the same thing with its own reason.
Before this the failure was a bare rejection from the spawn:
nothing named the written units or the timer that was never enabled.
The control
(`package/monorepo-task/core-exec/src/daily-update-timer-install.unit.test.ts`) was shown red with the report removed,
and green with it back.

### A machine with no machine-global toolchain

A machine that never had a machine-global toolchain has no `toolchain.plan.jsonc` and no `toolchain.lock.json` in
`${XDG_CONFIG_HOME:-$HOME/.config}/monochromatic-dev/toolchain/`;
the installation of 2026-11-16 came without that folder,
and the first daily run of 2026-11-28 ended on the absent lock.
Both global tasks refuse there:
`toolchain:update:global` and `toolchain:install:global` end with
`mpm-shadow: the toolchain plan <path> does not exist` and exit 2,
because every verb reads the plan before anything else
(`package/mpm-shadow/cli/src/toolchain/load.rs`,
`load` for `update` and `load_agreeing` for `install`),
and adding a tool needs the plan too
(`package/mpm-shadow/cli/src/toolchain/install_argument/adding_them_to_the_plan.rs`,
`add_named_tools`).
Neither writes an empty lock,
and neither installs a tool.

So the machine-global group runs no step on such a machine:
it reports `unchanged`,
writes one journal line naming the missing plan and what makes one,
and the run goes on to the dependency group.
A plan is written into that folder by hand,
or seeded from the tools an older install left
(`doc/planning/chromapm-account-history.md`,
"Global plan"),
because `mpm-shadow` only adds tools to a plan that already exists.
The absence is not a failure:
it raises no notification,
and the exit status stays 0,
since a machine with no machine-global toolchain is not a failed update.
The test for it is the plan's absence,
not the lock's:
a plan with no lock yet is a machine whose first update writes one,
and there the lock is recorded as absent,
so a failed group puts it back by removing it.

### A group that throws

A throw anywhere in a group is that group's failure,
never the run's:
nothing from the group is landed,
its files go back to the state the snapshot read
(a file that was not there is removed again),
the notification names the group,
the groups after it run,
the package checks after the update run and compare,
and the exit status is the failed-group status.
That status is the same one a failed command gives,
because it is decided by the group's outcome and never by how the failure happened.
A throw after the snapshot restores the group;
a throw before any step,
such as a failure to read one of the group's files,
has changed nothing and only fails the group.

## The twelve days the timer was off

The update did not run between 2026-11-16T12:05:09-05:00 and 2026-11-28T17:18:42-05:00.
What is measured:

- The newest commit whose subject is a daily update of the repository toolchain lock is `8b6e9c6a33`,
  committed 2026-11-16T12:05:09-05:00,
  by
  `git log --max-count=1 --fixed-strings --grep='chore(toolchain): daily update of the repository toolchain lock' --format='%H %cI' -- toolchain.lock.json`.
  The decision record named `9a07b4be11` (2026-11-16T00:16:50-05:00),
  which is an earlier run of the same day.
- The root file system of this installation was made at 2026-11-16T20:29:37-05:00,
  the move to the new drive.
- Both units were written into the account's unit folder at 2026-11-17T12:32:28-05:00,
  and the timer was disabled,
  with no link under `timers.target.wants`
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`).
- The timer was enabled again at 2026-11-28T17:18:42-05:00,
  and an update started then.
- At 2026-11-28T17:37-05:00 the lock was twelve days and five hours old,
  longer than the timer's own 1 day 2 hours,
  which is what the new sentence says.

The cause,
as far as it is known:
the install verifies the units before it enables the timer,
`systemd-analyze --user verify` of these two units failed on this installation under AppArmor until rules were applied
on 2026-11-24 at about 02:35-05:00
(`doc/troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md`,
"Applied,
and what the runs showed"),
and a failed verify left the units written and the timer off while saying neither
(section "When the install fails").
The install that wrote the units on 2026-11-17 ran before those rules existed,
so a verify failure there is the one lead that fits both the written units and the disabled timer.
It is not proven:
that install's own output was not kept,
and no record says who ran it or why.

## Checking every package after the update

Added 2026-11-07 for the owner's answer "Move anyway,
fix forward" (`doc/planning/rust-nightly-always-latest.md`,
section "What happens when a new nightly breaks a package").
The lock goes to the newest versions regardless;
this section is how a package the update breaks becomes a fix-forward issue instead of a surprise.
The first daily run (`d61dc1934a`) raised the zbus floor and moved the nightly,
`package/nested-wayland-session/cli` and `package/music-player/desktop-app` stopped compiling,
and nobody was told.

### What is checked (the proposal)

This list is a proposal made by the agent that built the check,
recorded here so the owner can change it.
Each check is the package's own `mise` task,
run from the repository root as `mise run //package/<path>:<task>`.

What kind a check is comes from what its task runs,
never from the task's name
(`doc/troubleshooting/daily-update-times-out-a-rust-check-named-lint-types.md`):

- A check whose command names the Rust toolchain
  (`cargo`,
  `clippy`,
  `nextest`,
  `rustc` or `rustup`),
  including in a task it runs through `mise run`,
  is a Rust check.
  Its task is usually `lint:clippy`,
  which compiles the crate and runs Clippy with warnings denied;
  a compile break from a compiler or dependency move shows here and nowhere sooner.
- A check whose command names only `tsc` is a TypeScript check.
  Its task is usually `lint:types`,
  the package's `tsc` run through `task-tsc`.
- A package that carries both tasks has two checks,
  and each is read on its own.
- Packages with neither task are not checked.
- Not checked:
  tests,
  fuzz and mutation tasks,
  container-only builds,
  Android,
  and Windows and macOS
  ("Ignore Win and mac until I say so.").
  A failing test is a different report from a package that no longer compiles,
  and the test tasks take hours on this host.
  One exception was built for issue 6984 (section "Fuzz package unit tests whose original moved"):
  the unit test suites of fuzz packages whose original moved in the update.

The checks are found by `mise tasks ls --all --json` on every run,
so a package that gains one of the two tasks is checked from the next run.
On 2026-11-07 that was 31 Rust crates and 218 TypeScript packages;
14 packages have neither task and are skipped
(`config/dprint`,
`config/typescript`,
`done/app`,
`done/variant-postcss`,
`figma/kiwi`,
`figma/to-penpot`,
`linter/kotlin`,
`logger/core`,
`music-player/design`,
`ssg/aquati.cat`,
three `test-fixture` packages and `zip-writer/core`).
On 2026-11-28 the same listing gave 266 checks,
47 of them Rust and 219 TypeScript,
of which 15 were a Rust compile named `lint:types`.

### Checks only for what the update moved

Built on 2026-12-20 under issue 7117 and the owner's yes of that day
(`doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md`,
section "The daily update checks only what it moved,
and the design is to be built").

1.  Before anything is updated,
    the update discovers every package check and reads the recorded failed package list;
    no check runs before the update.
2.  The three groups run and commit as before.
3.  After the commits,
    the update selects the checks to run:
    the packages whose Cargo lock,
    Cargo manifest or pnpm importer block moved in its own commits,
    every package that depends on those through the workspace graph,
    every package on the recorded failed list,
    every Rust check when the last full Rust pass is seven days old or older,
    and every TypeScript check when the TypeScript compiler moved in the root pnpm importer.
    A move of the Rust compiler row alone selects no Rust check;
    a move of the linter selects every package declaring `lint:oxlint` through the linter-move step.
    The selection is `src/daily-update-check-selection.ts`.
4.  The state file `.cache/chromapm-daily-update-failed-packages.json` holds only the failed package folders and the
    time of the last full Rust pass.
    It is written by renaming a fresh file into place and needs no lock.
    A missing or unreadable file selects every check once to rebuild it
    (`src/daily-update-check-state.ts`).
5.  A package on the failed list is checked on every run;
    a package that was red before and is red after opens no new issue,
    and one whose checks all pass leaves the list.
    A verdict is a check that ran its own package command and printed its own diagnostic;
    a store failure,
    a check that never started,
    a stop without an error,
    and a timeout of the tool's start are unknown,
    enter no list and open no issue
    (`src/daily-update-check-comparison.ts`).
    The report and the journal name what was selected and why,
    what was skipped,
    what is unknown,
    and when the last full Rust pass ran on every run.
    A notification fires only for the reasons it fires on `main`,
    stays silent on a clean night,
    and when it fires it carries those four things too.

The earlier two-pass design measured one pass before the update and one after it,
and its cost is in the measurements below.
It was replaced on 2026-12-20 by the selection above;
the recorded failed list takes the place of the baseline pass.

The move never waits on the check and is never undone by it:
the groups commit before the check pass starts,
nothing in the check phase restores a file,
and a failure anywhere in the check phase (the task listing,
a check,
`gh`) is logged,
told to the owner,
and does not change the exit status of the update.

### An unfinished run's baseline (proposal, not built)

Proposal made by the agent that fixed the group runner on 2026-11-28,
not accepted by the owner,
and nothing of it is built.

The proposal was written for the earlier two-pass design and is not built.
In the current design a run that ends before its check pass leaves the recorded failed list unchanged,
and a later run reports a move only if the move is in that run's own commits or its package is on the list.
The rest of this section records the proposal as it was written.

Without it,
a run that moves the toolchain and ends before its second pass
(an uncaught throw,
a killed unit,
a crash) leaves no record that the comparison never happened.
The next run measures its own baseline with the moved toolchain already installed
(`package/monorepo-task/core-exec/src/daily-update-check-before-update.ts`,
`checkBeforeUpdate`),
so a package the move broke fails in that baseline,
`compareOne` calls it already red
(`package/monorepo-task/core-exec/src/daily-update-check-comparison.ts`),
only a newly red check gets an issue
(`package/monorepo-task/core-exec/src/daily-update-check-after-update.ts`,
`checkAfterUpdate`),
and no later run reports it.
Already-red checks are left out on purpose,
so the exceptions the owner named
(`package/linter/monochromatic-lint-closure`,
"Wait for Dylint") are not reported every day.

What closes it,
and keeps the rule above that a baseline is measured in this checkout:

- Kept:
  the check keys that passed in the baseline,
  the commit `HEAD` named before the groups ran,
  the commits the groups made,
  and the texts of the files outside the repository read before the update.
  No check output and no error text.
- Where:
  `.cache/toolchain-daily-update-baseline.json`,
  beside the run lock,
  written after the baseline pass and before the first group runs.
- For how long:
  until a run reaches its own second pass and removes it in a `finally`;
  a record whose commit is no longer an ancestor of `HEAD` is dropped with one journal line,
  and a record is read by the next run only.
- How the next run uses it:
  it compares its own baseline with the stored one,
  and a check that passed in the stored baseline and fails in the new one is
  reported as red since the unfinished update,
  with the commits and the moves the record names,
  through the same notification and issue path as a newly red check.
  When `HEAD` at the new baseline is still the commit the record names,
  the attribution is exact;
  when other commits landed in between,
  the issue names both commits and says the cause may be one of them.
- Cost:
  one small file in `.cache`,
  one comparison over the check keys,
  and the caveat above.

Ways not taken:

- Report every already-red check on every run:
  that buries the packages the update broke under the ones red for their own reasons,
  which the owner's answers reject.
- Keep the whole second pass of the unfinished run:
  it is the same design carrying output the comparison never reads,
  and a larger file to keep.
- Re-run the checks against the toolchain the unfinished run replaced:
  a toolchain is installed rather than kept per commit,
  so there is nothing to run those checks against.

### Fuzz package unit tests whose original moved (recorded 2026-12-15T21:54:24-05:00)

UNAPPROVED AND NON-FINAL;
the owner declares completion,
and this record cites no owner acceptance.
It records issue 6984's smallest form,
built by the round of 2026-12-15T21:54:24-05:00;
the wider form was not built.

A lock can move a dependency that still compiles its consumer but answers differently.
`matcher` 7.0.0 and `quick-lru` 8.0.0 did that to their fuzz sidecars,
which compare a workspace fork with the original upstream package,
and no check saw it (issue 6984).

- Which packages run:
  after the groups commit and `pnpm-lock.yaml` is among the committed paths,
  every package whose task listing has `test:unit` has its `package.json` read
  (`src/daily-update-fork-test-packages.ts`,
  `forkOriginalsOf`).
  A package compares a fork with its original when its declaration names both
  `@monochromatic-dev/upstream-fork-<name>` as a workspace dependency and `<name>` as a dependency or devDependency.
  That read needs no list of names:
  the seven current upstream-fork fuzz packages match,
  while `package/upstream-fork/conf.fuzz` (a vendored upstream snapshot with no `conf` dependency) and
  `package/upstream-fork/deepmerge-ts.fuzz` (no workspace fork) do not.
- When it runs:
  the pnpm lock's importer block for that package is compared before and after the update,
  and its `test:unit` suite runs only when one of the originals its declaration names is among the moved versions
  (`movedForkTests`).
  A lock move that touches none of them runs no suite and opens nothing.
- What it reports:
  the suites run after the second check pass,
  inside the same check comparison and issue publishing
  (`src/daily-update-fork-test-issues.ts`).
  A failed suite,
  or one stopped at its time bound after printing an error,
  is newly red and becomes the same
  fix-forward issue a red type check becomes:
  label `needs-triage`,
  the same marker and search phrase,
  what moved in the package's pnpm importer and the toolchain locks,
  the first error and `mise run //<package>:test:unit` to reproduce it.
  The body says the original moved in the update and places the baseline before the update rather than at an earlier
  passing run.
  A suite stopped at its bound without printing an error,
  or one that never started,
  is unknown:
  named in the notification,
  never an issue.
- First error:
  `errorStartOf` in `src/daily-update-first-error.ts` now also recognizes a line starting `[error] `,
  the repository logger's error-level record.
  The format is built from `formatRecord` at `package/logger/core/src/sink/console.ts:213` and
  `failLogger.error` at `package/test-harness/core/src/describe.ts:438`,
  not captured from a run;
  a suite printing no recognized line gets the existing fallback text.
- Never stops the update:
  a throw anywhere in this step is logged,
  pushed to the one notification,
  and leaves the update's commits,
  exit status and the type-check report as they were
  (`forkTestComparisons`).
- Bounds and measurement (2026-12-15,
  this worktree,
  scopes capped at `CPUQuota=200%`,
  `MemoryMax=8G`,
  `TasksMax=2048` and `IOWeight=10`,
  host load average 19 to 26):
  each suite has 3 minutes,
  two run at once,
  and the step is bounded to 15 minutes.
  The seven suites one at a time took 25.0 s (`make-asynchronous.fuzz`),
  12.8 s (`matcher.fuzz`),
  12.0 s (`pify.fuzz`),
  7.5 s (`p-limit.fuzz`),
  7.2 s (`p-map.fuzz`),
  4.3 s (`p-memoize.fuzz`) and 3.4 s (`quick-lru.fuzz`);
  six times the longest isolated run,
  rounded to three minutes,
  as the TypeScript check bound is six times its longest.
  All seven moved at two at once took 50.1 s wall,
  their own reports 4.5 to 33.2 s,
  so two fills the service's two cores without competing.
  The 15-minute step ceiling covers seven suites at the 3-minute bound two at a time (10.5 minutes)
  and keeps the update's measured 21 minutes,
  two 90-minute check passes and this step inside the service's four-hour start bound.
  On the real daily update `06e1a74edd`,
  whose lock moved none of the seven originals,
  reading 177 declarations and both lock texts took 22.3 ms and ran no suite.
  On the real daily update `7406a1aa3a`,
  which moved `quick-lru` 7.3.0 to 8.0.0,
  the one suite ran in 3.8 s and passed.
  The all-seven figure used stand-in lock texts that moved all seven originals;
  the suites were the real ones.
- Guards shown red:
  each of the following was removed and its control failed,
  then restored and the suite was green:
  the original-declaration check (a fork-only package was read as comparing `conf`),
  the moved-original check (a lock move of `typescript` alone ran `matcher.fuzz`),
  the call from the second pass (the moved suite did not run),
  the red verdict (a failed suite opened no issue),
  the unknown verdict (a stop without error opened an issue),
  the step's own catch (the failure message was lost into the outer check step),
  and the `[error] ` first-error line (the issue body lost the failing line).
- Not built:
  the wider form issue 6984 names,
  running the unit tests of every package that names a moved dependency.
  The issue asks for what each adds to the daily run to be measured before choosing;
  only the smallest form is measured and built here,
  because between readings that differ only in how far they go the narrower is done and the broader is proposed.
  Also not done:
  no baseline run of these suites before the update,
  so a red suite whose original moved is reported without comparison and a suite already red is reported the first
  night its original moves.

### Linting every package when the linter moves

Status:
unapproved and non-final,
recorded 2026-12-15 by the round of issue 6986,
citing no owner acceptance.

The issue's finding still held on `main` at `107ac2cc0e`:
`push-checks.yml` ran the repository linter over Markdown,
Rust and workflow files and ran `lint:oxlint` for no package.
The thirteen packages that `a3637a605e` cleaned on 2026-12-15 were clean,
yet a fresh package-by-package baseline after each package's build found 52 more red packages:
37 with findings,
and 15 crash-only whose run printed `Found 0 warnings and 0 errors.` before the TypeScript semantic bridge crashed
(one more crashed after reporting 2 warnings;
issue 6268,
worked on by another run,
not touched here).
The table of all 197 packages,
built and then linted one at a time under four CPUs,
is in the round's scratch `keep/`,
in `lint-after-build-correct-2026-12-15/table.tsv`.
The two Rust `build` tasks of `git-policy/cli` and `git-policy/cli.fuzz` were skipped for this lint baseline,
because their Oxlint check reads no JavaScript output;
their lint runs passed.

Ten of the 37 finding packages took a small change and are clean again:
`array-at/core`,
`async-iter/core`,
`claude-cpu-cap/daemon`,
`config/tofu`,
`done/app`,
`done/variant-postcss`,
`electron-infra/core`,
`fs-id/core`,
`logger/core`,
and `test-harness/core-expect`.
The remaining 42 stood in one list in
`package/monorepo-task/core-exec/src/known-red-oxlint-packages.ts`,
including the 15 crash-only entries with 0 and 0.
`oxlint-packages` prints the list and says that it leaves those packages out on every run;
a listed package that has become clean fails the check with the words that remove it.

After `main` moved and issue 6268 merged,
a recheck of those 42 packages on 2026-12-16
(table in the round's scratch `keep/known-red-after-main-merge-2026-12-16/table.tsv`)
found 14 clean and removed them;
`claude-code-plugin/guardrail` now reports its one warning instead of crashing,
and the list has 28 entries,
all with their recorded warnings and errors
(`monorepo-task/core-exec` now 564 warnings and 69 errors after the merge's additions).

`oxlint-packages` is one check in its own `oxlint-packages` job in `push-checks.yml`,
which needs `quick` and runs in parallel with the other quick checks and the heavy jobs,
so no other check waits behind the linter.
Its `reads` pattern is `package/`,
so a push that changes no package path does not select it and pays nothing for it.
The changed files map through `folderOfPath` to their package folders;
`ci-push-checks-oxlint-build-needs.ts` reads each folder's linted TypeScript imports and builds only what they read:
its own `dist` output,
a generated source module the checkout lacks,
or a workspace dependency whose published export target lies under `dist`.
A folder whose imports reach none of those is linted from its sources with no build.
Where a build is needed the check runs it through mise-free `task-run`:
`build` when generated source is imported and declared,
otherwise `build:js` when declared,
otherwise `build` for a package without a `Cargo.toml`
(a `Cargo.toml` package with no JavaScript build task runs no build),
after building imported workspace dependencies first,
each folder once per run.
A package whose needed build has no `task.ts` or task is named as not looked at,
which fails the check and is neither a pass nor a finding of the package.
Then it runs `oxlint-wrapper` once with the package folder as its working directory,
after building the Oxlint config once.
A package's verdict is clean only when the run exited zero and its last
`Found <warnings> warnings and <errors> errors.` line reported zero of each;
a missing summary fails,
so a lost answer cannot look clean.
A failed build fails the check without linting stale output,
and the package is recorded red.
The check's marker moved to `ci-push-checks-oxlint-packages-v3` with the per-package selection and its record state.

Amended on 2026-12-16 by the round of the push lint check that lints what it changed and what was red:
a push lints the packages it changed since its record,
the packages whose lint reads a changed package through the workspace dependency graph,
every package when the Oxlint configuration,
rules,
wrapper or lock changed,
and the packages the record says were red at the last run that looked at them.
A package that passed and has not changed since is not looked at again.
The record step name carries `state=0` or `state=<count>:<folder>,...` of the red packages after the run.
Its step runs even when a package is red,
so the packages that passed are recorded at that head while the red ones stay selected until they pass.
A lost,
unreadable or malformed record lints every package.
The check still fails while any package is red and names every red package,
including ones this push did not touch.
The `KNOWN_RED_OXLINT_PACKAGES` list no longer leaves packages out of this check;
it stays for the daily update's linter-move report.

Measured on 2026-12-16:
the 17 completed quick jobs of the 20:40 to 20:53 UTC hour each ran the old check over 197 packages,
taking 695 to 1,432 s,
with a median of 953 s;
run 49900520002 took 1,304 s in a 1,461 s quick job.
Every one failed to record a pass.
A captured run of that day's 14:45 UTC push logged per-package build plus lint durations summing to 1,015 s
for the 197 packages and 73 packages red at its end:
28 on the old known-red list,
27 lint failures,
and 18 build failures.
Under this rule the first push after the marker bump still lints all 197 once:
1,015 s by those timings,
and 1,304 s in run 49900520002.
After the first no-record run the 16 later pushes of that hour would have taken 480.6 to 608.9 s each
from the red set and their changed packages,
except one push that changed a package every package depends on at 1,015.1 s,
and the quick job's other steps no longer wait behind the linter.
The red set after the build-task merge of 2026-12-16 was not remeasured here.

What the check costs a TypeScript push,
from the measured table:
for one changed package,
build plus lint has a median of 9 seconds,
a mean of 9.2 seconds,
a 95th percentile of 18 seconds,
and a maximum of 55 seconds (`ssg/aquati.cat`,
45 seconds of build and 10 of lint);
the 148 built packages have a median build of 6 seconds and a maximum of 45,
and lint has a median of 3 seconds and a maximum of 39.
The table's named examples are 8 seconds for `named-error/core` (6 build,
2 lint),
11 seconds for `search-fetch/core` (6 build,
5 lint),
and 27 seconds for `pi-shared/subagent-driver` (6 build,
21 lint);
the issue's lint-only measurements on a built tree were 3.2,
4.1 and 24.8 seconds.
The Oxlint config build is one more 6-second row (`config/oxlint`),
and the check runs only one package at a time:
the whole 197-package table took 1817 seconds of build plus lint.
A push without TypeScript runs no step of this check.

When a daily update commits `pnpm-lock.yaml` and the root importer moves `oxlint`,
`oxlint-tsgolint` or an
`@oxlint/*` package,
the daily update runs `lint:oxlint` for every package whose task listing declares it
(`daily-update-linter-move.ts`),
after the update's groups commit.
A failed run outside the known-red list becomes the existing fix-forward issue,
whose "What moved" section names the root importer's linter moves;
a listed package is reported as already red and opens no issue,
and a stop at the bound or a check that did not start is unknown and opens no issue.
The pass is bounded to 15 minutes,
uses the four-at-a-time TypeScript pool and the ten-minute TypeScript check bound,
and a failure of this step is logged,
told to the owner,
and never stops the update or undoes its commits.
A lock move that touches no linter package runs no Oxlint task.
The check and the daily update have controls in
`src/ci-push-checks-oxlint-packages.unit.test.ts`,
`src/daily-update-linter-move.unit.test.ts`,
and `src/push-checks-workflow.unit.test.ts`;
each guard was shown red and restored.

### Bounds and measurements

Every value is a ceiling that stops a hung check,
not a forecast,
and cites the run that sets it.
The measured run (2026-11-07,
this worktree,
host load average between 10 and 40) used the pools and caps below,
in a transient unit with `CPUQuota=400%`,
`MemoryMax=14G`,
`TasksMax=3000` and `IOWeight=10`.

- Rust check:
  30 minutes.
  Measured on all 31 crates in a fresh worktree:
  median about 60 seconds,
  longest passing 332 seconds,
  longest failing 452 seconds (`ide/app`,
  a container build);
  four times the longest.
  Measured again 2026-11-29 on the cold compile of the fuzz sidecar
  (`cargo check --all-targets --locked --offline`,
  335 packages resolved):
  213 s at `CPUQuota=200%` and 584 s at `CPUQuota=66%`,
  the share one check of six gets from the service's 400%,
  which is where the ten-minute TypeScript bound used to stop it
  (`doc/troubleshooting/daily-update-times-out-a-rust-check-named-lint-types.md`).
- TypeScript check:
  10 minutes.
  Measured on 218 packages:
  median 3.5 seconds,
  90th percentile 6.5 seconds,
  longest 97 seconds;
  six times the longest.
- Pools:
  2 Rust checks and 4 TypeScript checks at once,
  `CARGO_BUILD_JOBS=2` for each Rust check.
  The measured run of the 64 checks not yet done after a first attempt took 19.5 minutes of wall clock,
  42 minutes of CPU
  (2.2 cores on average) and peaked at 5.5 GiB of memory including page cache,
  with 240 MiB of swap.
  The first attempt (185 checks,
  179 of them TypeScript) took 5.1 minutes at 3.3 cores.
  Both fit the service's two cores and 8 GiB.
- Fuzz package unit suite whose original moved:
  3 minutes each,
  2 at once,
  and a 15-minute step deadline.
  Measured on 2026-12-15 in a 200% CPU scope on this worktree:
  the seven current suites one at a time took 3.4 to 25.0 s,
  all seven at two at once took 50.1 s wall with each suite 4.5 to 33.2 s,
  a real night that moved none of the originals spent 22.3 ms and ran no suite,
  and a real night that moved `quick-lru` ran its one suite in 3.8 s
  (section "Fuzz package unit tests whose original moved").
- One pass:
  90 minutes,
  after which checks that have not started are skipped and counted as unknown.
  About twice the estimate for the service's two cores;
  a pass after a nightly change rebuilds every crate,
  which was not measured.
- Start timeout of the service:
  4 hours,
  up from 2 hours:
  the update (21 minutes in the rehearsal) plus two passes of at most 90 minutes plus the 15-minute moved-original
  suite step (216 minutes,
  inside the bound).
  The installed unit still says 2 hours until `mise run toolchain:timer:install` runs from the main checkout.
- `gh`:
  60 seconds per call;
  `notify-send`:
  30 seconds;
  `mise tasks ls --all`:
  120 seconds (5.2 seconds cold).
- Moved versions listed in an issue: 100.
  The first daily update moved a median of 52 crates in a package's `Cargo.lock`,
  and 206,
  124 and 104 in the three largest.

The measured run also showed the failures a pass reports,
none of which this update caused:
`linter/monochromatic-lint-closure` (E0797,
the known "Wait for Dylint" red),
`terminal/app` (its build script runs `git checkout`,
which the Git wrapper's linked-worktree guard refuses,
so it is red in any worktree),
`ide/app` (the same family,
in a container build;
its 2026-11-07 output started no line with `error`,
though the check runner then read only the first 20,000 characters of a check's output,
so that reading could not have seen an error further in) and `vm-builder/cli` (`lint:types`,
TS2307).
Several TypeScript packages fail in a fresh worktree only because their `dist` is not built;
the first attempt saw 13.
These are baseline reds when the daily run sees them before and after the update,
and so never get an issue.

### The issue

One issue per newly red check,
opened through `gh` in this repository (it infers the repository from the checkout).
`gh` reads its own credentials;
no token is on a command line or in the output,
the body travels on standard input,
and the process runs with `GH_PROMPT_DISABLED=1`,
`GH_NO_UPDATE_NOTIFIER=1`,
`GIT_ASKPASS` set and empty,
and `GIT_TERMINAL_PROMPT=0`.

Labels:
`needs-triage` only (`doc/agent/triage-labels.md`).
Nobody has evaluated an automatic report,
which is what that label means;
the owner or an agent adds `ready-for-agent` after reading it.

Title:
`<package>: <task> fails after the daily update (<error code or message start>)`.

Body,
in order:

- One sentence that says which check of which package passed before the update and fails after it,
  and that the update is kept and this is the fix-forward report.
- Update:
  the commits the update made (full object names),
  or the statement that only the machine-global toolchain moved;
  and the commit the repository was at when the check last passed.
- What moved:
  per lock,
  the versions that moved,
  one `name from to to` line each.
  For a Rust crate that is its `Cargo.lock`;
  for a TypeScript package,
  its importer block in `pnpm-lock.yaml`;
  for every package,
  the repository `toolchain.lock.json` and the machine-global lock.
  Entries whose crate or package the first error names come first and say so;
  the list is capped,
  and the rest is counted.
  When no lock of the package moved,
  the body says that plainly.
- First error:
  its code,
  then the error line and the lines that continue it up to the next blank line.
  It is the first error the check printed anywhere in its output,
  found as that output streams past,
  so a check whose start holds megabytes of compiler warnings still reports the error at its end
  (`doc/troubleshooting/cargo-loop-warnings-before-the-first-error.md`);
  a check whose whole output starts no line as an error reports that it printed none.
- Reproduce:
  `mise run //<package>:<task>` from the repository root,
  on the update commit.
- A visible sentence containing "toolchain daily update report" (what a later run searches for) and a hidden marker
  `<!-- toolchain-daily-update package=<package> task=<task> cause=<cause> -->`.

Cause is the error code (`E0433`,
`TS2307`) or,
for an error without one,
a digest of its message with the digits removed,
so a moved line number does not make a new cause.

Deduplication:
before creating,
one `gh issue list --state open --search '"toolchain daily update report" in:body'` finds the open reports (a search,
because this repository has thousands of open issues and a plain listing is capped),
and the marker decides.
An open issue with the same package,
task and cause gets a comment with the update commits and the first error instead of a second issue.
Two findings with one marker in one run make one issue and one comment.
The marker names the package followed by a fixed word,
so `package/a/b` is never matched by the issue of `package/a/bc`.

A `gh` failure (offline,
authentication,
a timeout) is logged with its command,
status and error text,
reported in the notification,
and the rendered issue is kept in `.cache/toolchain-daily-update-pending-issues.json`.
The next run publishes the kept issues first,
before its baseline pass,
even when it moves nothing.
It never fails the update.

Limits:
GitHub's search index can lag by minutes,
so an issue opened a moment ago may not be found by a retry
(within one run the issues just created are remembered);
an issue is not closed when the package recovers;
and the cause of a break that the update shares with another commit in the same window is the reader's to judge,
which is why the body shows what moved.

### Notifications

At most one desktop notification per run:
the update's own problems (a skipped or failed group),
the issues opened or commented on (with their addresses,
five listed and the rest counted),
the checks that could not be compared,
and any `gh` failure,
joined in one text.
The journal keeps the whole text.
The desktop shows the first thousand characters.
`notify-send` is bounded to 30 seconds (GLib waits at most 25 seconds for a bus reply),
and the notifier is never given a session bus address the caller did not have.

On 2026-11-07 about eleven real desktop notifications named `toolchain-daily-update` appeared on the owner's desktop.
The cause was this change's own whole-path test:
it ran the real entry point,
whose notifier fell back to the owner's session bus at `/run/user/<uid>/bus`
when the test environment carried no address.
The timer had not fired.
The measurement run did not call the notifier.
The fixes are the removal of that fallback,
and a test environment in which the real `notify-send` can only reach a private bus:
the whole-path test hosts the update in the nested-wayland-session notification recorder (below),
and a probe refuses to start unless the hosted environment has a private bus address and no runtime directory.

From lines 38896 to 38906 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

    Owner,
    verbatim:
    "You can send real desktop notifications.
    But you can also make sure I don't see them.
    We already have the nested wayland compositor.
    And we might not need it in full."
    So tests and runs may send real notifications into a private session bus the owner never sees,
    reusing what `package/nested-wayland-session/cli` has (its stand-in notification service);
    the agent proposes the smallest shared piece,
    keeps a red-first guard against reaching the owner's bus,
    and limits a real run to one summary notification.

### Tests

- `src/daily-update-package-checks.unit.test.ts`:
  which checks exist,
  the first error,
  newly red against already red,
  lock moves,
  the issue text,
  publishing and deduplication,
  pools and deadlines,
  the whole sequencing with scripted effects,
  one notification for a run in which thirty packages break,
  and a `gh` failure kept for the next run.
- `src/daily-update-fork-test-packages.unit.test.ts`:
  the declaration rule and its exclusions,
  a fuzz suite whose original moved running with the measured bound,
  a lock move that moved no original running nothing,
  a red suite opening the fix-forward issue,
  a suite that does not end opening no issue and named in the notification,
  a failure to read declarations keeping the update and being told to the owner,
  and the comparison's four verdicts.
- `src/daily-update-whole-path.expensive.unit.test.ts` (run with `--all`,
  because it needs the recorder's build):
  the real entry point over a disposable repository with a recording stand-in for `gh`,
  real `mise` and `git`,
  two crates and one TypeScript package,
  one that the update breaks and one that was already red.
  The entry point runs inside `monochromatic-nested-wayland-session-notification-recorder`
  (`package/nested-wayland-session/cli`,
  a private `dbus-daemon` with no service directories and its recording `org.freedesktop.Notifications` service,
  no compositor),
  so the real `notify-send` sends into a bus the owner's desktop never sees,
  and the test asserts the notification the recorder logged.
  The probe `assertHostedOnPrivateBus` passes inside the recorder and fails for the same command run outside it.
  The repository has no remote and the stand-in `gh` is first on `PATH`,
  so no real issue can be opened.
  The recorder is built by `mise run //package/nested-wayland-session/cli:test` (or `:build`),
  or named by `NESTED_WAYLAND_NOTIFICATION_RECORDER`.
- Proof,
  2026-11-07:
  with the stand-in,
  one `issue list` and exactly one `issue create` were recorded,
  with the label `needs-triage`,
  the update commits,
  the `zbus` and toolchain moves,
  `E0433` and the reproduce command,
  and none for the crate that was already red;
  the recorder logged one notification,
  `Daily update needs a look`,
  naming the issue address;
  with `gh` failing,
  no `create` was recorded,
  the issue was kept in the pending file,
  and the notification carried the `gh` error.

### Limits of the check

- A package is checked for its build by one task;
  a break that only the tests show is not seen,
  except a fuzz package whose original moved,
  whose `test:unit` suite runs after that lock move and is reported like a red check.
- The baseline is taken immediately before the update in the same checkout,
  so a commit by someone else during the run can still appear in the second pass.
- The whole-path test needs a build of the recorder and so is not part of the default unit run.
- The check phase cannot tell a failure the update caused from one that another commit caused in the same window;
  the issue shows what moved and the reader judges.
- Container-built crates (`ide/app`,
  `terminal/app`,
  `nested-wayland-session/cli`,
  `music-player/desktop-app`) are checked through their own task,
  which falls back to a container on this host;
  a failure there may print no line that starts with `error`,
  and the issue then says so.

### The build a check runs first (recorded 2026-12-04T19:52:39-05:00)

UNAPPROVED AND NON-FINAL;
the owner declares completion.
This subsection records a survey of the checks the daily update reported red on 2026-12-04,
the five ways the check could be made to say what it means,
what this round built among them,
and the one proposal that is the owner's to decide.

#### What the survey found

The run of 2026-12-04 printed 45 failed lines,
which are 23 distinct package-and-task checks:
22 ran in both passes and `package/git-policy/cli` `lint:clippy` failed in the second pass only.
The survey,
recorded by the coordinating session on 2026-12-04,
ran each check once from its own worktree as the update runs it,
built the package where the check was red,
and ran it once more.
Its classes,
over the 22 distinct checks:

- 13 pass once their package is built:
  their unit tests or their `exports` read a file under `dist/`,
  and the checkout's copy was old or absent.
  Twelve went green on a second run;
  `package/intellij-plugin/islands-black` is the thirteenth,
  whose `build` writes the plugin's jar and whose `build:js` wrote the bundle its check reads.
- 7 are red on their own source.
- 1 is red for the toolchain:
  `package/linter/monochromatic-lint-closure` `lint:clippy`,
  whose `dylint_linting 6.4.0` imports a compiler item that `nightly-2026-12-04` made private.
- 1 could not run on this machine:
  `package/ide/app` `lint:clippy`,
  whose task builds a container image this machine does not have.

#### The loss behind that class

Three of the seven red on their own were broken by earlier daily updates and never reported,
because their check was already red:

- `@oxlint/plugins` 1.96.0,
  in the lock at `37464a610d` (2026-12-02),
  broke `package/oxlint-plugin/tsdoc` and `package/config/oxlint`:
  the `Property` visitor's `kind` test compares against `'get'` and `'set'`,
  which that version no longer puts on the node the check reads.
- `nano-spawn` 3.0.0,
  in the lock at `7406a1aa3a` (2026-11-16),
  broke `package/config/tofu` and `package/git-clone-size/cli`:
  `Options.stdin` no longer takes `{ string }`,
  and a string goes in `input`.

That is the one thing the check exists to report,
and a stale `dist/` file hid it.

#### The five ways, with the survey's measured costs

- **A**:
  the check builds its package before its type check.
  Cost:
  253.5 s of build for the 12 packages that needed one,
  in each of the two passes,
  against a measured pass of 125.9 s over the 19 TypeScript checks;
  repo-wide,
  148 packages at the median 17.7 s build is 44 to 46 minutes per pass,
  by the survey's extrapolation from 18 build runs.
- **B**:
  the root `lint:types` task itself depends on the build.
  Cost:
  the same build for every `lint:types` run anywhere,
  which turns a 5.7 s check into a 23.4 s one at the survey's medians,
  and 148 of the 250 packages pay it whether or not their tests read a built file.
- **C**:
  the update says how many checks were red before it.
  Cost:
  no build and no extra check run;
  it reports the gap and still hides a break inside an already-red check.
- **D**:
  one build of everything before the checks.
  Cost:
  about 78 minutes at the mean build by the survey's extrapolation,
  against a pass deadline of 90 minutes
  (`package/monorepo-task/core-exec/src/daily-update-check-bounds.ts`,
  `CHECK_PASS_MINUTES`),
  and the pass runs twice.
- **E**:
  the tests and `exports` read source.
  Cost:
  2,736 files and 148 `exports` maps at the survey's count,
  and the type check would stop seeing a bundle whose exports disagree with its source.

The survey's ranking was B > A > D > E > C.

#### What this round built, and where it stands

This round built **A**,
inside the daily update alone,
because between readings that differ only in how far they go the narrower is done and the broader is proposed.
A check whose package reads a file only a build writes now runs that build first,
inside the check's own bound,
and its verdict is what the type check says after it
(`package/monorepo-task/core-exec/src/daily-update-package-built-file.ts`,
and the README section `task-daily-update`).
Which packages those are is read from what a package declares and what its own files import,
never from a list of names.
A failed build is a status of its own,
so it is never read as a type error and never as a pass.
A Rust check is untouched.

Measured on 2026-12-04 in the round's worktree,
one check at a time,
each check once per arm,
over the survey's 12 packages plus `package/monorepo-task/core-exec`:

- without the build,
  the code path `main` runs:
  1 of 13 passed,
  12 failed,
  every failure a `TS2307`,
  `TS2305`,
  `TS2724`,
  `TS2353`,
  `TS2339`,
  `TS2741` or `TS7053`
  that names a stale or absent built file,
  and the arm took 50.4 s.
  The one pass is `package/monorepo-task/core-exec`,
  whose built files this round rebuilt while it worked,
  so it was not stale here.
- with the build:
  13 of 13 passed,
  202.8 s for the arm,
  of which 150.6 s is the 13 builds,
  and the decision over all 271 discovered checks,
  which read the sources of every package that has a build task,
  took 0.5 s.

So a pass over those 13 costs about 200 s instead of 50 s,
and by the survey's own times a pass that builds the 12 costs about 380 s against the 90-minute deadline
(`CHECK_PASS_MINUTES` in `daily-update-check-bounds.ts`;
the 90 minutes itself was measured 2026-11-07 and is not re-measured here).

One limit,
stated where a reader meets it:
the build is the check's own package's,
so a check that reads another package's stale built file stays red on that file,
and that other package's own check is where its build runs.

#### The open proposal: B, the owner's to decide

**B was answered by the owner on 2026-12-07 and is not taken**:
`lint:types` stays a type check,
and a caller that needs a build first calls a task named for both
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "The owner's answer on proposal B,
`lint:types` building first").
Since the merge `6223d628f3` (2026-12-07T18:49:57-05:00),
the daily update's two check passes run a package's own `buildAndLint:types` for every package that declares it,
and a package without it keeps the build and then `lint:types`.
The proposal as it stood:
It is not built here.
`task_templates."lint:types"` in the root `mise.toml` would gain the build,
as one `run` entry before the type check or as `depends`,
so that every `lint:types` run builds first:
the daily update's two passes,
the root `lint` fanout,
the workflow steps that run one package's check,
and a developer's `mise run //package/x/y:lint:types`.
By the survey's times that makes each such check 23.4 s instead of 5.7 s at the medians,
and 148 of the 250 packages pay it whether or not their tests read a built file.
This round changed nothing of the root `mise.toml` and nothing of any other package,
because that trade is the owner's.

A later round took the same work the other way on 2026-12-07:
the 29 package task files whose `lint:types` declared a build through `depends` dropped it,
so no type check builds,
and a caller that needs the build runs the package's `buildAndLint:types`.
The guard at `package/monorepo-task/core-exec/src/package-build-and-lint-types-declarations.unit.test.ts`
fails a `lint:types` whose `depends` names a build task,
or a generating one whose name begins `generate`.
A generating step writes a source file the package's sources import,
so it builds what the check reads,
and a checkout with no generated module fails the check on the import it cannot resolve.

## Images built

On 2026-11-07,
through the repository's own image tasks,
each in a capped scope.
Every image reports `rustc 1.101.0-nightly (c980177d8 2026-11-06)`,
the lock's `nightly-2026-11-07`.

- `package/nested-wayland-session/cli:image`:
  built,
  370 s.
- `package/forbidden-strings/core:test:mutation:image`:
  built,
  239 s.
- `package/terminal/app:image`:
  built,
  320 s.
- `package/terminal/app:image:release`:
  built,
  95 s.
- `package/music-player/desktop-app:image`:
  built,
  704 s.
- `package/music-player/desktop-app:image:windows-gnu`:
  built,
  515 s (an image that only builds on Linux;
  no Windows task ran).
- Not built:
  nothing was skipped.
  `package/ide/app` images start `FROM` the terminal images and set no toolchain of their own,
  so they follow the rebuilt base.

## Zig 0.17.1 results

Run on 2026-11-07 in containers capped with `--cpus`,
`--memory`,
`--pids-limit` and `--blkio-weight` inside a `systemd-run --user --scope` with `IOWeight` 10.

- The five images below were rebuilt by `container-image-build-if-inputs-changed` (each carried no label,
  so each was stale):
  `localhost/monochromatic/terminal`,
  `terminal-release`,
  `music-player`,
  `ide` and `ide-release`.
  `zig version` printed 0.17.1 in `terminal`,
  `terminal-release`,
  `music-player` and `ide`
  (`ide-release` starts from `terminal-release`),
  and `cargo-about --version` printed 0.9.3 in `ide`.
  A second run of the command on each image built nothing,
  so the labels match the digests the tasks compute.
- `package/terminal/app`:
  `cargo clippy --locked --release --all-targets -- --deny warnings` passed,
  and `cargo nextest run --locked --release` ran 16 tests,
  16 passed.
- `package/music-player/desktop-app`:
  `cargo zigbuild --locked --release --target x86_64-unknown-linux-gnu.2.39` finished in 5m09s on Zig 0.17.1
  after the `branches` and `zbus` repairs;
  `cargo clippy --locked --release --all-targets -- -D warnings` passed after five findings of the newest nightly's Clippy
  (a shadowed binding,
  two constant assertions and two needless borrows in tests) were fixed.
  `cargo nextest run --locked --release --no-fail-fast` with `SLINT_EMIT_DEBUG_INFO=1` ran 1594 tests,
  1593 passed,
  1 skipped,
  1 failed:
  `ui_lists_render_tests::a_search_result_title_wider_than_the_page_ends_in_an_ellipsis`
  ("the long title ends in an ellipsis",
  `src/ui_lists_render_tests.rs:227`).
  That is a text-layout assertion in the Slint renderer test;
  it was not investigated and nothing in this change touches it.
- The terminal task `mise run //package/terminal/app:test:container` ran through the rewired dispatch:
  the image was current (no build),
  and 16 of 16 tests passed.
- Found on the way,
  separate from Zig:
  the open-ended `zbus` floor and the `branches` feature unification
  (section "Fix-forward items").

## Measured run

A rehearsal ran the whole update as a transient systemd unit in a throwaway worktree
(`.claude/worktrees/toolchain-daily-rehearsal`,
branch `feat/toolchain-always-latest-code`),
with the same working directory,
caps and environment as the installed service,
from 2026-11-07T06:39:09-05:00.

- Wall clock 20 min 51 s,
  CPU time 2 min 55 s,
  memory peak 4 GiB (the cap of that rehearsal,
  page cache included),
  at most 582 tasks (sampled once a second).
- Repository toolchain group:
  2 min 39 s (`toolchain:update` 67 s,
  `toolchain:install` 92 s).
- Machine-global group:
  14 min 34 s,
  almost all of it `toolchain:install:global` building from source
  (a `go install` with cgo,
  and the Git wrapper's crate through `cargo install`),
  which is why the memory peak is high.
- Dependency group:
  3 min 36 s (`deps:update` 29 s,
  `cargo-shadow update` 100 s,
  `catalog:tighten` 8 s,
  `sync:files` 9 s,
  `pnpm install` 15 s,
  `cargo-shadow install` 45 s,
  `check:files` 9 s).
- The rehearsal committed one lock file for the toolchain group and 51 files for the dependency group in the throwaway
  worktree,
  and touched the real machine-global tools (it installed what the global lock names).
- Sizing from it:
  `CPUQuota=200%` (the mean was well under one core),
  `MemoryMax=8G` (twice the peak,
  which touched the old cap;
  the host has far more),
  `TasksMax=2048` (3.5 times the peak),
  `IOWeight=10` (the ceiling the rules allow),
  `TimeoutStartSec=2h` (six times the run).
  The per-command bounds in `daily-update-plan.ts` (15 min for a resolution,
  45 min for everything else) are chosen ceilings that stop a hung registry or download;
  the measured longest single command was the global install at 14 min.
- Replaced on 2026-12-20:
  issue 7117 measured a real run at `CPUQuota=200%` throttled in 17,935 of 18,313 periods while the host was 90% idle
  of 30 threads,
  and no period throttled after its cap was raised to the machine's threads less four;
  the timer install now renders `CPUQuota` from the installing machine's thread count less four
  (`CPU_QUOTA_SPARE_THREADS` in `package/monorepo-task/core-exec/src/daily-update-cpu-quota.ts`).
  `MemoryMax`,
  `TasksMax` and `TimeoutStartSec` keep the figures above.

## First run

Run 2026-11-07T08:30:04-05:00 to 2026-11-07T08:33:17-05:00,
after the crate release batch finished
(2026-11-07T13:10:36Z) and the seven repository tools moved to the `archive` route (`doc/planning/one-release-each-batch-2026-11.md`,
"Steps after the batch").

- Steps taken:
  merge `feat/toolchain-always-latest-landing` (`ea2f72c3c1`,
  2026-11-07T08:20:23-05:00);
  `mise run toolchain:timer:install` (2026-11-07T08:29:48-05:00,
  timer enabled,
  next run 2026-11-08T00:07:05-05:00);
  `systemctl --user start --no-block toolchain-daily-update.service`,
  followed with `journalctl --user --unit toolchain-daily-update`.
- Result of the service:
  `success`;
  3 min 12.6 s wall clock,
  1 min 15.3 s CPU,
  1.4 G memory peak
  (the rehearsal took 20 min 51 s because its global install compiled the wrapper;
  now every repository tool installs from an archive).
- Repository toolchain:
  unchanged,
  0 files committed (the lock had just been updated by hand through `toolchain:update`);
  `toolchain:update` 38 s,
  `toolchain:install` 3 s.
- Machine-global toolchain:
  unchanged,
  0 files committed (outside the repository);
  `toolchain:update:global` 24 s,
  `toolchain:install:global` 14 s.
- Dependency locks:
  landed,
  51 files in one commit,
  `d61dc1934a` (2026-11-07T08:33:16-05:00,
  pushed):
  `deps:update` 6 s,
  `cargo-shadow update` 76 s,
  `catalog:tighten` 6 s,
  `sync:files` 2 s,
  `pnpm install` 4 s,
  `cargo-shadow install` 16 s,
  `check:files` 3 s;
  35 lockfiles satisfy their manifests;
  `bincode` stayed on 1.3.3 in `package/git-policy/cli/Cargo.lock`
  (the `bincode-1` catalog held).
- No group failed;
  no restore and no notification were triggered.
- Seen,
  not changed:
  `toolchain:install:global` and `toolchain:list:global` disagree about 12 npm-routed global tools
  (`npm:@github/copilot`,
  `npm:@deepseek-ai/dsh` and others):
  each install reports them installed
  (`12 installed, 50 unchanged, 0 failed`,
  again on the repeated run),
  the list reports them absent
  (`12 of 62 tools drifted`) and an `unresolved bins:` line names their programs.
  The service still ends `success`,
  because the install step exits 0.

## Dependency locks: what the daily update changes and what usually breaks

What each tool changes,
all through the repository's own tasks,
never by hand:

- `mise run deps:update` is `pnpm update --recursive --no-save`:
  it moves `pnpm-lock.yaml` inside the catalog ranges.
  Exact catalog entries (the `@deepseek-ai/dsh-*` family at `0.2.1-rc.5`,
  `@deepseek-ai/cordis`,
  `schemastery`) never move.
  A same-day release under the strict release age is refused,
  and the task explains which one.
- `cargo-shadow update` re-resolves every `Cargo.lock` to the newest release older than `minimumReleaseAge` that passes the
  trust policy,
  and keeps the result only when nothing was refused;
  a refusal restores every lock file.
- `mise run catalog:tighten` raises each `>=` floor in `pnpm-workspace.yaml` and `rust-catalog.toml` to the highest locked
  version;
  `mise run sync:files` renders `rust-catalog.toml` into the generated tables of the crate manifests.
- `pnpm install` and `cargo-shadow install` then make each lock satisfy the new floors.
- `pnpm install --lockfile-only` then writes the pnpm metadata mirror the offline lockfile regeneration reads.
  This repository's settings put the night's writes and the offline read in different namespaces:
  with `trustPolicy: no-downgrade` and `minimumReleaseAge: 1440` a resolution reads the full packument and `mirror_path_for`
  stores it filtered,
  in `v12/metadata-full-filtered`,
  while the offline read answers the tarball-URL binding from `v12/metadata` and the trust check from `v12/metadata-full`
  (`pnpm/crates/resolving-npm-resolver/src/mirror.rs:149-161`,
  `pnpm/crates/resolving-npm-resolver/src/fetch_full_metadata_cached.rs:377-384`,
  `pnpm/crates/resolving-npm-resolver/src/create_npm_resolution_verifier/metadata_fetch.rs:405-428`,
  tag `v12.26.0`).
  An entry the resolving process has just resolved is answered from memory
  (`metadata_fetch.rs:179-188`),
  so a night that moves entries writes neither slot the offline read uses,
  and `pnpm install --lockfile-only --offline` then refuses those entries with `ERR_PNPM_TARBALL_URL_MISMATCH`
  until something online fetches them.
  The two commands carry `--config.optimisticRepeatInstall=false` and a fixed `--config.referenceTime` so both reach the
  verifier and neither answers from a verdict;
  the offline one is the group's proof,
  and its `--reporter=ndjson` prints `"status":"done"` with the entry count.
  Recorded 2026-12-06T12:37:32-05:00;
  `doc/troubleshooting/pnpm-offline-lockfile-regeneration-tarball-url-mismatch.md` has the measurement.

What usually breaks,
with what the first update showed:

- An open-ended floor (`>=1.3.3`) lets an update cross a major version or land a placeholder.
  The first update locked `bincode` 3.0.0,
  a crate whose library is a single `compile_error`
  (its message is an xkcd address,
  comic 2347),
  in seven lock files;
  `forbidden-strings/core` uses the 1.x functions,
  so the Git wrapper's crate and every crate that depends on `forbidden-strings-core` stopped compiling.
  Fixed on the branch:
  `[catalogs.bincode-1]` in `rust-catalog.toml` (`^1.3.3`),
  selected by `forbidden-strings/core`,
  and the seven lock files back on 1.3.3.
  Other open-ended floors can do the same on a later day;
  a daily job that lands first and fixes forward will meet them.
- A compiler update breaks crates that read compiler internals:
  `package/linter/monochromatic-lint-closure`
  (already red,
  "Wait for Dylint";
  `dylint_linting` and `dylint_testing` moved to 6.3.2 and it still stops at E0277 and E0797).
- A new `typescript` or `oxlint` plugin API breaks lint rules;
  the packages checked after the update lint clean.

Checked after the first update,
one at a time,
on the branch with the new locks:

- Passed:
  `mpm-shadow/cli` (`lint:clippy`,
  `test`),
  `file-enforcer/cli` (`lint:clippy`,
  `test`),
  `pnpm-shadow/cli` (`test`),
  `search-shadow/cli` (`test`),
  `jsonc-edit/core-rust` (`test`),
  `cargo-shadow/cli` (`test`,
  652 tests),
  `linter/monochromatic-lint` (`lint:types`,
  `test`),
  `forbidden-strings/core` (`lint:clippy`,
  after the bincode fix),
  `monorepo-task/core-exec` (`lint:types`,
  `lint:oxlint`),
  `test-harness/core-matrix` (`test`,
  `lint:types`,
  `lint:oxlint`),
  `config/oxlint` (`lint:types`).
- Failed before the fix:
  `forbidden-strings/core` (`lint:clippy`) on bincode 3.0.0.
- Failed and already failing:
  `linter/monochromatic-lint-closure` (`lint`),
  unchanged cause.
- Not run:
  the container-built desktop packages' tests,
  the Git wrapper's container gate,
  fuzz and mutation tasks,
  Android and Windows and macOS tasks.

## A family that cannot move

A night can meet one family of packages that cannot move together while everything else can.
On 2026-11-30 the nightly run's `deps:update` resolved `@luma.gl/engine` 10.0.0 while `@deck.gl/layers` 9.4.2,
`@deck.gl/mesh-layers` 9.4.2 and `@luma.gl/gltf` 9.4.2 still wanted `@luma.gl/engine` `~9.4.0`,
pnpm refused the resolution with `ERR_PNPM_PEER_DEP_ISSUES`,
and because the tail is a hard step the group landed nothing at all,
the Cargo locks included.
What happened,
why,
and every workaround that was tried is `doc/troubleshooting/the-daily-updates-dependency-group-fails-whole-on-one-peer-conflict-luma-gl-10-against-deck-gl-9-4.md`.

The group now answers that case itself (built 2026-11-30,
commit `e547e4f2bd`,
unapproved and non-final):

- It reads pnpm's block,
  which names both sides of the conflict.
- It takes the package pnpm says stands at a version,
  and reads the version the lock's own `catalogs.default` record holds for it.
- It writes that version into the package's default-catalog value in `pnpm-workspace.yaml`,
  runs the failed command once more,
  and writes the declared value back.
- It leaves the rest of the group to run:
  the tail's plain `pnpm install` re-records the declarations in the lock while keeping the held version,
  and the frozen install proves the pair before anything lands.
- It says the hold once,
  in the journal,
  the notification and the commit body:
  which packages were kept,
  what each package around them needs,
  and what would end the hold.
- It keeps the night the hold started in `.cache/toolchain-daily-update-holds.json`,
  and deletes that file on a night that held nothing.

Nothing the commit carries says the family may not move.
The lock keeps the version and the catalog keeps its floor,
so the next night's `pnpm update` tries the move again by itself,
and the night deck.gl ships a stable release that accepts luma.gl 10 the family moves with no file to clean up.
A conflict that names no package the lock records a catalog version for is not held:
the group fails,
puts its install back to the lock it restored
(since the merge `089fe62f6c` of 2026-12-07,
issue 6748),
and says what it could not trace.

The controls are `package/monorepo-task/core-exec/src/daily-update-peer-hold.unit.test.ts`:
five nights over a scripted pnpm that answers the way 12.23.0 does,
red on `main`'s code at `3aa78a078a` and green after the change.

## Fix-forward items

- bun 1.4.4 in both locks:
  nothing has run on it;
  the pin's reason was a doubt about the rewrite.
- zig 0.17.1:
  done (section "Containers follow the lock").
  The Slint and `cargo-zigbuild` builds of the music player and the terminal's Clippy and nextest ran on 0.17.1
  (section "Zig 0.17.1 results").
- `libghostty-vt` comes from a `libghostty-rs` git revision;
  return to a crates.io release once one vendors a Ghostty that builds with the current Zig.
- `branches` 0.4 and `turso_core`:
  the named catalog `branches-0-4` enables `std` on the line `turso_core` uses;
  remove it when `turso_core` requires `branches` 0.5 or newer
  (`doc/troubleshooting/branches-0-4-calls-removed-core-intrinsics-abort.md`).
- zbus 6:
  done on 2026-11-07.
  The daily update locked 6.2.1,
  which removed `zbus::blocking`;
  `package/music-player/desktop-app` and `package/nested-wayland-session/cli` are ported to `zbus::block_on`
  and the named catalog `zbus-5` is gone
  (`doc/troubleshooting/zbus-6-removed-the-blocking-api.md`).
- cargo-fuzz:
  the next point release may break the fuzz crates;
  the pin's reason says it has before.
- llama.cpp and `llama.cpp-cpu`:
  `mpm-shadow` needs a way to take prerelease GitHub releases before they can follow latest.
- Git-sourced global tools (`cargo:below`,
  `slint-lsp`):
  `mpm-shadow` needs a branch or `HEAD` request before they can follow latest.
- java:
  the resolver has no latest form;
  a newer major waits for Android Gradle Plugin support.
- Open-ended `>=` floors in `rust-catalog.toml` and the pnpm catalog can cross majors on any day;
  a bounded named catalog (as `bincode-1`) is the repair each time.
- `package/monorepo-task/core-exec:test:unit` runs every test of the package;
  `depends.unit.test.ts` ran for more than half an hour in one attempt and the run was stopped.
  It is not part of this change and was not investigated.
- Two files that `format:oxlint` reformatted as a side effect (`mpm-shadow.unit.test.ts`,
  `playwright-image.unit.test.ts` in `core-exec`) were left uncommitted in the working branch:
  the guard on `git restore` refused to put them back.

## Limits

- Windows and macOS were not touched ("Ignore Win and mac until I say so.").
- The rehearsal could not run the failure path against a real failing network step;
  the failure rules are covered by the unit tests with scripted effects,
  and the desktop notification was sent once as a test.
- The machine's tool installs are shared by every checkout:
  while two checkouts hold different locks,
  each `toolchain:install` replaces the other's versions,
  so tools flip until the locks agree.
