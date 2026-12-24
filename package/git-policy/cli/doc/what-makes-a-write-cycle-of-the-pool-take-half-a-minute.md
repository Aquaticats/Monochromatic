# What makes a write cycle of the pool take half a minute

2026-12-24T17:30:00-05:00.

Status:
unapproved and non-final.
Written by Claude,
an agent round with no owner acceptance or edits.
Done and checked:
the 204 s worktree add record,
the commit service journal of 2026-12-24T17:07 to 17:12,
a live read-only watch of the pool's transaction groups from 17:24,
the block reference table counters,
and OpenZFS tag `zfs-2.4.5`,
the module version this host reports.
Open:
the guest measurement of cloning,
plain copying and small-file removal is not run yet,
the OpenZFS source section is not complete,
and the ranked list of what the Git wrapper could do is not written.

## What a write cycle is

OpenZFS groups dirty data and metadata into a transaction group,
which its source and its statistics call a txg.
The pool opens a txg,
lets writers assign transactions to it,
quiesces it,
syncs it with `spa_sync`,
and commits it.
`/proc/spl/kstat/zfs/zpcachyos/txgs` holds the last 100 txgs
(`zfs_txg_history` is 100 in `module/zfs/spa_stats.c:42`).
The header of the file names its columns:

```text
# /proc/spl/kstat/zfs/zpcachyos/txgs, first two lines at 2026-12-24T17:29:07-05:00
txg      birth            state ndirty       nread        nwritten     reads    writes   otime        qtime        wtime        stime
968050   419509465356137  C     195311104    21590016     85155840     2894     1356     2264552465   20360        3980         254423865
```

State `C` is `TXG_STATE_COMMITTED`;
`stime` is the time from wait-for-sync to synced,
which is the time `spa_sync` ran
(`module/zfs/spa_stats.c:207` to `:247`).
A snapshot or clone request runs `dsl_sync_task`,
whose common end calls `txg_wait_synced`
(`module/zfs/dsl_synctask.c:101`);
the snapshot calls it at `module/zfs/dsl_dataset.c:1991`
and the clone at `module/zfs/dsl_dataset.c:3413`.
So a snapshot or clone request waits for its txg to finish its write cycle.

## The add of 17:08:48 and the service beside it

The worktree add that took 204 s is one line of the add timing file.
Its steps and work over one second are:

```sh
# /home/user/Monochromatic/.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl
jq --raw-output 'select(.startMillis == 1798150128057)
  | "time \(.time) totalMs \(.totalMs) release \(.release)",
    ((.steps + .work) | to_entries[] | select(.value.ms > 1000)
     | "\(.key) \(.value.ms) ms, \(.value.calls) calls")' \
  /home/user/Monochromatic/.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl
```

```text
# output of the jq command above, 2026-12-24T17:29
time 2026-12-24T22:12:11.617Z totalMs 203559.921 release 0.6.1-alpha.142
git ls-files 36596.001 ms, 7 calls
git check-ignore 7766.327 ms, 1 calls
git status 3265.108 ms, 1 calls
zfsPreflight 11170.552 ms, 1 calls
zfsRegistration 2053.351 ms, 1 calls
zfsSnapshot 56682.400 ms, 1 calls
zfsClone 47123.664 ms, 1 calls
zfsMount 10066.028 ms, 1 calls
zfsProof 2019.920 ms, 1 calls
zfsLeaveOuts 15603.533 ms, 1 calls
git checkout-index 7471.057 ms, 1 calls
zfsFinish 1157.654 ms, 1 calls
untrackedScan 7775.812 ms, 1 calls
cargoMetadataWorktree 15844.237 ms, 86 calls
cargoMetadataSource 13485.422 ms, 80 calls
cargoRepairWorkspace 14174.217 ms, 80 calls
repairCargo 1163.072 ms, 1 calls
```

`zfsSnapshot` and `zfsClone` are the two steps that each call `dsl_sync_task`
and wait for a txg.
The commit service beside the add spent its housekeeping time and had prewarm items queued:

```sh
# user journal, 2026-12-24T17:07:00 to 17:12:30
journalctl --user --no-hostname --output=short-iso-precise \
  --since '2026-12-24T17:07:00' --until '2026-12-24T17:12:30' --lines 20000 \
  | rg 'housekeeping items|subvolume .* could not be deleted|package state .* relinked' \
  | cut --characters=1-240
```

```text
# output of the journalctl command above
2026-12-24T17:07:10.690368-05:00 monochromatic-git-policy-cli-service[3381687]: the round leaves 4 housekeeping items of /home/user/Monochromatic/.git for a later round, because it spent 70965 ms of its 30000 ms on housekeeping: maintenance-22c032a29fbdfaa0af0cf4fc98e7c48641c65cf3, maintenance-9425d0566a4dbcf4699b454ec1f193ea3d205412, landed-sweep-e19a8f967f3e6a2776afab1e97a2d759536ef25e3e7e96818b
2026-12-24T17:08:45.456303-05:00 monochromatic-git-policy-cli-service[3381687]: the round leaves 4 housekeeping items of /home/user/Monochromatic/.git for a later round, because it spent 94765 ms of its 30000 ms on housekeeping: prewarm-8f32de69232ef51902042ccef87e0692331f6c34, prewarm-466923dd94b3a41135e397620ac54a1c84a97767, prewarm-0c9b07bdc8b07598a0f82882ee602653910ce2c1, subvolume-delete-1a1f
2026-12-24T17:11:26.256655-05:00 monochromatic-git-policy-cli-service[3381687]: the round leaves 1 housekeeping items of /home/user/Monochromatic/.git for a later round, because it spent 160799 ms of its 30000 ms on housekeeping: subvolume-delete-1a1f49c1ff35418f77b2a6f0bda2f31a403050b48170852af284e3cee31fd686-684b370563480d8b at_ms=1798150286256
2026-12-24T17:11:45.454270-05:00 monochromatic-git-policy-cli-service[3381687]: the subvolume /home/user/Monochromatic/.claude/worktrees/ci-every-workflow-follows-the-repository-rules could not be deleted: the worktree was left in place, and the next command of this repository names it: the branch refs/heads/fix/ci-every-workflow-follows-the-repository-rules no longer has the same tip merged into 
2026-12-24T17:12:17.435606-05:00 monochromatic-git-policy-cli-service[3381687]: the package state of /home/user/Monochromatic/.claude/worktrees/perf-git-policy-cli-a-restarted-add-reads-change-times-side-by-side was relinked relink_ms=6893 at_ms=1798150337435
```

