# Where the seconds of an ordinary worktree add go

**Written by Claude**,
not decided.
Unapproved and non-final.

What was done and checked:
the timing records of real `git worktree add` runs in this repository were read,
with `0.6.1-alpha.153` and `0.6.1-alpha.152` of the Git wrapper,
and the code that writes and names each step was read in `package/git-policy/cli/src`.
No program change was built,
no test was changed,
no worktree was made or removed for this page,
no rented machine was used,
and no synthetic load was made.
What is open:
the owner has decided no candidate and makes no program change here;
the owner's question about the relink is stated with its numbers at
[What the owner has to decide](#what-the-owner-has-to-decide-the-relink-after-the-answer).

## The records and the ordinary adds

The records are the lines of `monochromatic-git-policy-cli-worktree-add-timing.jsonl`
in the repository's common Git directory,
and the older files beside it with the same beginning.
A line is written once by the route that answers.

An add counts here only when it took the ZFS clone route,
made a clone,
exited 0,
and has all the steps of a full ZFS add.
This leaves out an add that took another route,
reports a waited claim or restart,
or was cut off with another exit code.

- With `0.6.1-alpha.153`:
  65 written lines,
  0 left out,
  all 65 on the ZFS clone route with `cloneMade` `yes` and exit 0,
  no line names a waited claim or a restart,
  and the last record is `2026-12-30T17:47:46.541Z`.
- With `0.6.1-alpha.152`:
  43 written lines,
  1 left out,
  and 42 ordinary adds.
  The one left out is `2026-12-30T04:53:38.228Z`,
  whose `notes.route` is `a partial clone`,
  whose steps are the ordinary ladder's (`recover`,
  `chooseRung`,
  `gitAdd`,
  `finishRung`,
  `copyIgnored`),
  and whose whole time was 13,853.777 ms.
  The other 42 are on the ZFS clone route with `cloneMade` `yes` and exit 0,
  with no waited-claim or restart note,
  and their last record is `2026-12-30T09:09:31.784Z`.
- A cut-off add that wrote no line is not in these counts;
  every counted line ended 0 and has every full ZFS step.

## The answer

With `0.6.1-alpha.153`,
65 ordinary adds took a median of 3,868.0 ms,
from 3,172.7 to 5,361.2 ms
(n=65,
last record `2026-12-30T17:47:46.541Z`).
With `0.6.1-alpha.152`,
42 ordinary adds took a median of 6,078.6 ms,
from 5,230.7 to 9,458.6 ms
(n=42,
last record `2026-12-30T09:09:31.784Z`).
The median is 2,210.6 ms shorter with 153.

Under 153 the largest recorded blocks of the median add are:

- the preflight and its source proof:
  the sum of `zfsPreflight`,
  `readIndexAndTree`,
  `indexAgainstTree` and `walkSource` is a median of 571.3 ms,
  from 367.3 to 804.4 ms
  (n=65,
  last record `2026-12-30T17:47:46.541Z`);
- the clone capture and its proof:
  `zfsCaptureFromSnapshot` and `zfsProof` together are a median of 711.3 ms,
  from 401.0 to 894.4 ms
  (n=65,
  last record `2026-12-30T17:47:46.541Z`);
- the restore's visible steps:
  `zfsRestore`,
  `git clean`,
  `git diff-index` and `git diff-files` together are a median of 655.9 ms,
  from 493.8 to 943.4 ms
  (n=65,
  last record `2026-12-30T17:47:46.541Z`);
- the leave-out walk and moves:
  `zfsLeaveOuts` is a median of 222.3 ms,
  from 136.0 to 744.4 ms
  (n=65,
  last record `2026-12-30T17:47:46.541Z`);
- the conversion write and its check after the restore:
  at most a median of 310.4 ms,
  from 285.7 to 406.8 ms
  (n=65,
  last record `2026-12-30T17:47:46.541Z`),
  counted with both `git check-attr` calls (one is the fence read),
  `git config`,
  `git update-index`,
  `git checkout-index`,
  `zfsConversions` and `zfsCheckWrites`
  as an upper bound;
