# Where a worktree add spends its time under concurrency

**Written by Claude**.
Unapproved and non-final.
Read-only analysis of the recorded add timing files and one throwaway add with an `execve` trace.
The throwaway was made under `.claude/worktrees/tmp-perf-probe-add` and removed.

## What the timings hold now

The window is the adds after `0.6.1-alpha.150` entered use at `2026-12-28T12:59:00Z`
(`07:59` at `-05:00`) through `2026-12-28T16:45:00Z`.
The timing log is `.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl` with its generations `.19` and `.20`.

Three events changed the earlier ranking:

- `0.6.1-alpha.150` is in use since `2026-12-28T12:59:00Z` and no longer asks the pool
  for the quick leave-out list
  (`package/git-policy/cli/doc/what-was-tried-for-a-zfs-leave-out-list-and-why-it-does-not-pay-2026-12-27.md`).
- About 24,400 leftover folders in `target` were deleted at `2026-12-28T12:58:00Z`.
- 5,345 run folders of Pants and 647 logs were deleted at `2026-12-28T15:49:00Z`.

All adds since `07:59` local,
`12:59:00Z`:

- 26 adds:
  23 successful `zfs` adds and 3 successful `Git's checkout` adds.
- 17 adds ran alone,
  median 17.1 s,
  longest 144.3 s.
- 9 adds ran together,
  median 16.0 s,
  longest 589.5 s.

Successful `zfs` adds,
23 adds:

- whole:
  median 15.09 s,
  slowest 399.51 s.
- `zfsFinish`:
  median 4.151 s,
  slowest 17.662 s,
  sum 113.8 s.
- `zfsLeaveOuts`:
  median 1.913 s,
  slowest 17.344 s,
  sum 102.0 s;
  walk median 1.749 s,
  slowest 16.476 s,
  sum 88.0 s;
  moves sum 14.0 s.
- `git ls-files`:
  median 0.767 s,
  slowest 33.941 s,
  sum 88.5 s.
- `zfsCaptureFromSnapshot`:
  median 0.919 s,
  slowest 13.058 s,
  sum 68.5 s.
- `zfsProof`:
  median 0.879 s,
  slowest 10.371 s,
  sum 66.5 s.
- `zfsRestore`:
  median 0.573 s,
  slowest 26.205 s,
  sum 64.7 s.
- `zfsPreflight`:
  median 0.471 s,
  slowest 28.605 s,
  sum 51.0 s.
- `git check-ignore`:
  median 0.264 s,
  slowest 18.466 s,
  sum 46.5 s.
- `zfsExchange`:
  median 0.040 s,
  slowest 33.554 s,
  sum 40.1 s.
- `zfsMount`:
  median 0.232 s,
  slowest 10.084 s,
  sum 25.6 s.
- `git clean`:
  median 0.207 s,
  slowest 7.543 s,
  sum 21.8 s.
- `zfsClone`:
  median 0.061 s,
  slowest 1.751 s,
  sum 5.6 s.
- leave-out folders listed:
  median 44,364,
  least 39,025,
  most 44,379.
- `zfsSnapshot`:
  sum 206.4 s,
  of which 202.7 s is one add.

The 15 `zfs` adds alone have whole median 11.83 s and slowest 97.78 s;
the 8 together have whole median 15.55 s and slowest 399.51 s.

All adds since `10:49` local,
`15:49:00Z`:

- 12 adds:
  11 successful `zfs` adds and 1 successful `Git's checkout` add.
- 7 adds ran alone,
  median 22.4 s,
  longest 97.8 s.
- 5 adds ran together,
  median 286.0 s,
  longest 589.5 s.

Successful `zfs` adds since `10:49`,
11 adds:

- whole:
  median 74.14 s,
  slowest 399.51 s.
- `zfsLeaveOuts`:
  median 10.233 s,
  slowest 17.344 s,
  sum 88.6 s;
  walk median 2.576 s,
  sum 75.8 s.
- `zfsFinish`:
  median 5.825 s,
  slowest 17.662 s,
  sum 84.7 s.
- `git ls-files`:
  median 0.995 s,
  slowest 33.941 s,
  sum 80.0 s.
- leave-out folders listed:
  median 39,027,
  least 39,025,
  most 39,030.

The 7 `zfs` adds alone have whole median 22.43 s and slowest 97.78 s;
the 4 together have whole median 180.05 s and slowest 399.51 s.

The slow adds stayed outside the ranking of what the add itself makes long:

