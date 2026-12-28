# Where a worktree add spends its time under concurrency

**Written by Claude**.
Unapproved and non-final.
Read-only analysis of the recorded add timing file,
the user journal of the commit service,
the root helper journal,
the work records and the source.
No worktree,
load,
build,
pool change or setting change was made for the measurement.

## What was read and how the numbers were made

The window is the last 48 hours before this page began:
from `2026-12-26T12:05:52Z` to `2026-12-28T12:05:52Z`.
The source files are the add timing log
`.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl`
and its generations `.19` and `.20`,
the user journal of `monochromatic-git-policy-cli-service`,
the system journal of `monochromatic-git-policy-cli` as root,
the work records under `.git/monochromatic-git-policy-cli/work` and `worktree-clones/v1`,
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

## The three adds at 05:05 local time on 2026-12-28

The three records start at
`2026-12-28T10:05:13.196Z`,
`2026-12-28T10:05:15.340Z` and
`2026-12-28T10:05:15.893Z`.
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

The lines that prove the waiting beside the merge:

- The root helper journal at 05:05:57,
  05:06:00 and 05:06:02 records clone-mount sweeps that reached 64 then 66 children,
  attached 62 then 3 clones,
  and names process `2227393` holding `/run/git-worktree-clone-mount-sweeps/run.313`
  while other triggers ran no pass.
  At 05:06:38 and 05:06:39 process `2238878` held `run.315` and the pass attached three more,
  and at 05:07:28 process `2260429` held `run.317`.
  The mount wait is inside `zfsMount` at
  `package/git-policy/cli/src/making_and_mounting_a_worktree_clone/making_a_clone_of_a_worktree_with_zfs/add_mount.rs:141`.
  The attach/isolation proof is that the sweeps at those moments attached the new clones;
  the exact split of `zfsMount` between filing the request and waiting for that pass is not logged,
  so it is an inference from those sweep lines and the `zfsMount` durations.
- The commit service journal at 05:06:20 says the round left 32 housekeeping items
  because it spent 619,984 ms of its 30,000 ms on housekeeping.
  Service fillings of build folders at the same period copy tens of gigabytes per add:
  across the 48 hours there are 544 filling lines,
  waited median 10.5 s and longest 1083.4 s,
  worked median 49.3 s and longest 541.0 s,
  entries median 82,612 and bytes median 11.5 GB,
  and `source_stale=true` on all 544.
  For the three worktrees added at 05:05,
  the service lines at 05:11:03 say `published=90 kept=0 failed=0 entries=115387 bytes=11509990217 waited_ms=10184 worked_ms=203851 source_stale=true`.
  Those three fillings started after the adds returned at 05:07:36 and ran about 204 s of work each;
  the fillings that competed with the 05:05 snapshot and clone waits were those of earlier adds.
  That attribution is an inference from the times and the service journal,
  not a line that joins a filling to a snapshot wait.
- The source line that names why a snapshot and a clone wait on the pool is in
  `package/git-policy/cli/doc/what-makes-a-write-cycle-of-the-pool-take-half-a-minute.md`:
  `dsl_sync_task` calls `txg_wait_synced` for both a snapshot and a clone,
  and a filling's `FICLONE` writes counted as `write_bytes` hold transaction groups.
  `zfsSnapshot` and `zfsClone` are the calls at
  `package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_proof_attempts.rs:123` and `:124`.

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
13.45 s and 13.20 s on four ZFS adds around
2026-12-27T00:06Z to 00:30Z.
Those values include the claim,
the first record write and its sync,
so they do not all prove a claim wait;
the missing step is what made that indistinguishable.

Commit `44e73df0f64` adds step `zfsClaim` around taking the claim,
and notes `zfsClaimWaitedFor` with the try's process when the add waited for one.
The standing-notice sentence table and the SPEC and README name the new step and note.
The control
`a_claim_that_waits_for_a_try_writes_the_claim_step_and_the_holder`
reads the timing line the add wrote and asserts `steps.zfsClaim.calls` is 1
and the note names the try's process.
Without the change it fails with
`the claim is its own step` and a record whose `steps` is `{}` and `otherMs` is the whole 68.284 ms.
It passed on the rented machine with the change.

