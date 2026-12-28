# Where a worktree add spends its time under concurrency

**Written by Claude**.
Unapproved and non-final.
Read-only analysis of the recorded add timing file,
the user journal of the commit service,
the root helper journal,
the standing add records and the source,
with one walk of the main checkout's folders in the idle I/O class for the leave-out measurement.
No worktree,
load,
build,
pool change or setting change was made for the measurement.

## What was read and how the numbers were made

The window is the last 48 hours before this page began:
from `2026-12-26T12:05:52Z` to `2026-12-28T12:05:52Z`.
The add timing log is `.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl` with its generations `.19` and `.20`.
The other sources are the user journal of `monochromatic-git-policy-cli-service`,
the system journal of `monochromatic-git-policy-cli` as root,
the standing slots' `.left-out-changes` records and trash manifests,
and `package/git-policy/cli` on this branch.

There are 703 adds in the window:
671 successful `zfs` adds,
21 `Git's checkout` adds,
5 `clones` adds,
3 `a partial clone` adds,
and 3 failed `zfs` adds.
An add counts as running at a moment when its start is at or before that moment and its end is after it.
“At start” means how many adds overlapped the moment this add started;
“peak” means the most that overlapped any moment of its run.

All adds by overlap at start:

- one at once:
  421 adds,
  median 23.1 s,
  longest 1060.7 s.
- two at once:
  143 adds,
  median 71.2 s,
  longest 972.3 s.
- three at once:
  64 adds,
  median 122.9 s,
  longest 596.3 s.
- four at once:
  34 adds,
  median 135.7 s,
  longest 527.1 s.
- five or more at once:
  41 adds,
  median 192.1 s,
  longest 700.6 s.

Successful `zfs` adds alone:

- one at once:
  393 adds,
  median 22.6 s,
  longest 653.2 s.
- two at once:
  139 adds,
  median 71.2 s,
  longest 972.3 s.
- three at once:
  64 adds,
  median 122.9 s,
  longest 596.3 s.

By peak overlap the medians are 15.4 s for one at once,
52.2 s for two,
73.6 s for three,
166.7 s for four,
175.5 s for six,
375.3 s for seven and 642.2 s for eight.
The longest single add is an ordinary `Git's checkout` add typed in a linked worktree:
1060.7 s,
of which `copyIgnored` took 1039.2 s.
The longest successful `zfs` add took 972.3 s with a peak of eight.

## The steps by concurrency

For successful `zfs` adds,
medians in seconds at start overlap 1,
2 and 3:

- `zfsLeaveOuts`:
  3.91,
  10.60,
  14.94 (max 202.7).
- `zfsSnapshot`:
  0.20,
  0.37,
  0.71 (max 284.6).
- `zfsClone`:
  0.05,
  0.17,
  0.30 (max 393.9).
- `zfsMount`:
  0.27,
  0.44,
  0.89 (max 194.3).
- `zfsProof`:
  0.95,
  2.32,
  6.96 (max 58.3).
- `zfsRestore`:
  0.87,
  1.49,
  1.97 (max 91.1).
- `zfsCaptureFromSnapshot`:
  0.88,
  1.35,
  4.65 (max 72.9).
- `zfsFinish`:
  0.85,
  2.42,
  8.09 (max 102.4).
- `git ls-files` (four calls):
  1.32,
  5.98,
  10.37 (max 96.4).
- `git check-ignore`:
  0.91,
  2.08,
  4.08 (max 33.2).
- `git clean`:
  0.22,
  0.30,
  0.56 (max 32.6).

The total seconds over the 671 successful `zfs` adds rank the steps:

- `zfsLeaveOuts` 12,444 s.
- `git ls-files` 7,228 s.
- `zfsSnapshot` 5,748 s.
- `zfsRestore` 4,964 s.
- `zfsFinish` 4,648 s.
- `zfsProof` 3,796 s.
- `zfsClone` 3,628 s.
- `zfsCaptureFromSnapshot` 3,570 s.
- `git check-ignore` 2,641 s.
- `zfsExchange` 2,368 s.
- `zfsMount` 1,893 s.

## What the shares say about concurrency

Every step takes longer when more adds run at once,
and nearly every step's share of the whole add stays similar.
The means and shares across concurrency groups,
from the records:

