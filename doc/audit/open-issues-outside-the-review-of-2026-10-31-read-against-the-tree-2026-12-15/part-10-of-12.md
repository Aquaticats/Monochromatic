# Open issues outside the 2026-10-31 review, part 10 of 12, read against the tree at 2026-12-15

This file is unapproved and non-final.
It records one reading of the 95 open issues outside the 2026-10-31 repository review
that were handed to part 10 of 12 of the backlog cut on 2026-12-15,
each read against `origin/main` at `0260386ef8`.
A Pi run on the project's writer wrote it and nobody has checked it.
The three later changes weighed against each entry are the split of the Git wrapper's crate,
the move of the checkout to ZFS on 2026-12-13,
and `chromapm` replacing `mpm-shadow`.

## Counts

- Issues read: 95.
- `holds`: 72.
- `no longer holds`: 23.
- `cannot tell`: 0.
- Overtaken by the split of the Git wrapper's crate:
  6261,
  with the cited source paths of 1770,
  6286,
  6293,
  6296 and 6313 moved by it.
- Overtaken by the move of the checkout to ZFS on 2026-12-13:
  none;
  6313 is only touched by it.
- Overtaken by `chromapm` replacing `mpm-shadow`:
  1797,
  1798,
  6304,
  6316 and 6317 name the old package or manager.
- Duplicates inside this list:
  1732 and 1744;
  1729 and 1748;
  1730 and 1745;
  1731 and 1749;
  6301 and 6302.

## Entries

### 1714

- Still holds:
  **holds**.
- Still holds reason:
  `doc/todo/README.md` still heads the section `### Active development (March 2026)` and keeps the July 2026 `mcp-stdio` bullet under it.
- Met by:
  reader's observation (static read of the README).
- Lost while it stays:
  a wrong result a user meets (the todo index presents a stale sprint as current).
- Later change:
  none of the three.
- Same as:
  none.

### 1715

- Still holds:
  **holds**.
- Still holds reason:
  `doc/handover/file-manager-gtk-build.md:1` still carries an em dash,
  and a scan of the seven named doc families finds dash lines in 28 files.
- Met by:
  reader's observation (static scan).
- Lost while it stays:
  nothing a user meets (prose style only).
- Later change:
  none of the three.
- Same as:
  none.

### 1716

- Still holds:
  **holds**.
- Still holds reason:
  149 three-column numbered markers remain in `doc/handover`,
  `doc/todo`,
  `doc/howto` and `doc/runbook`;
  MD2 now words the width in words and no lint check enforces it.
- Met by:
  reader's observation (static scan).
- Lost while it stays:
  nothing a user meets (list alignment only).
- Later change:
  none of the three.
- Same as:
  same subject as 1726,
  1732 and 1744 in other doc families.

### 1717

- Still holds:
  **holds**.
- Still holds reason:
  the named pointer forms now return zero in `doc/handover`,
  but 22 pointer lines remain in 9 files (newer handovers),
  and the lint rule the issue asks for is not built.
- Met by:
  reader's observation (static scan).
- Lost while it stays:
  time (readers chase moved targets,
  and the guard is missing).
- Later change:
  none of the three.
- Same as:
  same subject as 1723,
  1730 and 1745.

### 1718

- Still holds:
  **holds**.
- Still holds reason:
  `doc/planning/music-player-shared-truepeak-core.md:987` and `:994` still call the `0.8 dB` margin and one-fifth coverage shipped,
  while `truepeak-core/src/policy.rs` builds a per-provenance bucket table with `PASS1_COVERAGE_FRACTION = 0.1`.
- Met by:
  reader's observation (plan against source).
- Lost while it stays:
  a wrong result a user meets (policy tuning from retired figures).
- Later change:
  none of the three.
- Same as:
  none.

### 1719

- Still holds:
  **holds**.
- Still holds reason:
  no TypeScript source defines or exports `StructuredReviewContract`,
  `runStructuredReviewAttempt` or `runReviewWithFallback`,
  and `doc/planning/pi-goal-stop-hook.md` still presents them as the interface.
- Met by:
  reader's observation (repo-wide search and plan read).
- Lost while it stays:
  a wrong result a user meets (a plan that names an interface nothing exports).
- Later change:
  none of the three.
- Same as:
  none.

### 1720

- Still holds:
  **holds**.
- Still holds reason:
  the dispositions and every citing site now carry dated retirement notes (`718e8663e3`,
  `4f5bc1d30c`,
  `5bc05682ec`);
  what remains is the CRN reservation of the four codes,
  absent from `forbidden-strings.append.local.txt` and left as an owner question.
- Met by:
  reader's observation (static read).
- Lost while it stays:
  nothing a user meets (a code reservation decision only).
- Later change:
  none of the three.
- Same as:
  none.

### 1722

- Still holds:
  **holds**.
- Still holds reason:
  both owner spellings remain in `doc/planning` (`github.com/Aquaticat/...` and `github.com/Aquaticats/...`),
  and no rename note records which is current.
- Met by:
  reader's observation (static scan).
- Lost while it stays:
  a wrong result a user meets (links under the stale owner).
- Later change:
  none of the three.
- Same as:
  none.

### 1723

- Still holds:
  **holds**.
- Still holds reason:
  103 relative-position pointer lines in 57 files remain under `doc/planning` (scan for the named and related phrases).
- Met by:
  reader's observation (static scan).
- Lost while it stays:
  time (a reader must scan for each unnamed target).
- Later change:
  none of the three.
- Same as:
  same subject as 1717,
  1730 and 1745.

### 1725

- Still holds:
  **holds**.
- Still holds reason:
  prose italics remain in `doc/planning/prefer-readonly-return-substitution.md` (for example `*is*`,
  `*package export*` and `*which*`).
