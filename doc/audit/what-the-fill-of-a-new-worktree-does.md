# What the fill of a new worktree does

Unapproved and non-final.
Written by Claude on 2027-01-01T09:32:37-05:00.
Decided by none.
Owner acceptance,
rejection or edit:
none.
Checked by Claude with the requests,
source lines and command named here.
Read on branch `perf/git-policy-cli-the-log-says-what-the-fill-of-a-new-worktree-does` at commit `4ae7bc6e3fa`:
the fill's order,
the timing steps it enters,
and the real add timing log.
No program change was made on this page.
The fill's recording change is in the same branch,
and no ZFS command ran on this computer.

## The answer in plain words

Every `git worktree add` that makes a ZFS clone appends one JSON line to
`<common-git-dir>/monochromatic-git-policy-cli-worktree-add-timing.jsonl`.
In that line `steps.zfsFill` is the time no nested step of the fill covered,
not the fill's whole time.
The fill covers the capture read,
the proof or the package leave-out question,
the leave-outs,
the fill records,
the private index,
the restore beside the conversion fence,
the conversions,
the write check,
and the exchange.
The recording change names each part that was untimed before,
and a part that runs on several threads is one step from the first start to the last end.

The log line of release `0.6.1-alpha.160` was read with this command on the main checkout's record file
(`.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl`):

```sh
# repository root: read only the alpha.160 ZFS lines
jq -s '[.[] | select(.release=="0.6.1-alpha.160" and .steps.zfsFill)]
  | {lines: length,
     zfsFillOwnSumMs: (map(.steps.zfsFill.ms) | add),
     zfsLeaveOutsSumMs: (map(.steps.zfsLeaveOuts.ms) | add),
     zfsRestoreSumMs: (map(.steps.zfsRestore.ms) | add)}' \
  .git/monochromatic-git-policy-cli-worktree-add-timing.jsonl
```

Its answer was:

```text
# .git/monochromatic-git-policy-cli-worktree-add-timing.jsonl at 2027-01-01T09:32-05:00
{"lines":64,"zfsFillOwnSumMs":1729459.955,"zfsLeaveOutsSumMs":551379.29,"zfsRestoreSumMs":324195.233}
```

That number is the sum of the `zfsFill` fields themselves,
after the recorder took out the nested steps.
The record file grows while adds run,
so a later read has more lines.
The steps the fill enters before this change leave the package leave-out question,
the record flushes,
the private index write and the exchange tail inside that remainder.
No line of the log alone measured which of those spent the seconds;
the new step names let a guest add show it.
No cause is named here:
a cause is named only when a measurement shows it.

## The fill's steps in order, and what contains what

The runner enters `zfsFill` around `step_fill`
(`package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_proof_attempts.rs:202`),
and `step_fill` calls the fill
(`package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_route_steps.rs:141` to `:212`).
Everything in the rows below lies inside `zfsFill`,
and the recorder takes every contained step out of the outer step's own time
(`package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/recording_where_worktree_add_spent_its_time/add_timing_record.rs:131` to `:144`,
`:354` to `:372`).
No part is counted twice against `zfsFill`.
Wrapper source names without a folder stand under `package/git-policy/cli/src/`.
The fill files stand under
`package/git-policy/cli/src/the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/`,
the leave-out and restore files under
`package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/`,
`worktree_copy_chromapm_question.rs` under
`package/git-policy/cli/src/extra_working_folders_for_one_project/copying_ignored_files_into_a_stage/`,
the clone administration files under
`package/git-policy/cli/src/making_and_mounting_a_worktree_clone/making_a_clone_of_a_worktree_with_zfs/`,
and `add_fill_check.rs` under
`package/git-policy/cli/src/extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/`.

- `zfsReadCapture` lies inside `zfsFill` and reads the capture record
  (`add_route_steps.rs:157`).
- `zfsProofBesidePackageLeaveOuts` lies inside `zfsFill` only when the capture came from the live checkout,
  and wraps the proof on the calling thread beside the chromapm question on another thread,
  from the first start to the last end
  (`add_fill.rs:195` to `:213`).
