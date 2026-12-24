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