- Met by:
  reader's observation (static read).
- Lost while it stays:
  nothing a user meets (emphasis style only).
- Later change:
  none of the three.
- Same as:
  same subject as 1731 and 1749.

### 1726

- Still holds:
  **holds**.
- Still holds reason:
  601 three-column numbered markers remain across 76 files in `doc/planning` (scan),
  against the four-column form MD2 asks for.
- Met by:
  reader's observation (static scan).
- Lost while it stays:
  nothing a user meets (list alignment only).
- Later change:
  none of the three.
- Same as:
  same subject as 1716,
  1732 and 1744.

### 1727

- Still holds:
  **holds**.
- Still holds reason:
  the five named headings now have a blank line before them,
  but 51 headings in 15 `doc/planning` files still sit directly under prose or a closing fence.
- Met by:
  reader's observation (static scan).
- Lost while it stays:
  nothing a user meets (heading rendering only).
- Later change:
  none of the three.
- Same as:
  none.

### 1729

- Still holds:
  **holds**.
- Still holds reason:
  4 bold label lines and 33 bold label bullets remain in 9 files of `doc/troubleshooting`,
  far fewer than the 39 and 188 filed but not gone.
- Met by:
  reader's observation (static scan).
- Lost while it stays:
  nothing a user meets (outline structure only).
- Later change:
  none of the three.
- Same as:
  same subject as 1748.

### 1730

- Still holds:
  **holds**.
- Still holds reason:
  174 relative-position pointer lines in 135 `doc/troubleshooting` files remain (scan for the named and related phrases).
- Met by:
  reader's observation (static scan).
- Lost while it stays:
  time (each pointer silently retargets on reordering).
- Later change:
  none of the three.
- Same as:
  same subject as 1745,
  1717 and 1723.

### 1731

- Still holds:
  **holds**.
- Still holds reason:
  79 italic spans remain in 40 `doc/troubleshooting` files,
  and one of the six named files (`dprint.md`) still carries one.
- Met by:
  reader's observation (static scan).
- Lost while it stays:
  nothing a user meets (emphasis style only).
- Later change:
  none of the three.
- Same as:
  same subject as 1749 and 1725.

### 1732

- Still holds:
  **holds**.
- Still holds reason:
  575 three-column numbered markers remain in 88 `doc/troubleshooting` files (scan).
- Met by:
  reader's observation (static scan).
- Lost while it stays:
  nothing a user meets (list alignment only).
- Later change:
  none of the three.
- Same as:
  1744 says the same thing for the same folder;
  1716 and 1726 for other families.

### 1733

- Still holds:
  **holds**.
- Still holds reason:
  18 bold-delimiter splits in 5 files and 45 split code spans in 31 `doc/troubleshooting` files remain (scan).
- Met by:
  reader's observation (static scan).
- Lost while it stays:
  a wrong result a user meets (raw `**` markers render literally).
- Later change:
  none of the three.
- Same as:
  same subject as 1747.

### 1734

- Still holds:
  **holds**.
- Still holds reason:
  291 repeated inline URLs in 120 `doc/troubleshooting` files remain (scan).
- Met by:
  reader's observation (static scan).
- Lost while it stays:
  time (duplicated targets drift apart when one copy is edited).
- Later change:
  none of the three.
- Same as:
  none.

### 1738

- Still holds:
  **holds**.
- Still holds reason:
  `doc/troubleshooting/dprint-exec.md:247` still links `oxlint.md#bug-1-type-aware-...`,
  while the heading's slug keeps the hyphens of `--type-aware` (`bug-1---type-aware-...`).
- Met by:
  reader's observation (link and heading read).
- Lost while it stays:
  a wrong result a user meets (the link lands at the top of the file).
- Later change:
  none of the three.
- Same as:
  same class as 1743 and 1767.

### 1739

- Still holds:
  **no longer holds**.
- Still holds reason:
  the pipe table is gone from `doc/troubleshooting/module-test-unhandled-rejection.md`;
  the comparison is carried as prose and lists,
  and a scan finds no table row.
- Met by:
  reader's observation (static read).
- Lost while it stays:
  nothing now.
- Later change:
  none of the three.
- Same as:
  none.

### 1743

- Still holds:
  **holds**.
- Still holds reason:
  10 anchors in `doc/troubleshooting/README.md` match no heading of their targets,
  including `dprint.md#bug-4-...` at line 14 and `bash.md#rg---glob-...`,
  and `bash.md` still documents only redirection ordering.
- Met by:
  reader's observation (anchor check against headings).
- Lost while it stays:
  a wrong result a user meets (the index lands at the top of a file).
- Later change:
  none of the three.
- Same as:
  same class as 1738 and 1767.

### 1744

- Still holds:
  **holds**.
- Still holds reason:
  575 three-column numbered markers remain in 88 `doc/troubleshooting` files (scan).
- Met by:
  reader's observation (static scan).
- Lost while it stays:
  nothing a user meets (list alignment only).
- Later change:
  none of the three.
- Same as:
  1732 says the same thing for the same folder.

### 1745

- Still holds:
  **holds**.
- Still holds reason:
  174 relative-position pointer lines in 135 `doc/troubleshooting` files remain (scan for the named and related phrases).
- Met by:
  reader's observation (static scan).
- Lost while it stays:
  time (each pointer silently retargets on reordering).
- Later change:
  none of the three.
- Same as:
  1730 says the same thing for the same folder.

### 1747

- Still holds:
  **holds**.
- Still holds reason:
  `doc/troubleshooting/pi-extensions-pi-tui-rename.md` still splits bold spans across lines,
  for example `**Is it really upstream's fault?` then ` ** Yes.` at lines 465 to 466.