- The add started at `11:14:34` local took 399.5 s.
- The add started at `11:16:58` local took 286.0 s,
  and 202.7 s of it was `zfsSnapshot`.
  The pool was in two write rounds of 106 s and 151 s
  ([what makes a write round last minutes](what-makes-a-zfs-write-round-last-minutes.md)).
- The `Git's checkout` add recorded at `2026-12-28T16:24:38Z` took 589.5 s.
- The `Git's checkout` add recorded at `2026-12-28T15:33:50Z` took 144.3 s.

`zfsSnapshot` stays out of the ranking of the add's own work
because its long values belong to those pool rounds.

## The commit service reads the wake and does not claim the relink

In 17 of the 23 successful `zfs` adds since `07:59`,
the commit service read the wake for the relink record and did not claim it within the wait,
so the add took the record back and ran the tools itself.
In the other 6 adds the service claimed the record within 79 ms
(`relinkHandOver` 68.5,
79.1,
71.4,
42.0,
44.6 and 44.1 ms).

The 17 adds and what the service's journal shows around the claim wait
(`journalctl --user --since '2026-12-28 07:55' --until '2026-12-28 11:30'`):
each row gives the add's local start,
its claim wait in `work.relinkHandOver`,
the `zfsFinish` of the add,
and the service's nearest `the round leaves ... spent N ms of its 30000 ms on housekeeping` lines
with the last `the Cargo build directory of ... ended` before it.

1. `08:00:26`,
   wait 2.021 s,
   finish 4.78 s;
   the service spent 97,753 ms on housekeeping in its round ending `07:59:42`
   and 101,504 ms in its round ending `08:01:31`.
2. `08:00:27`,
   wait 2.021 s,
   finish 4.57 s;
   the same two rounds.
3. `10:08:27`,
   wait 2.021 s,
   finish 3.77 s;
   the service's rounds stood at 66,871 ms ending `09:40:12` and 56,590 ms ending `10:09:29`.
4. `10:08:30`,
   wait 2.023 s,
   finish 3.93 s;
   the same two rounds.
5. `10:08:32`,
   wait 2.020 s,
   finish 3.70 s;
   the same two rounds.
6. `10:10:50`,
   wait 2.019 s,
   finish 3.71 s;
   the last Cargo filling ended `10:10:28` with `waited_ms=55078 worked_ms=58670`,
   and the round ended `10:11:00` after 48,625 ms on housekeeping.
7. `10:55:58`,
   wait 2.016 s,
   finish 4.54 s;
   the rounds stood at 103,336 ms ending `10:51:55` and 125,349 ms ending `10:56:53`.
8. `10:56:00`,
   wait 2.011 s,
   finish 4.74 s;
   the same two rounds.
9. `10:58:57`,
   wait 2.019 s,
   finish 5.42 s;
   the last Cargo filling ended `10:57:17` with `waited_ms=4965 worked_ms=60916`,
   after a round of 86,143 ms;
   the next round ended `11:02:08` with 228,516 ms.
10. `11:02:32`,
    wait 2.022 s,
    finish 9.97 s;
    the rounds stood at 228,516 ms ending `11:02:08` and 179,018 ms ending `11:05:07`.
11. `11:02:35`,
    wait 2.019 s,
    finish 9.86 s;
    the same two rounds.
12. `11:06:18`,
    wait 2.025 s,
    finish 5.83 s;
    the last Cargo filling ended `11:05:22` with `waited_ms=12207 worked_ms=90503`,
    and the next round ended `11:06:50` with 103,186 ms.
13. `11:10:04`,
    wait 2.029 s,
    finish 17.66 s;
    the last Cargo filling ended `11:09:58` with `waited_ms=7065 worked_ms=195822`,
    and the round ended `11:11:15` with 264,701 ms on housekeeping.
14. `11:13:32`,
    wait 2.131 s,
    finish 11.62 s;
    the rounds stood at 264,701 ms ending `11:11:15` and 606,689 ms ending `11:21:22`.
15. `11:14:34`,
    wait 1.703 s,
    finish 1.87 s;
    the same two rounds;
    this add also spent 202.7 s in `zfsSnapshot`.
16. `11:16:58`,
    wait 2.019 s,
    finish 9.02 s;
    the round ended `11:21:22` with 606,689 ms on housekeeping.
17. `11:24:45`,
    wait 2.019 s,
    finish 4.15 s;
    the last Cargo filling ended `11:23:49` with `waited_ms=48304 worked_ms=85180`,
    between rounds of 451,002 ms ending `11:22:24` and 215,740 ms ending `11:24:57`.

