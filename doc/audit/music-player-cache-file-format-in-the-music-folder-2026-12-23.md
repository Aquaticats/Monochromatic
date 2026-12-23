# Which file format fits the music player's cache in the music folder, measured on 2026-12-23

Written by a Pi writer run on DeepSeek V4.1 Flash,
read by the coordinating session,
checked by nobody else.
It changed no product code.
Its scratch folder named here expires;
what the design needs from it stands in
[the design](../planning/music-player-cache-in-the-music-folder.md).

## Answers first

### Lines of our own code (build, read-all, update, same feature set)

- JSON Lines (serde_json):
  106 code lines (255 non-blank with the dum-dum comments).
- SQLite (rusqlite 0.44.0 bundled):
  123 code lines (255 non-blank).
- Plain sorted binary table:
  85 code lines (199 non-blank).
- Append log with per-record XXH3-64 check and snapshot compaction:
  115 code lines (273 non-blank).
- Segment store without encryption:
  333 code lines for a replica (727 non-blank).
  The real crate store is `package/music-player/truepeak-core/src/cache_store.rs` plus its 8 submodules:
  2,649 lines before stripping AES-GCM (`wc -l` over that file and `cache_store/*.rs`).
- Shared helpers across all five:
  101 code lines.
  Counted as non-blank,
  non-`//` lines per `//region` in `keep/bench-src/`.

### Read time and peak RSS, 1,000,000 invented tracks (3 rounds, one process per read)

- JSON Lines:
  warm 954 ms median [874..1061],
  cold 5,082 ms [2,959..9,348],
  peak RSS 152 MB.
- SQLite:
  warm 1,120 ms [753..1,330],
  cold 2,735 ms [1,709..5,106],
  peak RSS 155 MB.
- Sorted binary:
  warm 503 ms [173..508],
  cold 489 ms [414..533],
  peak RSS 265 MB.
- Append log:
  warm 206 ms [194..331],
  cold 577 ms [545..623],
  peak RSS 272 MB.
- Segments unencrypted:
  warm 1,162 ms [1,072..1,725],
  cold 1,954 ms [1,246..2,224],
  peak RSS 356 MB.

At 100,000 tracks:
warm 68,
84,
25,
25,
85 ms;
cold 859,
565,
44,
46,
108 ms;
peak RSS 17,
20,
29,
29,
38 MB.
At 5,000 tracks:
warm 3.0,
3.6,
1.3,
1.0,
2.6 ms;
cold 3.8,
3.6,
1.4,
1.1,
2.1 ms;
peak RSS 4 to 5 MB.
Every format returned the same library checksum at each size (`keep/summary.txt`).
RSS for sorted,
log and segments includes a whole-file read buffer;
jsonl and sqlite stream.

### Size on disk (logical bytes; 1 file each except segments)

- 1,000,000 tracks:
  sorted 113,778,200 (1 file);
  segments 120,008,780 (3 level files + 1 manifest = 4 files);
  log 121,778,196 (1);
  sqlite 142,180,352 (1 after clean close);
  jsonl 214,515,397 (1).
- 100,000:
  sorted 11,320,685;
  segments 11,948,106 (4);
  log 12,120,681;
  sqlite 14,159,872;
  jsonl 21,395,392.
- 5,000:
  sorted 566,318;
  segments 602,183 (3);
  log 606,314;
  sqlite 716,800;
  jsonl 1,069,968.
Per track at 1M:
  sorted 113.8 B (4 + path 60.8 average + payload 49),
  log plus 8 B check,
  segments plus chunk padding and index,
  sqlite 142 B,
  jsonl 214.5 B.
  Dataset paths average 60.8 bytes (max 139),
  91.8% hold non-ASCII scripts.

### Bytes written on change (`wchar` from `/proc/self/io`, identical all 3 rounds; no format fsyncs on update)

- At 1,000,000 tracks,
  one change:
  log 113 B;
  sqlite 8,256 B;
  segments 8,283 B;
  sorted 113,778,200 B;
  jsonl 214,515,397 B.