- Met by:
  reader's observation (static read).
- Lost while it stays:
  a wrong result a user meets (raw `**` markers render literally).
- Later change:
  none of the three.
- Same as:
  same subject as 1733.

### 1748

- Still holds:
  **holds**.
- Still holds reason:
  4 bold label lines and 33 bold label bullets remain in 9 files of `doc/troubleshooting`.
- Met by:
  reader's observation (static scan).
- Lost while it stays:
  nothing a user meets (outline structure only).
- Later change:
  none of the three.
- Same as:
  1729 says the same thing for the same folder.

### 1749

- Still holds:
  **holds**.
- Still holds reason:
  79 italic spans remain in 40 `doc/troubleshooting` files (scan).
- Met by:
  reader's observation (static scan).
- Lost while it stays:
  nothing a user meets (emphasis style only).
- Later change:
  none of the three.
- Same as:
  1731 says the same thing for the same folder.

### 1751

- Still holds:
  **holds**.
- Still holds reason:
  `doc/troubleshooting/zram-live-swap-resize.md:557` still carries the fifth-level heading `##### End-to-end verification`.
- Met by:
  reader's observation (static read).
- Lost while it stays:
  nothing a user meets (heading level only).
- Later change:
  none of the three.
- Same as:
  none.

### 1752

- Still holds:
  **holds**.
- Still holds reason:
  none of the five named docs has both a `## Symptom` and a `## Root cause` section today.
- Met by:
  reader's observation (heading scan).
- Lost while it stays:
  a wrong result a user meets (readers find no symptom or cause section).
- Later change:
  none of the three.
- Same as:
  none.

### 1759

- Still holds:
  **holds**.
- Still holds reason:
  `package/config/lfs-r2-worker/src/authorize.ts` now compares through `constantTimeEqual`,
  but `package/pi-plugin/ask-user-question/src/answer-channel-auth.ts` still rejects with `candidate !== token` at line 278.
- Met by:
  reader's observation (source read).
- Lost while it stays:
  nothing a user meets (the remaining site is a loopback per-request token).
- Later change:
  none of the three.
- Same as:
  none.

### 1760

- Still holds:
  **holds**.
- Still holds reason:
  many of the fifteen now have tests and the stub packages are gone,
  but `package/pnpm-override/shim-node-domexception`,
  `shim-ungap-structured-clone`,
  `package/syllable-break-demo` and `package/music-player/android-app/rust` still ship code with no tests.
- Met by:
  reader's observation (file scan).
- Lost while it stays:
  a wrong result a user meets (uncovered exported behaviour).
- Later change:
  none of the three.
- Same as:
  related to 1761.

### 1761

- Still holds:
  **holds**.
- Still holds reason:
  `runTestFiles` in `package/monorepo-task/cli/src/task-script-prelude.ts:99` still returns when zero files match,
  so the template exits 0;
  the `vm-builder` instance now has tests.
- Met by:
  reader's observation (source read).
- Lost while it stays:
  a wrong result a user meets (a green test task that ran nothing).
- Later change:
  none of the three.
- Same as:
  related to 1760.

### 1762

- Still holds:
  **holds**.
- Still holds reason:
  the bounds remain,
  for example `expect(elapsed).toBeLessThan(250)` in `package/wg/cli-quicker/src/config.unit.test.ts:222` and `MAX_SEQUENTIAL = 180` in `package/test-harness/core/src/describe.unit.test.ts:34`;
  the issue's own comment corrects the inventory to seven sites and records no observed failure.
- Met by:
  reader's observation (source read;
  no run met these bounds failing).
- Lost while it stays:
  time (a false red can cost a run).
- Later change:
  none of the three.
- Same as:
  related to 1771.

### 1763

- Still holds:
  **holds**.
- Still holds reason:
  `package/music-player/android-app/rust/README.md` exists now (`8fdb719ca9`),
  but the seven listed `package/test-fixture` packages still have no `README.md`.
- Met by:
  reader's observation (file check).
- Lost while it stays:
  time (completeness sweeps keep flagging the fixtures).
- Later change:
  none of the three.
- Same as:
  none.

### 1767

- Still holds:
  **holds**.
- Still holds reason:
  five links in `package-paused/module/es/TODO.md` still point at anchors `TODO.missing-implementations.md` does not produce (object,
  async-iterator,
  datetime,
  math and array utilities).
- Met by:
  reader's observation (anchor check).
- Lost while it stays:
  a wrong result a user meets (each link lands at the top of the target).
- Later change:
  none of the three.
- Same as:
  same class as 1738 and 1743.

### 1770

- Still holds:
  **holds**.
- Still holds reason:
  the wrapper was ruled out by reproduction:
  the failure needs the unrelated LFS asset staged and `.git/lfs/tmp` unwritable,
  and raw Git fails identically;
  the consumer's mount state is still unconfirmed.
- Met by:
  real run met (observed failure,
  then reproduced in triage).
- Lost while it stays:
  a wrong result a user meets (a scoped commit fails in that consumer container).
- Later change:
  split moved the cited `src/native` source paths.
- Same as:
  none.

### 1771

- Still holds:
  **holds**.
- Still holds reason:
  `package/async-time/core/src/with-timeout.ts` still schedules with the global `setTimeout` and clears with the global `clearTimeout` inside a `using` disposer.
- Met by:
  reader's observation (source read).
- Lost while it stays:
  time (a fake clock in a test turns disposal into a deadlock).
- Later change:
  none of the three.
- Same as:
  related to 1762.

### 1772

- Still holds:
  **holds**.
