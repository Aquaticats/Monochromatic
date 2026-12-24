# Android: the packed list tried on an emulator, 2026-12-24

What was tried of the packed list and the steps around it on Android's own runtime,
what held and what did not.
No code is changed.
Unapproved:
one run made and checked this.

## In short

- On a folder of up to 20,000 songs,
  the packed list held:
  the whole list loaded,
  search answered at once,
  a hit opened the right song,
  shuffle,
  next and previous agreed with each other,
  and there was no crash and no ANR in the whole run.
- Right after a folder was chosen,
  main held about a third of the Java heap that 0.1.21 held.
  After a restart,
  with levels being measured,
  it held **more** than 0.1.21 (48 against 37 MB).
- Fast scrolling and the slowest frames of a page change may be somewhat worse on main;
  two turns do not settle it.
- The library of 100,000 songs could not be put on the emulator,
  so it is **not** tried.

## What ran

- Main at `9bd69fd46ea` (release build,
  x86_64,
  signed with the debug key,
  installed under an application ID with `.main` added) and the published x86_64 APK of `music-player-v0.1.21`,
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
  20,000 in 1,000 albums,
  and one folder of 18,768 songs (the part of the 100,000 library that arrived).
  Names with é,
  other scripts,
  emoji,
  `%` and `#`,
  songs in the root,
  folders two and ten deep,
  and names that differ only in case (in different folders).
  Times are an emulator's:
  compare them with each other only.

## Results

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

### Memory a song, Java heap

- Release build,
  right after the folder was chosen (`Dalvik Heap` allocated,
  garbage included;
  one run each):
  from 300 to 20,000 songs main grew by about 550 bytes a song,
  0.1.21 by about 1,000.
- Debug build of main at `617f895b7c4`,
  after a forced collection (`am dumpheap -g`) and 45 s of measuring levels:
  about 1,030 bytes a song.
  This is well above the 563 to 586 of the JVM tests.
  It holds what the screen,
  the measuring and the loaded levels keep too,
  and which of those makes the difference was not looked at.

### Java heap after a restart, 20,000 songs, levels being measured

`dumpsys meminfo`,
after the page changes and the scrolling,
two turns each:

- 0.1.21:
  Java heap 36 and 38 MB,
  total PSS 95 and 95 MB.
- Main at `9bd69fd46ea`:
  Java heap 48 and 48 MB,
  total PSS 97 and 98 MB.

The number counts pages the heap holds,
garbage included.
Why main is higher here was not looked at.

### One folder of 18,768 songs (main at `617f895b7c4`)

- Folder chosen:
  first songs after 2.6 s,
  all 18,793 after 3.0 s.
- Fast scroll while the levels were measured:
  90 frames,
  37 janky,
  90th percentile 48 ms,
  99th 101 ms
  (not comparable with the 20,000 runs,
  and not run on 0.1.21).
  `dumpsys meminfo`:
  Java heap 56 MB,
  total PSS 106 MB.
- A search for `Harbor` showed hits from that folder.

### TalkBack (main at `617f895b7c4`, a page of 500 songs, read by touch with speech shown on screen)

- Title:
  `Artist 06. Heading`.
- The playing row:
  `Selected. Gentle Window 003281. 1:30. Button. In list. 525 items`.
- Other rows:
  `Not selected. Idle Window 003283. 1:30. Button`.
- After a page change:
  `Artist 03. Heading`,
  then `Not selected. Amber Ember 001500. 1:30. Button. In list. 525 items`.
- An album heading:
  `Album 0075`.
  The code marks it as a heading;
  the word was not seen in the captured line.
- Swipes sent through the emulator console did not move TalkBack's focus one item at a time,
  so reading order by swipe is not tried.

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

## After main moved: the two own files read on two threads, and the walk that keeps only what differs

These results are from a build of main at `617f895b7c4` installed over the one before,
on the folder of 20,000 songs that held its cache already.

### Five cold starts

- All five listed all 20,000,
  put the last place back (the same song,
  paused at 0:25,
  91 of 500),
  and found nothing left to measure (`PeakSweepService not started readable=true work=0`),
  so the levels came back too.
- From the process start to the whole list:
  13.8,
  12.2,
  11.5,
  23.2 and 20.1 s.
- No `the music folder store could not be asked`,
  no `failed with code`,
  no exception,
  no `ANR`.
- Each start logged `could not seal the selected track; keeping the stored selection` twice.
  The place still came back.
  Whether main before the merge or 0.1.21 log it too was not settled.

### Rescan after a song was added, one renamed and one deleted while one played

- While the app stayed in front,
  nothing changed in 20 s and nothing was logged.
- On return to the app:
  `a rescan follows`,
  13 s of walking,
  `reconciled 20000 tracks`.
  The added and the renamed song were found by search,
  the old names were gone,
  and playback went on.
- The folder was walked a second time 10 s after the first walk.

## Things to look at

None of these is shown to be a fault,
and none was mended.

- `could not seal the selected track` on each cold start with a selected track:
  choose a folder,
  play a song,
  pause,
  force-stop,
  start.
  The same starts logged `keystore answer=Lost reason=sealed_file_missing`.
  The place came back each time.
- A return to the app walks the folder twice,
  10 s apart.
- The 99th percentile of page changes,
  89 and 109 ms on main against 48 and 57 ms on 0.1.21.
- A cold start lists 20,000 songs in 12 to 23 s while the first walk of the same folder took 7 to 9 s.
  0.1.21 did the same in its one run (18 s).

## Not tried

- The library of 100,000 songs with one folder of 30,000.
  The emulator's shared storage took about 12 new files a second in the large folder.
- The songs with special names opened one by one (their folders were listed;
  all 300 songs of the small library were counted).
- On 0.1.21:
  search,
  a hit,
  shuffle,
  rescan,
  TalkBack and the large folder.
- Frames and cold starts of the library of 300.
- Time to open the largest folder on its own,
  and scrolling all the way to a page's end.
- A phone,
  sound,
  and the device's music library.
