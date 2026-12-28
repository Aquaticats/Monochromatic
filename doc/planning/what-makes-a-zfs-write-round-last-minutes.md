# What makes a ZFS write round last minutes

2026-12-28T11:50:00-05:00.

Status:
unapproved and non-final.
Written by Claude on 2026-12-28 from this computer's kernel record,
its journals,
the OpenZFS 2.4.5 source,
and one rented ZFS guest run.
No owner acceptance is cited.
Done:
the record of the long write rounds (txg syncs) on `zpcachyos`,
the OpenZFS 2.4.5 code paths that do the work inside a round,
and a rented-guest measurement of cloning,
unlinking,
destroying,
and two bounds.
Open:
the per-round block reference table counters before 11:24 were not recorded,
and the guest differs from this computer in pool size,
ARC size and load.

## Symptoms and the record

Between 11:12 and 11:23 local time (-05:00) on 2026-12-28,
the pool `zpcachyos` (OpenZFS 2.4.5,
one pool,
3 vCPUs on the host) completed
98 rounds in the last 100 rows of its `txgs` kstat record.
84 of them synced in 5 s or less (median 0.24 s,
maximum 4.59 s);
14 synced longer than 5 s,
and two took 106.3 s and 150.9 s.

Every long round is listed here as `txg start-end sync s dirty MB read MB written MB reads writes`,
with the times converted from the record's birth nanoseconds to local time (-05:00):

- `1072544` 11:12:31-11:12:51,
  16.4 s,
  dirty 32,
  read 1,634 MB,
  written 587 MB,
  279,759 reads,
  27,210 writes.
- `1072545` 11:12:35-11:12:56,
  5.1 s,
  dirty 281,
  read 359 MB,
  written 375 MB,
  66,126 reads,
  10,540 writes.
- `1072568` 11:14:03-11:14:19,
  11.2 s,
  dirty 448,
  read 1,530 MB,
  written 312 MB,
  190,287 reads,
  8,521 writes.
- `1072569` 11:14:08-11:14:30,
  11.0 s,
  dirty 857,
  read 1,192 MB,
  written 469 MB,
  170,861 reads,
  17,901 writes.
- `1072581` 11:14:41-11:14:55,
  8.7 s,
  dirty 107,
  read 1,109 MB,
  written 236 MB,
  139,180 reads,
  13,935 writes.
- `1072587` 11:15:09-11:15:25,
  13.8 s,
  dirty 1,203,
  read 2,115 MB,
  written 583 MB,
  232,423 reads,
  41,950 writes.
- `1072590` 11:15:30-11:15:41,
  8.0 s,
  dirty 60,
  read 1,347 MB,
  written 92 MB,
  124,843 reads,
  4,782 writes.
- `1072591` 11:15:33-11:15:52,
  11.2 s,
  dirty 247,
  read 1,965 MB,
  written 211 MB,
  188,132 reads,
  10,496 writes.
- `1072592` 11:15:41-11:16:06,
  14.0 s,
  dirty 257,
  read 2,231 MB,
  written 224 MB,
  245,595 reads,
  7,537 writes.
- `1072593` 11:15:52-11:16:14,
  8.0 s,
  dirty 89,
  read 1,011 MB,
  written 95 MB,
  108,503 reads,
  7,741 writes.
- `1072594` 11:16:06-11:16:26,
  11.9 s,
  dirty 66,
  read 1,844 MB,
  written 181 MB,
  163,205 reads,
  7,430 writes.
- `1072595` 11:16:14-11:16:54,
  28.2 s,
  dirty 205,
  read 6,932 MB,
  written 252 MB,
  380,566 reads,
  14,133 writes.
- `1072596` 11:16:26-11:18:41,
  106.3 s,
  dirty 781,
  read 18,238 MB,
  written 666 MB,
  1,428,537 reads,
  53,820 writes.
- `1072597` 11:16:54-11:21:12,
  150.9 s,
  dirty 1,892,
  read 35,663 MB,
  written 1,380 MB,
  1,631,914 reads,
  55,979 writes.

