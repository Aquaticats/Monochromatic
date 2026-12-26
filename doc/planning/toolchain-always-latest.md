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
since 2026-11-07 the update also opens a fix-forward issue for each package it newly breaks;
since 2026-12-25 it builds and tests no package on this computer,
and reads what GitHub's push checks say of them
(section "Checking every package after the update").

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

Recorded 2026-12-25,
verbatim:

- "Make sure the daily update (never compiles stuff on this machine) (may compile using cloud or gh ci or something)."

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
  `TimeoutStartSec=4h` (sized while the update also checked packages here;
  it stays as the stop for a hung run).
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
  a desktop notification,
  posted through `@monochromatic-dev/desktop-notification-core` on the channel `monochromatic-daily-update`,
  and the same text in
  the journal (`journalctl --user --unit toolchain-daily-update`).
  A run sends at most one notification,
  which holds the groups' problems and what GitHub's checks found together;
  the posting library bounds each step on the session bus.
  A failed group makes the service exit nonzero;
  nothing in the reading of GitHub's checks or in `gh` changes the exit status.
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
GitHub's checks are read,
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

**Written by Claude** on 2026-12-25 for the owner's words of that day (section "Owner's words");
the owner has accepted no detail of it.

### Where the checks run

The update builds and tests no package on this computer.
It commits and pushes,
and `.github/workflows/push-checks.yml` checks the push.
GitHub's checks finish after the run that made the commit has ended,
so a run of the update reports what its earlier commits came to,
usually the night before's.

Three of the workflow's checks keep the packages they found red in the name of their record step,
and the update reads those,
the way the workflow's own plan reads them
(`package/monorepo-task/core-exec/src/daily-update-github-checks.ts`):

- `package-tests`:
  every TypeScript package's build,
  type check and unit tests,
  the fuzz packages that compare a workspace fork with its original among them.
- `rust-lint`:
  Clippy and rustfmt of every crate.
  A move of the Rust compiler or Zig row of the tool lock lints every crate.
- `oxlint-packages`:
  `lint:oxlint` of every package.
  A move of `pnpm-lock.yaml` or of the tool lock lints every package.

Which packages a push checks is the workflow's choice
(`package/monorepo-task/core-exec/README.md`,
"The push-checks plan"),
not the update's.

### What a run reports

A run records its own commits as waiting for each of the three checks,
and a later run judges them (`src/daily-update-github-judgment.ts`):

- The result read for what the update broke is that of the first listed push that holds the commits
  and whose job recorded a result of its own.
  A later push is not blamed,
  because every push adds other people's commits;
  it is read only for whether a package is still red.
- A package gets an issue when that result names it red
  and the last push from before the update did not.
  A package already red is never reported.
- Before an issue opens for a package found red,
  or a comment is added to its open issue,
  the newest finished run with a record of the same check is asked whether the package is still red.
  A passing record there opens no issue and adds no comment,
  and the journal says so in one line naming the package,
  the run that found it red and the run that passed it.
  No later record,
  or one that cannot be read,
  counts as still red.
- An open issue carrying the update's own report marker is closed with a comment naming the newest run
  whose record passes the package and check that marker names.
  Only the check the marker names is asked,
  and other update issues are left alone.
- A check with no such result yet is looked at again by the next run,
  and the notification says which check and which commit.
  Each check waits on its own.
- A package the job had no time left to start is asked of the next push.
  A package whose build cannot run on GitHub's runner is let go.
- When no listed push from before the update holds a result of a check,
  nothing tells what the update broke there;
  the owner is told once and the commits stop waiting.

The record of what waits is `.cache/chromapm-daily-update-github-checks.json`.
It is renamed into place after the issues are published or kept,
so a run that dies in between judges the same results again,
and needs no lock.
When it is missing,
nothing waits.
When it cannot be read,
the owner is told and what it held is not judged.
A read of GitHub that fails leaves the commits waiting,
is logged and told to the owner,
and never changes the exit status of the update.