- `zfsPackageLeaveOuts`
  lies inside `zfsFill` and is the chromapm question on the calling thread when no proof ran beside it
  (`add_fill_leave_outs.rs:109` to `:119`).
- `zfsLeaveOuts` lies inside `zfsFill` and sets the clone's leave-outs aside
  (`add_fill_leave_outs.rs:120` to `:123`).
- `zfsFillTreeDigest` lies inside `zfsFill` only for a capture from the live checkout,
  around the copied Git digest before the fill,
  the leave-out record with a tree digest,
  and the restore record with a tree digest
  (`add_fill.rs:254` to `:263`,
  `add_fill_leave_outs.rs:135` to `:146`,
  `add_fill.rs:331` to `:342`).
- `zfsFillRecords` lies inside `zfsFill`,
  around the proof marker,
  the leave-out record,
  the clean-removes record,
  the restore record,
  and the final binding record after the fill
  (`add_fill.rs:234` to `:237`,
  `add_fill_leave_outs.rs:124` to `:134`,
  `add_fill_restore.rs:129` to `:139`,
  `add_fill_restore.rs:245` to `:257`,
  `add_route_steps.rs:206` to `:209`).
- `zfsPrivateIndex` lies inside `zfsFill`,
  around the in-memory rewrite of the captured index bytes
  (`add_fill.rs:303` to `:306`).
- `zfsPrivateIndexWrite` lies inside `zfsFill`,
  around the write and flush of `index.pending`
  (`add_fill.rs:321` to `:324`).
- `zfsRestoreBesideConversionFence` lies inside `zfsFill`,
  wraps the restore on the calling thread beside the conversion fence read on another thread,
  and spans the first start to the last end
  (`add_fill_restore.rs:215` to `:225`).
- `zfsCleanList` lies inside `zfsRestoreBesideConversionFence` and `zfsFill`,
  and holds the stage's untracked listing and status run
  (`add_fill_restore.rs:125` to `:128`).
- `zfsRestore` lies inside `zfsRestoreBesideConversionFence` and `zfsFill`,
  and holds the writer set-aside and the reset
  (`add_fill_restore.rs:145` to `:165`).
  `git clean` is a nested Git step inside `zfsRestore`,
  recorded by the Git runner's own `begin_step`
  (`package/git-policy/cli/src/running_the_real_git_program/the_word_a_typed_line_names_and_running_git_for_it/transaction_git.rs:101`
  and `worktree_dirty_restore.rs:325` to `:366`),
  so it is not beside `zfsFill`.
- `zfsConversions` lies inside `zfsFill` and writes the converted paths
  (`add_fill_restore.rs:231` to `:240`).
- `zfsCheckWrites` lies inside `zfsFill` and checks the written paths
  (`add_fill_restore.rs:241` to `:244`).
- `zfsExchange` lies inside `zfsFill` and holds its preparation,
  the private index publication,
  the pointer exchange,
  the result check,
  and the removal of the proof records
  (`add_fill.rs:345` to `:348`,
  `:361` to `:364`,
  `:367` to `:370`,
  `:373`,
  `:377` to `:380`).

An older line keeps its own names:
`schemaVersion` is unchanged,
a reader that sums the names it knows still works,
and a new line has the richer set of steps.

## What runs side by side

- In an add whose capture came from the live checkout,
  the proof and the package leave-out question run beside each other
  (`add_fill.rs:196` to `:212`).
  They are recorded as one step,
  `zfsProofBesidePackageLeaveOuts`,
  from the first start to the last end,
  and not as two overlapping steps that would add up past their wall time.
- In a snapshot-order add,
  the package leave-out question runs on the calling thread as `zfsPackageLeaveOuts`
  (`add_fill_leave_outs.rs:111` to `:118`),
  with no proof beside it.
- In the restore,
  the conversion fence read runs on another thread beside the restore
  (`add_fill_restore.rs:216` to `:224`).
  They are recorded as one step,
  `zfsRestoreBesideConversionFence`,
  from the first start to the last end.
  The nested `zfsCleanList` and `zfsRestore` steps and the Git steps stay inside that span,
  and the recorder subtracts them from its own time.
