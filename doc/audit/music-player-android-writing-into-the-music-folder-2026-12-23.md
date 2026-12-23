# How Android behaves when an app writes its cache into the chosen music folder, tried on 2026-12-23

Written by a Pi writer run on DeepSeek V4.1 Flash,
read by the coordinating session,
checked by nobody else.
It used a small app of its own on an emulator with Android 37.2.
Its scratch folder named here expires;
what the design needs from it stands in
[the design](../planning/music-player-cache-in-the-music-folder.md).

## Answers

### 1. Hidden folder and unusual names through DocumentsContract

- `.mono-cache` was created under `primary:Music`,
  kept its name (`name=[.mono-cache] id=primary:Music/.mono-cache`),
  was found again by a child query (`Q1_FOUND_HIDDEN_DIR id=primary:Music/.mono-cache`),
  and accepted a write/read-back `hello-hidden` (`keep/q1-logcat.txt`).
- Asked name -> stored name (`application/octet-stream`):
  `probe.bin` -> `probe.bin`;
  `probe` -> `probe`;
  `.dotfile` -> `.dotfile`;
  `weird.` -> `weird` (trailing dot stripped);
  `trailing ` -> `trailing ` (space kept);
  `semi;colon` -> `semi;colon`;
  `q?.txt` -> `q_.txt` (mime `text/plain`);
  `hash#x` -> `hash#x`.
- Extensions are appended from MIME only when the asked name lacks one:
  `audio/mpeg` `probeaudio` -> `probeaudio.mp3`;
  `text/plain` `probetxt` -> `probetxt.txt`;
  `application/json` `probejson` -> `probejson.json`;
  `image/png` `probeimg.png` unchanged;
  `audio/mpeg` `song.mp3` unchanged;
  `application/octet-stream` `probe_noext` unchanged.
- Existing names are never overwritten on create:
  the provider makes `target (1).bin`,
  `gen2 (1).dat` (`q2seq-logcat.txt`,
  `q2unique-sd.txt`).

### 2. Replacing a file without a missing or half-written moment

- `renameDocument` over an existing name is **not** replacement:
  it made `target (1).bin` (then `(2)`,
  `(3)`,
  `(4)`) and left `target.bin` untouched (`q2seq-logcat.txt`).
- `openFileDescriptor` opened in all modes `w`,
  `wt`,
  `rw`,
  `rwt`,
  `wa`.
  `wt` and `rwt` truncate at open (`statSize=0` before writing);
  `w`/`rw` do not truncate;
  `wa` appends.
  None is atomic in place.
- Rename via descriptor path fails:
  `/proc/self/fd/<fd>` -> `ErrnoException: rename failed: EXDEV (Cross-device link)`;
  raw path from `readlink` (`/storage/emulated/0/Music/.mono-cache/...`) -> `EPERM (Operation not permitted)`.
- Kill mid-operation:
  - `wt`:
    target left 98304 `A` bytes (`q2kill-wt-inspect.txt`);
    `rwt`:
    81920 `A` bytes (`q2kill-rwt.txt`);
    `rw` on 15-byte target:
    81920 `A` bytes (`q2kill-rw.txt`).
  - kill during temp write:
    target intact 15 bytes,
    `replace.tmp` 98304 bytes (`q2kill-tmpwritekill.txt`).
  - kill after complete temp,
    before rename:
    target intact,
    temp full 327680 bytes (`q2kill-renamekill-fulltmp.txt`).
  - delete target then rename,
    kill between:
    target **missing**,
    `delrename.tmp` full 327680 bytes (`q2kill-delrename-writer.txt`,
    `q2kill-delrename-left.txt`).
- Rename to an unused name works:
  `gen1.tmp` -> `gen1.dat` (readback `GEN1:PAYLOAD`),
  `gen2.tmp` -> `gen2.dat` (`q2unique-sd.txt`).
- Safest measured way:
  write a new uniquely numbered file (`genN.tmp`),
  `fsync` (returns 0),
  close,
  then `renameDocument` to an unused final name (`genN.dat`).
  Never rename over the live name and never delete it first.
  The reader lists the folder,
  ignores `.tmp`,
  picks the highest generation whose length+checksum (header or sidecar) validates,
  and falls back to the previous valid generation.

### 3. Native descriptor and read timings

