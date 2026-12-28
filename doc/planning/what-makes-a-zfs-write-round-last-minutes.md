# What makes a ZFS write round last minutes

2026-12-28T12:40:00-05:00.

Status:
unapproved and non-final.
Written by Claude on 2026-12-28 from this computer's kernel record,
its journals,
the OpenZFS 2.4.5 source,
and two rented ZFS guest runs.
No owner acceptance is cited.
Done:
the record of the long write rounds (txg syncs) on `zpcachyos`,
the OpenZFS 2.4.5 code paths that do the work inside a round,
and two rented-guest measurement sets:
cloning,
unlinking,
destroying,
two bounds,
a table the size of this computer's in a 4 GiB ARC,
and `zpool prefetch -t brt`.
Open:
the per-round block reference table counters before 11:24 were not recorded,
and the guests differ from this computer in pool size,
ARC size and load.

## Symptoms and the record

Between 11:12 and 11:23 local time (-05:00) on 2026-12-28,
the pool `zpcachyos` (OpenZFS 2.4.5,
one pool,
30 processors on the host) completed 98 rounds in the last 100 rows of its `txgs` kstat record.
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

What rises in every long round is the pool's read volume and read count:
the smallest long round read 359 MB in 66,126 reads,
and every round of 8 s or more read at least 1,011 MB in at least 108,503 reads.
The 84 rounds at or under 5 s had a median of 24 MB and 2,814 reads,
and a maximum read of 1,544 MB.
Those reads are all reads of the pool while the round syncs,
including every program's reads (the adds' git and copy reads,
the plain copy's reads,
builds and removals),
not only metadata the pool itself reads for the BRT.
Round `1072597` read 35,663 MB,
while a BRT for this computer's 36.4 GB of cloned data at the measured mean block size
holds about 1.47 million entries,
which is tens of megabytes,
not tens of gigabytes.
The read volume therefore shows heavy concurrent pool reads and writes,
not that the BRT was the reader;
what the record alone shows is that long rounds had large concurrent reads and an add,
fill or removal active,
and that time was in `stime`.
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
  `fix-zfs-request-to-openzfs-kernel-device-a-check-removes-the-home-it-made` with four of its snapshots,
  and at 11:21:22 that its round spent 606,689 ms of its 30,000 ms on housekeeping,
  a clock that spans about 11:11:16 to 11:21:22,
  across all the long rounds.
- Automatic maintenance runs in the same minutes each took 0.6 to 2.8 s,
  so they did not themselves fill a round.

The kernel's `brtstats` counters since boot (8.4 h before 11:23:33) were `addref_entry_on_disk` 12,892,054,
`decref_entry_loaded_from_disk` 32,664,727,
and `decref_entry_not_in_memory` 36,548,357.
The watcher that started at 11:24 records two-second deltas of these counters,
not per-round deltas.
Before 11:24 no per-round `brtstats` sample exists,
so the exact addref and decref counts of `1072595`,
`1072596` and `1072597` cannot be read from this record.
From 11:24 onward the watcher saw no new round over 5 s while this page was written.

What always went with a long round in this record:
a large pool read count and volume in the round's own `stime`
(from all pool users,
not attributed to the BRT),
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
and the in-memory tree holds only the entries touched in the current sync;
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
`dsl_scan_async_block_should_pause` pauses when `scn_visited_this_txg` reaches `zfs_async_block_max_blocks`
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
`brt_vdev_sync` rewrites the whole 16 MiB region count array instead of dirty blocks whenever any region count changed,
a `TODO` still in the source (`brt.c:811` to `:819`).
So a round's time grows with both the number of BRT entries looked up
and the number of dirty entries written,
and only the async free loop has a time bound.

### What `zpool prefetch -t brt <pool>` does