- Still holds reason:
  the calibration is still open:
  the issue's own comment of 2026-10-19 says no labelled audit was chosen,
  the cutoff stands at 0.60,
  and precision of the blocks is unmeasured.
- Met by:
  plan (the issue asks for measurement work;
  no failure was met).
- Lost while it stays:
  a wrong result a user meets (an interim cutoff blocks or releases wrongly).
- Later change:
  none of the three.
- Same as:
  none.

### 1773

- Still holds:
  **holds**.
- Still holds reason:
  the fallback moved from `luna-key.ts` to `package/claude-code-plugin/source/src/handler/stop-reminder/gateway-key.ts`,
  which still runs `mise env --json` when the key is absent.
- Met by:
  reader's observation (source read).
- Lost while it stays:
  time (0.10 to 0.14 s per fallback,
  and a dependency on mise).
- Later change:
  none of the three.
- Same as:
  none.

### 1774

- Still holds:
  **holds**.
- Still holds reason:
  the defect sits in a package this repository does not own (`@deepseek-ai/dsh-goal-round-driver` 0.2.1-alpha.4),
  and triage's question of upstream filing or a local patch is unanswered.
- Met by:
  real run met (the owner reported pressing stop did not regain control).
- Lost while it stays:
  a wrong result a user meets (stop does not end a session with an active goal).
- Later change:
  none of the three.
- Same as:
  none.

### 1782

- Still holds:
  **no longer holds**.
- Still holds reason:
  `.github/workflows/advisory-core.yml` was removed with the nine per-push workflows in `23344eba5e` (2026-12-06);
  its checks now run in `.github/workflows/push-checks.yml`,
  whose admission reads per-check records rather than the run list this issue names.
- Met by:
  reader's observation (workflow source analysis at filing).
- Lost while it stays:
  nothing now.
- Later change:
  none of the three.
- Same as:
  1783 and 1788 track the same retired workflow.

### 1783

- Still holds:
  **no longer holds**.
- Still holds reason:
  the workflow this issue quotes is gone (`23344eba5e`);
  `.github/workflows/push-checks.yml` runs the heavy checks through the selection program in `package/monorepo-task/core-exec`.
- Met by:
  reader's observation (workflow source analysis at filing).
- Lost while it stays:
  nothing now.
- Later change:
  none of the three.
- Same as:
  1782 and 1788 track the same retired workflow.

### 1786

- Still holds:
  **no longer holds**.
- Still holds reason:
  the native Pi build was retired on 2026-10-19 (`ff55ced353`),
  and `package/pi-plugin/auto-mode/doc/build-lifecycle.md` records that `bin`,
  `native` and `dist` were removed,
  so no native release command exists to miss `cross-spawn`.
- Met by:
  real run met (the error was seen on 2026-10-19).
- Lost while it stays:
  nothing now.
- Later change:
  none of the three.
- Same as:
  none.

### 1788

- Still holds:
  **no longer holds**.
- Still holds reason:
  `advisory-core.yml` is gone (`23344eba5e`),
  and the lint check in `push-checks.yml` now reads changed files since its own last passing commit (`check-lint-since`),
  so canceled runs leave their changes in the next run's range.
- Met by:
  reader's observation (workflow source analysis at filing).
- Lost while it stays:
  nothing now.
- Later change:
  none of the three.
- Same as:
  1782,
  1783,
  1789 and 1790.

### 1789

- Still holds:
  **no longer holds**.
- Still holds reason:
  `logger-fuzz.yml` is gone (`23344eba5e`);
  `push-checks.yml` runs the logger-fuzz check from its own last passing commit record,
  so a canceled run writes no record and its changes stay in the next range.
- Met by:
  reader's observation (workflow source analysis at filing).
- Lost while it stays:
  nothing now.
- Later change:
  none of the three.
- Same as:
  1788 and 1790.

### 1790

- Still holds:
  **no longer holds**.
- Still holds reason:
  `toml-edit-fuzz.yml` is gone (`23344eba5e`);
  `push-checks.yml` runs the toml-edit-fuzz check from its own last passing commit record,
  so a canceled run's changes stay in range.
- Met by:
  reader's observation (workflow source analysis at filing).
- Lost while it stays:
  nothing now.
- Later change:
  none of the three.
- Same as:
  1788 and 1789.

### 1792

- Still holds:
  **holds**.
- Still holds reason:
  the three user-boundary checks (`/advisor status`,
  mask and unmask,
  tool catalog in a new GUI chat) are still unticked and nothing in the tree records them done;
  the shipped packages are present.
- Met by:
  plan (the open items are user-boundary checks).
- Lost while it stays:
  nothing a user meets (verification gap only).
- Later change:
  none of the three.
- Same as:
  none.

### 1795

- Still holds:
  **holds**.
- Still holds reason:
  `doc/` now holds 31 tracked `.mjs` files (file scan of the tree),
  more than the 24 filed.
- Met by:
  reader's observation (file scan).
- Lost while it stays:
  time (the `NMJ` rule cannot be checked green).
- Later change:
  none of the three.
- Same as:
  none.

### 1797

- Still holds:
  **holds**.
- Still holds reason:
  the lock now named `chromapm.lock.json` carries no `darwin` row,
  and `package/chromapm/cli/src/toolchain/update_resolve.rs:208` still declares the four `LINUX_PLATFORMS`.
- Met by:
  reader's observation (lock and source read).
- Lost while it stays:
  time (macOS provisioning stays unverified).
- Later change:
  chromapm replaced mpm-shadow,
  moving the package path.
- Same as:
  1798 covers the other OS.

### 1798

- Still holds:
  **holds**.