- Inside `zfsCleanList`,
  the untracked listing and the status run are two tasks of the process runtime,
  joined together
  (`worktree_dirty_restore_stage_git_questions.rs:439` to `:450`).
  `zfsCleanList` is the span from the first start to the last end,
  and the Git steps inside it keep their own names.
- Inside `zfsLeaveOuts`,
  the walk lists folders on several threads
  (`worktree_trash_leave_out_walk.rs:422`),
  and `notes.leaveOutWalkMs` is the time around that walk from its first start to its last end
  (`worktree_trash.rs:272` to `:280`).
  The moves follow on the calling thread,
  and `notes.leaveOutMoveMs` times them
  (`worktree_trash.rs:355` to `:358`).

## Which parts wait for the disk

None of the fill's parts sends a ZFS request that ends in `dsl_sync_task` or `txg_wait_synced`.
Every part that writes files joins the pool's open transaction group,
and waits for a committed group only when that group is full or over its dirty limit,
or while a group quiesces
(`doc/audit/how-many-write-rounds-of-the-pool-a-worktree-add-waits-for.md`,
the OpenZFS lines for `dmu_tx.c` and `txg.c`).
The flushes wait on the intent log,
not on a finished transaction group,
under a healthy log
(`doc/audit/how-many-write-rounds-of-the-pool-a-worktree-add-waits-for.md`,
the `zfs_fsync` and `zil_commit` lines).

The parts that wait on storage are:

- `zfsReadCapture` reads and parses the capture record,
  so it waits on the file read.
- `zfsProofBesidePackageLeaveOuts` reads the capture's paths and the clone's entries,
  and `zfsPackageLeaveOuts` waits on a `chromapm leaves-out` process that reads folders and manifests.
- `zfsLeaveOuts` reads every folder of the clone in its walk,
  writes one trash manifest,
  and renames the left-out folders,
  so its walk waits on directory reads and its moves on directory metadata writes.
- `zfsFillTreeDigest` hashes the tree from directory reads and metadata,
  and writes a record file.
- `zfsFillRecords` writes and flushes each record file and its folder.
- `zfsPrivateIndex` reads and rewrites the captured index in memory,
  and `zfsPrivateIndexWrite` writes the private index and calls `fsync` on it
  (`add_index.rs:131` to `:140`).
- `zfsRestoreBesideConversionFence` waits for both sides:
  the fence read asks Git's attributes and tree,
  and the restore lists paths,
  runs `git clean --force -d`,
  rewrites the index and tree with `git read-tree --reset -u` when needed,
  and runs its untracked and tracked proof
  (`worktree_dirty_restore.rs:325` to `:366`).
  Its `fsync` calls are on the diff record's own writes,
  not on ZFS sync requests.
- `zfsCleanList` runs the two stage listings,
  which read folders and the index.
- `zfsConversions` reads attributes and tree sizes,
  rewrites part of the private index,
  and writes converted paths through Git's checkout-index
  (`add_fill_conversion_write.rs:132` to `:194`).
- `zfsCheckWrites` reads the two index files and stats every written path
  (`add_fill_post_restore_check.rs:80` to `:125`).
- `zfsExchange` flushes the pointer entry,
  the trash manifest,
  the administration folder,
  the clone root and the trash,
  and checks the result against the file system
  (`add_exchange_preparation.rs:97`,
  `add_exchange.rs:205` to `:214`,
  `add_index.rs:155` to `:183`).

The fsync waits are `zfsFillRecords` and `zfsPrivateIndexWrite`.
The fill's ZFS sync wait is none:
the committed transaction groups the add waits for belong to the snapshot,
the clone and the property requests before the fill
(`doc/audit/how-many-write-rounds-of-the-pool-a-worktree-add-waits-for.md`).

## One row for each part

Each part is a row with its lines,
what it asks of the disk,
and,
as a suggestion only,
what could be left out,
done beside something else,
or handed to the service.
No suggestion here was done in this task.

### `zfsReadCapture`