- one at once:
  389 adds,
  mean 48.4 s;
  `zfsLeaveOuts` 22%,
  `git ls-files` 13%,
  `git check-ignore` 5%,
  `zfsSnapshot` 7%,
  `zfsClone` 4%.
- two at once:
  137 adds,
  mean 112.7 s;
  `zfsLeaveOuts` 21%,
  `git ls-files` 10%,
  `git check-ignore` 4%,
  `zfsSnapshot` 9%,
  `zfsClone` 8%.
- three at once:
  62 adds,
  mean 158.0 s;
  `zfsLeaveOuts` 18%,
  `git ls-files` 11%,
  `git check-ignore` 4%,
  `zfsSnapshot` 8%,
  `zfsClone` 6%.
- four or more at once:
  82 adds,
  mean 217.2 s;
  `zfsLeaveOuts` 18%,
  `git ls-files` 11%,
  `git check-ignore` 4%,
  `zfsSnapshot` 12%,
  `zfsClone` 5%.

The other steps keep the same pattern:
`zfsCaptureFromSnapshot` is 5,
6,
8 and 5%;
`zfsProof` 7,
7,
6 and 5%;
`zfsRestore` 9,
8,
8 and 7%;
`zfsFinish` 7,
6,
8 and 9%;
`zfsMount` 1,
2,
3 and 6%;
`zfsExchange` 3,
4,
4 and 5%;
`git clean` 3,
3,
3 and 3%;
`zfsPreflight` 3,
3,
2 and 2%.

No single wait explains the adds at once:
the whole add is slower,
not one phase.

Two waits are rare and long:

- `zfsSnapshot` took over 5 s in 118 of 670 adds,
  and those 118 hold 5,458 of its 5,746 s.
- `zfsClone` took over 5 s in 63 of 670 adds,
  and those 63 hold 3,483 of its 3,628 s.

The pool wait is the likely reason of those rare long snapshots and clones:
a snapshot or clone request calls `dsl_sync_task` and waits for its transaction group to finish,
as `package/git-policy/cli/doc/what-makes-a-write-cycle-of-the-pool-take-half-a-minute.md:48` and `:49` show,
and the commit service's build-folder fillings write a median of 11.5 GB while they run.
That is not the cause of the slow adds as a whole:
it is a likely reason of the rare long waits in two steps,
and the steps that dominate the whole add are `zfsLeaveOuts` and `git ls-files`.

A limit of these records:
adds that overlap others are also longer because a long add overlaps more adds by its own length,
and the records hold no load of the computer.
They cannot tell adds slowing each other from a busy computer slowing both.
The shares above therefore say which steps grow with concurrency,
not that one add caused another's wait.

## The three adds at 05:05 local time on 2026-12-28

The three records start at `2026-12-28T10:05:13.196Z`,
`2026-12-28T10:05:15.340Z` and `2026-12-28T10:05:15.893Z`.
They took 143.02 s,
140.87 s and 140.32 s.
Their steps,
in seconds,
are:

- `zfsSnapshot`:
  25.94,
  25.94,
  14.99.
- `zfsClone`:
  0.37,
  0.33,
  10.79.
- `zfsOriginSnapshotMount`:
  1.13,
  0.88,
  0.15.
- `zfsCaptureFromSnapshot`:
  25.31,
  25.61,
  23.02.
- `zfsMount`:
  11.61,
  11.36,
  15.05.
- `zfsProof`:
  19.74,
  19.97,
  20.05.
- `zfsLeaveOuts`:
  10.12,
  10.12,
  10.12.
- `zfsRestore`:
  2.71,
  2.34,
  2.28.
- `zfsFinish`:
  8.01,
  8.07,
  8.10.
- `zfsPreflight`:
  5.26,
  5.54,
  5.04.
- `git ls-files` (four calls):
  13.24,
  13.51,
  13.71.
- `git check-ignore`:
  12.66,
  12.50,
  12.45.
- `git status`:
  2.79,
  0.52,
  0.52.
- `git clean`:
  1.47,
  1.47,
  1.47.

The other steps are each below 0.4 s.
Record `otherMs` was 57.7,
57.7 and 58.1 ms.
The three adds overlap each other and the merge beside them;
their `zfsLeaveOuts` and `git ls-files` shares match the three-at-once group above,
so this event does not isolate one wait as its cause.