- Still holds reason:
  `chromapm.lock.json` carries no `windows` row and the resolver keeps `LINUX_PLATFORMS`;
  `package/music-player/desktop-app/Containerfile.windows-gnu` and the Windows CI steps still consume the lock.
- Met by:
  reader's observation (lock and source read).
- Lost while it stays:
  time (Windows provisioning stays unverified).
- Later change:
  chromapm replaced mpm-shadow,
  moving the package path.
- Same as:
  1797 covers the other OS.

### 1799

- Still holds:
  **holds**.
- Still holds reason:
  no monorepo manager has been adopted:
  `mise.toml` still runs the tasks,
  the task code lives in `package/monorepo-task`,
  and `doc/decision/monorepo-manager-all-rust.md` still names meow as the design target.
- Met by:
  plan (the issue invites an alternative or meow work).
- Lost while it stays:
  time (the workarounds stay).
- Later change:
  none of the three.
- Same as:
  none.

### 1801

- Still holds:
  **no longer holds**.
- Still holds reason:
  the measured divergence has closed:
  a scan of the `Cargo.lock` files under `package` finds one version each of `anyhow` (1.0.105),
  `serde` (1.0.230),
  `clap` (4.6.10) and `libc` (0.2.191),
  and `zbus` spans the major versions 5.19.0 and 6.6.0;
  the report and transitive policy the issue keeps open are not built.
- Met by:
  reader's measurement (lockfile scan).
- Lost while it stays:
  nothing a user meets now (a policy question remains).
- Later change:
  none of the three.
- Same as:
  none.

### 1802

- Still holds:
  **holds**.
- Still holds reason:
  no change-intent path for Rust exists:
  `.changeset/config.json` names npm packages only,
  and `.github/workflows/cargo-publish.yml` publishes a hand-bumped `Cargo.toml` version.
- Met by:
  plan (the issue is blocked on a versioning choice).
- Lost while it stays:
  time (catalog updates leave no per-crate intent).
- Later change:
  none of the three.
- Same as:
  none.

### 1803

- Still holds:
  **holds**.
- Still holds reason:
  no audit decision is recorded;
  the package moved to `package/deps-update/cli`,
  gained a README,
  and `package/monorepo-task/core-exec/src/daily-update-plan.ts` now calls `deps:update`.
- Met by:
  reader's observation (docs and task search).
- Lost while it stays:
  time (the package is used without the audit the owner asked for).
- Later change:
  none of the three.
- Same as:
  none.

### 1805

- Still holds:
  **holds**.
- Still holds reason:
  the owner kept the `RUSTUP_TOOLCHAIN` export as a canary (comment of 2026-10-29),
  and the source of the value is still unrecorded.
- Met by:
  real run met (measured with `systemctl --user show-environment`).
- Lost while it stays:
  nothing a user meets (canary by owner decision).
- Later change:
  none of the three.
- Same as:
  none.

### 1814

- Still holds:
  **holds**.
- Still holds reason:
  `package/music-player/desktop-app/mise.toml:506` still builds through `zigbuild --target x86_64-unknown-linux-gnu.2.39`,
  and the comment at line 547 still names issue 1814 as the tracker.
- Met by:
  real run met (the host glibc failure was observed).
- Lost while it stays:
  time (the Zig dependency stays).
- Later change:
  none of the three.
- Same as:
  none.

### 1815

- Still holds:
  **no longer holds**.
- Still holds reason:
  `96c1da743a` (2026-11-07) moves the render tests' own Slint clock one fade-in per pass,
  so the search-result ellipsis test draws at full ink and passes on a host debug build;
  the test itself is unchanged at `src/ui_lists_render_tests.rs:381`.
- Met by:
  real run met (`verify:container` failed on every image).
- Lost while it stays:
  nothing now.
- Later change:
  none of the three.
- Same as:
  none.

### 1816

- Still holds:
  **holds**.
- Still holds reason:
  `buildRunReport` in `package/mutation-test/cli/src/host/report.ts` still drops `detail` from every mutant record,
  and the terminal summary names no file whose mutants were untested.
- Met by:
  real run met (the p-memoize run reported 15 survivors,
  five untested).
- Lost while it stays:
  a wrong result a user meets (untested survivors read as test gaps).
- Later change:
  none of the three.
- Same as:
  none.

### 1817

- Still holds:
  **holds**.
- Still holds reason:
  none of the three proposed rules landed in `AGENTS.md` (no closed-source evidence rule is there),
  and `doc/decision/file-enforcer-rust-rewrite.md:647` still defers the follow-ups to issue 1817.
