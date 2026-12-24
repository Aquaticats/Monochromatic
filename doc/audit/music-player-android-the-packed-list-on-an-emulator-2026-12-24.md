# Android: the packed list tried on an emulator, 2026-12-24

What was tried of the packed list and the steps around it on Android's own runtime,
what held and what did not.
No code is changed.
This page is being written while the run goes on;
a part without a result has not been tried yet.

## What ran

- Main at `9bd69fd46ea` (release build,
  x86_64,
  signed with the debug key,
  installed under an application ID
  with `.main` added) and the published x86_64 APK of `music-player-v0.1.21`,
  both on one emulator.
- Emulator:
  a private copy of the owned AVD,
  Android 17,
  headful,
  host GPU,
  4096 MiB,
  four cores.
  The app's Java heap limit there is 192 MB (`dalvik.vm.heapgrowthlimit`),
  576 MB with `largeHeap`.
- Invented libraries of 90 s silent FLAC files in `/sdcard/Invented`:
  300 songs,
  and 20,000 in 1,000 albums.
  Times are an emulator's:
  compare them with each other only.

## First results

### 300 songs, folder chosen (seconds from the choice; one value each run)

- Main:
  first songs 0.16 and 0.16,
  whole library 0.23 and 0.18.
- 0.1.21:
  first songs 0.30 and 0.18,
  whole library 0.37 and 0.22.

### 20,000 songs, folder chosen (one run each)

- Main:
  first songs 0.32,
  whole library 8.7;
  Java heap 15 MB,
  total PSS 72 MB.
- 0.1.21:
  first songs 0.20,
  whole library 6.8;
  Java heap 47 MB,
  total PSS 99 MB.

### 20,000 songs, cold start, main at `9bd69fd46ea` against 0.1.21

- 0.1.21:
  first songs 1.0 s after the start,
  all 20,000 listed about 18 s after it (one run).
  The sweeps that measure levels were running,
  so this is far slower than the first walk.
- Main:
  in one run 19,968 were listed 21 s after the start.

### Scrolling and page changes, 20,000 songs (gfxinfo, two turns each, milliseconds)

- Page changes:
  0.1.21 90th percentile 25 and 23,
  janky 18 and 19 of 303 frames;
  main 24 and 23,
  janky 14 of 287 and 13 of 298.
  The 99th percentile was 48 and 57 on 0.1.21,
  89 and 109 on main.
- Fast scroll to the end of a 500-song page and back:
  0.1.21 90th percentile 23 and 16,
  janky 38 and 24 of about 207;
  main 32 and 23,
  janky 44 and 35 of about 198.
  Main is somewhat worse;
  the run-to-run spread is as large as most of the difference.

### Search, a hit, shuffle (main at `9bd69fd46ea`, 20,000 songs)

- A letter,
  `harbor` and `Xylophone` answered in under 1 ms each by the app's own log,
  with all 20,000 known.
- Opening the hit `Xylophone Quixotic` played that song.
- Shuffle all,
  next,
  next and previous:
  the media session's title followed,
  and previous returned to the song before.

### The same on 0.1.21

- The folder list shows a letter again after a section's last folder (for example `C` after `Case`).