## First finding: the log did not name the lock wait or its holder

The ZFS add takes a per-slot claim in
`package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_claim.rs`.
When a running settle try holds the claim,
`take_the_slot_claim_over_a_try_to_settle` waits for it to let go.
No timing step covered that wait before this change:
it fell into `otherMs` with no note of whose claim it was.
The largest `otherMs` values are 20.80 s,
19.17 s and 15.42 s on ordinary adds,
and 14.48 s,
13.69 s,
13.45 s and 13.20 s on four ZFS adds around 2026-12-27T00:06Z to 00:30Z.
Those values include the claim,
the first record write and its sync,
so they do not all prove a claim wait;
the missing step is what made that indistinguishable.

Commit `44e73df0f64` adds step `zfsClaim` around taking the claim,
and notes `zfsClaimWaitedFor` with the try's process when the add waited for one.
The standing-notice sentence table and the SPEC and README name the new step and note.
The control `a_claim_that_waits_for_a_try_writes_the_claim_step_and_the_holder`
reads the timing line the add wrote and asserts `steps.zfsClaim.calls` is 1
and the note names the try's process.
Without the change it fails with `the claim is its own step` and a record whose `steps` is `{}` and `otherMs` is the whole 68.284 ms.
It passed on the rented machine with the change.

Still missing from the record,
and therefore still inferred in this page:
the split inside `zfsMount` between the request and the wait for the root pass,
the split inside `zfsSnapshot` and `zfsClone` between the call that waits for a transaction group and the inventory or record work around it,
and the first command run in the new worktree after an add returns.

## The leave-out walk: what it reads and where the moves stand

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
after the walk returns at `:210` and before the walk's own findings move at `:278`;
SPEC lines 2324 to 2326 say those copies and an earlier add's trash have already moved by the time the moves run.
The 68,607 folders the walk listed are therefore the main checkout's own,
apart from one listing of each copied worktree root.
The earlier proposal to stop walking below other registered worktrees is wrong and is withdrawn;
nothing is left of it,
because those folders were already not entered.

One single walk of the main checkout's folders in the idle I/O class,
not crossing filesystems and reading folder names only,
read 68,532 folders.
By top two path parts and by what holds them,
where `build` means a folder inside a `target` directory:

- `package/git-policy`:
  26,725 read,
  19,899 build,
  6,823 tracked,
  3 node_modules.
- `package/ide`:
  15,940 read,
  15,845 build,
  93 tracked,
  1 node_modules,
  1 other.
- `.pants.d/workdir`:
  5,436 read,
  all other.
- `package/zfs`:
  4,655 read,
  4,630 build,
  22 tracked,
  3 node_modules.
- `package/music-player`:
  4,084 read,
  2,773 build,
  1,128 other,
  177 tracked,
  6 node_modules.
- `package/nested-wayland-session`:
  2,566 read,
  2,534 build,
  29 tracked,
  3 node_modules.
- `package-paused/dev-script`:
  1,598 read,
  1,584 other,
  14 tracked.
- `package/linter`:
  877 read,
  681 other,
  127 tracked,
  63 build,
  6 node_modules.
- `package-paused/module`:
  431 read,
  426 tracked,
  5 other.
- `package-paused/translation-repair`:
  324 read,
  138 tracked,
  102 other,
  84 node_modules.
- `package/upstream-fork`:
  254 read,
  163 other,
  54 tracked,
  37 node_modules.
- `package/pi-plugin`:
  182 read,
  58 tracked,
  67 node_modules,
  57 other.
- `doc/planning`:
  179 read,
  164 tracked,
  14 build,
  1 other.
- `package/claude-code-plugin`:
  152 read,
  82 tracked,
  45 other,
  25 node_modules.
- `package/forbidden-strings`:
  146 read,
  69 tracked,
  55 build,
  13 other,
  9 node_modules.
- `package/wg`:
  143 read,
  94 build,
  26 tracked,
  12 other,
  11 node_modules.
- `package/config`:
  134 read,
  58 other,
  53 tracked,
  23 node_modules.
- `package/before-enter`:
  134 read,
  111 build,
  20 tracked,
  3 node_modules.
- `package/windows-firewall`:
  133 read,
  81 build,
  49 tracked,
  3 node_modules.
- `package/mutation-test`:
  118 read,
  80 tracked,
  16 build,
  11 other,
  11 node_modules.