The round that ended at 17:11:26 spent 160,799 ms on housekeeping
and had the three prewarm items before it.
What a prewarm item does is copy a source build directory into the new worktree's
build directory,
file by file,
through `copy_file_exclusive` (`worktree_copy_stage_file_copying.rs:129`),
which asks the filesystem to clone the file's blocks with `FICLONE`
(`worktree_copy_stage_file_copying.rs:83`)
when the filesystem allows it,
and `cargo clean` removes the worktree's own crates from the staging copy afterward
(`package_repair_prewarm_job_filling.rs:316`).

## What counts as written and what costs time

A block clone gives the destination file a block pointer to the source's existing block.
`dmu_brt_clone` holds the destination buffers and calls `brt_pending_add` for each
non-hole,
non-embedded block (`module/zfs/dmu.c:2756` onward).
Holding the destination buffers calls `dmu_buf_hold_array`,
which calls
`zfs_racct_write`
(`module/zfs/dmu.c:597`),
and on Linux that calls `task_io_account_write`
(`module/os/linux/zfs/zfs_racct.c:41`).
So a process's `/proc/<pid>/io` `write_bytes` counts cloned logical bytes,
not bytes the drive received.
The service at 17:29:07 had:

```sh
# /proc/3381687/io at 2026-12-24T17:29:07-05:00
awk '/^(rchar|wchar|syscr|syscw|read_bytes|write_bytes)/' /proc/3381687/io
```

```text
# output of the awk command above
rchar: 194571711202
wchar: 3722613432
syscr: 30818831
syscw: 1372730
read_bytes: 45846833664
write_bytes: 3546011071211
```

The block reference table has counters of its own in `/proc/spl/kstat/zfs/brtstats`:

```text
# cat /proc/spl/kstat/zfs/brtstats at 2026-12-24T17:28:51-05:00
name                            type data
addref_entry_not_on_disk        4    87531870
addref_entry_on_disk            4    179177125
decref_entry_in_memory          4    52856215
decref_entry_loaded_from_disk   4    408728078
decref_entry_not_in_memory      4    571230159
decref_entry_read_lost_race     4    27831
decref_entry_still_referenced   4    278460612
decref_free_data_later          4    181236802
decref_free_data_now            4    1914710
decref_no_entry                 4    162474250
```

## The live watch, 2026-12-24T17:24 onward

The watch listed every committed txg from `/proc/spl/kstat/zfs/zpcachyos/txgs`
and kept the cycles whose `stime` was at least 3 s,
with the processes whose `/proc/<pid>/io` counters grew during that cycle
and the deltas of `/proc/spl/kstat/zfs/brtstats`.
The two slow cycles already seen by this watch are:

```text
# live-pool-watch.txt lines for txg 968078 and 968079, wrapped excerpt
CYCLE txg=968078 start=17:25:11 end=17:26:17 otime_ms=26788.2 qtime_ms=0.0
  wtime_ms=0.3 stime_ms=38720.3 ndirty_mib=2161.3 nread_mib=4680.6
  nwritten_mib=1544.7 reads=474830 writes=87302
  BRT_DELTA addref_entry_not_on_disk=142965 addref_entry_on_disk=841791
  decref_entry_loaded_from_disk=125306 decref_entry_not_in_memory=126388
  decref_free_data_later=125307 decref_no_entry=1077
  TOP pid=3381687 comm=monochromatic-g d_write_bytes=26707241839
CYCLE txg=968079 start=17:25:38 end=17:26:29 otime_ms=38720.8 qtime_ms=0.0
  wtime_ms=0.0 stime_ms=12133.5 ndirty_mib=1346.0 nread_mib=379.7
  nwritten_mib=1422.1 reads=88485 writes=32969
  BRT_DELTA addref_entry_not_on_disk=8298 addref_entry_on_disk=444335
  decref_entry_loaded_from_disk=398449 decref_entry_not_in_memory=401484
  decref_free_data_later=398449 decref_no_entry=3035
  TOP pid=3381687 comm=monochromatic-g d_write_bytes=9567139645
```

The watch is still running;
this section is to be completed with its whole window.

## What the OpenZFS source says

This section is to be completed with file and line citations for
`brt_pending_apply`,
`brt_sync`,
`brt_entry_decref` and `zio_brt_free`.

## The guest measurement

This section is to be completed from the guest of the
`cachyos-7.3.5-1-zfs-2.4.4` template that was created at
2026-12-24T17:28:33-05:00 and reports kernel `7.3.5-1-cachyos`
and OpenZFS `2.4.4-1`.

## What the Git wrapper could do, ranked

This section is to be completed.