The CLI parses `-t brt` and calls `zpool_prefetch` with `ZPOOL_PREFETCH_BRT`
(`cmd/zpool/zpool_main.c:4208` to `:4278`);
the ioctl handler is `zfs_ioc_pool_prefetch`
(`module/zfs/zfs_ioctl.c:4366` to `:4401`),
which calls `brt_prefetch_all(spa)`.
`brt_prefetch_all` (`module/zfs/brt.c:1515` to `:1538`) walks every top-level vdev,
and for each vdev whose `bv_mos_entries` is nonzero calls `zap_prefetch_object` on that ZAP object.
`zap_prefetch_object` (`module/zfs/zap_micro.c:1217` to `:1230`) reads the object's
`doi_max_offset` and calls `dmu_prefetch_wait(os, zapobj, 0, doi.doi_max_offset)`.
`dmu_prefetch_wait` (`module/zfs/dmu.c:836` to `:878`) reads the entire L0 range of the
BRT entries ZAP object into ARC in chunks of 16 indirect blocks (at least `SPA_MAXBLOCKSIZE`),
without decompression,
and waits in `dmu_prefetch_wait_by_dnode` (`dmu.c:803` to `:834`) until every L0 prefetch read completes.
It does not enforce `dmu_prefetch_max`,
and it is interruptible by a signal (`dmu.c:874`).
It loads only the entries ZAP object,
not the per-vdev count array in `bv_mos_brtvdev`,
which `brt_vdev_sync` rewrites whole (`brt.c:811` to `:819`).
The blocks are ordinary ARC buffers:
they are not pinned,
and ARC pressure or metadata reclaim evicts them like other metadata.
The ioctl is registered with `zfs_secpolicy_config` (`zfs_ioctl.c:7695` to `:7699`),
which requires `secpolicy_sys_config`,
the SYS_CONFIG privilege (`zfs_ioctl.c:1155` to `:1168`):
the command needs root (or a root-run helper/timer),
not an ordinary worktree account.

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
The 23.9 to 24.4 s clone rounds of this machine are the price of a table that does not fit its 64 MiB ARC.
This computer has 61 GiB of memory,
an ARC of about 17.2 GB at 12:20 (15.4 GB of it metadata) (`c_max=65,143,377,920`,
`size=16,843,107,264`,
`arc_meta_used=15,404,925,488`),
`bcloneused=39,118,405,632` bytes (36.4 GiB),
and `bclonesaved=1,187,233,075,200` bytes.
At the mean block size measured for the 2026-12-25 tree
(26.22 GiB cloned in 1,031,596 BRT entries,
26.7 KiB per entry),
36.4 GiB is about 1.47 million BRT entries,
which its 15.4 GB of metadata ARC can hold;
the 24 s figure from the 64 MiB-ARC guest therefore does not carry over to this computer.
The second guest run below tests a table of that size with a 4 GiB ARC.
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

That control wrote only 402 MB for 15.69 GB logical,
a 39-to-1 shrink
(its repeated 1536-byte seed compressed far more than a build folder does),
so it shows that no BRT table work happens when bytes are written plainly,
not what a plain copy costs on data shaped like a build folder.
The later guest run below uses data that shrinks about 2.2 to 1,
matching this computer's clone-dataset `compressratio=2.19`.

### Table the size of this computer's, 4 GiB ARC, cold, prefetched and warm

Measured in one rented Google Cloud spot machine `zw-brt-arc` (c3-highcpu-8,
8 vCPUs,
16 GiB),
kernel `7.3.9-1-cachyos-server`,
OpenZFS 2.4.5,
made with `mvm --backend gcloud create --image cachyos-plain --vcpus 8 --memory 16`.
The pool was a 35 GiB file-backed pool with `recordsize=32K`,
`compression=zstd-3`,
`atime=off`,
and `zfs_arc_max=4 GiB` (set in `/sys/module/zfs/parameters/zfs_arc_max`),
large enough to hold the table:
`arc_meta_used` moved between about 0.5 and 0.75 GB during the arms.
The table was seeded with 1,572,864 entries from a 4 KiB-record dataset (6 files of 1 GiB,
`compression=off`) plus 335,638 entries from the 110,000-file tree,
about 1.9 million entries,
above the 1.19 to 1.47 million estimated for this computer from `bcloneused=39,118,405,632` bytes
and a mean block size of 26.7 to 32 KiB.
The 110,000-file tree was the 2026-12-25 histogram scaled to 110,000 files (15,690,814,596 logical bytes);
its physical size on the pool was 6.71 GiB,
a 2.34-to-1 shrink,
and the plain copy below wrote 7.29 GB of 15.69 GB logical (2.15 to 1),
close to this computer's clone-dataset `compressratio=2.19`.
Each clone arm ran ZFS block cloning on all 110,000 files;
each unlink arm unlinked them;
each arm ran three times,
taking turns in each round.
Combined metadata misses are `demand_metadata_misses` and `prefetch_metadata_misses` from `arcstats`.