- `package/async-prompt`:
  117 read,
  69 tracked,
  45 build,
  3 node_modules.
- `package/agent-harness-shared`:
  112 read,
  45 other,
  40 tracked,
  27 node_modules.
- `doc/troubleshooting`:
  112 read,
  all tracked.
- `package/jsonc-edit`:
  107 read,
  40 build,
  34 tracked,
  25 other,
  8 node_modules.
- `package/cargo-shadow`:
  104 read,
  64 build,
  37 tracked,
  3 node_modules.
- `package/dependency-catalog`:
  97 read,
  31 tracked,
  26 other,
  24 build,
  16 node_modules.
- `package/chromapm`:
  91 read,
  65 tracked,
  23 build,
  3 node_modules.
- `package/test-fixture`:
  87 read,
  54 tracked,
  21 other,
  12 node_modules.
- `package/fs-id`:
  87 read,
  59 build,
  18 tracked,
  5 other,
  5 node_modules.
- `package/file-enforcer`:
  86 read,
  68 build,
  15 tracked,
  3 node_modules.

The whole walk's split is 47,283 build folders,
10,480 tracked folders,
744 node_modules folders and 10,025 other.

Of the 52 standing slots with a `.left-out-changes` record,
50 had a trash manifest on disk.
Across those 50 manifests there are 26,416 moved entries,
a mean of 528 per manifest,
which matches the about 530 folders one add moves.
Grouped by the rule that named them:

- cache names (`.pnpm-store`,
  `.gradle`,
  `.kotlin`,
  `.zig-cache`,
  nested `.cache`,
  and `incremental` or `zig-global-cache` below `target`):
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
  `package/git-policy` 400 and `package/podman-shadow` 175.
- copies of registered worktrees set aside before the walk:
  4,147,
  of which 586 mapped to `.claude/worktrees/<slot>` by object number and 3,561 did not map because the live slot is a ZFS mount whose object number is not the snapshot directory's;
  those 3,561 are the `copiedWorktrees` entries around 71 per manifest.
- other: 24.

The mapped moved entries by top two path parts,
with read folders beside them:

- `package-paused/translation-repair`:
  1,850 moved (1,800 cache,
  50 run record),
  324 read.
- `package/ide`:
  1,651 moved (1,350 checkout,
  250 cache,
  50 run record),
  15,940 read.
- `package/pi-plugin`:
  1,394 moved (847 cache,
  547 run record),
  182 read.
- `package/upstream-fork`:
  1,200 moved (850 cache,
  350 run record),
  254 read.
- `package/agent-harness-shared`:
  900 moved (600 cache,
  300 run record),
  112 read.
- `package/claude-code-plugin`:
  850 moved (600 cache,
  250 run record),
  152 read.
- `package/config`:
  740 moved (440 cache,
  300 run record),
  134 read.
- `package/git-policy`:
  601 moved (400 checkout,
  150 run record,
  50 cache),
  26,725 read.
- `package/oxlint-plugin`:
  600 moved (350 cache,
  250 run record),
  72 read.
- `.claude/worktrees`:
  587 moved (586 copies of registered worktrees,
  1 other),
  25 read.
- `package/music-player`:
  500 moved (300 cache,
  200 run record),
  4,084 read.
- `package/advisor`:
  450 moved (300 cache,
  150 run record),
  58 read.
- `package/css` and `package/test-harness`:
  448 each (250 cache,
  198 run record),
  50 read each.
- `package/linter`:
  400 moved (250 cache,
  150 run record),
  877 read.
- `package/podman-shadow`:
  175 moved (all checkout),
  49 read.

Areas that read many folders and never moved one in any of the 50 manifests:

- `.pants.d/workdir`:
  5,436 read,
  0 moved.
- `package/zfs`:
  4,655 read,
  0 moved.
- `package-paused/dev-script`:
  1,598 read,
  0 moved.
- `package-paused/module`:
  431 read,
  0 moved.
- `doc/planning`:
  179 read,
  0 moved.
- `doc/troubleshooting`:
  112 read,
  0 moved.
- `package/chromapm`:
  91 read,
  0 moved.
- `doc/audit`:
  62 read,
  0 moved.
- `package/browser-selector`:
  57 read,
  0 moved.