- On the SAF fd (131,
  raw path `/storage/emulated/0/Music/.mono-cache/native-probe.bin`,
  `q3-native.txt`):
  `fstat`,
  `pread`,
  `pwrite`,
  `fsync`,
  `ftruncate` (4 and 1024),
  `mmap` read-only and read-write shared,
  `fcntl(F_SETLK)` lock/unlock all work;
  **`flock` fails errno 38 ENOSYS (Function not implemented)**.
- Cold-process read from query start to last byte (`am force-stop`,
  fresh launch,
  no root so page cache warm;
  host load ~30,
  large spread):
  - 1 MB own:
    1.35,
    1.63,
    2.44,
    15.37 ms (median ~2).
    Tree:
    28.4,
    33.4,
    88.0,
    128.4 ms (query 10–70,
    read 14–66).
  - 10 MB own:
    13.5,
    20.9,
    105.4,
    292.4 ms (median ~63).
    Tree:
    65.7,
    92.1,
    153.7 ms (query 5–24,
    read 52–129).
  - 100 MB own:
    288,
    314,
    385,
    501,
    718 ms (median ~385).
    Tree:
    260,
    269,
    544,
    1283,
    1487 ms (query 14–112,
    read 183–1460).
  - Raw rows in `q3-cold-timings.txt`,
    `q3-cold-primary-vs-own-3runs.txt`,
    `q3-cold-primary-vs-own-new.txt`;
    SD-card tree rows separately in `q3-cold-timings-runs2-3.txt`.
    Spread often exceeds the own-vs-tree difference;
    SAF adds query + FUSE round trip.

### 4. Media index and observers for the hidden folder

- `MediaStore.Files` and `MediaStore.Audio` queries for `%hidden-song%` and `%mono-cache%` returned 0 rows after writing `hidden-song.mp3` (4096 bytes) and `hidden-data.bin` into `.mono-cache` (`Q4_FILES_COUNT 0`,
  `Q4_AUDIO_COUNT 0`,
  `q4-logcat.txt`,
  `q4-second-run.txt`).
- MediaStore generation for `external_primary` changed every pass:
  269 -> 283 -> 297 -> 311 (14 each),
  even when overwriting an existing file.
- ContentObservers on `MediaStore.Audio.Media.EXTERNAL_CONTENT_URI` (`PlaybackService.kt:707`) and on the tree root's children URI (`PlaybackService.kt:1551-1554`) got **0 callbacks in 4 s** in three runs (`mediaCalls=0 treeCalls=0`).
- Nuance:
  a file inserted via `MediaStore.Audio` into `Music/.mono-cache/` did get a `MediaStore.Files` row (`id=101`),
  unlike DocumentsContract-created files.

### 5. Two grants kept, grant limit, picker restrictions

- Holding `primary:Music` and `primary:Music/Artist` together (`GRANT_COUNT 2`),
  the earlier `Music` grant listed `song.txt` and `invented.mp3`,
  and `Artist` listed `a.txt` (`q5-logcat.txt`).
  This held after `am force-stop` and after `adb install -r` (`q5-after-reinstall-transcript.txt`).
  Picking Music/Artist does not lose Music;
  both survive restart and reinstall.
- Cap from Android source:
  `MAX_PERSISTED_URI_GRANTS = 512` on Android 11+ (`frameworks/base/services/core/java/com/android/server/uri/UriGrantsManagerService.java:127` on `refs/heads/main`,
  `:118` on `refs/heads/android11-release`);
  128 before Android 11 (`.../UriGrantsManagerService.java:112` at `refs/tags/android-10.0.0_r1`).
  Oldest grants are pruned by `persistedCreateTime` when exceeded (`maybePrunePersistedUriGrantsLocked`).
- Picker (`picker-restrictions.txt`,
  `picker-ui-last-dump.xml`):
  root of primary volume,
  root of SD-card volume,
  and primary `Download` show “Can’t use this folder” / “To protect your privacy,
  choose another folder” with `USE THIS FOLDER` disabled (`enabled=false`).
  `Music`,
  `Music/Artist` and SD-card `Music` were selectable.

### 6. Folder renamed, or card removed

- External rename revokes the grant:
  `mv Music/Artist .../ArtistRenamed` dropped `GRANT_COUNT` 2 -> 1,
  leaving only `primary:Music`;
  `mv Music .../MusicMoved` dropped 1 -> 0 (`q6-rename-mv-transcript.txt`,
  `q6-music-renamed.txt`).
  Restoring the original names did not restore grants (`GRANT_COUNT 0`).
  Files remained intact at the new path/after restore.