- the finish:
  `zfsFinish` is a median of 313.0 ms,
  from 260.1 to 876.6 ms
  (n=65,
  last record `2026-12-30T17:47:46.541Z`),
  and its origin snapshot unmount,
  work `originSnapshotUnmount`,
  is a median of 313.9 ms,
  from 260.8 to 509.8 ms
  (n=65,
  last record `2026-12-30T17:47:46.541Z`).

The groups are not additive:
nested steps are taken out of their outer step,
and steps that run beside each other keep their own times.
In 153 the sum of all `steps` and `otherMs` exceeds `totalMs` by a median of 246.4 ms,
from 92.2 to 416.1 ms
(n=65,
last record `2026-12-30T17:47:46.541Z`).
That excess is the time two overlapping steps count twice.

What 153 changed beside 152:
the capture and the proof read their paths on several threads,
the origin snapshot unmount runs on a thread beside the package repair,
the preflight keeps a passed tracked proof instead of walking the source again,
and the Cargo look is handed to the commit service behind the claimed relink.
The conversion fence read beside the restore was already in 152.
In 153 the record also sees steps on worker threads,
and two Git runs beside each other keep their own times.

## What each step name covers

The record's steps are named where each work runs in `package/git-policy/cli/src`:

- `zfsPreflight`:
  the route's preflight without its nested steps and work,
  in `extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_preflight.rs`;
  it includes the source checks,
  the ZFS device,
  dataset checks,
  grants and readiness.
- `readIndexAndTree`,
  `indexAgainstTree` and `walkSource`:
  the tracked proof inside the preflight,
  in `running_the_real_git_program/deciding_whether_one_worktree_is_clean_enough_to_copy_from/`
  `worktree_clean_tracked_proof.rs`;
  `walkSource` stops at the first file whose stat data cannot vouch for it.
- `zfsClaim`:
  taking the slot claim,
  in `the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_claim.rs`.
- `zfsRegistration`:
  Git's registration and the record of the slot,
  in `add_route_steps_slot_and_registration.rs` and `add_route_run.rs`.
- `zfsSnapshot`,
  `zfsClone`,
  `zfsOriginSnapshotMount`,
  `zfsCaptureFromSnapshot` and `zfsMount`:
  the snapshot,
  the clone,
  the origin snapshot mount,
  the frozen capture read from that snapshot,
  and the clone mount,
  in `add_proof_attempts.rs`,
  `add_route_steps_snapshot_and_capture.rs`,
  `add_route_steps_clone.rs`,
  `add_route_origin_snapshot_capture.rs`,
  `add_route_origin_snapshot_mount.rs` and `add_route_steps.rs`.
- `zfsReadCapture`,
  `zfsProof`,
  `zfsLeaveOuts`,
  `zfsPrivateIndex`,
  `zfsCleanList`,
  `zfsRestore`,
  `zfsConversions`,
  `zfsCheckWrites`,
  `zfsExchange` and `zfsFill`:
  the fill's own steps,
  in `add_route_steps.rs`,
  `add_fill.rs`,
  `add_fill_leave_outs.rs`,
  `add_fill_restore.rs`,
  `add_fill_conversion_write.rs` and `add_fill_post_restore_check.rs`;
  `zfsFill` excludes the nested steps listed here.
- `zfsFinish`:
  the package repair,
  the trash hand-over and the last record write,
  in `add_route_run_end.rs`;
  the origin snapshot unmount runs on another thread as work `originSnapshotUnmount`.