- `package/pnpm-shadow`:
  52 read,
  0 moved.
- `package/starting-and-watching-programs`:
  50 read,
  0 moved.

None of these is a candidate for not being entered on the "can hold no cache name,
no run record and no `.git` file" test.
Every one is a writable folder that can gain a `.git` entry,
a cache name or a run record later:
a `.git` entry is a file or directory any folder can hold,
and the design page `package/git-policy/cli/doc/how-a-zfs-worktree-add-can-find-leave-outs-without-listing-every-folder-2026-12-26.md:147`
already says that skipping a folder that has no cache name can leave a nested checkout behind.
The specific cases:

- `.pants.d/workdir` is generated Pants state ignored by `.gitignore:349` (`/.pants.d/`),
  with 5,434 `run-tracker/pants_run_*` leaf folders and one `sandboxer` folder.
  It has moved nothing only in these records;
  Pants could write a `.cache` folder,
  a run-record name or a nested checkout there in another version.
  If it is skipped and one of those appears,
  the new worktree carries another checkout's `.git` pointer and that points at another worktree's administrative state,
  or carries stale caches and run records.
- `package/zfs` reads 4,630 folders inside a `target` build folder,
  22 tracked folders and 3 `node_modules` folders.
  A build folder can hold all three:
  elsewhere under `package/git-policy` and `package/ide` `target` held 1,750 checkouts the walk moved,
  and `target` holds `incremental` caches and `verification` run records by the rule itself.
  It only happened to hold none in the 50 standing manifests.
- `package-paused/dev-script` reads 1,584 untracked folders under `inference-canary/src/canary-lint` and 14 tracked folders.
  It is an ordinary writable data tree;
  only happened to hold none.
- `package-paused/module`,
  `doc/planning` and `doc/troubleshooting` are tracked source and evidence trees.
  They can gain untracked caches,
  run records and nested checkouts;
  only happened to hold none.
- The remaining smaller areas are the same:
  ordinary writable source or build folders that happened to hold none in these manifests.

## Leftovers in build folders were a third of the walk

Of the 68,532 folders,
about 24,400 stood in six folders that checks of the wrapper and of the ZFS package had left in `target`
between 2026-12-21 and 2026-12-26:
made-up homes and logs,
one folder for each run,
which nothing removed and nothing read.
They were deleted on 2026-12-28 at 07:58 (-05:00).
The adds after that list about 44,370 folders.
The first four adds that ran alone took 7.1 s in the median,
with 0.57 s for the leave-outs;
the 49 adds alone in the hours before took 14.8 s and 3.77 s.
Those four also ran `0.6.1-alpha.150`,
which no longer asks the pool,
and four adds are few,
so the two causes are not told apart here.
The checks now remove what they make
(`package/zfs/request-to-openzfs-kernel-device/e2e/fixture.the-home-a-check-writes-under.ts`).

What is left in that list:
about 19,000 folders of builds in `package/ide/app/target`,
and 5,434 empty run folders of Pants in `.pants.d/workdir`.

## The quick leave-out list in 0.6.1-alpha.148 and 149

In this page's window,
525 adds of `0.6.1-alpha.148` and `0.6.1-alpha.149` had `zfsLeaveOuts` and the quick-list fields.
Of them 524 walked all the same:
224 of `0.6.1-alpha.148` and 300 of `0.6.1-alpha.149`;
one add of `0.6.1-alpha.149` used the list.
Counting every record now in the files gives 538 of 539 walked:
224 of `0.6.1-alpha.148` and 314 of `0.6.1-alpha.149`,
with one add of `0.6.1-alpha.149` using the list;
the 14 records written after this page's window end are outside its other numbers.
The asking cost inside `zfsLeaveOuts` was 1,134 s over those 525 adds,
median 0.81 s,
longest 20.55 s.
That asking is saved from `0.6.1-alpha.150` on.
The walk itself was 7,109 s over the same adds and did not go away with the list;
the design that measured the list and removed it is
`package/git-policy/cli/doc/what-was-tried-for-a-zfs-leave-out-list-and-why-it-does-not-pay-2026-12-27.md`.

## The four `git ls-files` calls in one add

One successful ZFS add records four `git ls-files` calls.
They are not four calls on one source:

- Source cleanliness scan:
  `package/git-policy/cli/src/running_the_real_git_program/deciding_whether_one_worktree_is_clean_enough_to_copy_from/worktree_clean_untracked_scan.rs:52` to `:59`,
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
  `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_dirty_restore_proof.rs:137` to `:149`,
  and a conditional second query at `:177` to `:182` without `--directory`,
  run in the stage after the reset and clean.
  It asks `git ls-files --others --exclude-standard --directory --no-empty-directory -z` which untracked names remain beside the ignored paths the restore carried,
  and the second query opens a collapsed carried directory.
- Package repair manifest list:
  `package/git-policy/cli/src/the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/the_git_facts_a_package_repair_is_given.rs:164`,
  run in the new worktree destination.
  It asks `git ls-files -z --full-name -- *Cargo.toml` for the tracked Cargo manifests whose workspaces need repair.

Which get the same answer:
the source scan and the stage proof use the same options,
but they run on different trees at different moments:
the source scan is the main checkout before the snapshot,
and the stage proof is the restored clone after the snapshot and the restore.
The stage untracked list and the stage proof run in one stage but on opposite sides of `git clean --force -d`,
and their options differ on empty folders,
so their answers differ by construction.
The package repair list is a tracked-file query limited to `*Cargo.toml` in the destination,
which none of the other three asks.
No two of the four ask the same question of the same state,
so no two can become one listing.
Only the package repair list can leave Git if the tracked paths recorded by the source's index reader are used for the destination's unchanged tree,
and that saves one of the four calls at most.

## Changes ranked by seconds they can save

1. Cut the leave-out walk,
   which is the largest share of each add.
   `zfsLeaveOuts` totals 12,444 s and holds 22,
   21,
   18 and 18% of the whole add at one,
   two,
   three and four or more at once.
   The asking already saved from `0.6.1-alpha.150` is 1,134 s over the window;
   the walk it did not remove was 7,109 s over the 148 and 149 adds alone.
   A cache of kept folders by change times or a snapshot-difference list can save most of that walk;
   the second was tried and does not pay because its pool question costs as much as the walk,
   and the kept-list design still needs each folder's change time checked.
   Skipping a folder because it has no matching name is not safe,
   and no zero-move area above passes the "can hold none" test.
   What it could break:
   a stale list or a changed folder that is not re-listed can leave a nested `.git` pointer or a cache in the new worktree;
   a snapshot-difference list needs a kept snapshot and must handle renames and new folders.
2. Pace the build-folder fillings so a snapshot or clone does not wait for their transaction group.
   This can save at most the 5,458 s in 118 long `zfsSnapshot` adds and 3,483 s in 63 long `zfsClone` adds,
   8,941 s in all.
   It is the likely reason of those rare long waits,
   not the cause of the slow adds,
   so this is ranked below the leave-out walk and its saving depends on proving the pool wait first.
   What it could break:
   a worktree built before its filling gets an empty build folder and compiles everything;
   stopping a filling loses only build cache,
   but delaying the filling delays that cache.
3. Remove the package repair's `*Cargo.toml` listing from Git by deriving it from the index the add already read.
   `git ls-files` totals 7,228 s and holds 13,
   10,
   11 and 11% of the add;
   the four calls cannot merge,
   so only this one call can go,
   at most about a quarter of that time.
   What it could break:
   a manifest path the index reader misses or a staged path change would leave a workspace unrepaired;
   the index path is the target commit's tree while Git's listing is the worktree's index,
   so the two must be proved equal first.
4. Keep pnpm and toolchain relinking off the add's waiting path.
   `zfsFinish` totals 4,648 s and holds 7,
   6,
   8 and 9% of the add;
   the 05:05 adds each spent 8.0 s there with `relinkHandOver` 2.03 s,
   `repairPnpm` about 2.9 s and `repairToolchain` about 3.1 s.
   That saves about 8 s per add in that event and at most the 4,648 s of `zfsFinish` in the window.
   What it could break:
   pnpm links and toolchain launchers stay stale until a service runs the record,
   so a first `node` or tool command can resolve the source's packages or fail;
   a bounded fallback and a clear notice are still needed.
5. Name the record's first write in a `zfsRecord` step.
   The largest `otherMs` is 20.8 s on an ordinary add and 13.2 to 14.5 s on four ZFS adds.
   This changes logging only and saves no seconds by itself;
   it is ranked last.