- `clone_cold` (export and import before each run):
  longest rounds 2.477,
  2.686 and 2.773 s;
  whole 19.43,
  19.86 and 15.46 s;
  op 13.02,
  13.45 and 12.05 s;
  5 to 6 rounds;
  BRT `addref_entry_on_disk` +335,638 every run;
  demand metadata misses 19,208 every run,
  prefetch metadata misses 31,893,
  31,892 and 31,892;
  read total 37.9,
  34.6 and 36.8 MB.
- `clone_prefetch` (export/import,
  then `zpool prefetch -t brt`,
  which took 0.168 to 0.172 s):
  longest rounds 2.635,
  2.654 and 2.65 s;
  whole 15.11,
  15.09 and 19.67 s;
  op 11.90,
  11.88 and 13.26 s;
  BRT add +335,638 every run;
  demand misses 18,665,
  19,748 and 18,662,
  prefetch misses 0,
  1,537 and 0;
  read total 21.5,
  28.6 and 19.2 MB.
- `clone_warm` (table warm from the arm before,
  no export/import):
  longest rounds 2.669,
  2.68 and 2.811 s;
  whole 14.96,
  15.15 and 15.65 s;
  op 11.95,
  11.95 and 12.05 s;
  BRT add +335,638 every run;
  demand misses 18,666,
  19,546 and 18,667,
  prefetch misses 182,
  2,040 and 19;
  read total 23.6,
  25.0 and 21.9 MB.
- `unlink_cold` (export/import before):
  longest rounds 2.002,
  2.123 and 2.046 s;
  whole 15.84,
  15.34 and 16.06 s;
  op 9.04,
  8.73 and 9.25 s;
  BRT `decref_entry_loaded_from_disk` +335,638 every run;
  demand misses 51,096,
  51,098 and 51,095,
  prefetch misses 1,
  0 and 0;
  read total 121.1,
  123.6 and 121.3 MB.
- `unlink_prefetch` (export/import,
  then prefetch):
  longest rounds 2.052,
  2.051 and 2.049 s;
  whole 16.05,
  15.97 and 15.21 s;
  op 9.24,
  9.16 and 8.60 s;
  BRT decref +335,638 every run;
  demand misses 19,875,
  18,977 and 18,663,
  prefetch misses 0,
  1 and 0;
  read total 25.0,
  22.2 and 24.2 MB.
- `unlink_warm` (after the warm clone,
  no export/import):
  longest rounds 2.384,
  2.255 and 2.411 s;
  whole 16.59,
  16.44 and 16.79 s;
  op 9.78,
  9.63 and 10.18 s;
  BRT decref +335,638 every run;
  demand misses 66,141,
  61,786 and 36,713,
  prefetch misses 3,
  0 and 0;
  read total 170.3,
  156.6 and 92.1 MB.
- `best_with_reader` (the prefetched clone once more while another program read an 8 GiB file,
  8,589,934,592 bytes read in one pass,
  to push metadata out of the 4 GiB ARC):
  longest round 21.446 s,
  whole 60.76 s,
  op 38.12 s,
  7 rounds,
  190,413 reads,
  read total 13,777.8 MB,
  read max 6,125.1 MB,
  BRT add +335,638,
  demand misses 71,308,
  prefetch misses 18,973.