- Lines:
  `add_route_steps.rs:157`;
  `add_capture_store.rs:164`.
- Disk:
  opens and reads the capture record under the wrapper's record home,
  and parses it in memory.
- Suggestion:
  read it beside the mount request once the slot's clone exists;
  the fill needs its pointer and entries before it can prove or fill.

### `zfsProofBesidePackageLeaveOuts`

- Lines:
  `add_fill.rs:195` to `:213`;
  `add_fill_leave_outs.rs:59` to `:63`;
  `worktree_copy_chromapm_question.rs:66` to `:194`.
- Disk:
  the proof reads the copied index and every captured path of the clone;
  the question runs `chromapm leaves-out` over the clone and its tracked Cargo files.
- Suggestion:
  only the older live-checkout order reaches this pair.
  A snapshot-order add skips it;
  the question could be answered by the service or recycled from the snapshot,
  as the leave-out planning page proposes.

### `zfsPackageLeaveOuts`

- Lines:
  `add_fill_leave_outs.rs:109` to `:119`;
  `worktree_copy_chromapm_question.rs:66` to `:194`.
- Disk:
  `chromapm leaves-out --folder <clone> --tracked-paths <file> --whole-build-folders`
  reads the clone's folders and tracked manifests and locks;
  it writes the tracked-paths file.
- Suggestion:
  ask it before the fill or hand it to the service,
  or overlap it with the clone mount and private index work,
  since it only reads the clone and the source's index;
  its answer is needed by `zfsLeaveOuts`.

### `zfsLeaveOuts`

- Lines:
  `add_fill_leave_outs.rs:120` to `:123`;
  `worktree_trash.rs:196` to `:410`.
- Disk:
  the walk lists directories and stats entries on several threads;
  the moves rename directories and rewrite the clone's manifest;
  notes `leaveOutWalkMs` and `leaveOutMoveMs` time each half.
- Suggestion:
  the walk could be prepared by the service or checked from a kept list,
  as the leave-out planning page measures;
  the moves must stay before the restore and the exchange.

### `zfsFillTreeDigest`

- Lines:
  `add_fill.rs:254` to `:263`,
  `add_fill_leave_outs.rs:135` to `:146`,
  `add_fill.rs:331` to `:342`;
  `add_proof_tree.rs:305` to `:355`.
- Disk:
  walks the clone's tree and reads its metadata for the rollback record;
  writes the fill tree record.
- Suggestion:
  this is the live-checkout order only.
  The snapshot order records the origin snapshot proof instead,
  which `add_proof_attempts` already uses in new adds;
  no further change is suggested for the snapshot order.

### `zfsFillRecords`

- Lines:
  `add_fill.rs:234` to `:237`,
  `add_fill_leave_outs.rs:124` to `:134`,
  `add_fill_restore.rs:129` to `:139`,
  `add_fill_restore.rs:245` to `:257`,
  `add_route_steps.rs:206` to `:209`.
- Disk:
  writes each record file and flushes the file and its folder with `sync_all` or `fsync`;
  the records are the proof marker,
  the leave-out record,
  the clean-removes record,
  the restore record and the final binding record.
- Suggestion:
  keep the records for resume and rollback;
  where two writes publish independent records,
  one folder flush could carry both,
  but no change is made here.

### `zfsPrivateIndex`

- Lines:
  `add_fill.rs:303` to `:306`;
  `add_index.rs:89` to `:115`.
- Disk:
  reads the seed in memory and rewrites the index bytes,
  with no file opened.
- Suggestion:
  it can run beside `zfsLeaveOuts`,
  as the alpha-143 audit noted;
  the fill waits for both before the restore.

### `zfsPrivateIndexWrite`

- Lines:
  `add_fill.rs:321` to `:324`;
  `add_index.rs:118` to `:141`.
- Disk:
  creates `index.pending`,
  writes the bytes and calls `sync_all`.
- Suggestion:
  keep the flush before the restore;
  the `index.pending` write could be held open until the restore's first use,
  but the fill still waits on the flush before publishing.

### `zfsRestoreBesideConversionFence`