- At 1,000,000 tracks,
  a thousand changes:
  log 121,941 B;
  segments 127,068 B;
  sqlite 8,216,040 B;
  sorted 113,778,200 B;
  jsonl 214,514,718 B.
- At 100,000:
  one:
  log 117,
  sqlite 8,256,
  segments 8,281,
  sorted 11,320,685,
  jsonl 21,395,392;
  thousand:
  log 121,498,
  segments 127,066,
  sqlite 8,191,392,
  sorted 11,320,685,
  jsonl 21,394,755.
- At 5,000:
  one:
  log 118,
  sqlite 8,256,
  segments 8,278,
  sorted 566,318,
  jsonl 1,069,968;
  thousand:
  log 121,278,
  segments 127,063,
  sqlite 1,429,624,
  sorted 566,318,
  jsonl 1,069,313.
SQLite pays 8.2 KB per scattered row (one 4 KiB page into the WAL per touched page);
  its 1,000-row batch at 1M took 2,107 ms median [206..2,741] against 6.9 ms for one row.
  Segments floor is two 4 KiB chunks (data + index) plus a 70 to 100 B manifest.

### What is left after a write cut short, and how the reader notices (200 tracks, 512 sampled offsets; `keep/tear.log`)

First state `s1=1c3b4faba94e0708`,
second `s2=3277ebcd4aabcec4`.
- JSON Lines:
  rewrite is temp + rename,
  so the live file is never torn (a `.tmp` sibling remains).
  Reader on a cut file:
  511 of 512 truncations refused ("jsonl truncated last line"),
  1 (cut to 0) returned an empty library silently.
  512 bit flips:
  433 errors,
  78 silently wrong libraries.
  It has no checksum.
- SQLite:
  closed database file truncation:
  510 errors,
  2 silently wrong libraries.
  Bit flips:
  172 unchanged,
  232 silently wrong libraries,
  108 errors (no page checksums).
  WAL cut at all 256 offsets returned the old state;
  deleting the WAL returned the old state (WAL frames are checksummed,
  a torn commit is dropped whole).
  Write protocol:
  `facts.db`,
  `facts.db-wal`,
  `facts.db-shm` belong together.
- Sorted binary:
  truncation 511/512 "binary checksum mismatch",
  1 "header short";
  bit flips 511/512 checksum mismatch,
  1 bad magic.
  Never silent,
  never partial.
  Write protocol:
  temp + rename,
  live file is old or new.
- Append log:
  truncation 508 cuts inside the snapshot refused ("log torn snapshot at record ..."),
  3 cuts inside the appended tail returned the old state (partial frame dropped,
  `clean=false`),
  1 header short.
  Bit flips 508 snapshot errors,
  3 tail flips returned the old state,
  1 bad magic.
  Write protocol:
  snapshot replaced by temp + rename;
  changes appended after it;
  a cut-short append loses only the incomplete frame.
- Segments unencrypted:
  segment cuts 256/256 old state;
  segment bit flips 256/256 old state (bad chunk check drops that segment);
  manifest cuts 83 old,
  1 new (uncut);
  manifest bit flips 84/84 old;
  deleting the new segment old;
  deleting the new manifest old.
  Never wrong data,
  never a hard error;
  the last save is lost.
  Write protocol:
  segment files per level plus alternating manifests;
  merges fsync output and manifest before deleting replaced segments (`cache_store/writes.rs:69-75`).

### Works on only an open file descriptor?

Tested by opening a file,
unlinking it,
and reading/updating through `/proc/self/fd/N` (`keep/fd-test-unlinked.log`):
- JSON Lines,
  sorted binary,
  append log read fine with only the fd,
  checksum matches.
  The log's one-track update also succeeds through the same fd (106 B appended,
  checksum became `s2`);
  only snapshot compaction needs a sibling temp file and rename.