The sum of the 17 waits is 34.1 s.
Each of those 17 adds spent its wait in `work.relinkHandOver`,
and its `zfsFinish` came to 109.1 s of the 113.8 s,
of which `repairPnpm` 44.3 s and `repairToolchain` 29.8 s ran in turn.
The cause:
one lane of the service ran the relink and the housekeeping,
and a housekeeping item that had begun ran for minutes.
Branch `fix/git-policy-cli-the-service-takes-a-relink-while-it-keeps-house` gives the relink a lane of its own.

## What takes the time in `zfsFinish`, and the change built

The repair of the new worktree holds `relinkHandOver`,
`repairPnpm`,
`repairToolchain`
and `repairCargo`.
Over the 23 successful `zfs` adds since `07:59`:

- `relinkHandOver`:
  23 calls,
  sum 34.5 s,
  median 2.019 s.
- `repairPnpm`:
  sum 44.3 s.
- `repairToolchain`:
  sum 29.8 s.
- `repairCargo`:
  sum 22.1 s.

One throwaway add at `2026-12-28T16:10:04Z`,
traced for `execve`,
took 97.78 s,
with `zfsFinish` 17.66 s,
`repairPnpm` 11.34 s and `repairToolchain` 4.20 s,
and listed 39,027 leave-out folders.
Its 529 successful `execve` calls held one `pnpm install --offline --frozen-lockfile`
and one `chromapm install --frozen-lockfile`;
that install started 10 calls of `pnpm list --global --depth=0 --json`
and 16 calls of the `bin` program with `list`.

Commit `ab583d2534a` makes two changes to the add's own relink:

- The claim wait after the wake is `RELINK_CLAIM_WAIT`,
  250 ms,
  in `package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits.rs`,
  not the 2 s greeting bound a cold start keeps.
  A service that does not claim in 250 ms leaves the add to relink the worktree itself,
  as it already did when the 2 s bound ran out.
- When no service took the record,
  the add runs `pnpm` and `chromapm` side by side with `tokio::join!` in
  `package/fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_relink_here.rs`,
  both finished before the add returns,
  with pnpm's finding still before the toolchain's.

The record model of these two changes removes 59.0 s of the 113.8 s of `zfsFinish`
since `07:59`,
and 43.5 s of 84.7 s since `10:49`.
Both controls were shown red without the change and green with it on rented Beam machines:
`the_add_relinks_pnpm_and_the_toolchain_without_waiting_for_each_other` took 2.008 s
against a bound of 1.7 s and passed in a two-test run whose summary took 1.026 s;
`a_service_that_reads_the_wake_and_never_claims_is_not_waited_for_the_whole_greeting_bound`
took 1.008 s against a bound of 0.5 s and passed in the same run.

## The leave-out walk: what it reads and where its folders stand

The leave-out walk does not list anything below another checkout:
`package/git-policy/cli/SPEC.md:2316` to `:2319` says it does not list the snapshot's own Git directory,
the trash parent,
a folder it sets aside by name,
or anything below another checkout.
The source enforces this at
`package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_trash_leave_out_walk.rs:301` to `:309`,
where a folder holding `.git` and not tracked is pushed as one left-out folder and the reader returns without listing its children.
The copies of registered worktrees are set aside at
`package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_trash.rs:276`,
after the walk returns at `:210` and before the walk's findings move at `:278`;
SPEC lines 2324 to 2326 say those copies and an earlier add's trash have already moved by the time the moves run.
The folders the walk lists are therefore the main checkout's own,
apart from one listing of each copied worktree root.
Stopping the walk below other registered worktrees was proposed earlier and withdrawn:
those folders were already not entered.

The walk lists about 39,025 to 44,379 folders in the 23 successful `zfs` adds since `07:59`:
median 44,364 before the Pants cleanup and median 39,027 from `10:49`,
a difference of about 5,345,
which is the number of Pants run folders deleted then.
An earlier single walk in the idle I/O class read 68,532 folders;
about 24,400 of them stood in six `target` folders of check leftovers (see the section
"Leftovers in build folders and Pants run folders").

What the walk moves,
from 50 trash manifests read on 2026-12-26
(26,416 moved entries,
mean 528 per manifest;
not re-counted after the cleanup):

- cache names (`.pnpm-store`,
  `.gradle`,
  `.kotlin`,
  `.zig-cache`,
  nested `.cache`,
  `incremental` or `zig-global-cache` below `target`):
  13,400.