- Lines:
  `add_fill_restore.rs:215` to `:225`;
  `add_fill_restore.rs:100` to `:167`.
- Disk:
  waits for the restore's listings,
  renames,
  `git clean`,
  `git read-tree`,
  and the asked proof,
  beside the fence's Git attribute and tree reads.
- Suggestion:
  keep the restore before the exchange and keep the fence beside it;
  the conversion fence could be prefetched once the source is proven,
  as the alpha-143 audit suggests.

### `zfsCleanList`

- Lines:
  `add_fill_restore.rs:125` to `:128`;
  `worktree_dirty_restore_stage_git_questions.rs:408` to `:450`.
- Disk:
  runs the untracked listing and the status run,
  each reading the clone's folders and index;
  it is a nested step of the restore pair.
- Suggestion:
  the two listings are already joined;
  the status alone answers the ignored paths and tracked proof,
  while the clean list needs its own untracked names.

### `zfsRestore`

- Lines:
  `add_fill_restore.rs:145` to `:165`;
  `add_fill_keep_the_writers_files.rs:211` to `:216`;
  `worktree_dirty_restore.rs:269` to `:366`.
- Disk:
  stats listed paths,
  renames the writers' files to trash,
  runs `git clean --force -d`,
  may run `git read-tree --reset -u`,
  and runs the untracked and tracked proof.
  `git clean` and the other Git runs are nested steps with their own names.
- Suggestion:
  keep the reset and clean before the exchange;
  the writer set-aside walk repeats the frozen proof's tracked walk for the snapshot order,
  as the walk audit notes,
  and could be narrowed to the paths whose facts differ.

### `zfsConversions`

- Lines:
  `add_fill_restore.rs:231` to `:240`;
  `add_fill_conversion_write.rs:132` to `:194`.
- Disk:
  reads the cloned paths' attributes and recorded sizes,
  reads the LFS-sized files as needed,
  rewrites zeroed index entries with `git update-index`,
  and writes converted paths with `git checkout-index`.
- Suggestion:
  keep it before the exchange when Git has conversion rules;
  a source with no converted path already returns without a Git write.

### `zfsCheckWrites`

- Lines:
  `add_fill_restore.rs:241` to `:244`;
  `add_fill_post_restore_check.rs:80` to `:125`.
- Disk:
  reads the copied and private index files and stats every written path.
- Suggestion:
  keep the check before the exchange;
  it is the proof that another session did not change a path Git wrote.

### `zfsExchange`

- Lines:
  `add_fill.rs:345` to `:348`,
  `add_fill.rs:361` to `:364`,
  `add_fill.rs:367` to `:370`,
  `add_fill.rs:373`,
  `add_fill.rs:377` to `:380`;
  `add_exchange_preparation.rs:97`,
  `add_index.rs:155` to `:183`,
  `add_exchange.rs:93` to `:216`,
  `package/git-policy/cli/src/extra_working_folders_for_one_project/what_one_zfs_add_asks_the_pool_proves_and_writes_down/add_fill_check.rs:36`.
- Disk:
  writes and flushes the pointer entry and trash manifest,
  publishes the index with one rename and flushes the administration folder,
  swaps `.git` with one `renameat2(RENAME_EXCHANGE)`,
  flushes the clone root and trash,
  checks the result,
  and removes the proof records.
- Suggestion:
  keep the exchange and result check before the answer;
  the record flushes could share one folder flush where durability allows,
  and the final binding record is already its own `zfsFillRecords` entry.

## What the guest test checks

`the_fill_timing_record_names_its_parts_and_leaves_a_small_rest` in
`package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_zfs_add_guest_tests.rs`
makes one fresh snapshot add in the guest,
reads the add's timing line,
requires every fill part this page names that a fresh add enters,
and checks that the sum of those parts fits in the fill with the untimed rest within
the larger of five percent of the parts or 250 ms.
The guest suite runs it through the `asRoot` list in
`package/zfs/request-to-openzfs-kernel-device/e2e/fixture.run-the-zfs-worktree-add-tests.ts`;
the session starts that guest run.