- SQLite read fails ("unable to open database file") and update reports "no such table:
  facts".
  With the real path present (renamed directory,
  `keep/fd-test.log`),
  SQLite "worked" only because SQLite resolved the symlink and created `facts.db-wal` beside the real path;
  a content provider fd has no sibling path.
  rusqlite takes a path,
  not an fd.
- Segments:
  one named file per level plus manifest;
  reading worked with per-file fd symlinks,
  an update creates new sibling files.
  One fd is not enough;
  the format joins `Path` names (`cache_store.rs:187`).

### What a sync program sees

- JSON Lines,
  sorted binary:
  one file replaced by rename (a `.tmp` during the write and after a crash);
  one file change,
  but 114 to 215 MB uploaded per change at 1M.
- Append log:
  one file grows by 113 B to 122 KB per batch;
  compaction briefly adds `facts.log.tmp` and replaces the file.
  One file,
  small deltas.
- SQLite:
  `facts.db`,
  `facts.db-wal`,
  `facts.db-shm` belong together during writes (WAL is fixed by `doc/decision/music-player-sqlite-rusqlite.md`);
  a sync copying them at different moments pairs a db with another moment's WAL.
  After clean close one file remains.
- Segments:
  several files belong together (`s{id}-a0-l{level}` plus `manifest-a`/`manifest-b`).
  Our trials show a manifest copied before its segment yields the old state (safe,
  last save lost),
  never wrong data.
  Merges add a segment then delete old ones,
  a transiently larger file set.

### Where a million or a billion breaks each

At 1M all five work:
the in-memory library is about 150 MB (paths plus struct);
sorted and log read in 0.2 to 0.5 s warm,
jsonl and sqlite in about 1 s;
cold 0.5 to 2.0 s binary,
2.7 to 5.1 s sqlite/jsonl on a busy host.
Per-change writes at 1M:
jsonl 214 MB,
sorted 114 MB,
sqlite 8.2 MB per 1,000 rows,
log 0.12 MB,
segments 0.13 MB.
At 1B (linear extrapolation,
not built):
jsonl about 214 GB,
every change rewrites it,
warm read about 16 minutes;
sqlite about 142 GB,
warm read about 19 minutes,
hours to build;
sorted about 114 GB,
rewrite per change,
warm read about 8.4 minutes;
log about 122 GB,
warm read about 3.4 minutes,
and its compaction would rewrite 122 GB (over 3 hours at 10 MB/s on a slow card),
so compaction must be abandoned or the format breaks;
segments about 120 GB across bounded level files,
and the real store's merge and bucket spill were measured in the design at 10M under a 168 KiB cap (554 MB read,
1.9 GB bucket files,
`doc/planning/music-player-peak-cache-privacy-design.md` section 7),
while my replica without merge sorts all records in memory on read.
All break at 1B first on the in-memory library (roughly 150 GB),
which the design's capped `preload` already acknowledges.

### Ranking

1. Append log with per-record XXH3-64 check and snapshot compaction.
2. Segment store without encryption.
3. SQLite.
4. Plain sorted binary table.
5. JSON Lines.

Adjacent reasons:
- 1 over 2:
  both never return wrong data after a cut,
  but the log is one file with a 113 B change write against 4 files and an 8.3 KB floor,
  206 ms warm read at 1M against 1,162 ms,
  115 lines against 333 (or 2,649 already-owned in the crate),
  and appending works through one fd.
- 2 over 3:
  segments refused every cut and flip (256/256 segment,
  84/84 manifest to old),
  while SQLite returned silently wrong libraries on 232 of 512 flips and 2 of 510 truncations,
  needs three files for sync,
  and cannot run on a bare fd.
- 3 over 4:
  SQLite writes 8.2 KB for one change at any size;
  sorted rewrites 114 MB at 1M and starts a whole-folder sync each time,
  despite SQLite's slower read and no page checksums.
- 4 over 5:
  sorted is smaller (114 against 214 MB),
  faster (warm 503 against 954 ms,
  cold 489 against 5,082 ms),
  checksummed (never silent),
  and JSON rewrites 214 MB per change and corrupts silently on 78 of 512 flips;
  JSON's only win is readability,
  which the brief makes a wish.