- Clean SD-card removal (`sm unmount public:253,80`):
  grant stayed listed (`GRANT_COUNT 1`,
  `tree/0000-0000%3AMusic`),
  child query returned a null cursor (`CHILDREN_NULL`),
  create threw `java.io.FileNotFoundException: No root for 0000-0000` (`q6-sd-unmounted.txt`).
  After `sm mount public:253,80`,
  the same grant listed children,
  created and read `q6test.bin` (`q6-sd-remounted.txt`);
  card files survived.

### 7. Owner’s added question: MediaStore writes without a folder grant

With `READ_MEDIA_AUDIO` and `GRANT_COUNT 0` (`q7-results.txt`,
`q7-logcat.txt`,
`q7check-after-restart.txt`,
`q7check-after-reinstall.txt`):

- `MediaStore.Files`,
  `application/octet-stream`,
  names `cachetest.bin`,
  `.cachehidden`,
  `cachetest2.bin`,
  `cache3.bin`,
  paths `Music/`,
  `Music/.mono-cache/`,
  `Music/SomeFolder/`:
  all `java.lang.IllegalArgumentException: Primary directory Music not allowed for content://media/external/file; allowed directories are [Download, Documents]`;
  no files created.
- `MediaStore.Audio`,
  `audio/mpeg`,
  `Music/invented.mp3`:
  succeeded,
  created `/storage/emulated/0/Music/invented.mp3` with arbitrary bytes,
  URI `content://media/external/audio/media/100`,
  visible in Audio query.
- `MediaStore.Audio`,
  `audio/mpeg`,
  `Music/.mono-cache/invented2.mp3`:
  succeeded,
  created file with arbitrary bytes,
  but returned `content://media/external/file/101` (a `Files` row,
  not in Audio query).
- `MediaStore.Audio`,
  `audio/x-madeup`:
  `java.lang.IllegalArgumentException: Unsupported MIME type audio/x-madeup`.
- `MediaStore.Downloads`,
  `Music/` and `Music/SomeFolder/`:
  `java.lang.IllegalArgumentException: Primary directory Music not allowed for content://media/external_primary/downloads; allowed directories are [Download]`.
- After process restart and after `adb install -r`,
  the grantless app found both accepted files (`Q7CHECK_COUNT 2`,
  stat 18 bytes each).
  `adb shell` (uid 2000,
  another app context) saw both by `MediaStore.Files` query and raw `stat`;
  a media-only query saw only `invented.mp3`.
- One sentence:
  an app without a folder grant cannot keep a non-media cache beside the music through MediaStore (`Files` and `Downloads` reject `Music`,
  unsupported MIMEs are rejected),
  though `MediaStore.Audio` with a real audio MIME will create a file with arbitrary bytes even under `Music/.mono-cache/`,
  indexed only as a file row.

## How it was measured

Private reflink copy `Pixel9CacheProbe.avd` of the owned Pixel 9 Pro Fold AVD (Android 37.2 x86_64 Google APIs image),
headful host-GPU unit on ports 5582/5583,
private `HOME`/AVD dir,
own adb server port 5589 with `-s emulator-5582` on every command.
Probe app `dev.probe.cachefoldertest` (Java + JNI `libnativeprobe.so`,
NDK 30) built with javac/d8/aapt2/apksigner,
driven by `am start --es action ...` and read from `logcat -s CacheProbe:I`.
Folder grants came through the real `ACTION_OPEN_DOCUMENT_TREE` picker driven by UI taps and `takePersistableUriPermission`.
Timings:
force-stop,
1 s wait,
fresh launch,
timer around folder query through last byte;
raw values in `q3-*.txt`.
Host load was ~30–34 on 8 cores,
so timing spread is reported as ranges.

## What could not be found out

- True cold-storage reads:
  no root to drop page cache;
  numbers are cold process with warm page cache.
- The 512-grant cap is from AOSP source only,
  not exercised to 512 on the emulator.
- Physical surprise SD-card removal:
  only clean `sm unmount` / `sm mount` tried.
- No second app with only `READ_MEDIA_AUDIO` was built for question 7;
  “another app” is `adb shell` plus MediaStore collection queries.
- The real `PlaybackService` was not installed;
  its exact observer registration lines were reproduced in the probe app.
- Observer waits were 4 s per run;
  later delayed notifications and manual media scans were not checked.
- Sync programs’ handling of a replaced file was not tested.
- Host load made several timing runs noisy;
  no strictly interleaved control experiment was run.