- run records (`mutants.out`,
  `mutants.out.old`,
  `playwright-report`,
  `test-results`,
  `.monochromatic` below `node_modules`,
  `target/verification`,
  `.serena/cache`):
  6,920.
- another checkout found by the walk (a folder holding `.git`):
  1,925,
  of which `package/ide` 1,350,
  `package/git-policy` 400,
  `package/podman-shadow` 175.
- copies of registered worktrees set aside before the walk:
  4,147,
  of which 586 mapped to `.claude/worktrees/<slot>` by object number
  and 3,561 did not map because the live slot is a ZFS mount.
- other: 24.

Moved entries by top two path parts:

- `package-paused/translation-repair`:
  1,850 (cache and run records).
- `package/ide`:
  1,651 (1,350 checkout,
  250 cache,
  50 run record).
- `package/pi-plugin`:
  1,394 (cache and run records).
- `package/upstream-fork`:
  1,200.
- `package/agent-harness-shared`: 900.
- `package/claude-code-plugin`: 850.
- `package/config`: 740.
- `package/git-policy`:
  601 (400 checkout,
  150 run record,
  50 cache).
- `package/oxlint-plugin`: 600.
- `.claude/worktrees`:
  587 (copies of registered worktrees).
- `package/music-player`: 500.
- `package/advisor`: 450.

Areas that read many folders and moved none in the 50 manifests:
`.pants.d/workdir` 5,436,
`package/zfs` 4,655,
`package-paused/dev-script` 1,598,
`package-paused/module` 431,
`doc/planning` 179,
`doc/troubleshooting` 112,
`package/chromapm` 91.
None is a candidate for not being entered on the "can hold no cache name,
no run record and no `.git` file" test:
every one is a writable folder that can gain a `.git` entry,
a cache name or a run record later,
and the design page
`package/git-policy/cli/doc/how-a-zfs-worktree-add-can-find-leave-outs-without-listing-every-folder-2026-12-26.md:147`
already says that skipping a folder that has no cache name can leave a nested checkout behind.
`.pants.d/workdir` holds `run-tracker/pants_run_*` folders that Pants could fill with a `.cache`,
a run record or a checkout;
`package/zfs` reads folders inside a `target` build folder,
which elsewhere held 1,750 checkouts,
caches and run records;
`package-paused/dev-script` is an ordinary writable data tree;
the rest are tracked source and evidence trees that can gain untracked entries.

## Leftovers in build folders and Pants run folders

About 24,400 folders of checks of the wrapper and of the ZFS package had stood in six `target` folders
between 2026-12-21 and 2026-12-26:
made-up homes and logs,
one for each run,
which nothing removed and nothing read.
They were deleted on 2026-12-28 at `07:58` (`-05:00`).
The checks now remove what they make and remove stale folders of a gone process:
`package/zfs/request-to-openzfs-kernel-device/e2e/fixture.the-home-a-check-writes-under.ts`
has `useTheHomeACheckWritesUnder`,
`removeACheckFolder` and `removeStaleCheckFolders`,
and the package's e2e checks hold together that they remove their folders
(`package/zfs/request-to-openzfs-kernel-device/e2e/fixture.the-check-fixture-removes-its-folders.ts`).

Pants leaves `run-tracker/pants_run_*` folders and `exceptions.<number>.log` files
in the main checkout's `.pants.d/workdir`;
the earlier 5,434 run folders and 647 logs stood there.
The daily update removes those older than one day
(`package/monorepo-task/core-exec/src/daily-update-pants-leftovers.ts`,
described in `doc/runbook/pants.md`):
it never follows a link,
never touches `.pants.d/pids`,
keeps other names,
and keeps an old run folder a running process holds a file inside.
To do that step alone,
run
`node package/monorepo-task/core-exec/src/daily-update-pants-leftovers-cli.ts --repository /home/user/Monochromatic --dry-run`.
The cleanup at `10:49` was the manual one.

What was left after the two deletions was measured only by the walk's folder counts:
about 39,000 folders per add,
not split again by area.

## What each of the four `git ls-files` calls is for

One successful ZFS add records four `git ls-files` calls.
They are not four calls on one source:

- Source cleanliness scan:
  `package/git-policy/cli/src/running_the_real_git_program/deciding_whether_one_worktree_is_clean_enough_to_copy_from/worktree_clean_untracked_scan.rs:50` to `:59`,
  run in the main checkout.
  It asks `git ls-files --others --exclude-standard --directory --no-empty-directory -z`,
  the first untracked name no ignore rule covers,
  to decide whether the source is clean enough to clone.
