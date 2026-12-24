# What a commit waits for while a worktree is added

Status:
measured,
and the repair it points at is being built (issue 7272).
The three answers were written on 2026-12-24 from frozen copies of the timing records read at 2026-12-24T06:02:16Z.
The section that follows was added afterwards from the service's own journal lines,
which the answers say were not found.

## What the service's own line says

The commit service writes one line for each answer to the journal
(`journalctl --user`,
`answered request="<id>"`),
which splits the time it holds the lock:

- **The commit of 00:26:40** held the lock for 22,109 ms.
  The branch move took 54 ms of it (`ref_ms`) and the index update 22,045 ms (`index_update_ms`).
- **The commit of 00:46:03** held it for 9,255 ms:
  476 ms for the branch and 8,624 ms for the index.
- **Of 2,042 landed commits** between 2026-12-23 12:00 and 2026-12-24 01:15,
  73 held the lock for over 5 seconds,
  and the index update took over 5 seconds in 73.
  No branch move did.

In the first case the last Git command before the gap ended 1,109 ms into the landing (`git update-ref`),
and the next one began at 23,085 ms (`git update-index`,
66 ms long).
So for 22 seconds the service worked on the index by itself and ran no Git at all.
Which of its own steps that is,
no record says yet.

Neither commit waited for a worktree being added:
the adds beside the first one ended at 00:25:54 and began at 00:26:39,
and its wait lasted from 00:26:14 to 00:26:37.
Issue 7272 had said otherwise when it was opened.

## Answer 1: what the records alone say

The records are the JSONL files named by the issue,
one line per landed or stopped commit and one line per add:
`/home/user/Monochromatic/.git/monochromatic-git-policy-cli-commit-timing.jsonl*`
and
`/home/user/Monochromatic/.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl*`.
The live files grow and rotate while other agents work,
so the counts below are the frozen copies read at 2026-12-24T06:02:16Z:
33,939 commit lines,
33,249 with `outcome: landed`,
and 9,064 add lines.
The issue's 33,221 landed commits and 9,062 adds are an earlier read of the same files.
A commit is "with an add" when its interval
`[startMillis, startMillis + totalMs)` overlaps some add's interval on the same rule.

- With an add:
  5,436 commits,
  828 over 10 s (15.2 %),
  mean total 8,351 ms,
  mean `answerWaitMs` 3,526 ms,
  mean `prepareMs` 3,429 ms.
- Without an add:
  27,813 commits,
  971 over 10 s (3.5 %),
  mean total 2,680 ms,
  mean `answerWaitMs` 1,189 ms,
  mean `prepareMs` 1,007 ms.
- These reproduce the issue's 5,430,
  826,
  15.2 %,
  27,791,
  968 and 3.5 % within the lines
  appended between the two reads.

### Same-hour control and the release split

Comparing commits in the same clock hour removes a busy hour's total volume from the comparison.
There are 855 hours with landed commits and 476 hours that contain both groups.
Inside those 476 hours there are 5,188 commits with an add (696 over 10 s,
13.4 %) and
20,920 without one (857 over 10 s,
4.1 %).
For each hour the difference of the group means,
with-add minus without-add,
is:

- `totalMs`:
  mean +724.7 ms,
  median +269.8 ms;
  the with-add mean is larger in 312 hours,
  the without-add mean in 164.
- `answerWaitMs`:
  mean +300.6 ms,
  median +101.3 ms;
  larger with an add in 316 hours,
  without in 160.
- `prepareMs`:
  mean +318.3 ms,
  median +52.0 ms;
  larger with an add in 280 hours,
  without in 196.
- `buildMs`:
  mean +68.6 ms,
  median +11.2 ms.
- `gateMs`:
  mean +48.2 ms,
  median +5.3 ms.

The association survives the same-hour comparison,
but it is small beside the slow tails and it
is not uniform across releases.
For example,
`0.6.1-alpha.44` has 951 commits with an add (249 over 10 s,
26.2 %) and 6,493 without
(108,
1.7 %),
while `0.6.1-alpha.139` has 11 with an add (2 over 10 s) and 49 without (7,
14.3 %).
Older add records name other steps:
`0.6.1-alpha.44` and `0.6.1-alpha.57` record `copyIgnored`,
`0.6.1-alpha.106` onward records the ZFS route with `zfsFill`,
`0.6.1-alpha.109` adds `zfsProofRetrySettle`,
and `0.6.1-alpha.115` drops `handOverTrash`.
Pooling steps across those releases would compare different work.

### Which part of a slow commit is long

Among all 1,799 landed commits over 10 s,
the mean and median of each recorded part are:

- `totalMs`:
  mean 38,543 ms,
  median 20,711 ms.
- `prepareMs` (the command's own preparation):
  mean 13,641 ms,
  median 7,199 ms.
- `buildMs`:
  mean 3,700 ms,
  median 1,473 ms.
- `submitMs`:
  mean 18,890 ms,
  median 9,405 ms;
  `answerWaitMs`:
  mean 18,386 ms,
  median 9,070 ms.
- `gateMs`:
  mean 1,705 ms,
  median 301 ms.
- The service's answer reports `landing.lockHoldMs`:
  mean 7,527 ms,
  median 2,567 ms,
  and
  `landing.readsMs`:
  mean 5,908 ms,
  median 2,172 ms.

The largest single phase of each slow commit is `submitMs` for 958 (53.3 %),
`prepareMs` for 736 (40.9 %),
`buildMs` for 78 (4.3 %) and `gateMs` for 27 (1.5 %).
Inside `prepareParts`,
the `index` part is the largest (mean 7,776 ms,
median 3,240 ms),
mostly its `index stat check` span (mean 7,095 ms,
median 2,687 ms);
the two `policy security/forbidden-strings` spans average 1,451 ms and 1,109 ms.
No landed commit's answer reports a sync with `waited: true`:
all 33,249 landed records have
only queued syncs with `waited: false` and `ms: 0` in the `landing.syncs` list,
so no recorded wait in these files is an fsync wait.
Split by whether an add overlaps,
slow commits with an add average 15,919 ms of `prepareMs` and
17,383 ms of `answerWaitMs`,
while slow commits without one average 11,709 ms and 19,240 ms.

### At which step of the add it fell

An add record holds only the total `ms` and `calls` of each step,
no offsets.
`add_timing_record.rs` records each step name's own time in the order names are first left,
so aligning a commit wait to a step needs the assumption that the listed steps ran in that order
with only `otherMs` outside them.
With that approximation,
for the `0.6.1-alpha.136` to `0.6.1-alpha.139` ZFS route,
slow commits whose service wait interval overlapped an add had these steps under the wait:
`zfsFill` 61,
`zfsMount` 29,
`zfsLeaveOuts` 16,
`zfsFinish` 13,
`zfsProofRetrySettle` 13,
`git checkout-index` 11,
`git ls-tree` 11,
`zfsRestore` 10,
`git check-attr` 8,
`git clean` 7,
`git diff-index` 7,
`git diff-files` 7,
`git rev-parse` 7,
`zfsPrivateIndex` 6,
and the rest
occurred once or twice.
The waits are spread over the snapshot,
clone,
mount,
fill,
checkout and finish steps;
no single step covers them.

### The two slow commits of 2026-12-24 at 00:26:40 and 00:46:03

Both are `0.6.1-alpha.139` on `refs/heads/main`,
both landed,
and both records are in the current
commit file (lines 99 and 124 in the frozen copy):

The records pretty-printed here are lines 99 and 124 of the current commit file;
fields not quoted are unchanged,
and each record's `landing.syncs` has six entries,
for
`intent-file`,
`intent-dir`,
`index-dir`,
`indexed-file`,
`indexed-dir` and `journal-dir`,
all with `waited: false` and `ms: 0`.

```json
// /home/user/Monochromatic/.git/monochromatic-git-policy-cli-commit-timing.jsonl lines 99 and 124
{
  "time": "2026-12-24T05:26:40.511Z",
  "startMillis": 1798089972600,
  "requestId": "5cc5e027-d0e7-4902-88f0-41d7dbde2e4a",
  "release": "0.6.1-alpha.139",
  "outcome": "landed",
  "totalMs": 27910,
  "routeMs": 3,
  "prepareMs": 1462,
  "buildMs": 193,
  "submitMs": 23169,
  "answerWaitMs": 23169,
  "gateMs": 3065,
  "waitingNotices": 0,
  "lockHolderKind": null,
  "landing": {
    "lockHoldMs": 22109,
    "queuedBehind": 0,
    "readsMs": 659,
    "reads": {"config": 14, "branch": 8, "parents": 0, "changed": 0,
              "content": 0, "witness": 0, "conclusion": 0, "owed": 9,
              "follow": 0}
  }
}
{
  "time": "2026-12-24T05:46:03.888Z",
  "startMillis": 1798091141643,
  "requestId": "7b94ef1f-b933-43b4-a5cf-a2f06303d9ba",
  "release": "0.6.1-alpha.139",
  "outcome": "landed",
  "totalMs": 22244,
  "routeMs": 49,
  "prepareMs": 3442,
  "buildMs": 4773,
  "submitMs": 13741,
  "answerWaitMs": 13740,
  "gateMs": 214,
  "waitingNotices": 1,
  "lockHolderKind": null,
  "landing": {
    "lockHoldMs": 9255,
    "queuedBehind": 0,
    "readsMs": 4215,
    "reads": {"config": 68, "branch": 69, "parents": 0, "changed": 0,
              "content": 0, "witness": 27, "conclusion": 0, "owed": 112,
              "follow": 9}
  }
}
```

The 00:26:40 commit started at 00:26:12.600 and ended at 00:26:40.510.
Its own preparation was 1,462 ms and its build 193 ms;
it then waited 23,169 ms for the service
answer,
of which the answer reports 22,109 ms holding the service's lock over the branch move and
index update and 659 ms in residual reads,
with no sync waited.
Its wait interval,
from start plus route,
prepare,
build and provision to plus submit,
is
approximately 00:26:14.258 to 00:26:37.427.
The add record that overlaps it (worktree add file line 320) started at 00:26:39.498 and ended at
00:27:31.435,
total 51,937 ms.
It began 2,071 ms after the commit's wait interval ended and only 1,012 ms before the commit's
record time;
its first step `git ls-files` (1,463 ms) covers that tail overlap.
No add was running during the 23,169 ms wait,
and no other landed commit overlaps this commit's
lifetime.
The add is not the reason for this commit's wait.

The 00:46:03 commit started at 00:45:41.643 and ended at 00:46:03.888.
Its own preparation was 3,442 ms,
its build 4,773 ms,
and it waited 13,740 ms for the service
answer (13,741 ms in `submitMs`),
with `landing.lockHoldMs` 9,255 ms and `landing.readsMs` 4,215 ms.
Its `waitingNotices` is 1,
the record of the service's message that the request was inside its
`git update-ref --stdin` write;
no sync waited.
No add overlaps it:
the previous add ended at 00:34:44.599 and the next started at 00:48:11.720.
Two other commits overlapped its lifetime (00:45:29.548 to 00:45:45.616,
and 00:45:44.087 to
00:46:08.448),
and the same hour has slow commits at 00:45:29,
00:45:44,
00:47:14,
00:50:52 and
00:54:35 without any add.
The add is not the reason for this commit's wait either;
the busy hour is shared by other commits.

### Positive controls and the commands behind these numbers

The phase-sum method finds the waits that are recorded:
on line 124,
whose `waitingNotices` is 1,
it reports `submitMs` 13,741 and `answerWaitMs` 13,740
out of 22,244 ms;
on line 99 it reports `submitMs` 23,169 and `answerWaitMs` 23,169 out of 27,910 ms.
The overlap method also finds a real overlap when one is present:
line 99 and add line 320 overlap by 1,012 ms and the method reports it,
while line 124 reports zero overlapping adds.
For the step-alignment arithmetic a probe at 5,000 ms from add line 320's start returns
`zfsSnapshot`,
at 12,000 ms `zfsClone`,
at 20,000 ms `zfsLeaveOuts`,
at 40,000 ms
`git checkout-index`,
and at 100 and 500 ms `git ls-files`;
the step offsets are cumulative durations of the record's own steps,
and the summed steps plus otherMs match `totalMs` within 22.48 ms on that record.

The reading was made with Python over the frozen copies;
the core computation is:

```python
# /home/user/Monochromatic/.git/monochromatic-git-policy-cli-commit-timing.jsonl
import bisect, glob, json, statistics

C = glob.glob('/home/user/Monochromatic/.git/monochromatic-git-policy-cli-commit-timing.jsonl*')
A = glob.glob('/home/user/Monochromatic/.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl*')

def load(files):
    rows = []
    for name in files:
        for line in open(name, encoding='utf-8', errors='replace'):
            if line.strip():
                rows.append(json.loads(line))
    return rows

def span(record):
    return record['startMillis'], record['startMillis'] + record['totalMs']

commits = [r for r in load(C) if r['outcome'] == 'landed']
adds = sorted((span(r)[0], span(r)[1], r) for r in load(A))
starts = [a for a, b, r in adds]
max_end = []
largest = -1
for a, b, r in adds:
    largest = max(largest, b)
    max_end.append(largest)

def overlaps(start, end):
    i = bisect.bisect_left(starts, end) - 1
    while i >= 0 and max_end[i] > start:
        if adds[i][1] > start:
            return True
        i -= 1
    return False

with_add = [r for r in commits if overlaps(*span(r))]
without = [r for r in commits if not overlaps(*span(r))]
slow = [r for r in commits if r['totalMs'] > 10000]
for label, rows in [('with', with_add), ('without', without)]:
    over = [r for r in rows if r['totalMs'] > 10000]
    print(label, len(rows), len(over),
          statistics.mean(r['answerWaitMs'] for r in rows),
          statistics.mean(r['prepareMs'] for r in rows))
print('slow', len(slow),
      statistics.mean(r['answerWaitMs'] for r in slow),
      statistics.median(r['answerWaitMs'] for r in slow))
```

The line numbers in this file are from the frozen copy;
a later read of the live files has more
lines and may have rotated the current file.

## Answer 2: what the source says the commit write and the add do

This section cites the tree of this branch,
OpenZFS tag `zfs-2.4.4` and Git tag `v2.56.1`.

### The commit service's write and the steps around it

`land_batch_body` in
`package/git-policy/cli/src/the_background_commit_helper/landing_commits/service_land_batch_body.rs:56`
runs one batch in this order:
read what the branch holds,
build the batch,
hold the index lock,
move the branch,
and finish the attempt.

- **The branch write** is `git update-ref -m <reflog> --stdin` with the transaction built by
  `reference_move_transaction`:
  `start`,
  `update <ref> <new> <old>`,
  removal of the batch's
  scratch reference,
  `prepare`,
  `commit`
  (`package/git-policy/cli/src/the_background_commit_helper/landing_commits/service_land_attempt_branch_move.rs:74`,
  `package/git-policy/cli/src/the_background_commit_helper/landing_commits/service_land_branch_move_transaction.rs:64`).
  It runs through `run_words` on the landing thread
  (`service_land_attempt_branch_move.rs:100`).
  The step is announced in the current-step record
  (`service_land_attempt_branch_move.rs:99`,
  `package/git-policy/cli/src/running_the_real_git_program/the_decisions_records_and_answer_of_one_git_step/transaction_git_step_about_to_start.rs:230`),
  which is what the client's `waitingNotices` and its inside-write sentence come from
  (`package/git-policy/cli/src/asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/service_client_wait_for_the_answer.rs:464`).
- **The index lock** is `index.lock`,
  placed by exclusive creation (a rename that does not replace,
  else a hard link) and held from `hold_the_index_lock` to the instalment of the new index
  (`package/git-policy/cli/src/the_background_commit_helper/landing_commits/service_land_take_index_lock.rs:56`,
  `package/git-policy/cli/src/waiting_your_turn_to_change_git_files/holding_the_index_lock_for_the_commit_service/putting_the_marked_file_in_place_as_the_lock.rs:66`,
  `package/git-policy/cli/src/the_background_commit_helper/landing_commits/service_land_finish_after_the_move.rs:119`).
  Its duration is the record's `landing.lockHoldMs`:
  `the.timing.hold += held.since.elapsed()`
  (`package/git-policy/cli/src/the_background_commit_helper/landing_commits/service_land_attempt_after_the_move.rs:74`).
  The hold covers the branch write and the index build and instalment,
  so a long branch write or a
  long index update both appear as `lockHoldMs`.
- **The commit's objects** come from `git fast-import` or from an already built commit;
  the import
  gets a `core.fsync` value only where the repository flushes loose objects
  (`package/git-policy/cli/src/running_the_real_git_program/reading_every_git_setting_once_and_looking_them_up/config_snapshot.rs:322`),
  and this repository sets no `core.fsync` (`git config --get core.fsync` exited 1 on
  2026-12-24).
- **The side reference** `refs/worktree/cli-git-service/<batch>` is written by the landing itself:
  lock file,
  value,
  rename
  (`package/git-policy/cli/src/the_background_commit_helper/landing_commits/side_reference_written_here.rs:347`).
  It is left to Git when `core.fsync` names the reference
  (`side_reference_written_here.rs:146`),
  which this repository does not.
- **The journal records** are `write_intent` (temporary file,
  rename,
  with flush of file and folder),
  `mark_indexed` (file flush and folder flush) and `mark_done` (rename and folder flush)
  (`package/git-policy/cli/src/the_background_commit_helper/landing_commits/service_journal.rs:208`,
  `:242`,
  `:294`).
  While a landing runs,
  `service_durable::begin` is active
  (`package/git-policy/cli/src/the_background_commit_helper/landing_commits/service_land.rs:167`),
  so `flush_file` and `flush_directory` only queue cloned handles and return
  (`package/git-policy/cli/src/waiting_your_turn_to_change_git_files/deciding_whether_a_commit_waits_for_the_disk/service_durable.rs:314`).
  `deferral.settle(published)` at `service_land.rs:221` hands the queue to the background task
  for a landing that published a commit,
  and forces the syncs only for a landing that published
  nothing (`service_durable.rs:233`).
- **The index marker** for the next batch is flushed in the background too:
  `marker_of_the_next_batch::start` uses `sync_file`,
  which calls `defer_file`
  (`package/git-policy/cli/src/waiting_your_turn_to_change_git_files/holding_the_index_lock_for_the_commit_service/marker_of_the_next_batch.rs:260`,
  `package/git-policy/cli/src/waiting_your_turn_to_change_git_files/holding_the_index_lock_for_the_commit_service/putting_the_marked_file_in_place_as_the_lock.rs:124`).
- **The installed index** is flushed by `flush_index` only when `core.fsync` names the index
  (`package/git-policy/cli/src/waiting_your_turn_to_change_git_files/deciding_whether_a_commit_waits_for_the_disk/service_durable.rs:373`,
  `package/git-policy/cli/src/waiting_your_turn_to_change_git_files/holding_the_index_lock_for_the_commit_service/holding_the_lock_after_it_is_placed.rs:304`).
  This repository does not name it;
  the configuration snapshot's default set is objects and
  derived metadata without loose objects (`config_snapshot.rs:278`,
  `package/git-policy/cli/src/running_the_real_git_program/reading_one_git_setting_the_way_git_reads_it/which_parts_git_flushes_to_disk.rs:34`)
  and `hardens_index` is false when `core.fsync` names no index.

Git's own `update-ref` writes the reference by writing a lock file and renaming it,
and it
calls `fsync_component(FSYNC_COMPONENT_REFERENCE, ...)` only when `core.fsync` names the reference
(`refs/files-backend.c:2069` in Git `v2.56.1`).
Git's default component set excludes both the reference and loose objects
(`write-or-die.h:34` in Git `v2.56.1`,
assigned at `environment.c:51`).
So on this repository `git update-ref --stdin` of the branch makes no `fsync`.
The records agree:
all 33,249 landed records have `waited: false` and `ms: 0` for every entry of
`landing.syncs`,
so no landed commit in the records waited for a flush.

What remains for the write are the locks and the filesystem's own turn:

- Git's `refs/heads/<branch>.lock` beside the branch is taken and renamed by `update-ref`
  itself.
- File and folder changes on ZFS are committed through `dmu_tx_assign(DMU_TX_WAIT)`,
  which waits
  for a new transaction group when the open one is full or over a dirty-data limit
  (`module/zfs/dmu_tx.c:1191` and `:1358` in `zfs-2.4.4`).
- `txg_quiesce` takes every `tc_open_lock` before it advances the open transaction group
  (`module/zfs/txg.c:398`),
  so a write that needs a transaction while a group is quiescing waits
  there too.

### What the add does at the steps the records put the wait on

The ZFS route runs `zfsSnapshot`,
`zfsClone`,
`zfsMount` and `zfsFill` in a loop
(`package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_proof_attempts.rs:109`).

- **`zfsSnapshot`**:
  `step_snapshot` calls `snapshot_the_checkout`
  (`package/git-policy/cli/src/extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_route_steps_snapshot_and_capture.rs:45`,
  `add_zfs.rs:194`) which sends the snapshot request through the opened ZFS device
  (`add_zfs.rs:200`).
  OpenZFS handles it in `dsl_dataset_snapshot`,
  which runs `dsl_sync_task`
  (`module/zfs/dsl_dataset.c:1991`);
  `dsl_sync_task_common` ends in `txg_wait_synced`
  (`module/zfs/dsl_synctask.c:101`).
  The snapshot therefore waits for the transaction group it was assigned to reach disk.
- **`zfsClone`**:
  `step_clone` calls `clone_the_origin` (`add_route_steps.rs:59`,
  `add_zfs.rs:236`)
  which sends the clone request (`add_zfs.rs:254`).
  OpenZFS runs `dsl_sync_task` in `dsl_dataset_clone` (`module/zfs/dsl_dataset.c:3413`),
  so the
  clone waits for its transaction group too.
  Right after the clone,
  the same step calls `record_what_the_new_clone_counts_as_written`
  (`add_route_steps.rs:111`),
  which calls `written_after_a_sync`
  (`package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_proof_untouched_clone.rs:150`).
  `written_after_a_sync` first calls `sync_pool`
  (`add_proof_untouched_clone.rs:99`,
  `add_zfs.rs:287`),
  which sends `ZFS_IOC_POOL_SYNC` with
  `force=false` (`package/zfs/request-to-openzfs-kernel-device/src/requests/read_requests.rs:167`,
  `package/zfs/request-to-openzfs-kernel-device/src/kernel_device/read_requests.rs:128`).
  OpenZFS `zfs_ioc_pool_sync` ends in `txg_wait_synced(spa_get_dsl(spa), 0)`
  (`module/zfs/zfs_ioctl.c:7306`).
  With `txg=0`,
  `txg_wait_synced_flags` waits for `tx_open_txg + TXG_DEFER_SIZE`
  (`module/zfs/txg.c:714`),
  so the add pushes the pool's open group to disk and waits for the
  sync thread to run `spa_sync` and mark it synced (`txg.c:602`,
  `:607`,
  `:704`).
  Every other writer that needs a transaction in that interval is throttled by the same open
  group and dirty-data limits described above.
- **`zfsMount`**:
  the add writes a mount request and waits for the root handler's receipt
  (`add_zfs.rs:370`);
  this is a mount and does not itself call a ZFS sync task.
- **`zfsFill`**:
  prove,
  leave outs,
  private index,
  restore,
  exchange and check
  (`package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_fill.rs:158`).
  The fresh-clone proof path calls `sync_the_folder` and then `device.sync_pool` again
  (`package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_proof_fresh_clone.rs:306`).
  The fill also writes metadata and files through `zfsLeaveOuts`,
  `git checkout-index`,
  `zfsRestore` and the conversion steps.
- **`zfsLeaveOuts`,
  `zfsFinish` and the Git steps** are ordinary file and metadata work on the
  same pool:
  removals,
  checkout writes,
  conversions and a final cleanup.
  They do not call
  `dsl_sync_task`,
  but they add dirty data to the pool whose transaction groups the commit's
  writes must join.

For ZFS's own account of a flush waiting on another operation of its pool,
the manual
`zfsprops(7)` says `sync=standard` ensures synchronous requests are written to stable storage
and devices are flushed,
while `sync=disabled` commits only periodically and ignores synchronous
demands.
The kernel source shows the wait points:
`zfs_fsync` calls `zil_commit`
(`module/os/linux/zfs/zfs_vnops.c:112` at `:120` in `zfs-2.4.4`),
which normally writes the
intent log,
and falls back to `txg_wait_synced` only when the log crashed or is suspended
(`module/zfs/zil.c:4014`,
`:4028`,
`:4062`).
The add's `ZFS_IOC_POOL_SYNC` is the stronger case:
`zfs_ioc_pool_sync` calls `txg_wait_synced` (`zfs_ioctl.c:7306`),
which waits on
`tx_sync_done_cv` until `tx_synced_txg` reaches the target (`txg.c:704`),
and the sync thread
runs `spa_sync` for each group in sequence (`txg.c:520`,
`:602`).
A write needing a transaction
meanwhile waits for the open group or for dirty space (`dmu_tx.c:1191`,
`:1358`).

## Answer 3: what would keep the commit fast, ranked

No code was changed.
The options are ranked by how directly the records and source tie them to the wait,
and each
states what it costs a power loss or an add.

### Option A: shorten the commit service's index-lock hold

Build the new index before taking `index.lock` and hold the lock only for the branch write and
the instalment,
or otherwise cut what runs inside `lockHoldMs`.

- Pros:
  directly targets the largest recorded part of a slow commit.
  Among all 1,799 slow
  commits,
  `submitMs` is the biggest phase for 958;
  the service reports `lockHoldMs` averaging
  7,527 ms (median 2,567 ms).
  The 00:26:40 commit spent 22,109 ms of its 27,910 ms holding the
  lock with only 659 ms in other reads.
  Slow commits with an add have median `lockHoldMs`
  2,660.5 ms and mean 7,846.1 ms;
  without one,
  median 2,481.5 ms and mean 7,256.9 ms. This
  option helps slow commits whether or not an add is running.
- Cons:
  the two named cases are not explained by an add;
  line 124's notice names
  `git update-ref --stdin` as the write in progress,
  and this option shortens only the index
  part unless the branch move itself is also made cheaper.
  Moving index work outside the lock
  needs the same witness and base checks under the lock,
  and a mistake there risks installing an
  index built from a stale snapshot.
- Cost to power loss:
  no change to what is durable;
  the branch move still follows the journal
  intent,
  and the index install still flushes only when `core.fsync` names it,
  which it does not
  here.
- Cost to an add:
  none.

### Option B: cut the commit command's own index stat check

The command's `prepareMs` is the biggest phase for 736 of 1,799 slow commits,
and
`index stat check` alone averages 7,095 ms (median 2,687 ms) in `prepareSpans`.

- Pros:
  addresses 40.9 % of slow commits directly and has no effect on the add's work.
  It is the largest phase for 340 of 828 slow commits with an add and 396 of 971 without.
  It can help commits that never reach a slow service wait.
- Cons:
  touches the command's own correctness:
  a stale stat entry hides a same-second edit,
  so any cache or shortcut must still check what changed.
  It leaves the service's `lockHoldMs`
  wait untouched.
- Cost to power loss:
  none;
  the index stat check reads worktree and index metadata and makes no
  durability promise.
- Cost to an add:
  none.

### Option C: remove or narrow the add's forced pool syncs

Stop the add calling `ZFS_IOC_POOL_SYNC` (`sync_pool`) after clone creation and in the
fresh-clone proof,
or replace each whole-pool sync with waiting for only the clone's own
transaction group.

- Pros:
  removes a known whole-pool `txg_wait_synced` from every add,
  which forces the pool's
  open group toward `spa_sync` while commits need their own transactions.
  Every add does it
  twice on the fresh-clone path (`add_proof_untouched_clone.rs:99`,
  `add_proof_fresh_clone.rs:306`).
  The 00:26 add spent 8,182 ms in `zfsClone`,
  where the first
  sync sits,
  and `zfsFill`,
  where the proof sync and the large writes sit,
  covered 61 of the
  approximate wait overlaps with slow commits on releases 136 to 139.
- Cons:
  the records have no waited sync,
  so the link from this pool sync to a commit's
  `lockHoldMs` is source reasoning,
  not an isolated measurement.
  Removing a sync weakens the
  `written@<snapshot>` proof:
  without a sync the value can be stale,
  so an untouched clone may
  be classified as possibly written and pay the expensive comparison,
  or a settle must be
  proved another way.
- Cost to power loss:
  none for commit durability;
  the commit already waits on no sync.
  For the
  add's proof,
  the cost is extra comparison time on some settles rather than lost data.
- Cost to an add:
  the sync is removed,
  so the add should get faster,
  but the proof may take the
  long comparison path more often.
  The net add cost needs the guest experiment below.

### Option D: run the add's fill and leave-outs at lower priority than commits

Give the add's ZFS and Git writes less I/O share while a commit is landing.

- Pros:
  attacks the shared pool's turn directly and leaves commit durability unchanged.
  It
  covers the steps that are not sync tasks (`zfsFill`,
  `zfsLeaveOuts`,
  `git checkout-index`).
- Cons:
  ZFS writeback and the sync thread run as kernel threads,
  so a process cgroup's
  `io.weight` may not reach the actual pool I/O;
  the effect is unmeasured.
  It slows every add,
  including those with no commit beside them.
- Cost to power loss:
  none.
- Cost to an add:
  longer foreground add when a commit runs beside it.

### Option E: put the repository and its worktrees on another pool or filesystem

Move `.git` and the worktrees off the shared ZFS pool,
for example to btrfs or a second pool.

- Pros:
  removes the shared-pool coupling entirely,
  including the add's clone,
  snapshot,
  checkout writes and pool syncs.
- Cons:
  a large migration;
  the ZFS worktree route and its measured timings change with it.
  The records cannot say how much the pool's turn alone costs,
  so the benefit here is not sized.
- Cost to power loss:
  none for commit durability;
  the other filesystem's sync behaviour must be
  measured separately.
- Cost to an add:
  the ZFS route's fast clone is lost or must be rebuilt for the new place.

### Option F: set `sync=disabled` on the repository dataset

- Pros:
  removes ZFS synchronous transaction waits and `zfsprops(7)` calls it the highest
  performance setting.
- Cons:
  no landed commit in the records waited for a sync at all (`landing.syncs` has
  `waited: false` everywhere),
  and the source shows the landing defers its syncs and Git's
  default does not fsync the reference.
  So this option gives up durability for no measured
  commit benefit.
- Cost to power loss:
  every synchronous write on the dataset can be lost since the last
  transaction-group commit,
  which `zfsprops(7)` describes as ignoring the synchronous demands
  of applications and as very dangerous.
  The interval is the pool's commit interval,
  not a
  bound fixed by the setting.
- Cost to an add:
  no measured change;
  a clone from the dataset still waits for its own
  snapshot and clone transaction groups.

### Ranking

Ranking:
A > B > C > D > E > F.

- A above B:
  A targets the recorded service lock hold that dominates the 53 % of slow commits
  whose biggest phase is `submitMs` and appears in the two named cases,
  while B covers only the
  41 % whose biggest phase is `prepareMs`.
  Both have no power-loss or add cost,
  but A's
  evidence is a measured phase in the record;
  B's is too,
  yet B leaves the service wait alone.
- B above C:
  B has direct measured evidence (7,095 ms mean `index stat check`) and helps both
  add and no-add slow commits.
  C is also source-visible and whole-pool,
  but its effect on the
  commit's recorded wait is inferred from ZFS's wait points rather than measured beside a
  commit,
  and it can add comparison time to an add.
- C above D:
  C removes a whole-pool sync;
  D only tries to lower the add's I/O share,
  and ZFS's
  kernel threads may sit outside the cgroup's I/O weight.
  C's add cost is a slower proof path,
  while D costs every add that runs beside a commit.
- D above E:
  D is a local scheduling change with no migration;
  E removes the coupling but is a
  large move whose benefit the records cannot size and which changes the add's route.
- E above F:
  E at least removes a real shared resource,
  while F trades away durability for a
  wait the records never show.
  F stays last because it does not answer the measured wait.

No option gives up a flush that protects a committed branch:
the records show none waited,
the
landing queues its record syncs to the background,
and Git does not fsync the reference under
the repository's unset `core.fsync`.
The only option that does give up durability is F,
and the
records give it no measured commit benefit.

### The experiments that would decide these, not run here

Only reading was allowed on this computer,
so none of these ran on the real pool.

1.  **Separate branch write from index update.**
    The service's journald answered line already
    carries `ref_ms`,
    `index_update_ms`,
    `objects_ms` and `journal_ms`,
    which the client's
    JSONL record does not.
    Replay one real commit in a careful kill-safe fixture or read that
    line in a guest to see whether the 00:26:40 `lockHoldMs` of 22,109 ms is `ref_ms` or
    `index_update_ms`.
2.  **Pool sync beside a commit,
    with a positive control.**
    In a guest with a file-backed ZFS
    pool of the same OpenZFS version,
    alternate:
    a commit alone;
    a commit during an add with
    the normal `sync_pool`;
    and a commit during a probe that calls `ZFS_IOC_POOL_SYNC` for a
    chosen duration.
    The probe is the positive control and must lengthen the commit's
    `lockHoldMs` or its waiting notice.
    If the add with the sync lengthens the commit but the
    add with the sync replaced by waiting for the clone's own group does not,
    option C is
    confirmed.
3.  **Index-lock hold,
    with a positive control.**
    In the same guest,
    plant a slowed
    `git update-index` or a held index build in the service and check that the commit's
    `lockHoldMs` and `waitingNotices` grow.
    This shows the record can see the part of the hold
    that option A would remove.

## What the index update did, measured 2026-12-24

The step was the stat walk,
not a Git command.
A landing asked the file system for the stat data of every tracked file
(53,383 in this repository) to find the entries whose files had moved,
on about twenty threads,
while it held `index.lock`.
It was measured with `strace` on a debug build of release 0.6.1-alpha.139 over a fixture of that many files:
53,382 `statx` calls on tracked files between the placement of the lock and its release,
and none of those files opened.
A disk whose caches are cold answers each of those calls from the disk,
which is why no time measured on this workstation's fixture says how long it takes.

Two things made it worse here.
The check compared the device number,
which Git does not,
and most entries of this checkout record another one than the file system reports now
(3,609 of 5,339 sampled entries of the main checkout,
5,160 of 5,339 of a linked worktree),
so each landing and each preparation also started a `git update-index --refresh`,
which wrote nothing.

Since then the walk and Git's refresh run on a copy of the index before the lock is taken,
and the lock sees only records held in memory
(`src/the_background_commit_helper/landing_commits/index_stat_refreshed_before_the_lock.rs`).
Counted under the lock for a commit of one file,
in repositories of 200 and of 1,000 tracked files:
308 opens and stats in both,
8 of them of tracked files,
all for the committed file and the folders above it,
and 192 reads of files other than an index in both
(`service_landing_index_hold`).
The committer still waits for the walk;
the commits queued behind it do not.

Under the lock there remain the copy,
the parse and the write of the index itself,
whose reads and writes grow with the size of the index file,
and the read of each committed file that proves its stat data.
The answered line and the timing record now name each part
(`index_before_lock_ms`,
`index_cleanup_ms`,
`index_copy_ms`,
`index_reset_ms`,
`index_stat_ms`,
`index_carry_ms`,
`index_install_ms`,
`index_owed_ms`),
so the next slow landing says which part it was.
Whether the slow landings of 2026-12-23 are gone is not shown until a release with this change has landed commits here.