GitHub runs one push run of `main` at a time and keeps only the newest waiting one
(`concurrency` in `.github/workflows/push-checks.yml`),
so the first push that holds the update's commits often holds others' commits too.
The runs are read from the two newest lists of finished push runs,
a hundred of them together,
which reached back about two and a half days on 2026-12-25.

### The issue

One issue per package and check,
opened through `gh` in this repository.
`gh` reads its own credentials;
no token is on a command line or in the output,
the body travels on standard input,
and the process runs with `GH_PROMPT_DISABLED=1`,
`GH_NO_UPDATE_NOTIFIER=1`,
`GIT_ASKPASS` set and empty,
and `GIT_TERMINAL_PROMPT=0`.
A job's log holds terminal colors,
which `gh` 2.108.0 prints only with `--allow-escape-sequences`.

The label is `needs-triage` (`doc/agent/triage-labels.md`):
nobody has evaluated an automatic report.
The title is `<package>: the GitHub check <check> fails after the daily update`.

The body holds:

- the update's commits,
  the commit of the push that passed the package before them
  and the commit of the push that found it red;
- the other commits between those two pushes,
  the newest twenty by name and the rest counted;
- what moved in the package's lock,
  in `chromapm.lock.json` and,
  for a TypeScript check,
  in the root of `pnpm-lock.yaml`;
- up to twenty lines of the job's log that name the package,
  each cut at 1,000 characters;
- the `gh workflow run` command that runs the check again on GitHub,
  so reading an issue starts no build here;
- a sentence containing "toolchain daily update report",
  which is what a later run searches for;
- a hidden marker,
  `<!-- toolchain-daily-update package=<package> task=<check> cause=red-on-github -->`.

An open issue with the same marker gets a comment instead of a second issue.
A `gh` failure keeps the rendered issue in `.cache/chromapm-daily-update-pending-issues.json`,
and the next run publishes it first.

Limits:
GitHub's search index can lag by minutes;
and the result is read a day after the update,
and holds other commits than the update's,
so one of those can be the cause,
which the reader judges from what moved and from the commits named.
A night with no night after it,
because the timer is off,
reports nothing of its own commits until a run follows.

### What is not seen

The update ran every package's type check and Clippy here until 2026-12-25.
What that saw and GitHub's three records do not:

- The Clippy of `package/music-player/android-app`,
  which the `music-player-android-app` check runs without keeping a list of red packages.
- A package that breaks only in a later push than the first one that holds the update.
- A break that only this computer's tools and system show,
  a move of the machine-global toolchain among them.
- A result on the night of the update itself.

The workflow's own daily run on GitHub checks every package and writes no record,
so the update does not read it.
A manual run of one check is not read either.

### The plugin bundles GitHub built

The update moves the bundler in the locks and builds no package here,
so the committed plugin bundles can be left behind and turn `plugin-bundles` red.
When its own commits moved a lock file,
the check phase takes the `plugin-bundles-built` artifact of a red run of the last update commit and commits the files
with explicit paths (`src/daily-update-plugin-bundles.ts`).
It finds a finished push run of that commit when one survived on `main`;
when a newer push replaced its waiting run it makes a temporary branch at the commit and starts `push-checks.yml` with
only `checks=plugin-bundles`,
waits for it,
and removes the branch.
That costs one workflow run of the plan and quick jobs,
building every bundle because a manual run reads the whole tree.
A plugin whose own files or a lock file changed since the update commit is left alone and named in the night's report,
so a newer state on `main` is never overwritten,
and so is one that holds uncommitted changes.
A missing run,
missing artifact,
failed bundle build,
refused commit or GitHub not answering is a failed step in the
night's report and notice and holds up nothing else the update does.

### Gradle library checksum files

Writing a build's file of library checksums builds the project,
both of them about ten minutes here by the account of the session that added the step.
The update writes them on a rented machine instead
(`package/monorepo-task/core-exec/src/daily-update-gradle-checksums.ts`):