- Stage untracked list before restore:
  `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_dirty_restore_stage_git_questions.rs:136` to `:142`,
  run in the mounted clone's stage.
  It asks `git ls-files --others --exclude-standard --directory -z`,
  empty folders included,
  what `git clean --force -d` will remove,
  so a rollback accepts their absence.
- Stage proof after restore:
  `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_dirty_restore_proof.rs:139` to `:147`,
  and a conditional second query at `:177` to `:182` without `--directory`,
  run in the stage after the reset and clean.
  It asks which untracked names remain beside the ignored paths the restore carried,
  and the second query opens a collapsed carried directory.
- Package repair manifest list:
  `package/git-policy/cli/src/the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/the_git_facts_a_package_repair_is_given.rs:164`,
  run in the new worktree destination.
  It asks `git ls-files -z --full-name -- *Cargo.toml`
  for the tracked Cargo manifests whose workspaces need repair.

No two ask the same question of the same state:
the source scan is the main checkout before the snapshot and the stage proof is the restored clone after it;
the stage untracked list and the stage proof stand on opposite sides of `git clean --force -d`
and differ on empty folders by construction;
the package repair list is a tracked-file query limited to `*Cargo.toml` in the destination.
No two can become one listing.
Only the package repair list can leave Git if the tracked paths the source's index reader recorded
are used for the destination's unchanged tree,
saving one of the four calls at most.

## Changes ranked by seconds they can save

1. Built in commit `ab583d2534a`:
   the 250 ms claim wait and the two relink tools side by side.
   It removes 59.0 s of the 113.8 s of `zfsFinish` since `07:59`
   and 43.5 s of 84.7 s since `10:49`,
   and 49.3 s of `zfsFinish` remains on the 17 adds whose service did not claim the record.
2. Built on branch `fix/git-policy-cli-the-service-takes-a-relink-while-it-keeps-house`:
   have the commit service claim the relink record,
   as it did in 6 adds within 79 ms.
   Claimed within that time,
   the 17 timed-out adds save their waits and both tool runs,
   106.9 s of the 113.8 s of `zfsFinish` in the record model since `07:59`.
   The section "The commit service reads the wake and does not claim the relink" gives the times
   and what the service was doing then.
3. Leave the relink out of the add's waiting path,
   written down and not built.
   Over the 23 additions the record model saves 112.2 s of 113.8 s.
   It is not built because the worktree would return before `node_modules` or the toolchain launchers are relinked,
   and the person's next command could meet links naming the source.
   The owner decides whether a worktree may be handed over with that state and a notice.
4. Cut the leave-out walk.
   `zfsLeaveOuts` sums 102.0 s since `07:59` (walk 88.0 s,
   moves 14.0 s) and 88.6 s since `10:49`.
   The asking the pool cost was already saved from `0.6.1-alpha.150`.
   A cache of kept folders by change times or a snapshot-difference list can save most of the walk;
   the second was tried and does not pay because its pool question costs as much as the walk,
   and the kept-list design still needs each folder's change time checked.
   Skipping a folder because it has no matching name is not safe.
   What it could break:
   a stale list or a changed folder not re-listed can leave a nested `.git` pointer or a cache in the new worktree;
   a snapshot-difference list needs a kept snapshot and must handle renames and new folders.
5. Remove the package repair's `*Cargo.toml` listing from Git by deriving it from the index.
   `git ls-files` sums 88.5 s since `07:59` and holds 80.0 s since `10:49`;
   the four calls cannot merge,
   so only this one call can go,
   at most about a quarter of that time.
   What it could break:
   a manifest path the index reader misses or a staged path change would leave a workspace unrepaired;
   the index path is the target commit's tree while Git's listing is the worktree's index.
6. Pace the build-folder fillings so a snapshot or clone does not wait for their transaction group.
   This can save at most the `zfsSnapshot` sum of 206.4 s,
   and 202.7 s of it is one add.
   It is the likely reason of those rare long waits,
   not the cause of the slow adds,
   and its saving depends on proving the pool wait first.
   What it could break:
   a worktree built before its filling gets an empty build folder and compiles everything;
   stopping a filling loses only build cache,
   but delaying the filling delays that cache.
7. Name the record's first write in a `zfsRecord` step.
   This changes logging only and saves no seconds by itself;
   it is ranked last.