- Met by:
  plan (the maintainer's corrections during the grilling).
- Lost while it stays:
  nothing a user meets (the rule question waits).
- Later change:
  none of the three.
- Same as:
  none.

### 6261

- Still holds:
  **no longer holds**.
- Still holds reason:
  the split moved every source file:
  `package/git-policy/cli/src` now holds 70 folders and two files (`lib.rs`,
  `main.rs`) with descriptive folder names,
  and the split page's heading records the owner declared the split finished on 2026-12-10.
- Met by:
  reader's observation (file layout read).
- Lost while it stays:
  nothing now.
- Later change:
  the split of the Git wrapper's crate overtook it.
- Same as:
  none.

### 6262

- Still holds:
  **holds**.
- Still holds reason:
  the issue's closing section leaves open which questions to ask and how to word them,
  and no record in `doc/` answers it;
  `AGENTS.md` gained `QNF` and `QRX` on 2026-11-30 from other decisions.
- Met by:
  real run met (the owner's messages after two question batches).
- Lost while it stays:
  time (agents keep asking the wrong or badly worded questions).
- Later change:
  none of the three.
- Same as:
  none.

### 6263

- Still holds:
  **holds**.
- Still holds reason:
  `package/music-player/desktop-app/Cargo.toml:198` still declares `cpal = { workspace = true }` with no `realtime` feature,
  and the Windows path requests no thread priority.
- Met by:
  reader's observation (source and manifest read;
  no measurement was obtained).
- Lost while it stays:
  a wrong result a user meets (no realtime promotion on Windows;
  unmeasured).
- Later change:
  none of the three.
- Same as:
  none.

### 6264

- Still holds:
  **holds**.
- Still holds reason:
  no `notify-send`,
  `org.freedesktop.Notifications` or `zbus` reference exists under `package/file-enforcer`;
  watch mode still sends no notification.
- Met by:
  reader's observation (source search).
- Lost while it stays:
  a wrong result a user meets (watch changes managed files silently).
- Later change:
  none of the three.
- Same as:
  none.

### 6265

- Still holds:
  **holds**.
- Still holds reason:
  the proposal in `package/claude-code-plugin/guardrail/README.md` still reads "Not built yet;
  the owner picks",
  and `file-enforcer.config.jsonc` has no rule covering the bundles.
- Met by:
  reader's observation (README and config read).
- Lost while it stays:
  a wrong result a user meets (a stale bundle ships).
- Later change:
  none of the three.
- Same as:
  same subject as 6266.

### 6266

- Still holds:
  **holds**.
- Still holds reason:
  nothing auto-applies drift:
  `file-enforcer write` runs only in the `prepare:pnpm:others:files` and `sync:files` tasks,
  and no unit or hook starts `watch:sync:files`.
- Met by:
  real run met (stale skill copies seen on 2026-11-07 and again on 2026-11-11).
- Lost while it stays:
  a wrong result a user meets (generated files stay stale).
- Later change:
  none of the three.
- Same as:
  same subject as 6265.

### 6267

- Still holds:
  **holds**.
- Still holds reason:
  `mise run lint` is still the only whole-tree run and nothing starts it;
  the `lint` check in `push-checks.yml` lints changed files since its last pass,
  and the findings queue was swept on 2026-12-15 only by an explicit owner request.
- Met by:
  real run met (whole-tree runs report findings).
- Lost while it stays:
  a wrong result a user meets (findings return unnoticed).
- Later change:
  none of the three.
- Same as:
  none.

### 6268

- Still holds:
  **holds**.
- Still holds reason:
  the package `lint:oxlint` template sets no thread limit (only the root `lint` task sets `OXLINT_THREADS = "1"` at `mise.toml:1108`),
  and nothing in the tree records the bridge panic fixed.
- Met by:
  real run met (differential repro at two thread counts).
- Lost while it stays:
  a wrong result a user meets (a finding hidden behind exit 0).
- Later change:
  none of the three.
- Same as:
  none.

### 6269

- Still holds:
  **no longer holds**.
- Still holds reason:
  the stale install is repaired:
  `package/test-harness/core-matrix/package.json` declares the dependency,
  `pnpm-lock.yaml` references `container-limit-core` 8 times,
  and `package/test-harness/core-matrix/node_modules/@monochromatic-dev/container-limit-core` exists.
- Met by:
  real run met (typecheck failed on the stale install).
- Lost while it stays:
  nothing now.
- Later change:
  none of the three.
- Same as:
  none.

### 6270

- Still holds:
  **holds**.
- Still holds reason:
  `doc/handover/pi-goal-reviewer-human-input-rubric.md:346` still names issue 6270 as the home of the open measurement questions,
  including whether the unmerged phrase post-filter is needed.
  (That handover page was deleted on 2026-12-28 in `ed41e585713`;
  the rubric measurements stand in `doc/agent/pi-goal-extension-driven-through-rpc.md` and issue 6270 is closed.)
- Met by:
  plan (an investigation request).
- Lost while it stays:
  nothing a user meets (it is unmeasured whether the rubric holds).
- Later change:
  none of the three.
- Same as:
  none.

### 6272

- Still holds:
  **holds**.
- Still holds reason:
  `package/linter/monochromatic-lint/mise.toml:242-243` still carries `.replace(/^sha256:/u, '')` and `/^[a-f0-9]{64}$/u.test(base)` inside an inline script.
- Met by:
  reader's observation (source read).
- Lost while it stays:
  nothing a user meets (lint hygiene only).
- Later change:
  none of the three.
- Same as:
  none.

### 6275

- Still holds:
  **holds**.
- Still holds reason:
  `package/translation-repair` packages still import sibling packages by the root specifier (`@monochromatic-dev/translation-repair-markup` and others),
  which their `exports` map to `dist/final/node/index.mjs`;
  the owner's veto decision is not recorded.
- Met by:
  reader's observation (imports and package exports;
  owner stated a leaning).
- Lost while it stays:
  time (the exception stays undecided and uncodified).
- Later change:
  none of the three.
- Same as:
  none.

### 6276

- Still holds:
  **holds**.
- Still holds reason:
  `doc/handover/pi-agents-blocked-from-real-git.md` still states Claude Code sessions are not covered,
  and the repository's `.claude/settings.json` is held empty by the file-enforcer `claude-project-settings-empty` rule,
  so no repository hook stops real Git.
- Met by:
  real run met (a commit through `/usr/bin/git` succeeded from a Claude Code session).
- Lost while it stays:
  a wrong result a user meets (a guard bypassed).
- Later change:
  none of the three.
- Same as:
  none.

### 6281

- Still holds:
  **holds**.
- Still holds reason:
  `mise.toml:568` still builds `testTaskHeaders = ['[tasks.test]', '[tasks."test"]']` and matches trimmed lines of each package's `mise.toml`.
- Met by:
  reader's observation (source read).