- `write-library-checksums --list-moved` names the builds whose declarations moved.
  It reads and hashes files and starts nothing.
  A night with none rents nothing.
- The commit is waited for on `origin`'s `main`,
  because a rented machine takes only a pushed commit.
- The commit is checked out again under `.cache`,
  because a rented machine takes only a checkout with nothing uncommitted.
- `mvm --backend beam run-commit` writes the files there and brings them back.
  The files are placed only when every one came back.

On 2026-12-25 a Beam machine of 8 vCPUs and 16 GiB with nothing prepared wrote both builds' files
in 494 seconds from the call to its end,
byte for byte the committed files,
at a published 0.072 USD an hour.
When Beam has no room within thirty minutes,
or the run fails,
the group fails,
the owner is told,
and the next night tries again.
The `--backend gcloud` is not tried after it.

### What else in the update can compile here

Read from the commands of `src/daily-update-plan.ts` and what they start,
on 2026-12-25.
None of these is a package check,
and none was changed.

- `chromapm.install` and `chromapm.install.global`:
  build a tool from source (`cargo install`,
  `go install`) where the lock names no archive.
- The pnpm commands (`deps.update` and each `pnpm install`):
  run the install scripts `pnpm-workspace.yaml` allows,
  and `node-pty` compiles its C++ addon with `node-gyp` when its store entry is new,
  because it publishes no Linux build;
  `sharp` compiles only where its published build does not fit.
- `mvm --backend <kind> update --only-what-changed`,
  one transient unit per backend:
  for `libvirt` and `podman` it rebuilds virtual machine and container images on this computer,
  and a dev-tools image compiles OpenSSH among other things.
  This is the largest of these.
- The `cargo-shadow` commands,
  the fetch of Cargo locks,
  `catalog.tighten`,
  `sync.files`,
  `check.files`,
  `write.sandbox-deps`,
  the toolchain file and pin writers and the commit resolve,
  fetch,
  read or write and compile nothing.

### Notifications

At most one desktop notification per run:
the update's own problems (a skipped or failed group),
the issues opened or commented on (with their addresses,
five listed and the rest counted),
a result still missing,
and any `gh` failure,
joined in one text,
which then also says where the checks ran and what each one's newest result is.
The journal keeps the whole text and says that on every run.
The desktop shows the first thousand characters.
It is posted on the channel `monochromatic-daily-update`,
listed in System Settings as "Daily update needs a look",
through the notification package,
which ends its own wait for a server that does not answer.
Without `DBUS_SESSION_BUS_ADDRESS` that package finds the person's session bus by itself,
so a test gives every process that could post the address of a private bus.

On 2026-11-07 about eleven real desktop notifications named `toolchain-daily-update` appeared on the owner's desktop.
The cause was this change's own whole-path test:
it ran the real entry point,
whose notifier fell back to the owner's session bus at `/run/user/<uid>/bus`
when the test environment carried no address.
The fallback is removed,
and the whole-path test gives the update the address of a private bus whose notification service records each call.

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

In `package/monorepo-task/core-exec`:

- `src/daily-update-github-checks.unit.test.ts`:
  which push is judged against which,
  which packages get an issue and which wait,
  and that the run starts only the update's own commands.
- `src/daily-update-issues.unit.test.ts`:
  what moved in the locks,
  the issue's text,
  publishing and deduplication,
  and an issue kept for the next run.
- `src/daily-update-notification.unit.test.ts`:
  the notification's call as it arrives on a private bus,
  its channel,
  and a run that goes on when it cannot be shown.
- `src/daily-update-whole-path.expensive.unit.test.ts`:
  the real entry point over a disposable repository with real `git`,
  recording stand-ins for `gh`,
  `pants` and the compilers,
  and a notification service on a private bus;
  it fails when the run calls a Pants target that is not one of the update's own,
  or starts a compiler or a linter.

The checks that ran on this computer,
and the measurements they were sized from,
are this section as `git log --patch -- doc/planning/toolchain-always-latest.md` shows it before 2026-12-25.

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