What rises in every long round is read work:
the smallest long round read 359 MB in 66,126 reads,
and every round of 8 s or more read at least 1,011 MB in at least 108,503 reads.
The 84 rounds at or under 5 s had a median of 24 MB and 2,814 reads,
and a maximum read of 1,544 MB.
Written bytes alone did not track sync time:
`1072590` wrote 92 MB and took 8.0 s,
while `1072608` wrote 773 MB and took 1.84 s.
`qtime` and `wtime` stayed at or below 41 ms and 1 ms in every long round,
so the time is inside `stime`,
not waiting for quiesce or a txg waiter.
The `open` time of a round often copies the previous round's sync time
(`1072596` opened for 28.2 s with `1072595`'s 28.2 s sync,
and `1072597` opened for 106.3 s with `1072596`'s 106.3 s sync);
it is waiting for the previous round,
not the round's own cause.

## What the programs did in those minutes

The journals place every long round beside at least one of these operations:

- The commit service filled the Cargo build folder of
  `fix-container-limit-core-the-split-zfs-check-files-are-in-the-list-of-container-starts`.
  Its line at 11:22:24 reports `entries=110179 bytes=11540522235 waited_ms=13209 worked_ms=450963`.
  With 450.963 s of work and 13.209 s of wait ending at 11:22:24,
  that fill began about 11:14:40,
  during `1072581` (11:14:41).
- `git worktree add` recorded at 11:14:34 took 399 s (ended about 11:21:13),
  with `zfsOriginSnapshotUnmount` 257 s,
  `zfsExchange` 33 s,
  `git ls-files` 33 s,
  `zfsRestore` 26 s,
  `zfsLeaveOuts` 16 s and `git clean` 7 s.
  It overlaps `1072581` through `1072597`,
  and its end at 11:21:13 is one second after `1072597` ended.
- `git worktree add` recorded at 11:16:58 took 285 s (ended about 11:21:43),
  with `zfsSnapshot` 202 s,
  `zfsPreflight` 28 s,
  `git check-ignore` 18 s,
  `zfsLeaveOuts` 10 s and `zfsFinish` 9 s.
  Its snapshot wait overlaps `1072596` and `1072597`.
- A plain-copy add recorded at 11:14:48 took 589 s,
  of which `copyIgnored` took 545 s;
  it overlaps `1072581` through `1072597`.
- `cargo-shadow-lean` removed build folders in four runs:
  started 11:11:57,
  set aside 90 folders at 11:12:16,
  logged removals at 11:12:26,
  and reported `removed 90 (7.02 GiB)` at 11:12:43,
  beside `1072544` and `1072545`;
  ran 11:13:44 to 11:14:53 and removed 9,
  beside `1072568`,
  `1072569` and `1072581`;
  ran 11:15:54 to 11:19:50 and removed 16 (6.31 GiB),
  beside `1072592` through `1072597`;
  and ran from 11:21:12 to 11:22:24 and removed 91 (6.07 GiB),
  which starts one second after `1072597` ended and overlaps no round over 5 s in the record.
  Systemd's `Consumed ... over 2min 34.242s wall clock time` at 11:22:24
  is longer than the 72 s between that run's start and end timestamps;
  this is left as recorded.
- The service reported at 11:21:14 that it destroyed the clone dataset of
  `fix-zfs-request-to-openzfs-kernel-device-a-check-removes-the-home-it-made`
  with four of its snapshots,
  and at 11:21:22 that its round spent 606,689 ms of its 30,000 ms on housekeeping,
  a clock that spans about 11:11:16 to 11:21:22,
  across all the long rounds.
- Automatic maintenance runs in the same minutes each took 0.6 to 2.8 s,
  so they did not themselves fill a round.

The kernel's `brtstats` counters since boot (8.4 h before 11:23:33) were
`addref_entry_on_disk` 12,892,054,
`decref_entry_loaded_from_disk` 32,664,727,
and `decref_entry_not_in_memory` 36,548,357.
The watcher that started at 11:24 records two-second deltas of these counters,
not per-round deltas.
Before 11:24 no per-round `brtstats` sample exists,
so the exact addref and decref counts of `1072595`,
`1072596` and `1072597`
cannot be read from this record.
From 11:24 onward the watcher saw no new round over 5 s while this page was written.

What always went with a long round in this record:
a large read count and read volume in the round's own `stime`,
and at least one of the add,
fill or build-folder removal operations above active during it.
What sometimes went with a long round:
a large dirty or written volume,
a 106 to 151 s sync,
and the association with a clone or removal that the BRT counters measure.
What never went with a long round in this record:
a quiesce or waiter delay above 41 ms,
or a low read volume (none below 359 MB or 66,126 reads).

## What OpenZFS 2.4.5 does inside a round

The block reference table (BRT) holds one entry per cloned block pointer and top-level vdev
(`module/zfs/brt.c:72` to `:85`,
tag `zfs-2.4.5`).
Each entry lives in a ZAP object on disk,
and the in-memory tree holds only the entries
touched in the current sync;
`brt_pending_apply_vdev` requires the tree empty (`brt.c:1272`),
and `brt_sync_table` removes every node at the end of the round (`brt.c:1413` to `:1418`).

Cloning a block adds it to the pending tree for its txg (`brt.c:1192` to `:1228`)
and prefetches its ZAP entry when `brt_zap_prefetch` is 1 (`brt.c:251`,
`:1166` to `:1178`).
At the start of `spa_sync`,
before frees are issued,
`brt_pending_apply` walks every pending entry of every vdev (`spa.c:10986`,
`brt.c:1351` to `:1364`).
For each entry in a 16 MiB region whose region count is already nonzero,
it calls `zap_lookup_uint64_by_dnode` to read the old count (`brt.c:1300` to `:1321`),
which bumps `addref_entry_on_disk` on success or `addref_entry_not_on_disk` on `ENOENT`;
then the second loop adds the references (`brt.c:1342` to `:1347`).
There is no per-round count bound and no time bound in this pass:
every pending cloned block is looked up and applied in the same round.

Freeing a block that may be in the BRT is deferred first:
`dsl_dataset_block_kill` checks `brt_maybe_exists` and puts the block on `dp_free_bpobj`
instead of creating millions of free ZIOs in one txg (`module/zfs/dsl_dataset.c:294` to `:316`).
`zio_free_sync` also sends a BRT block down an asynchronous free ZIO (`module/zfs/zio.c:1477` to `:1491`),
and `zio_brt_free` runs in the free pipeline (`zio.c:3449` to `:3467`),
calling `brt_entry_decref`.
`brt_entry_decref` checks the in-memory tree,
bumps `decref_entry_not_in_memory` when absent,
then loads the entry from the ZAP with `brt_entry_lookup` (`brt.c:1065` to `:1106`,
`:882` to `:904`),
bumping `decref_entry_loaded_from_disk` before it decrements the count (`brt.c:1106`,
`:1120` to `:1127`).
Because the tree was emptied at the end of the previous round,
a free of a block cloned in an earlier round always takes the on-disk lookup path.

Destroying a dataset does not walk and free all its files in the destroy command:
`dsl_destroy_head_sync_impl` chooses an asynchronous destroy path
when `SPA_FEATURE_ASYNC_DESTROY` is enabled or a livelist is open
(`module/zfs/dsl_destroy.c:1029` to `:1036`),
moving the dataset into the pool's bptree or deleted-clone list
(`dsl_destroy.c:846` to `:950`).
The blocks are then freed from `dsl_process_async_destroys` during `spa_sync`
(`module/zfs/dsl_scan.c:3819` to `:3903`),
which calls `dsl_scan_free_block_cb` and `zio_free_sync` for each block.
That free loop is bounded per round:
`dsl_scan_async_block_should_pause` pauses when
`scn_visited_this_txg` reaches `zfs_async_block_max_blocks`
(default `UINT64_MAX`,
so effectively unbounded,
`dsl_scan.c:208` to `:209`),
or when elapsed time exceeds half `zfs_txg_timeout`
(`elapsed_nanosecs / (NANOSEC / 2) > zfs_txg_timeout`,
`dsl_scan.c:3604` to `:3605`),
which is 2.5 s at the default `zfs_txg_timeout = 5` (`module/zfs/txg.c:116`);
every 2,000 async free ZIOs it waits for them (`dsl_scan.c:217`,
`:3641` to `:3646`).
The pause bounds the visited blocks per round,
not the ZAP lookups done synchronously inside each `zio_brt_free`,
and `brt_sync` afterward still writes every dirty BRT entry with no bound
(`brt.c:1434` to `:1454`,
`brt.c:1413` to `:1418`,
`dsl_scan.c:3896` to `:3902`).
For an old pool without async destroy,
`dsl_destroy_head` frees objects from open context through `dmu_free_long_object`
and `dmu_free_long_range_impl` (`dsl_destroy.c:1182` to `:1200`).
The long-range free is bounded per txg by `zfs_per_txg_dirty_frees_percent`
(default 30,
`module/zfs/dmu.c:77`):
it waits for the next txg to open
when accumulated dirty free blocks reach that percentage of `zfs_dirty_data_max`
(`dmu.c:1047` to `:1051`,
`:1101` to `:1107`).

The BRT write path has one more unbound cost:
`brt_sync_table` calls `brt_sync_entry` once per dirty entry,
which does one ZAP update or remove (`brt.c:1367` to `:1388`,
`:1413` to `:1418`);
`brt_vdev_sync` rewrites the whole 16 MiB region count array instead of dirty blocks
whenever any region count changed,
a `TODO` still in the source (`brt.c:811` to `:819`).
So a round's time grows with both the number of BRT entries looked up
and the number of dirty entries written,
and only the async free loop has a time bound.

## Rented guest measurements

Measured in one rented Google Cloud spot machine `zx-r1` (c3-highcpu-8,
8 vCPUs,
16 GiB,
CachyOS),
kernel `7.3.9-1-cachyos-server`,
OpenZFS 2.4.5,
made with `mvm --backend gcloud create --image cachyos-plain`,
with the `linux-cachyos-server`,
`linux-cachyos-server-zfs` and `linux-cachyos-server-headers` packages installed
and the machine rebooted to load `zfs.kmem` (the image has no ZFS module;
its own `zfs-utils` is 2.4.5).
The pool `zbrt` was a 20 GiB file-backed pool with `recordsize=32K`,
`compression=zstd-3`,
`atime=off`,
`feature@block_cloning enabled`,
and `zfs_arc_min=32 MiB`,
`zfs_arc_max=64 MiB`
(the smallest maximum OpenZFS accepts,
`MIN_ARC_MAX = DMU_MAX_ACCESS = 64 MiB`,
`include/sys/arc.h:55`,
`include/sys/dmu.h:326`).

Before the arms the pool's BRT held 3,000,000 entries from a 4 KiB-record dataset and 582,310 entries from the
110,000-file tree,
so the table on disk was larger than the 64 MiB ARC the pool was allowed:
`arcstats` showed `c_max=67,108,864`,
`size=144,448,488`,
`arc_meta_used=137,329,672`.
The 110,000-file tree used the size histogram of the 2026-12-25 incident
(564,
8,722,
43,308,
385,206 and 9,266,762 bytes in the incident's counts) scaled to 110,000 files:
15,690,814,596 logical bytes,
146,025 records of 128 KiB by file size
(the source dataset was created with `recordsize=128K`;
the file-clone destination inherited 32K,
and each clone arm added 220,288 BRT entries).

Each clone arm ran `copy_file_range` (ZFS block cloning) on all 110,000 files with 8 threads;
unlink arms unlinked all 110,000 files with 8 threads;
destroy arms ran `zfs destroy` on a dataset holding that tree;
the control wrote the same tree's 15.69 GB of bytes plainly (no clone) into a fresh dataset.
Every figure below is from the guest log;
rounds are those completed between the start of the arm
and the pool's BRT counters becoming quiet for one to two seconds.

### (a) cloning 110,000 files, three times

- `a_clone_0`:
  op 79.4 s,
  whole 84.2 s,
  6 rounds,
  sync sum 80.7 s,
  max round 23.85 s,
  max read 1,216.7 MB,
  786,795 reads,
  1,227.8 MB written,
  BRT `addref_entry_on_disk` +220,288.
- `a_clone_1`:
  op 82.9 s,
  whole 87.5 s,
  6 rounds,
  sync sum 81.5 s,
  max round 24.38 s,
  max read 1,131.7 MB,
  773,934 reads,
  1,241.8 MB written,
  BRT `addref_entry_on_disk` +220,288.
- `a_clone_2`:
  op 85.7 s,
  whole 90.1 s,
  6 rounds,
  sync sum 84.2 s,
  max round 23.91 s,
  max read 1,141.8 MB,
  774,927 reads,
  1,235.9 MB written,
  BRT `addref_entry_on_disk` +220,288.

The longest rounds were 23.85 to 24.38 s (range 0.53 s),
with about 1.1 to 1.2 GB read from the BRT per round
and 220,288 entries added in three identical counts.

### (b) unlinking 110,000 cloned files, three times

- `b_unlink_0`:
  op 12.6 s,
  whole 19.8 s,
  4 rounds,
  sync sum 11.7 s,
  max round 5.60 s,
  max read 320.7 MB,
  227,314 reads,
  771.5 MB written,
  BRT `decref_entry_loaded_from_disk` +220,288,
  `decref_entry_not_in_memory` +220,288,
  `decref_entry_still_referenced` +220,288.
- `b_unlink_1`:
  op 12.4 s,
  whole 20.5 s,
  4 rounds,
  sync sum 12.7 s,
  max round 4.99 s,
  max read 316.1 MB,
  233,779 reads,
  864.0 MB written,
  same three decref counters +220,288 each.
- `b_unlink_2`:
  op 11.1 s,
  whole 14.1 s,
  3 rounds,
  sync sum 10.4 s,
  max round 4.19 s,
  max read 317.4 MB,
  230,701 reads,
  801.4 MB written,
  same three decref counters +220,288 each.

The longest rounds were 4.19 to 5.60 s (range 1.41 s),
about 317 MB read per round,
and every unlink loaded and decremented the same 220,288 on-disk BRT entries the clone arm added.

### (c) destroying a dataset holding them, three times

- `c_destroy_0`:
  op 6.4 s,
  whole 11.6 s,
  6 rounds,
  sync sum 14.6 s,
  max round 4.45 s,
  max read 353.3 MB,
  282,607 reads,
  863.9 MB written,
  BRT `decref_entry_loaded_from_disk` +220,288,
  `decref_entry_not_in_memory` +220,288,
  `decref_entry_still_referenced` +220,288,
  and `addref_entry_on_disk` +12,953 (a leftover tail of the setup clone).
- `c_destroy_1`:
  op 6.4 s,
  whole 11.6 s,
  6 rounds,
  sync sum 14.7 s,
  max round 4.59 s,
  max read 352.1 MB,
  283,866 reads,
  868.0 MB written,
  decrefs +220,288 each,
  `addref_entry_on_disk` +13,145.
- `c_destroy_2`:
  op 6.5 s,
  whole 11.7 s,
  6 rounds,
  sync sum 14.5 s,
  max round 4.51 s,
  max read 347.4 MB,
  281,889 reads,
  863.2 MB written,
  decrefs +220,288 each,
  `addref_entry_on_disk` +12,964.

The destroy command returned in 6.4 to 6.5 s while the pool spent 14.5 to 14.7 s of round sync across 6 rounds;
the longest round was 4.45 to 4.59 s and the counter that moved was the on-disk decref of the same 220,288 entries.

### Control: plain writes of the same dirty size, three times

- `control_plain_0`:
  op 19.1 s,
  whole 24.3 s,
  98 rounds,
  sync sum 1.43 s,
  max round 0.017 s,
  max read 0.1 MB,
  52 reads,
  402.1 MB written,
  no BRT counter moved.
- `control_plain_1`:
  op 18.7 s,
  whole 23.9 s,
  98 rounds,
  sync sum 1.43 s,
  max round 0.017 s,
  max read 0.1 MB,
  49 reads,
  397.5 MB written,
  no BRT counter moved.
- `control_plain_2`:
  op 19.4 s,
  whole 24.6 s,
  98 rounds,
  sync sum 1.56 s,
  max round 0.021 s,
  max read 0.1 MB,
  43 reads,
  407.3 MB written,
  no BRT counter moved.

Writing the same 15.69 GB plainly moved no BRT counter and kept every round at or below 21 ms,
while the whole copy took 23.9 to 24.6 s.
The 24 s clone rounds are therefore BRT table work,
not bytes written.

### (d) each while the others run

One concurrent arm completed before the rented machine's wall-clock limit
(`d_concurrent_0`):
clone 110,000 files into one dataset,
unlink 110,000 from a second,
and destroy a third holding them,
all at once.

- `d_concurrent_0`:
  op 107.3 s,
  whole 114.5 s,
  14 rounds,
  sync sum 114.4 s,
  max round 20.72 s,
  max read 1,157.8 MB,
  1,355,850 reads,
  2,601.6 MB written,
  dirty 529.4 MB,
  BRT `addref_entry_on_disk` +220,288,
  `decref_entry_loaded_from_disk` +440,566,
  `decref_entry_not_in_memory` +440,566,
  `decref_entry_still_referenced` +440,556.

The concurrent arm is worse than any one alone:
longest round 20.72 s,
read volume 1,157.8 MB,
and the decref counter moved twice (440,566) for the unlink and the destroy;
14 rounds in all.

### Bound option 1: clone in portions of 16,384 files per round with a wait for the round end

- `e1_portions_16384_0`:
  op 79.3 s,
  whole 84.3 s,
  9 rounds,
  sync sum 75.4 s,
  max round 14.01 s,
  max read 640.0 MB,
  783,474 reads,
  1,525.5 MB written,
  BRT `addref_entry_on_disk` +220,288.

The portion bound cut the longest round from 23.9 to 14.0 s and kept the whole wait at 84.3 s,
about the same as the unbounded arm's 84.2 s,
because the clone work itself still takes 79 s
and each of the seven waits adds round time;
the max read per round fell from about 1.1 to 1.2 GB to 640 MB.
Only one run of this arm completed before the rented machine's wall-clock limit.

### Bound option 2: the build folder as a dataset of its own, cloned and destroyed as one

- `e2_dataset_clone_0`:
  op 14 ms,
  whole 5.22 s (the wait for the next transaction group close),
  2 rounds,
  max round 6 ms,
  5 reads,
  0.8 MB written,
  no BRT counter moved.
- `e2_dataset_clone_1`:
  op 12 ms,
  whole 5.22 s,
  2 rounds,
  max round 4 ms,
  4 reads,
  0.4 MB written,
  no BRT counter moved.
- `e2_dataset_destroy_0`:
  op 12 ms,
  whole 5.02 s,
  4 rounds,
  max round 5 ms,
  8 reads,
  1.1 MB written,
  no BRT counter moved.
- `e2_dataset_destroy_1`:
  op 12 ms,
  whole 5.42 s,
  4 rounds,
  max round 5 ms,
  9 reads,
  1.1 MB written,
  no BRT counter moved.

A dataset clone and its destroy each answer in 12 to 14 ms and leave every round at or below 6 ms;
the 5 s whole figure is the 5 s txg timer closing the idle round,
not work.
The price is not in time:
it puts a dataset and a mount into every worktree and keeps old build data alive in snapshots,
as the 2026-12-24 decision recorded (see `doc/decision/cargo-build-dir-host-cache.md`).


## Options, numbers and ranking

The job is:
keep every write round short on this computer while a person who asks for a filled worktree
still gets it soon,
and while other services can add,
fill and remove worktrees without stepping on each other.

### Option A: clone or unlink in portions of N files, waiting for the round's end, one at a time over all programs

Measured here with N = 16,384 files and one waiter:
max round 14.01 s against 23.85 to 24.38 s unbounded,
whole 84.3 s against 84.2 to 90.1 s unbounded,
one run.
This bounds the entries added per round by construction,
but it needs a single serial order across every
service and program that clones or unlinks,
and a person's add waits for every portion's round to finish.
It also does not by itself bound the destroy of a dataset that already holds cloned files:
`dsl_scan_async_block_should_pause` bounds that by time (2.5 s at default `zfs_txg_timeout`),
which the (c) arm measured at 4.19 to 4.59 s longest round.

### Option B: the build folder as a dataset of its own, cloned and destroyed as one

Measured:
dataset clone 12 to 14 ms,
dataset destroy 12 ms,
longest round 4 to 6 ms,
no BRT entry moved.
A person who waits for a filled folder waits for one dataset clone and a mount,
not for 110,000 file clones.
The costs are not time:
a dataset and mount in every worktree,
old build data kept alive in snapshots,
and the fill of the source dataset still happens once before it can be cloned as a whole.
The 2026-12-24 decision already rejected this for the filling for exactly those reasons
(`doc/decision/cargo-build-dir-host-cache.md`,
"What was built,
and the options left").

### Option C: leave more out of the filling

The record of 2026-12-24 already measured what leaving out buys:
a filling of `package/git-policy/cli.container-tests` from its real source folder after leaving out
`incremental` folders and package folders asked 3,384 files and 20,767 blocks of 32 KiB in 13.1 s,
against 1,821,483 blocks cloned by the unfiltered fills of the same day,
and the first
`cargo test --no-run` compiled the local packages and no registry library.
A later sample of 38 filled folders found one that a build used.
What it costs a person:
the largest workspace built in 76 s with a filled folder against 215 s from an empty one
(2026-12-24,
eight processors),
so leaving out more makes some people wait longer for a first build,
and it does not stop a removal from freeing a folder that was already filled.

### Ranking

Ranking:
B > A > C,
because B keeps every round at or below 6 ms and a person's wait at milliseconds,
while A leaves rounds at the portion size's sync time and adds waits and a global serial order,
and C helps only future fills while losing first-build time and leaving existing filled folders unbounded.
B's reasons against it are real (datasets,
mounts and snapshots in every worktree),
so if the repository will
not put a dataset under each build folder,
A is the second choice and C the third.

## What is not known

- The per-round `brtstats` deltas of `1072595`,
  `1072596` and `1072597`:
  the watcher began at 11:24,
  and the kernel keeps only the last 100 `txgs` rows.
- The exact number of BRT entries in this computer's pool and its table size:
  `brtstats` counts lookups,
  not entries,
  and the guest used 3,500,691 table entries
  (3,000,000 extra plus 500,691 tree blocks) against a 64 MiB ARC limit.
- How much of each long round came from the fill,
  the two adds,
  the clone destroy,
  or `cargo-shadow-lean`:
  their journal times overlap inside the same rounds,
  and the BRT deltas were not sampled per round before 11:24.
- Whether every future round over 5 s has the same cause:
  the watcher continues to 13:24 and caught none over 5 s from 11:24 to the time this page was written.
- The repeat counts are short of the plan:
  arms (a),
  (b),
  (c) and the plain control ran three times,
  but the concurrent arm (d) ran once and the portion bound ran once,
  while the dataset bound ran twice;
  the rented machine was destroyed at the end of the run,
  so the remaining repeats were not taken.
- The guest's clone arm added 220,288 BRT entries although the source tree's 110,000 files span 146,025
  128 KiB records by size;
  the difference was not traced and is recorded as measured.
- The guest ran CachyOS with kernel `7.3.9-1-cachyos-server`,
  OpenZFS 2.4.5,
  8 vCPUs and 16 GiB,
  on one file-backed 20 GiB pool with `recordsize=32K`,
  `compression=zstd-3`,
  `atime=off`,
  while this computer has a multi-TB pool,
  64 GiB of RAM,
  and heavy concurrent work.
- The guest's 110,000 files used the size histogram of the 2026-12-25 incident
  (564,
  8,722,
  43,308,
  385,206 and 9,266,762 bytes) scaled to 110,000 files,
  not a fresh histogram of the 11:22 fill's 110,179 entries.