- The Git steps carry the Git command's name:
  `git status` is the dirty source's changed-path listing,
  `git check-ignore` is the trash ignore probe,
  `git ls-files` is four listings together
  (the source untracked scan,
  the two stage listings and the proof's untracked listing),
  `git clean`,
  `git diff-index` and `git diff-files` are the restore's clean and tracked questions,
  `git check-attr` is two attribute reads
  (the fence read on the source and the large-file pointer check),
  `git ls-tree` is the fence's blob-size read,
  `git config` is the large-file settings read,
  `git update-index` and `git checkout-index` are the conversion write,
  and `git rev-parse` is a repository location query.
- The work names are not steps;
  `work` sums time on worker threads and may overlap:
  `readConfig`,
  `trashIgnored`,
  `untrackedScan`,
  `cargoMetadataWorktree`,
  `cargoMetadataSource`,
  `cargoRepairWorkspace`,
  `cargoLookHandOver`,
  `cargoPrewarmHandOver`,
  `relinkHandOver`,
  `repairCargo` and `originSnapshotUnmount`.

## The steps with 153 beside 152

Every value is own time in milliseconds,
the time of the step after nested steps are taken out.
The 152 record kept only the calling thread's steps,
and two Git steps awaited together could take each other's label,
so `git ls-files`,
`git check-ignore`,
`git status` and steps that contain others do not compare with 153.
A 153-only step was still run in 152 before it was recorded from a worker thread.

- `git check-attr`:
  153 n=65,
  median 115.0 ms,
  range 107.7 to 156.3 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 12.5 ms,
  range 10.4 to 19.3 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `git check-ignore`:
  153 n=65,
  median 1.9 ms,
  range 1.6 to 5.3 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 242.6 ms,
  range 194.9 to 605.6 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `git checkout-index`:
  153 n=65,
  median 36.3 ms,
  range 32.8 to 51.3 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 36.6 ms,
  range 32.9 to 56.1 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `git clean`:
  153 n=65,
  median 192.0 ms,
  range 179.7 to 231.8 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 193.9 ms,
  range 180.1 to 256.3 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `git config`:
  153 n=65,
  median 1.9 ms,
  range 1.3 to 2.5 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 1.9 ms,
  range 1.3 to 3.2 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `git diff-files`:
  153 n=65,
  median 27.3 ms,
  range 24.3 to 55.4 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 27.4 ms,
  range 25.3 to 58.8 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `git diff-index`:
  153 n=65,
  median 9.8 ms,
  range 8.7 to 28.4 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 9.9 ms,
  range 7.5 to 30.6 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `git ls-files`:
  153 n=65,
  median 525.2 ms,
  range 312.7 to 1,279.8 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 608.6 ms,
  range 572.3 to 725.7 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `git ls-tree`:
  153 n=65,
  median 107.7 ms,
  range 92.5 to 806.3 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 does not record it.
- `git rev-parse`:
  153 n=65,
  median 2.0 ms,
  range 1.7 to 7.0 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 2.1 ms,
  range 1.6 to 4.5 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `git status`:
  153 n=59,
  median 227.7 ms,
  range 82.9 to 356.1 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=32,
  median 92.4 ms,
  range 83.0 to 214.6 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `git update-index`:
  153 n=65,
  median 28.4 ms,
  range 26.8 to 40.3 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 28.9 ms,
  range 25.7 to 59.4 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `indexAgainstTree`:
  153 n=65,
  median 1.0 ms,
  range 0.9 to 1.6 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 does not record it.
- `readIndexAndTree`:
  153 n=65,
  median 109.4 ms,
  range 103.2 to 142.0 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 does not record it.
- `walkSource`:
  153 n=65,
  median 113.9 ms,
  range 0.6 to 306.3 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 does not record it.
- `zfsCaptureFromSnapshot`:
  153 n=65,
  median 379.3 ms,
  range 223.2 to 522.2 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 832.1 ms,
  range 790.3 to 1,125.8 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsCheckWrites`:
  153 n=65,
  median 41.5 ms,
  range 35.5 to 66.7 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 47.0 ms,
  range 38.1 to 74.9 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsClaim`:
  153 n=65,
  median 3.9 ms,
  range 3.5 to 21.8 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 4.1 ms,
  range 3.8 to 13.9 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsCleanList`:
  153 n=65,
  median 0.3 ms,
  range 0.2 to 1.2 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 0.2 ms,
  range 0.1 to 0.7 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsClone`:
  153 n=65,
  median 26.5 ms,
  range 16.5 to 673.2 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 30.2 ms,
  range 19.4 to 1,522.0 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsConversions`:
  153 n=65,
  median 83.5 ms,
  range 78.7 to 119.8 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 88.7 ms,
  range 82.3 to 128.6 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsExchange`:
  153 n=65,
  median 30.1 ms,
  range 5.7 to 833.1 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 40.1 ms,
  range 12.2 to 404.6 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsFill`:
  153 n=65,
  median 59.1 ms,
  range 47.3 to 98.5 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 62.8 ms,
  range 52.4 to 385.1 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsFinish`:
  153 n=65,
  median 313.0 ms,
  range 260.1 to 876.6 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 1,189.2 ms,
  range 565.8 to 1,920.2 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsLeaveOuts`:
  153 n=65,
  median 222.3 ms,
  range 136.0 to 744.4 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 239.1 ms,
  range 139.3 to 803.5 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsMount`:
  153 n=65,
  median 108.9 ms,
  range 106.8 to 177.4 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 112.2 ms,
  range 106.7 to 325.0 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsOriginSnapshotMount`:
  153 n=65,
  median 68.0 ms,
  range 65.6 to 127.9 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 69.4 ms,
  range 64.7 to 162.5 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsOriginSnapshotUnmount`:
  153 does not record it as a step;
  it is work `originSnapshotUnmount` beside `zfsFinish`.
  152 n=42,
  median 264.6 ms,
  range 259.2 to 332.4 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsPreflight`:
  153 n=65,
  median 360.3 ms,
  range 60.7 to 490.2 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 362.0 ms,
  range 156.1 to 562.1 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsPrivateIndex`:
  153 n=65,
  median 12.5 ms,
  range 12.0 to 18.2 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 13.6 ms,
  range 12.9 to 19.4 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsProof`:
  153 n=65,
  median 332.0 ms,
  range 170.0 to 407.7 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 813.3 ms,
  range 754.7 to 1,107.5 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsReadCapture`:
  153 n=65,
  median 28.2 ms,
  range 27.2 to 46.9 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 28.8 ms,
  range 27.4 to 47.9 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsRegistration`:
  153 n=65,
  median 15.6 ms,
  range 13.6 to 21.0 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 14.6 ms,
  range 10.1 to 23.1 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsRestore`:
  153 n=65,
  median 426.0 ms,
  range 265.2 to 676.8 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 429.5 ms,
  range 411.1 to 870.0 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `zfsSnapshot`:
  153 n=65,
  median 38.5 ms,
  range 23.8 to 890.0 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 40.0 ms,
  range 24.1 to 1,493.4 ms,
  last record `2026-12-30T09:09:31.784Z`.

### Work beside the steps

- `cargoLookHandOver`:
  153 n=60,
  median 0.8 ms,
  range 0.6 to 1.4 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=31,
  median 252.4 ms,
  range 251.4 to 256.7 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `cargoMetadataSource`:
  153 n=5,
  median 9,276.2 ms,
  range 7,232.5 to 12,370.3 ms,
  last record `2026-12-30T12:55:35.671Z`;
  152 n=42,
  median 1,891.7 ms,
  range 1,411.4 to 15,520.1 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `cargoMetadataWorktree`:
  153 n=65,
  median 77.4 ms,
  range 49.7 to 12,863.4 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 2,119.2 ms,
  range 1,597.3 to 15,963.1 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `cargoPrewarmHandOver`:
  153 n=5,
  median 0.9 ms,
  range 0.7 to 1.7 ms,
  last record `2026-12-30T12:55:35.671Z`;
  152 n=42,
  median 1.3 ms,
  range 0.9 to 3.2 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `cargoRepairWorkspace`:
  153 n=5,
  median 9,819.4 ms,
  range 7,515.8 to 13,146.8 ms,
  last record `2026-12-30T12:55:35.671Z`;
  152 n=42,
  median 1,936.4 ms,
  range 1,419.8 to 16,427.5 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `originSnapshotUnmount`:
  153 n=65,
  median 313.9 ms,
  range 260.8 to 509.8 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 does not record it as work.
- `readConfig`:
  153 n=65,
  median 0.8 ms,
  range 0.7 to 1.1 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 0.7 ms,
  range 0.6 to 2.4 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `relinkHandOver`:
  153 n=65,
  median 37.2 ms,
  range 8.6 to 98.9 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 40.5 ms,
  range 30.0 to 365.5 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `repairCargo`:
  153 n=65,
  median 28.8 ms,
  range 20.4 to 865.3 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 1,177.9 ms,
  range 553.2 to 1,907.0 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `trashIgnored`:
  153 n=65,
  median 2.0 ms,
  range 1.7 to 5.3 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 2.1 ms,
  range 1.7 to 16.5 ms,
  last record `2026-12-30T09:09:31.784Z`.
- `untrackedScan`:
  153 n=65,
  median 237.2 ms,
  range 193.0 to 1,190.1 ms,
  last record `2026-12-30T17:47:46.541Z`;
  152 n=42,
  median 242.9 ms,
  range 195.1 to 606.2 ms,
  last record `2026-12-30T09:09:31.784Z`.

`otherMs` is 4.6 ms median with 153,
from 3.8 to 10.4 ms (n=65,
last record `2026-12-30T17:47:46.541Z`),
and 5.3 ms median with 152,
from 3.7 to 20.7 ms (n=42,
last record `2026-12-30T09:09:31.784Z`).

## Which steps run beside each other and make the wait

These groups are on the waiting path at once.
Shortening one part below its longer partner gains no wall time in the median add.

- The source checks in `check_clean`:
  the untracked scan,
  work `untrackedScan` median 237.2 ms
  (n=65,
  last record `2026-12-30T17:47:46.541Z`),
  runs beside the tracked proof:
  `readIndexAndTree`,
  `indexAgainstTree` and `walkSource` together median 222.3 ms,
  from 108.4 to 416.8 ms
  (n=65,
  last record `2026-12-30T17:47:46.541Z`).
  The configuration read and trash probe run beside them too.
  Shortening either the scan or the tracked proof alone gains nothing
  until it is shorter than the other.
- The two stage listings in `zfsCleanList`:
  the untracked and the ignored listings are two `git ls-files` calls awaited together.
  The record sums all four `git ls-files` calls of an add into one step,
  median 525.2 ms (n=65,
  last record `2026-12-30T17:47:46.541Z`),
  and does not split the two lists,
  so one listing shortened alone gains only the difference between the two.
- The conversion fence read beside the restore:
  the fence's source read (one `git check-attr` and `git ls-tree`)
  runs on a thread beside `restore_and_name_what_was_kept`,
  which holds `zfsCleanList`,
  `zfsRestore`,
  `git clean`,
  `git diff-index`,
  `git diff-files` and the restore's other Git runs.
  The fence read's upper bound by the record is both `git check-attr` calls plus `git ls-tree`,
  median 229.4 ms,
  from 204.0 to 918.5 ms
  (n=65,
  last record `2026-12-30T17:47:46.541Z`).
  The restore's lower bound is the four named steps,
  median 655.9 ms,
  from 493.8 to 943.4 ms
  (n=65,
  last record `2026-12-30T17:47:46.541Z`).
  Only one of the 65 adds has the upper bound above the lower bound,
  at `2026-12-30T15:46:57.806Z`,
  by 261.0 ms,
  and its fence read is shorter than that upper bound by the other check-attr call.
  In the other 64 adds shortening the fence read gains nothing by the records.
- `zfsFinish`:
  the origin snapshot unmount,
  work `originSnapshotUnmount` median 313.9 ms
  (n=65,
  last record `2026-12-30T17:47:46.541Z`),
  runs on a thread beside the package repair lane.
  In 60 adds that handed the Cargo look over,
  `zfsFinish` is 312.7 ms median
  and its excess over the unmount is 0.0 ms median,
  from 0.0 to 10.6 ms
  (n=60,
  last record `2026-12-30T17:47:46.541Z`):
  the relink hand-over,
  `relinkHandOver` 37.2 ms median
  (n=65,
  last record `2026-12-30T17:47:46.541Z`),
  and the Cargo probes,
  work `cargoMetadataWorktree` 76.0 ms median
  (n=60,
  last record `2026-12-30T17:47:46.541Z`),
  lie beside the unmount and are hidden by it.
  In 5 adds the whole Cargo lane ran in the add:
  `repairCargo` 756.3 ms median,
  from 631.3 to 865.3 ms
  (n=5,
  last record `2026-12-30T12:55:35.671Z`),
  is longer than the unmount 381.3 ms median
  (n=5,
  last record `2026-12-30T12:55:35.671Z`),
  and the waiting excess is the Cargo lane,
  median 359.1 ms,
  from 253.2 to 557.4 ms
  (n=5,
  last record `2026-12-30T12:55:35.671Z`).
- Inside the repair,
  the relink hand-over and the Cargo lane run beside each other.
  Inside a relink the add runs itself,
  pnpm and the toolchain run beside each other;
  no 153 record shows that fallback,
  because all 65 handed the relink to a service.
- The capture and the proof read paths on several worker threads each,
  but they run one after the other.
  The wait they make is both steps in turn:
  median 711.3 ms together,
  from 401.0 to 894.4 ms
  (n=65,
  last record `2026-12-30T17:47:46.541Z`).

The steps that make the wait of the person are therefore sequential:
the preflight source checks and preflight,
the claim,
registration,
snapshot,
clone,
origin snapshot mount,
capture,
mount,
read capture,
proof,
leave-outs,
private index,
restore's listings,
clean and reset,
conversion write and check,
exchange and the finish.
The record's median add spends its visible time in preflight 571.3 ms,
capture and proof 711.3 ms,
restore 655.9 ms,
leave-outs 222.3 ms,
conversion at most 310.4 ms,
and finish 313.0 ms
(each n=65,
last record `2026-12-30T17:47:46.541Z`),
with the remaining recorded steps and `otherMs` around them.

## The candidates with 153

### Candidate 1: skip the tracked restore when the clone already holds the requested tree

153 already has its smaller form,
built in 152:
`git read-tree --reset -u` is left out when the clean and content settle removed nothing,
no index entry carries a flag or the index an extension the reset would change,
and both `git diff-index --cached --quiet <commit>` and `git diff-files --quiet` answer 0;
the proof then asks only the untracked files.
The source is in
`package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_dirty_restore.rs`
and `worktree_dirty_restore_reset_questions.rs`.
In the 153 records two of 65 adds call `git diff-index` twice,
which shows the tracked questions did not agree and the reset ran
(times `2026-12-30T12:03:47.687Z` and `2026-12-30T13:04:44.992Z`,
n=2,
last record `2026-12-30T13:04:44.992Z`);
the other 63 have one call,
which does not say whether the reset was left out or ran before the questions.
What is left of the candidate is the targeted removal of the source's baseline untracked entries
in place of the full `git clean --force -d`,
and skipping the content settle when the clone already holds the requested tree.
By the records the full `git clean` costs a median of 192.0 ms,
from 179.7 to 231.8 ms
(n=65,
last record `2026-12-30T17:47:46.541Z`),
and the content settle sits inside `zfsRestore`'s median 426.0 ms,
from 265.2 to 676.8 ms
(n=65,
last record `2026-12-30T17:47:46.541Z`),
which the record does not split from work that stays.
So at most the saved named time is `git clean`'s 192.0 ms
plus the unmeasured part of `zfsRestore`'s 426.0 ms,
and the targeted removal's own cost is not in the records.

### Candidate 2: run the conversion fence's read beside the fill

153 already has it,
since 152:
the fence read runs on a thread beside `restore_and_name_what_was_kept`.
The source is `add_fill_restore.rs` and `add_fill_conversion_write.rs`.
By the records the fence read upper bound is 229.4 ms median,
from 204.0 to 918.5 ms
(n=65,
last record `2026-12-30T17:47:46.541Z`),
against the restore lower bound 655.9 ms,
from 493.8 to 943.4 ms
(n=65,
last record `2026-12-30T17:47:46.541Z`).
Only one of 65 adds has any excess,
261.0 ms at `2026-12-30T15:46:57.806Z`
(n=1,
last record `2026-12-30T15:46:57.806Z`),
and that upper bound counts both `git check-attr` calls,
so the fence read's own excess is smaller.
At most 0 s is left in the other 64 adds;
at most 261.0 ms in that one add.

### Candidate 3: move the Cargo package-repair lane after the answer

153 partly has it:
the Cargo look is handed to the service behind the claimed relink in 60 of 65 adds,
through `cargoLookHandOver`,
median 0.8 ms,
from 0.6 to 1.4 ms
(n=60,
last record `2026-12-30T17:47:46.541Z`),
in `package_repair_cargo_look_hand_over.rs`.
Those 60 adds still spend their manifest listing and one probe per group before the answer:
work `cargoMetadataWorktree` 76.0 ms median,
from 49.7 to 199.5 ms
(n=60,
last record `2026-12-30T17:47:46.541Z`),
and `repairCargo` 28.0 ms median,
from 20.4 to 61.4 ms
(n=60,
last record `2026-12-30T17:47:46.541Z`).
Because the unmount is 313.8 ms median in those adds
(n=60,
last record `2026-12-30T17:47:46.541Z`),
`zfsFinish` exceeds it by only 0.0 ms median,
from 0.0 to 10.6 ms
(n=60,
last record `2026-12-30T17:47:46.541Z`),
so moving those probes after the answer saves at most 10.6 ms of add wall time.
In the other 5 adds the add ran the whole Cargo lane itself:
`cargoMetadataWorktree` 11,947.1 ms median across its threads,
from 7,957.3 to 12,863.4 ms
(n=5,
last record `2026-12-30T12:55:35.671Z`),
and `repairCargo` 756.3 ms median,
from 631.3 to 865.3 ms
(n=5,
last record `2026-12-30T12:55:35.671Z`).
There the excess over the unmount is 359.1 ms median,
from 253.2 to 557.4 ms
(n=5,
last record `2026-12-30T12:55:35.671Z`),
which is what moving that lane after the answer could save at most.
The records do not say why those 5 adds settled the whole lane before the answer.

### Candidate 4: run the clone proof and the leave-out walk beside each other

153 does not have it.
`zfsProof` is 332.0 ms median,
from 170.0 to 407.7 ms
(n=65,
last record `2026-12-30T17:47:46.541Z`),
and `zfsLeaveOuts` is 222.3 ms median,
from 136.0 to 744.4 ms
(n=65,
last record `2026-12-30T17:47:46.541Z`).
Both run one after the other.
The most the records allow if they ran together is the shorter of the two in each add:
median 220.4 ms,
from 136.0 to 355.2 ms
(n=65,
last record `2026-12-30T17:47:46.541Z`).
Both read the same disk at once,
so contention can lower that.

### Candidate 5: move the leave-out walk and moves after the answer

153 does not have it.
`zfsLeaveOuts` is 222.3 ms median,
from 136.0 to 744.4 ms
(n=65,
last record `2026-12-30T17:47:46.541Z`),
and the notes split its walk at 184.0 ms median,
from 97.0 to 626.0 ms
(n=65,
last record `2026-12-30T17:47:46.541Z`),
and its moves at 27.0 ms median,
from 26.0 to 107.0 ms
(n=65,
last record `2026-12-30T17:47:46.541Z`).
At most 222.3 ms median is left in it by the records.

### Candidate 6: leave it as it is

153 is this candidate.
No seconds are left in it by definition.

### Candidate 7: move the conversion fence and write after the answer

153 does not have it.
The fence read is already beside the restore,
so what remains after the restore is the large-file decision,
the write and the check.
By the records that group is at most a median of 310.4 ms,
from 285.7 to 406.8 ms
(n=65,
last record `2026-12-30T17:47:46.541Z`),
counted with both `git check-attr` calls;
without `git check-attr` it is 192.1 ms median,
from 177.0 to 250.6 ms
(n=65,
last record `2026-12-30T17:47:46.541Z`).
It would leave the worktree before the conversion write not a whole checkout,
which is why the earlier page ranked it last.

## What the owner has to decide: the relink after the answer

The question is whether the pnpm relink of `node_modules` may still run after the add has answered.
Nothing is decided here.

What is already so in 153:

- All 65 ordinary adds handed the relink to the commit service:
  `relinkHandOver` appears in all 65,
  median 37.2 ms,
  from 8.6 to 98.9 ms
  (n=65,
  last record `2026-12-30T17:47:46.541Z`),
  and no record has work `repairPnpm` or `repairToolchain`.
  So the relink itself already runs after the answer in every 153 add.
- The add waits for the service to claim the relink record as `relinkHandOver`,
  whose wall time lies inside the package repair lane beside the origin snapshot unmount.
  In the 60 adds that also handed the Cargo look over,
  `zfsFinish` exceeds the unmount by 0.0 ms median,
  from 0.0 to 10.6 ms
  (n=60,
  last record `2026-12-30T17:47:46.541Z`),
  so removing that wait alone saves at most 10.6 ms by the records.
  In the 5 adds that ran the Cargo lane in the add,
  the Cargo lane 756.3 ms median
  (n=5,
  last record `2026-12-30T12:55:35.671Z`) is the longer part,
  so the relink hand-over wait is hidden there too.
- When no service took the relink record,
  the add itself runs the relink before returning,
  per the owner's answer of 2026-11-16 in `doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md`.
  None of the 65 153 records took that path,
  so the records hold no seconds for it,
  and the service's own relink duration is not in the records either.

What a person meets in the seconds after the answer:

- The slot is a whole worktree at `phase=filled`,
  with its tracked tree restored and converted,
  its index published and the pointer exchanged
  (`package/git-policy/cli/SPEC.md` lines 7324 to 7326).
- The copied `node_modules` links are not yet relinked while the service works;
  until they are,
  Node resolves through a parent `node_modules` to the source's packages without an error
  (`package/git-policy/cli/SPEC.md` lines 11271 to 11274).
- The toolchain install is queued in the same relink record
  (`package/git-policy/cli/SPEC.md` lines 11271 to 11274 and 11596 to 11597).
- The Cargo look stays pending behind the claimed relink and is run by the service after the relink ends,
  so the Cargo build directories are not yet filled
  (`package/git-policy/cli/SPEC.md` lines 11340 to 11358).
  A build started at once compiles what it needs itself and is correct but slower.
- The trash and the clone's kept trash are not emptied after the answer;
  the ZFS clone's trash shares blocks with the source snapshot
  (`package/git-policy/cli/SPEC.md` lines 2394 to 2400).

## What was not checked

No program change was built or timed.
The records carry only the answered add's own steps,
so the service's relink,
toolchain and Cargo fill durations are not measured.
The record does not split the inside of `zfsRestore`,
the two calls of `git check-attr`,
the four calls of `git ls-files`,
the fence read from the restore,
or the repair lane from the unmount.
No cause is named for the 5 adds that ran the whole Cargo lane in the add,
because the records carry no note on it.
No killed add was run,
and an add cut off before writing its line leaves no line in these counts.
No add in 153 ran without a service taking the relink,
so the fallback relink time is absent from the records.
No contention was measured for the parallel candidates.