Still missing from the record,
and therefore still inferred in this page:
the split inside `zfsMount` between the request and the wait for the root pass,
the split inside `zfsSnapshot` and `zfsClone` between the call that waits for a transaction group and the inventory or record work around it,
and the first command run in the new worktree after an add returns.

## Changes ranked by seconds saved

1. Keep build-folder fillings out of the pool while adds are taking snapshots and clones.
   The fillings copy a median of 11.5 GB and 82,612 entries per add,
   work a median of 49.3 s,
   and every recorded source is stale.
   In the 05:05 event the two snapshot calls and one clone call that wait on transaction groups took 26.3,
   26.3 and 25.8 s,
   against medians of 0.20 s and 0.05 s alone;
   the snapshot and clone totals over the window are 9,376 s.
   The newest-unit filter already merged for the next release measured 62,407 entries and 9.1 GB in place of 84,940 and 13.5 GB;
   the next step is to pace or delay the commit service's fillings while any add is running,
   or to bound how long a filling's transaction groups may hold the pool.
   What it could break:
   a worktree built before its filling runs starts with an empty build folder and compiles everything;
   stopping a filling loses only build cache,
   but a delay also delays the cache the filling exists to provide.
2. Do not walk below other registered worktrees in `zfsLeaveOuts`.
   `zfsLeaveOuts` is the largest step in the window at 12,444 s,
   median 3.91 s alone but 10.60 s at two and 14.94 s at three at once,
   and 10.1 s in each of the 05:05 adds.
   In those records the walk listed 68,607 folders and 262,940 entries for 73 copied worktrees
   while moving only 530 entries.
   A registered worktree root that no tracked path of the main checkout lies below can be renamed whole
   into the clone's trash without walking its entries.
   What it could break:
   a tracked file or gitlink below such a root must still be protected by the existing tracked-path proof;
   if that proof is wrong the move would put another worktree's files in the trash the service deletes.
   This is the change with the most seconds in the window and touches user worktrees,
   so it needs the tracked-path proof as a hard guard.
3. Keep pnpm and toolchain relinking off the add's waiting path.
   `zfsFinish` totals 4,648 s,
   median 0.85 s alone and 8.09 s at three at once,
   and 8.0 s in each of the 05:05 adds.
   Each of those adds shows `relinkHandOver` 2.03 s,
   `repairPnpm` about 2.9 s and `repairToolchain` about 3.1 s;
   the add ran the repair inline because the service did not claim its record within the greeting wait.
   If the add always leaves the record pending and returns,
   the 05:05 adds save about 8 s each;
   the ceiling is the 4,648 s of `zfsFinish` in the window.
   What it could break:
   pnpm links and toolchain launchers stay stale until a service runs the record;
   a person's first `node` or tool command can resolve the source's packages or fail before then,
   so a bounded fallback and a clear notice are still needed.
4. Stop listing the same source four times in the preflight.
   `git ls-files` is 7,228 s in the window,
   median 1.32 s alone and 10.37 s at three at once,
   and 13.2 to 13.7 s in each 05:05 add;
   `git check-ignore` adds 12.5 s in each of those adds.
   The source checks ask the same repository for tracked,
   untracked and attribute files from several call sites in
   `add_preflight.rs` and the restore check.
   Sharing one listing with a source-identity check saves most of those repeated seconds.
   What it could break:
   a source that changes between the checks would be judged by an older listing;
   the identity check against the captured commit and index must reject a moved source before the listing is reused.
5. Keep the record's first write out of `otherMs`.
   The largest `otherMs` is 20.8 s on an ordinary add and 13.2 to 14.5 s on four ZFS adds,
   and `fresh_the_record` writes and syncs the binding outside any step.
   Adding a `zfsRecord` step around that write would name it.
   This changes logging only and could break nothing in the add;
   it is ranked last because it saves no seconds by itself.