- `control_plain_ratio_1` (plain read and write of the same 15.69 GB into a fresh dataset;
  the first run overlapped the previous destroy's 129,205 BRT decrefs and is not used):
  op 61.0 s,
  whole 65.81 s,
  54 rounds,
  sync sum 48.95 s,
  longest round 1.345 s,
  max read 227.2 MB,
  read total 2,674.5 MB,
  84,283 reads,
  written 7,286.7 MB,
  no BRT counter moved,
  demand metadata misses 2,
  prefetch misses 0.

The 4 GiB-ARC table of about 1.9 million entries fits,
and every clone and unlink arm stayed at 2.00 to 2.81 s longest round and 15 to 20 s whole.
Cloning cost 13.0 s op cold against 11.9 s prefetched and warm,
and unlinking 8.7 to 9.8 s op;
the 335,638 entries per arm are the work left after the table fits.
Prefetch loads the whole BRT object in 0.17 s,
removes the prefetch misses (31,893 to 0 to 1,537) and halves clone read MB (about 36 MB to 19 to 29 MB),
but does not shorten the longest round
(2.63 to 2.65 s against 2.48 to 2.77 s cold).
When another program reads 8 GiB and pushes metadata out of the ARC,
the prefetched clone returns to a 21.45 s longest round and a 60.8 s whole time,
with 13.8 GB read and 71,308 demand misses:
the difference between about 2.5 s and about 21 s is the table staying in the ARC.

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
it puts a dataset and a mount into every worktree and keeps old build data alive in snapshots.
The only prior record found is `package/git-policy/cli/doc/what-makes-a-write-cycle-of-the-pool-take-half-a-minute.md`,
"A ZFS dataset clone for each build folder:
it puts datasets and mounts into every worktree and keeps old build data alive in their snapshots,
to save entries that are no longer made."
`doc/decision/cargo-build-dir-host-cache.md` contains no sentence about datasets.


## Options, numbers and ranking

The job is:
keep every write round short on this computer while a person who asks for a filled worktree still gets it soon,
and while other services can add,
fill and remove worktrees without stepping on each other.

### Option A: clone or unlink in portions of N files, waiting for the round's end, one at a time over all programs

Measured here with N = 16,384 files and one waiter:
max round 14.01 s against 23.85 to 24.38 s unbounded,
whole 84.3 s against 84.2 to 90.1 s unbounded,
one run.
This bounds the entries added per round by construction,
but it needs a single serial order across every service and program that clones or unlinks,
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
The prior record at `package/git-policy/cli/doc/what-makes-a-write-cycle-of-the-pool-take-half-a-minute.md`
under the options left has the sentence:
"A ZFS dataset clone for each build folder:
it puts datasets and mounts into every worktree and keeps old build data alive in their snapshots,
to save entries that are no longer made."
This is a record in a package document,
not a `doc/decision` page;
`doc/decision/cargo-build-dir-host-cache.md` has no sentence about datasets.

### Option D: `zpool prefetch -t brt` (with a root timer or helper)

Measured with a 4 GiB ARC and about 1.9 million entries,
three runs each:
`zpool prefetch -t brt` takes 0.17 s,
removes the prefetch metadata misses of a cold clone
(31,892 to 0 to 1,537) and lowers clone read total from about 35 MB to 19 to 29 MB,
but the longest round stays at 2.63 to 2.65 s against 2.48 to 2.77 s cold;
unlink longest round stays at 2.05 s and read total falls from about 122 MB to 22 to 25 MB.
With metadata evicted by another reader it gives 21.45 s.
It needs root (SYS_CONFIG,
or a root-run helper/timer to run it after import or before filling),
and its effect is lost once ARC pressure evicts the table.

### Option C: leave more out of the filling

The record of 2026-12-24 already measured what leaving out buys:
a filling of `package/git-policy/cli.container-tests` from its real source folder after leaving out
`incremental` folders and package folders asked 3,384 files and 20,767 blocks of 32 KiB in 13.1 s,
against 1,821,483 blocks cloned by the unfiltered fills of the same day,
and the first `cargo test --no-run` compiled the local packages and no registry library.
A later sample of 38 filled folders found one that a build used.
What it costs a person:
the largest workspace built in 76 s with a filled folder against 215 s from an empty one
(2026-12-24,
eight processors),
so leaving out more makes some people wait longer for a first build,
and it does not stop a removal from freeing a folder that was already filled.

### Ranking

Ranking for this computer (short rounds first,
then a person's wait):
B > A > D > C.
B gives the shortest rounds (4 to 6 ms,
no BRT entry) and the shortest person's wait (12 to 14 ms)
and needs the owner to accept a dataset and mount per build folder and snapshots holding old build data;
it is not what `doc/decision/cargo-build-dir-host-cache.md` forbids (that file says nothing of datasets),
but the package record's options-left list names those costs.
A is next:
it can be made as short as the portion size (14.0 s from 24 s in the old 64 MiB-ARC guest,
one run;
not rerun with the table fitting),
but it needs one serial order across all programs
and makes the person wait per portion (84.3 s whole against 84.2 to 90.1 s unbounded in that guest).
D is third:
with the table fitting its longest round is 2.63 to 2.65 s,
the same as warm (2.67 to 2.81 s) and cold (2.48 to 2.77 s),
so it buys no round time on this computer where 15.4 GB of metadata ARC holds the 1.19 to 1.47 million-entry table;
it needs root and a timer or helper,
and a reader that pushes metadata out brings rounds back to 21.45 s.
C is last:
it reduces future entries (20,767 blocks against 1,821,483 unfiltered) but leaves existing
destroy and unlink rounds unbound,
and a person's first build waits 215 s from empty against 76 s filled.

## How often it hits an add, and what is built

**Written by Claude** on 2026-12-28 at 12:41 (`-05:00`):
nothing is built now.
The step `zfsSnapshot` of a worktree add waits for the write round that is open,
so the timing log of the adds shows how often a long round met one
(`.git/monochromatic-git-policy-cli-worktree-add-timing.jsonl` with its generations,
days in UTC):

- 2026-12-25:
  363 adds,
  71 waited over 20 s,
  12 over a minute,
  80.9 min together.
- 2026-12-26:
  344 adds,
  36 over 20 s,
  4 over a minute,
  38.5 min together.
- 2026-12-27:
  444 adds,
  58 over 20 s,
  24 over a minute,
  80.5 min together.
- 2026-12-28 until 17:41 UTC:
  162 adds,
  3 over 20 s,
  1 over a minute (202.7 s),
  6.0 min together.

The waits became rare when `zfs_bclone_wait_dirty` was set to 0,
on 2026-12-27 at 21:19 (`-05:00`):

- from 2026-12-27 00:00 UTC to that change:
  467 adds,
  58 over 20 s,
  24 over a minute.
- from there to the restart on 2026-12-28 at 02:55:
  43 adds,
  none over 20 s.
- from the restart to `0.6.1-alpha.150` at 07:59:
  67 adds,
  2 over 20 s,
  none over a minute.
- from `0.6.1-alpha.150` to 12:42:
  29 adds,
  1 over 20 s,
  which is the one over a minute.

A recorder read the write rounds of this computer every two seconds from 11:24 to 13:24 (`-05:00`) on 2026-12-28.
One round lasted over five seconds in that time,
9 s at 13:14 (round 1074236,
1,005 MB read,
690 MB written),
while 1,425,156 entries of the block table were added
and 7,346,752 were loaded from disk to free a block.
So this much work on the table does not make a long round by itself.

The order speaks for that setting and proves no cause:
fewer adds ran per hour afterwards,
and nobody set it back to see the waits return.
One add of 162 does not pay for a dataset and a mount in every worktree,
nor for one serial order over every program that clones or removes files.
Option B is the one to take up when a day looks like 2026-12-27 again.
Loading the table ahead is no option:
it does not shorten the longest round.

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
- The new guest ran CachyOS with kernel `7.3.9-1-cachyos-server`,
  OpenZFS 2.4.5,
  8 vCPUs and 16 GiB,
  35 GiB file-backed pool,
  `zfs_arc_max=4 GiB`,
  about 1.9 million BRT entries,
  while this computer has 61 GiB of RAM,
  a 15.4 GB metadata ARC and 30 processors under heavy work;
  the old guest used a 64 MiB ARC over a 3.5 million-entry table,
  so its 24 s rounds do not carry over.
- The host's exact BRT entry count was not read (no `zdb` run here);
  1.19 to 1.47 million is derived from `bcloneused=39,118,405,632` and a 26.7 to 32 KiB mean block size,
  and the guest table of about 1.9 million entries is above that range.
- What made this computer's particular 106 s and 151 s rounds long was not isolated:
  their 18,238 MB and 35,663 MB reads are all pool reads during the round,
  not only BRT metadata,
  and per-round BRT counters were not recorded before 11:24;
  the new guest shows a fitted table gives 2.5 s clone rounds and an evicted table gives 21.4 s,
  but which of those,
  if either,
  the host's two rounds truthfully were is open.
- The guest's 110,000 files used the size histogram of the 2026-12-25 incident
  (564,
  8,722,
  43,308,
  385,206 and 9,266,762 bytes) scaled to 110,000 files,
  not a fresh histogram of the 11:22 fill's 110,179 entries.