- Lost while it stays:
  a wrong result a user meets (silent ownership flip in test routing).
- Later change:
  none of the three.
- Same as:
  none.

### 6285

- Still holds:
  **holds**.
- Still holds reason:
  `package/music-player/desktop-app/src/queue.rs:595` still returns `match self.current_index() { Some(index) => Some(&self.tracks[index]), None => None }`.
- Met by:
  real run met (the daily update's `lint:clippy` failed).
- Lost while it stays:
  a wrong result a user meets (a red check on main).
- Later change:
  none of the three.
- Same as:
  same daily-update family as 6301 to 6309.

### 6286

- Still holds:
  **no longer holds**.
- Still holds reason:
  the wrapper no longer asks for a manager reload:
  the sources state that nothing writes a unit file or asks a reload (`.../service_server_start_through_the_manager.rs:26-38`),
  and a guard test (`no_start_at_login_tests.rs`) refuses any `Reload` member in release code lines.
- Met by:
  real run met (the 2026-11-12 incident ended the desktop session).
- Lost while it stays:
  nothing now.
- Later change:
  split moved the cited source paths.
- Same as:
  none.

### 6288

- Still holds:
  **holds**.
- Still holds reason:
  installed `@earendil-works/pi-coding-agent` 1.10.0 still runs `dist/bundle/cli.js`,
  and `dist/bundle/chunks/chunk-SZMATOSV.js` inlines upstream `proper-lockfile` while `dist/core/auth-storage.js` and others import it by name,
  so the shim reaches only the library entry.
- Met by:
  real run met (two lock implementations were seen in one install).
- Lost while it stays:
  a wrong result a user meets (one file guarded by two differently named locks).
- Later change:
  none of the three.
- Same as:
  related to 6291.

### 6291

- Still holds:
  **holds**.
- Still holds reason:
  `package/pi-plugin/openai-fast/src/catalog.ts` still throws `Cannot restore the <provider> model catalog: ... Correct the cached catalog or model configuration.` and names no lock folder.
- Met by:
  real run met (Pi failed to start while a leftover lock folder stood).
- Lost while it stays:
  a wrong result a user meets (the remedy points at the catalog,
  not the lock).
- Later change:
  none of the three.
- Same as:
  none.

### 6292

- Still holds:
  **holds**.
- Still holds reason:
  16 files under `doc/` still match `Status:` followed by `complete` (scan),
  down from 25;
  none carries an owner approval line.
- Met by:
  reader's observation (static scan).
- Lost while it stays:
  a wrong result a user meets (an agent's word reads as the owner's).
- Later change:
  none of the three.
- Same as:
  none.

### 6293

- Still holds:
  **no longer holds**.
- Still holds reason:
  `doc/decision/cli-git-throwaway-clone-runs-use-the-private-runtime-directory-as-the-boundary.md` records the owner's choice,
  and the wrapper now keeps its service socket under `XDG_RUNTIME_DIR` and asks a manager only when the session's runtime directory is the manager's (`service_host_of_a_worktree.rs`);
  the 2026-12-04 commits start the service as a transient scope and write no unit.
- Met by:
  real run met (observed on 2026-11-13,
  not reproduced by another).
- Lost while it stays:
  nothing now.
- Later change:
  split moved the cited source paths.
- Same as:
  none.

### 6294

- Still holds:
  **holds**.
- Still holds reason:
  `.github/workflows/crate-release.yml:154` still dispatches `gh workflow run cargo-publish.yml --ref main`,
  and the 2026-12-06 comment records it publishing a commit newer than the bump.
- Met by:
  real run met (the 2026-12-06 comment's observation;
  filing was source-only).
- Lost while it stays:
  a wrong result a user meets (an unchecked commit is published).
- Later change:
  none of the three.
- Same as:
  none.

### 6296

- Still holds:
  **no longer holds**.
- Still holds reason:
  the issue 6296 round merged as `0cbbc41348` (2026-12-02),
  and the reaping now documents that a stage a record does not prove is reported and never removed (`worktree_copy_stage_claim_reaping.rs` top doc).
- Met by:
  real run met (reproduced in a harness and on the released wrapper).
- Lost while it stays:
  nothing now.
- Later change:
  split moved the cited source paths.
- Same as:
  none.

### 6297

- Still holds:
  **holds**.
- Still holds reason:
  the driver still leaves 429s to Pi (`retries-of-a-model-error.ts` says a 429 is not the driver's to answer),
  and installed pi-ai 1.10.0 still lists `insufficient_quota` as non-retryable,
  so a quota 429 still ends a run after one attempt;
  the plugin branch named in the 2026-11-24 comment is not merged.
- Met by:
  real run met (four runs ended on the answer).
- Lost while it stays:
  work (the run's finished turns are thrown away).
- Later change:
  none of the three.
- Same as:
  none.

### 6301

- Still holds:
  **no longer holds**.
- Still holds reason:
  `package/browserslist/core-rust/tests/conformance.rs:204` now compares by reference (`ours.iter().any(...)`),
  and commit `dad5a2a3a8` (2026-11-26) fixed clippy's `unnecessary_to_owned`.
- Met by:
  real run met (the daily update's check failed).
- Lost while it stays:
  nothing now.
- Later change:
  none of the three.
- Same as:
  6302 quotes the same error at the same site.

### 6302

- Still holds:
  **no longer holds**.
- Still holds reason:
  the same site is fixed by `dad5a2a3a8`:
  `tests/conformance.rs:204` now uses `ours.iter().any(...)`.
- Met by:
  real run met (the daily update's check failed).
- Lost while it stays:
  nothing now.
- Later change:
  none of the three.
- Same as:
  6301 quotes the same error at the same site.

### 6303

- Still holds:
  **no longer holds**.
- Still holds reason:
  the 2026-11-30 triage records it done by `353d5e06d7` (`fix(cargo-shadow): clippy six findings in three test files`,
  2026-11-14).
- Met by:
  real run met (the daily update's `lint:clippy` failed).
- Lost while it stays:
  nothing now.
- Later change:
  none of the three.
- Same as:
  none.

### 6304

- Still holds:
  **no longer holds**.
- Still holds reason:
  the 2026-11-30 triage records it done by `682b1072df` (2026-11-14);
  the package was later replaced by `package/chromapm/cli`.
- Met by:
  real run met (the daily update's `lint:clippy` failed).
- Lost while it stays:
  nothing now.
- Later change:
  chromapm replaced mpm-shadow.
- Same as:
  none.

### 6305

- Still holds:
  **no longer holds**.
- Still holds reason:
  `package/music-player/desktop-app/src/controller_flow_tests.rs:184` now reads `.any(|update| return update == "now Some(0)")`,
  and `db052eea84` (2026-11-26) cleared the release-profile lints in that file.
- Met by:
  real run met (the daily update's `lint:clippy` failed).
- Lost while it stays:
  nothing now.
- Later change:
  none of the three.
- Same as:
  none.

### 6306

- Still holds:
  **no longer holds**.
- Still holds reason:
  `package/search-shadow/cli/src/link_tests.rs:112` now compares by reference,
  and commit `86caa70f6f` (2026-11-26) fixed it.
- Met by:
  real run met (the daily update's `lint:clippy` failed).
- Lost while it stays:
  nothing now.
- Later change:
  none of the three.
- Same as:
  none.

### 6307

- Still holds:
  **no longer holds**.
- Still holds reason:
  the `contains(&name.to_string())` assertion is gone from `package/wg/cli-quicker-exempt/src/update_entry_points_source_tests.rs`,
  and commit `e8d32a3697` (2026-11-26) compares by reference.
- Met by:
  real run met (the daily update's `lint:clippy` failed).
- Lost while it stays:
  nothing now.
- Later change:
  none of the three.
- Same as:
  none.

### 6308

- Still holds:
  **holds**.
- Still holds reason:
  `package/config/tofu/src/external_data_scripts.unit.test.ts:252` still passes `stdin: { string: options.stdin ?? '{}' }`,
  and locked `nano-spawn` 3.0.0 types `stdin` as node's stdio option with no `string` member (string input is the `input` option).
- Met by:
  real run met (the daily update's `lint:types` failed with TS2353).
- Lost while it stays:
  a wrong result a user meets (a red type check on main).
- Later change:
  none of the three.
- Same as:
  6309 has the same cause in another package.

### 6309

- Still holds:
  **holds**.
- Still holds reason:
  `package/git-clone-size/cli/src/spawn.ts:86` still spreads `{ stdin: { string: stdin } }` into `nanoSpawn`,
  against `nano-spawn` 3.0.0's `StdioOption` type.
- Met by:
  real run met (the daily update's `lint:types` failed with TS2379).
- Lost while it stays:
  a wrong result a user meets (a red type check on main).
- Later change:
  none of the three.
- Same as:
  6308 has the same cause in another package.

### 6312

- Still holds:
  **no longer holds**.
- Still holds reason:
  `mvm create` and `mvm run` now take `--network none` (`package/mvm/cli/README.md:150-184`,
  `package/mvm/cli/src/network-mode.ts`,
  commit `0221cb44a1`,
  2026-11-30).
- Met by:
  plan (a feature request).
- Lost while it stays:
  nothing now.
- Later change:
  none of the three.
- Same as:
  none.

### 6313

- Still holds:
  **holds**.
- Still holds reason:
  the wrapper source has no refusal of a `git worktree add` destination outside `.claude/worktrees`;
  only the planning page `doc/planning/cli-git-zfs-worktree.md` exists.
- Met by:
  plan (a feature request).
- Lost while it stays:
  a wrong result a user meets (a worktree lands outside the allowed folder).
- Later change:
  the checkout moved to ZFS on 2026-12-13,
  which `WTU` already names;
  the refusal is still unbuilt.
- Same as:
  none.

### 6315

- Still holds:
  **holds**.
- Still holds reason:
  no rolling-window rate-limit demo exists in the tree:
  a search found no page or script for it under `doc/` or `package/`.
- Met by:
  plan (a feature request).
- Lost while it stays:
  nothing a user meets (a teaching artifact is absent).
- Later change:
  none of the three.
- Same as:
  none.

### 6316

- Still holds:
  **no longer holds**.
- Still holds reason:
  chromapm (which replaced mpm-shadow) reads the distribution package databases and prefers matching system packages:
  `doc/decision/chromapm-adoption.md` section "Distro package manager preference",
  "Selection on 2026-12-14",
  and `package/chromapm/cli/src/toolchain/system_packages/linux.rs`.
- Met by:
  plan (an implementation request).
- Lost while it stays:
  nothing now.
- Later change:
  chromapm replaced mpm-shadow.
- Same as:
  6317 names this issue as its blocker.

### 6317

- Still holds:
  **holds**.
- Still holds reason:
  the executable is still the manual `/usr/local/bin/setMaxCpuTemp` (`package/cpu-temperature/cli/systemd/set-max-cpu-temp.service:10-11`),
  and `chromapm.plan.jsonc` and `chromapm.lock.json` name neither it nor the package.
- Met by:
  plan (a migration task).
- Lost while it stays:
  time (a manual installation stays unmanaged).
- Later change:
  chromapm replaced mpm-shadow,
  so the owner would now be chromapm.
- Same as:
  blocker 6316.
