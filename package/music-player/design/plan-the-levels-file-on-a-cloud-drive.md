# The facts file on a cloud drive

A plan,
not yet built.
It asks what the player costs a drive that only knows whole files
while it measures the levels of a large library,
and what to do about it.
The file the question is about is each device's facts file in the hidden folder of the music folder,
which holds facts and levels
([the cache in the music folder](../../../doc/planning/music-player-cache-in-the-music-folder.md)).

## Recommendation

Write the facts file when it has grown by a share of its size,
and when measuring ends,
pauses or the folder is left,
not after every batch;
keep the levels that wait in a journal in the app's own folder.
One file per device stays.

## When the player writes

One write is the same in both apps,
in `truepeak-core/src/music_folder_library/writing.rs`:

1. Open the own file for reading,
   read its length and last record,
   close it (the ownership check).
2. Open it for adding (read and write),
   write one record per waiting level,
   `fsync`,
   read the length and last record,
   close it.
3. Where the file is new,
   or more than half of its records were replaced,
   write a whole new file beside it and rename it instead.
   Measuring a library for the first time never reaches this:
   replaced records end at exactly half.

Android writes through the descriptor its document provider opens with mode `rw`
(`MusicFolderProviderStore.kt`),
the desktop through `std::fs` (`desktop_cache_folder.rs`).

When that happens while measuring differs:

- **Android** writes after every 32 new levels in the measuring service (`PeakSweepService.kt`),
  after every 16 in the background check (`BackgroundSweepRun.kt`),
  and when a run pauses or ends (`PeakSweepCoordinator.kt`).
- **The desktop** writes when the whole queue's measuring is done
  (`controller_measures.rs`,
  `done >= total`),
  and at a rescan,
  a refresh,
  a change of folder and at quit.
  It does not write after batches.
  This is read in the code,
  not watched in the running app.
  A desktop player that is killed during a long measuring loses the levels that were still waiting.
