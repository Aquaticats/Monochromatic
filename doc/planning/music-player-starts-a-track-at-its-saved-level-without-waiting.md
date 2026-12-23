# The music player starts a track at its saved level without waiting

Status:
confirmed by the owner on 2026-12-22 ("Yes,
build it,
and smooth out the level change so it's max 1dB/s"),
built,
and on `main` since `53264c81116` (2026-12-23).
No release carries it yet.
A Pixel 6 has run it since 2026-12-23.
It [showed three older faults](#what-the-pixel-6-showed-with-a-library-of-4414-tracks),
and [runs without them](#what-the-pixel-6-showed-after-the-older-faults-were-mended) since the same day.
It covers problem 3 of the music player review of 2026-12-18
(`Music player review.html`,
rechecked on 2026-12-22):
"Android plays each track at full level until its gain arrives".

## What the owner decided on 2026-12-22

- On how long a start may wait for its saved gain:
  "The cache should be designed to coorperate with what we want to do -
  there should be essentially no situations where we click on a track but the peak cache haven't arrived.
  No delay,
  even if it's the edge case of the edge case."
- On a quiet track's first play,
  where the measurement says the level may rise:
  "Raise it at once".
- On which apps take their gains from memory:
  "Both apps",
  from a table built once in the shared `truepeak-core` crate.
- On which gains stay in memory:
  "Every track,
  preferring what can start next,
  evicting at memory bonds."
- On caching in general:
  "We're supposed to measure and cache on disk and cache in memory aggressively and only evict what doesn't fit."
- On the memory limit:
  "Add a setting to the music player to allow users to tune the mem limit",
  set with "Minus and plus buttons,
  plus allow putting in a number."
- On a gain that arrives after the start:
  "smooth out the level change so it's max 1dB/s".

An older decision stands:
on a cache miss the measured gain is applied mid-song when it lands
(`doc/handover/music-player-android-port.md:1133`).

## What happened before

Android:

- `RustEngine.load` sets the gain to 1.0 before the new file is open
  (`package/music-player/android-app/app/src/main/kotlin/dev/monochromatic/musicplayer/RustEngine.kt:805`).
  The audio callback reads that value at once,
  so the track still playing jumps to full level.
- The saved gain is looked up only after the native load,
  and is applied when the answer returns to the main thread.
- A track that cannot be looked up plays at 1.0 throughout (`RustEngine.kt:894`).
  A failed measurement already answers the ceiling gain,
  0.891 (-1 dB),
  in `package/music-player/android-app/rust/src/service_jni_support.rs`.

Desktop:

- `Controller::prepare_peak_for_path` asks the cache actor for the gain
  and waits for the reply with no time limit
  (`package/music-player/desktop-app/src/peakcache_handle.rs:158`).
- `Controller::lookup_visible_tracks` waits for the actor in the same way when the visible rows change
  (`package/music-player/desktop-app/src/controller_measures.rs:112`).
- The controller's thread also fills the audio ring,
  which holds one second of sound.
- An unmeasured track already starts at -1 dB.

How long these waits get has not been measured.

## The rule

A start reads its gain from memory and never waits for the cache.
When the gain is not there,
the track starts at -1 dB with no delay,
and the level moves to the gain when it arrives,
by at most 1 dB per second.
No path plays a track at full level unless its measurement says so.

## The table of gains

One table in `truepeak-core`,
used by both apps.
It holds the gain of each measured track and nothing else of the cache:
an 8-byte key made from the track's path or address,
and the 4-byte gain.
The key is there so that a changed track list can never give a track another track's gain.
4,500 tracks take about 54 KB,
and a million about 12 MB.

- Written by the cache actor alone,
  read by anyone without a lock and without a message to the actor.
  Snapshots are swapped with `arc-swap`,
  which `search-core` already uses for the Search index.
- Filled as soon as the cache unlocks,
  in this order:
  the saved track,
  the folder being played,
  the open page,
  Search results on screen,
  then the rest of the library in slices,
  so that other requests to the actor are answered in between.
- Kept current:
  every new measurement replaces its entry,
  and a file that was replaced or removed drops it.
- Bounded by the owner's cap for this part,
  `min(100 MB, total memory / 128)`,
  as a share set in `cache_budget.rs`.
  At the bound the entries that cannot start next leave first.
- A locked cache leaves the table empty.
  It never records "unmeasured" for a track it could not look up.

The desktop sweep already reads every page's decisions after a folder loads
(`package/music-player/desktop-app/src/measure/page_peek.rs`),
so filling the table there reads nothing more.
Android reads the library's records once in the background after each launch.
The cache design measured one read of 4,500 tracks at 13 ms on a hard drive and 22 ms on an SD card
(`doc/planning/music-player-peak-cache-privacy-design.md:497`).
It has not been measured on a phone.

## The cache itself in memory

Both apps also hold the cache's own records in memory:
`Library::preload` runs at idle,
after the first screen and the gains of the tracks that can start next.
Neither app calls it today.

- One read serves both:
  the rest of the table is filled from the records `preload` brought in.
- Later page reads,
  Search results and the analysis then find their records in memory.
- `preload` reads nothing today when the records do not all fit.
  It changes to hold as many as fit.

## The memory limit is a setting

Settings on both apps lets people change the cap for the table and the cache together
(`package/music-player/design/decisions.md`,
D144).
Automatic is the default and is the cap named in the section on the table.
A change applies while the app runs:
`truepeak-core` takes a new cap for an open cache and its table,
evicts what no longer fits,
and `preload` fills what a higher cap allows.

## How a late gain is applied

The level moves in even steps of decibels,
sample frame by sample frame,
at 1 dB per second of played sound,
up or down,
until it reaches the measured gain.
One piece of code in `truepeak-core` does it for both apps.

- It runs only for a gain that arrives during a track.
  A new track begins at its own starting gain at once.
- It does not touch the volume control.
- It stands still while playback is paused,
  and goes on from where it was after a seek.
- A loud track takes longer to come down:
  one that peaks at +3 dBTP starts 3 dB over the ceiling and stays over it for up to 3 seconds after its gain arrives.
  The owner's limit of 1 dB per second sets this.

## How a start works on Android

1.  `load` reads the table.
    It does not touch the gain of the track still playing.
2.  On a miss it asks for the gain while the file opens,
    without delaying anything:
    the cache first,
    and a measurement when the cache has nothing.
    An answer that is there by the native load is used.
    Quick skips through unmeasured tracks may each start a measurement.
    That is fine:
    each result is saved,
    and the analysis would do the same work later.
3.  The starting gain travels with the load:
    `nativeEngineLoad`,
    `Engine::load` and `Command::Load` each take it.
    The worker stores it after it closes the old output and before it starts the new one.
4.  A gain that arrives after the native load goes through the same command queue as the load.
    Written directly,
    as today,
    it could land before the worker handles the load,
    and the load's starting gain would then overwrite it.
5.  A start that had its gain asks nothing more,
    so its level does not change during the song.
6.  When the new file cannot be opened,
    the track that stays loaded gets its own gain from the table.

The table is filled and read in the native service,
so starts from the notification,
a headset or a car work without the app's window.

## How a start works on desktop

1.  `prepare_peak_for_path` reads the table on the controller's thread.
2.  A miss starts the measuring thread as today,
    and that thread asks the cache before it measures.
3.  Lookups for visible rows answer by message,
    so scrolling does not make the controller's thread wait either.

The other waits on the actor stay as they are:
opening a folder,
restoring the saved session and quitting.
None of them is a start of a track.

## What can still start at -1 dB and change once

- A start before the table has its entry after launch.
  On Android the lookup during the file open covers part of this.
- A track that has not been measured yet.
  This is the large case:
  the first analysis of a new library,
  or of a cache that had to start again.
- A track whose entry was evicted at the memory bound.

None of them delays the start.
On desktop the change is heard up to a second after the gain arrives,
because samples already in the ring are not changed.

## What this change leaves out

- A lower start for unmeasured tracks (problem 5).
  Until then,
  an unmeasured track that peaks over full scale still passes the ceiling until it is measured.
- Moving the next track to the front of the analysis.
  The analysis already measures every new file right after a library loads.
- Drawing the shuffle pick early,
  which a table of every track makes unnecessary.
- A release.

## Checks

- The table:
  a read while the actor is held busy returns at once,
  a new measurement replaces an entry,
  a replaced file misses,
  and at the bound the tracks that can start next are the ones kept.
- The late change:
  no second of sound moves by more than 1 dB,
  up or down and at every sample rate,
  it ends exactly at the measured gain,
  and a new track is not affected by the change of the one before.
- `preload`:
  a page read after it touches no file,
  and records that do not all fit are held as far as they fit.
- Android worker:
  a load's starting gain is in force before the first new sample,
  the old track's gain is unchanged until then,
  and a later gain sent after the load wins.
- Android Kotlin:
  a gain in the table,
  a gain that arrives while the file opens,
  no gain,
  a failed lookup,
  a failed open,
  and a second tap while the first is still opening.
- Desktop:
  a start and a scroll both finish while the cache actor is held busy.
- Each guard is removed once to show that its test fails.
- On an emulator,
  and on the owner's phone when it is attached:
  the gain in force at each start,
  the time from launch until the table is filled,
  and the time until the first row can be tapped.

## What the emulator showed on 2026-12-23

A private copy of the Pixel 9 Pro Fold AVD,
40 invented tracks of known true peak,
the app built from `4386d6ec1b0` of the branch `feat/music-player-track-starts-at-its-saved-level`.

- Starts of measured tracks by tap,
  next,
  previous,
  end of track,
  Search,
  shuffle,
  notification and media keys all took their gain from the table,
  and each gain was the one the file's true peak asks for.
- From the tap command's end to the start line:
  52 to 81 ms with the gain in the table (5 runs),
  63 to 148 ms without one (7 runs).
- A late gain,
  measured from the recorded output in windows of 100 ms:
  +0.999914 dB per second for a quiet file and -1.000022 for a loud one.
- Ten quick skips through measured tracks:
  ten starts from the table.
  Through unmeasured ones:
  nine at the ceiling gain and one from the cache while the file opened.
- A replaced file started at its new gain after a rescan,
  and at the old one again once it was put back.
- After a force stop,
  five launches:
  the table was filled 1203 to 3224 ms after the launch,
  and the earliest tap a script could make found no gain in four of them.
- The first Play by media key after the process was gone resumed nothing,
  in every try:
  the sealed saved track was read 4 to 12 ms before the cache unlocked.
  It dates from `c31335dacfc` (2026-12-19).

### What the desktop app played on the same day

The release build of the branch in a headless compositor,
recorded from a private PipeWire null sink,
five runs of each.

- Measured tracks started at their own level and stayed there:
  0.7130007 for a loud file in every window of 100 ms,
  1.000 within 0.03 dB for a quiet one.
- Unmeasured ones started at 0.89125 and moved at +1.004 (median) and -1.000 dB per second,
  from 1.3 to 1.6 s after the click,
  which is how long the probe of a long file takes.
- Skips by click,
  next,
  previous and at the end of a track,
  with the same and with another sample rate,
  changed no track's level up to its last sample.
- From the click to the first sample:
  18 to 27 ms in the median.
- After a restart,
  the earliest click a script could make started at its own level in ten of ten launches,
  508 to 796 ms after the launch.
- A seek during a level change jumped by 0.80 to 1.87 dB,
  because the level went on from the audio decoded ahead and not from what was heard.
  With that mended (`8a27f75db8a`),
  50 seeks during a change left a step of 0.020 to 0.053 dB,
  which is the change going on through the short silence of the seek,
  and it went on at 1.000 dB per second;
  40 seeks at a settled level changed nothing.
- A restored track whose gain arrived while it waited paused began at that gain in 11 of 11 plays.
  Played before the gain arrived,
  it began at the ceiling gain and moved at 1 dB per second.
- A seek back over a staged track no longer leaves the old track at the ceiling gain:
  in ten of ten it moved to its own.
- A long loud track played at its estimate,
  0.45 dB below its exact gain.
  That is the sampling of long tracks with its margin
  ([the shared core](../../package/music-player/truepeak-core/README.md)):
  the background pass measures every track exactly except the selected one,
  and this library held no other.

### What the emulator showed about the memory setting

Same AVD copy,
4 GiB of memory,
40 invented tracks.

- With 1 MB saved,
  three launches of three applied the limit 2 to 3 ms before the cache service was created,
  and the table filled afterwards.
- Automatic was 30 MB,
  which is 3912 MB divided by 128;
  9999 typed became 3912.
- A limit changed from 30 to 16 MB while a track played loaded nothing and moved no level in the log,
  and the next starts took their gain from the table.
  The sound itself was not recorded.

### What the emulator showed about the first start after a launch

A copy of the same AVD,
34 invented tracks,
all measured,
the app built from `adb68890c98`.

- The first Play by media key with the process gone resumed the saved track in 20 of 20 tries:
  350 to 425 ms after the key following a force stop,
  460 to 725 ms following a background kill.
- All 20 began at the ceiling gain:
  the table was filled 7 to 30 ms after the start.
- Of 20 taps made as early as a script could after a launch,
  13 began at the ceiling gain,
  3 with a gain from the cache while the file opened and 4 from the table.
  In 12 of the 13 the table was filled before the track started,
  but only the beginning of the load had looked into it.
- The wait for a slow unlock never happened there:
  the cache was unlocked 5 to 70 ms before the Play request was answered.
  Tests on the host cover it.

So a start looks into the table once more just before it plays,
and the saved session keeps the gain of the saved track.

Both gaps are closed.
Measured again on the same day at `186ade6afeb`,
with 40 invented files:

- Play by media key with the app's process gone began at the saved track's own gain in 20 of 20
  (`source=saved-session`),
  ten after a force stop and ten after `am kill`.
  Six of them were recorded:
  their first 100 ms are at that gain,
  and it stays flat.
- The earliest tap a script could make after a force stop and a launch began at the track's own gain in ten of ten
  (`source=table`).
  The table was filled 11 to 119 ms before the start,
  in some launches only after the tap.
- A track restored paused and then played in the window began at its own gain in five of five,
  and did not slide.
- A saved file replaced by a louder one while the app was gone began at its old gain and moved to its new one,
  0.92 dB lower,
  within 1.1 s,
  at no more than about 1 dB per second.
- A media key for a loaded track,
  playing or paused,
  leaves the player's notification and its controls in place.
- Play in the notification while a call holds the audio ended the app before `0df6734e148`,
  in three of three presses with the app in the background,
  about 40 s after the press:
  media3 enters the foreground only for a player that is set to play.
  With that commit the app lived through ten of ten,
  its notification kept its controls,
  and the service left the foreground again.
  Without a call the same button played in ten of ten,
  a notification swiped away stayed away in three of three,
  and Play worked again after the call.
- The Memory row stands in line at the usual and at the largest font,
  on both screens,
  light and dark,
  and stays whole above the keyboard.

An emulator's times are not a phone's,
and it has no hardware keystore,
headset or speaker.

### What the Pixel 6 showed with a library of 4,414 tracks

The build of `53264c81116`,
installed over 0.1.21 on 2026-12-23,
Android 17:

- Skips while the app was open took their gain from the table in five of five starts.
- A session restored after the process was gone began at its saved gain
  (`source=saved-session`).
- The first start after the update had no gain,
  because 0.1.21 had saved none.

Three faults showed,
all of them in 0.1.21 too:

- The cache opened 11 s and 14 s after the process started,
  both times through the files' sizes and times,
  after the whole library scan.
  The keystore did not open it,
  and no log line says why.
  Until then no track has its level,
  and Play by a media key waits.
- After a scan,
  the thread that owns the cache opened every Opus file of the library through Android's file provider.
  A press on Previous saved the session on the main thread,
  waited for that thread for more than ten seconds,
  and Android closed the app.
- `PeakSweepService` ended the app with `ForegroundServiceStartNotAllowedException`
  when the measuring was asked for in the background.
  The phone had recorded the same on 2026-12-20.

The owner added two on the same day:
"opening the app from a cold start makes me wait 1s visibly before showing anything,
which is bad too"
and "On a normal launch it should not even have to show the "loading your library" screen."

- The first frame came after 599 to 656 ms (five cold starts,
  a sixth took 1,307 ms),
  and after 500 to 565 ms (nine) once the app was compiled.
  In one compiled start of 474 ms from the process start to the first frame,
  408 ms had passed when the native library began to load:
  the app process runs a whole `ZygoteInit` of its own on this phone,
  before any code of the app.
  The app's own share was 66 ms.
  An installation through `adb` had left it uncompiled (`run-from-apk`),
  while the phone's other apps are compiled in full.
- The app saves no track list.
  With a chosen folder it walks that folder through the Storage Access Framework at every launch,
  about 10 s for 4,414 tracks.
  Asked whether to save an encrypted list,
  the owner answered "Surely there is a better way and the cache already saves it?"
  The cache holds only keyed hashes,
  so no name can be read back from it.
  Android's own media index holds 4,413 of the 4,414 tracks of that folder,
  and answered in about a tenth of a second (1,144 ms for a shell query that reads nothing,
  1,234 ms for all rows,
  medians of three).
  So Android lists the library from that index at launch,
  and the walk of the folder follows unseen,
  for what the index lacks.
- Desktop walks 4,946 files of the same library in 18 to 373 ms on the owner's computer,
  so it saves no list either.

The emulator showed none of the three faults:
its library had 40 files,
none of them Opus,
and its keystore answered.

### What the Pixel 6 showed after the older faults were mended

Build `4c84d34d432` of `fix/music-player-faults-a-large-library-on-a-phone-showed`,
signed with the release key and installed over the earlier one on 2026-12-23,
with the same library of 4,414 tracks.
The owner allowed it for the session:
"I'm giving you standing authorization to mess with my phone and sign this session."
Media was muted,
and lines with addresses of tracks were dropped on the phone.

- The first start after the update opened the old cache after two seconds,
  by an Opus lock,
  and started no new one.
  The analysis found 4,413 tracks measured and measured none;
  the last is an AAC file the app cannot decode.
- That build could not reach the keystore,
  and neither could any release before it:
  R8 removes Kotlin methods that only Rust calls,
  and no rule kept the three of `PeakKeystoreLoader`.
  Tests run without R8 and could not show it.
  The cache had therefore always waited for a time lock at the end of the folder walk.
  `kotlin_methods_kept_in_release_tests.rs` now compares each such call with the rules.
- With the rules in place the keystore answered after 12 to 14 ms.
  Over sixteen cold starts (compiled with `compile -m speed`),
  counted from the start of the process:
  the cache was open after 93 to 144 ms,
  the media index had answered after 326 to 383 ms,
  every level was in memory after 430 to 532 ms,
  and the library stood after 471 to 565 ms.
  The first picture came after 536 to 634 ms,
  against 500 to 565 ms before:
  it is the player with the library now,
  and was a line of text then.
  The folder walk of about eight seconds follows unseen.
- Thirty-five skips forth and back came about 70 ms apart,
  each start in the log took its level from the table,
  and nothing hung.
- Play from a headset key with the app swiped away and its process gone started the track 185 to 198 ms
  after the process,
  at its saved level,
  four times out of four.
- No crash and no hang was in the phone's log for the whole test.

## Records to correct with the change

- `doc/decision/music-player-android-port.md:210` says a first play is measured before it starts.
  The June decision replaced that;
  the line's December date is a formatting pass (`8d49befd870`).
- The player's READMEs where they describe the start of a track.

## Reviews of this design

Both read the version of 2026-12-22 that held only the tracks that can start next (`f292c6a740e`).

- Claude Sonnet read it against the code.
  It found the starts that version missed,
  that Android's page reply carries no gain,
  and that a gain per track is simpler.
- The advisor tool,
  answered by `claude-fable-5-2`,
  asked for the lookup during the file open,
  for dropped entries when a file changes,
  and for the early shuffle pick and the measuring ahead to go.

Both are from the vendor of the model that wrote the design.
No reader from another vendor has seen it.