What would rule out the first:
compaction writing the whole snapshot into a synced folder (122 MB,
about 12 s at 10 MB/s),
if the design forbids rewriting the whole file again the segment store's 8 KB incremental save wins;
a required cold single-record lookup (the log has no index);
an Android provider that truncates instead of appending or forbids a sibling temp file;
a rule that a bad tail byte must never fall back to the previous state (the log does,
flagged only by `clean=false`).

## How this was measured

Scripts and outputs in `keep/`:
`bench-src/` (three Rust files),
`run_all.sh`,
`aggregate.py`,
`matrix.csv`,
`summary.txt`,
`tear.log`,
`fd_test.sh`,
`fd_test2.sh`,
`fd-test*.log`.
- Rust release bench,
  `cargo build --release --offline`,
  cached crates:
  serde_json 1.0.149 (`float_roundtrip`),
  rusqlite 0.44.0 bundled,
  twox-hash 2.1.5,
  libc 0.2.192.
  Toolchain 1.103.0-nightly.
- Deterministic datasets (seed 42;
  tiny 200 tracks seed 1):
  path below root,
  size,
  time_ns,
  length,
  kind,
  gain,
  peak,
  16-byte content ID.
- Reads in a spawned process each;
  time is `Instant` around the read-all;
  RSS is `getrusage(RUSAGE_SELF)` at exit;
  warm is 2 warm-ups then 1 measured read;
  cold is 1 measured read on a fresh O_DIRECT-written copy (page-aligned 1 MiB buffer,
  buffered tail under 4 KiB,
  fsynced) because `posix_fadvise(DONTNEED)` did not evict on this ZFS dataset (200 MiB stayed at 20 ms) while an O_DIRECT copy read cold first time (1.7 s against 0.05 s warm).
- 3 rounds,
  sizes ascending,
  formats rotated by round;
  session 10:27:05 to 10:30:23 -05:00.
- Updates on a fresh buffered copy per trial,
  1 or 1,000 changed rows,
  `wchar` delta and wall time.
- Cut-short and bit-flip trials at 512 offsets (WAL 256,
  manifest every byte),
  checksum compared to state 1 and 2.
- fd trials via `/proc/self/fd/N` symlinks and inherited fd 3 after unlink.
- All under `systemd-run --user --scope --slice=agent-work.slice --property=CPUQuota=400% --property=MemoryMax=8G --property=TasksMax=1024 --property=RuntimeMaxSec=1500 --expand-environment=no`;
  no synthetic load.
  Host load from other runs spread cold times up to 3 times.
  None of my scopes or processes is left.
- Correctness find:
  with serde_json default features one `length` came back 1 ULP off after a JSON round trip (bits `404d528f5c28f5c2` against `404d528f5c28f5c3`,
  track 69);
  `float_roundtrip` fixed it and all formats then matched.

## What I could not find out

- Real Android behaviour through a folder grant:
  hidden folder creation,
  atomic replace,
  whether an append open appends or truncates,
  whether only a `ParcelFileDescriptor` can be read.
  The fd tests were Linux `/proc/self/fd/N`,
  not a ContentProvider fd.
- What a sync program does:
  none was run;
  sync statements rest on the formats' file sets and the tear trials.
- One billion tracks was not built;
  1B figures are extrapolations from 1M.
- Cold reads on ZFS:
  fadvise does not evict,
  so cold is an O_DIRECT fresh copy;
  the sub-page tail stays warm;
  host load varied cold times up to 3 times.
- RSS for sorted,
  log and segments includes the whole-file read buffer (114 to 122 MB);
  a streaming reader would cut that towards the 150 MB library baseline,
  not remeasured.
- The segment replica omits the real store's size-tier merge,
  resolves newer records by manifest sequence instead of a version byte,
  and does not verify index levels on read;
  merge cost comes from the design doc,
  not my run.
- Read-after-update was checked only at 200 tracks;
  the timed matrix read freshly built files.
