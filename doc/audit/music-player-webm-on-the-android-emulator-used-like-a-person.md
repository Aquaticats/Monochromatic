# The Android player with WebM and Matroska files, used on an emulator like a person, 2026-12-27

**Written by Claude** in a Pi writer run.
Nobody else has checked or accepted this report.
Nothing in the player was mended.

The rules it tests are the project's own:
D190 in [`design/decisions.md`](../../package/music-player/design/decisions.md),
D171 in the same file,
the [Android app README](../../package/music-player/android-app/README.md) ("Songs opened from another app"),
and the rule that both apps list WebM and Matroska files as they list MP4.
Times below are the emulator's UTC times.

## What ran

- Android Emulator 37.3.10 / Android 17,
  headful on the host GPU as the user unit `player-webm-film-emulator`,
  4096 MiB and 4 cores,
  serial `emulator-5792`,
  private adb server port 5782,
  `HOME` and `ANDROID_AVD_HOME` in the run scratch folder.
  `adb emu avd path` answered
  `/home/user/temp/agent/player-webm-on-the-android-emulator-used-like-a-person-scratch/emulator-home/.android/avd/player-webm-film.avd`.
  It was shut down with `sync`,
  an 8 s wait,
  `sync` and `adb emu kill`.
- The library in `/sdcard/Melodic Reels` has invented names:
  01 Amber Lane.flac (20 s),
  02 Cinder Waltz.mka (25 s,
  Opus,
  tags and PNG cover),
  03 Paper Lanterns.webm (20 s,
  VP9 + Opus),
  04 Quiet Harbor.flac (18 s),
  05 Silent Reel.mkv (15 s,
  H.264 only,
  no sound),
  06 Riverbend.mkv (70 s,
  H.264 + AAC,
  141,322,924 bytes),
  07 Twin Voices.mkv (20 s,
  H.264 + two sound tracks:
  AAC 440 Hz first and Opus 880 Hz second),
  08 Glass Meadow.mka (22 s,
  AAC,
  tags and PNG cover),
  09 Evening Train.mp3 (18 s).
  A control folder `/sdcard/Song Control` holds nine ordinary 18 s songs.
- The APK was built on a rented `mvm --backend gcloud` machine for x86_64 and destroyed with it.
  **Commit fdee8f5449d does not build for Android**:
  `truepeak-core` fails with
  `error[E0423]: cannot find function ... At` at `src/inputs.rs:242` (the previous fix b345c2c8bd8 changed `At(reader)` to `At { reader }`),
  and `musicplayer-native` fails with seven errors because commit 7f2f6ff6f1a deleted
  `decode::open` and `decode::open_media_source` while call sites still use them
  (`decode.rs:744`,
  `768`,
  `770`,
  `836`,
  `838`,
  `lib.rs:995`,
  `opening_probe.rs:51`).
  Both faults were put in the other agent's inbox.
  To audit the running app,
  the guest build restored those two forwarding wrappers from commit 98fabc48a26 and changed `At(reader)` to `At { reader }`;
  nothing was committed to the player.
  The installed APK is the debug build of fdee8f with that compile restoration only,
  version `0.2.1-alpha.4`,
  versionCode 20104,
  sha256 `6b90ad0a686075315a034e118e2718fbc094d427f0336111a9ca88d9d7334a5c`.
  Its package is `dev.monochromatic.musicplayer`.
- The library was scanned with `content call --uri content://media --method scan_volume --arg external_primary`.
  MediaStore held four film rows in `external/video/media` (video/webm and video/x-matroska) and
  14 audio rows,
  the two `.mka` songs among them,
  in `external/audio/media`.

## What is good, in few words

With a chosen folder and no audio permission the walk listed all nine tracks immediately,
with correct names and lengths (0:20,
1:10 for the 135 MB film),
measured levels for all eight files with sound,
including both films and both `.mka` songs.
File details read the containers correctly (`Opus in WebM`,
`AAC in Matroska`,
`Opus in Matroska`),
the MKA tags,
cover picture,
duration,
size and true peak.
Both WebM and both MKV films played and paused;
a WebM seek to half landed at 10.0 s and went on;
Next and Previous crossed song/film borders in about 28 to 30 ms;
automatic advance from the 20 s WebM film to the next song started from memory 4 ms after the load,
and from the MKA song to the WebM film 8 ms after the track ended,
staying `PLAYING` throughout.
With the screen off the WebM film stayed `PLAYING` and its position advanced from 8.6 s to 11.6 s.
The notification showed the film's title and its Pause,
Play,
Next and Previous buttons all worked.
Trash and Undo on the `.webm` film worked:
the 2,907,708-byte copy verified,
the file left and came back with the same size,
and the list went 8 to 9.
Opening `.mka` from Files offered Music Player and played it.

## What is wrong

### 1. The system media library never lists any WebM or MKV film

Steps:
clear the app,
choose **Allow access** and grant music and audio,
without choosing a folder.

What I saw:
the library showed 14 tracks in the two folders,
and in `Melodic Reels` only
01 Amber Lane,
02 Cinder Waltz,
04 Quiet Harbor,
08 Glass Meadow and 09 Evening Train.
The four films (03 Paper Lanterns.webm,
05 Silent Reel.mkv,
06 Riverbend.mkv,
07 Twin Voices.mkv) were absent.
Search for `Riverbend` answered `No results for “Riverbend”` / `Try another name.`.
`MediaStoreSource: queried 14 music tracks from MediaStore` was logged.
The same index's video collection held all four films (`_display_name` 03,
05,
06,
07).

What a person expects:
the films the app lists as MP4-class songs to appear in the device library too,
as D190 and the app README say;
here the person sees a partial library with no hint that four films are hidden.

Code:
`MediaStoreSource.kt` queries only `MediaStore.Audio.Media` with `IS_MUSIC != 0`;
`FolderIndexSource.kt` also reads only `MediaStore.Audio.Media`.
Neither reads `MediaStore.Video.Media`,
where Android files every WebM and MKV with a video track.

![Device library missing the four films](<https://monochromatic-lfs.aquaticat.workers.dev/aaccc970253d182772b7ce1a47fbf4bec9fd184fdbc28c40922ac4d370928e55/doc/audit/music-player-webm-on-the-android-emulator-used-like-a-person/app-device-library.png>)

![Search for a film in the device library](<https://monochromatic-lfs.aquaticat.workers.dev/0c47b1d2f75afe256b800c63dba9dc301ff3b0b0b4b539f46adabef8e9537ade/doc/audit/music-player-webm-on-the-android-emulator-used-like-a-person/app-device-search-riverbend.png>)

With a chosen folder the same index lists only five tracks first,
as logged at 03:59:37.671
(`FolderIndexSource: the media index listed 5 tracks for the chosen folder`),
and the unseen walk added the four films 0.72 s later at 03:59:38.393.
Without audio permission the walk lists all nine immediately.

### 2. Opening a .webm from Files app never offers Music Player

Steps:
in Files (DocumentsUI),
open `sdk_gphone16k_x86_64` > `Melodic Reels` and tap `03 Paper Lanterns.webm`,
once while Music Player was running in the background and once after `am force-stop`.

What I saw:
both times Files sent `ACTION_VIEW` with `typ=video/webm` and the system opened
`com.google.android.apps.photos/.pager.HostPhotoPagerActivity` directly;
Music Player did not start and did not appear.
`cmd package query-activities` for `video/webm` and `video/x-matroska` found only Photos;
for `audio/x-matroska` it found Music Player,
and the Files "Open with" list for `.mka` showed Music Player and YouTube Music.

What a person expects:
Music Player in the list of apps for `.webm` and `.mkv` films,
as D190 and the README's "a file manager or another app can hand one song ... to the player" say.

Code:
`AndroidManifest.xml` VIEW and SEND filters accept `audio/*`,
`application/ogg`,
`application/x-ogg`,
`application/x-flac` and a few `application/octet-stream` path patterns ending `.wave`,
`.flac`,
`.opus`;
they have no `video/webm` or `video/x-matroska`,
and `core/OutsideSongRules.kt` `isHandedSong` accepts only `audio/*`,
those application types,
or unknown type with an audio extension.

![Files opens a WebM in Photos while the player runs](<https://monochromatic-lfs.aquaticat.workers.dev/3a122509cf94e76546163d36078d7fdc774aa2dcb7c865e3d2c05ad66f59d679/doc/audit/music-player-webm-on-the-android-emulator-used-like-a-person/files-webm-open-runs.png>)

### 3. A film without sound is told "Its file could not be opened" and "could not be decoded"

Steps:
tap row `05 Silent Reel` (H.264 video only,
no audio track) while another track played.

What I saw:
the in-app message said
`Could not play 05 Silent Reel.mkv.` / `Its file could not be opened.`
and the previous track went on.
The log said `native load failed (code -2)` and `could not open a file to measure it ... cause=unsupported: no audio track`.
After the notification permission was granted,
the analysis-failure notification said
`Could not analyze 05 Silent Reel.mkv.` / `Its file could not be decoded. The app tries again when your library changes.`.
The row for this film had no length and no level.

What a person expects:
the file opens;
the reason is that the film has no sound track,
not that it could not be opened or decoded.

Code:
`RustEngine.kt` (`finishLoad`,
around lines 1411-1412) maps every non-zero native load result to `LoadFailure.UNREADABLE`,
discarding the Rust error text `no audio track`;
`trackLoadFailureMessage` in `core/TrackFileMessages.kt` renders `UNREADABLE` as "Its file could not be opened.".
The sweep in `core/AnalysisFailureNotice.kt` words every failure as "Its file could not be decoded."
even when the cause is the same missing audio track.

![The silent film tap message](<https://monochromatic-lfs.aquaticat.workers.dev/494d5d96c00a3ce1beae50ffe67c7602a1db9395c05334ef005e5dbe12acad47/doc/audit/music-player-webm-on-the-android-emulator-used-like-a-person/app-silent-film-tap.png>)

### 4. File details shows the whole film's bit rate as the sound's bit rate

Steps:
long-press `03 Paper Lanterns.webm`,
choose **File details**;
then `06 Riverbend.mkv`.

What I saw:
under **Sound**,
`03 Paper Lanterns.webm` showed `Format: Opus in WebM` and `Bit rate: 1,162 kbps`;
`06 Riverbend.mkv` showed `Format: AAC in Matroska` and `Bit rate: 16,143 kbps`.
Both are the size of the whole file divided by its duration,
video included (the Opus track is 96 kbps and the AAC track 192 kbps;
the `.mka` song correctly showed 109 kbps).
Duration,
true peak,
size and tags were right.

What a person expects:
the sound bit rate,
or a row clearly labelled as the overall file bit rate.

Code:
`package/audio-file-facts/core-rust/src/ordering.rs` lines 146-155 compute `audio_bytes = size_bytes.saturating_sub(picture_bytes)` and pass it to `average_bit_rate`;
for a WebM or Matroska film it subtracts only embedded pictures,
not the video track,
and calls the result the sound's "Bit rate".

![WebM File details](<https://monochromatic-lfs.aquaticat.workers.dev/eb09a0711ffd5aeacd0fcc09cc6eea28691db58a58c0c09003fb0a125d180ed2/doc/audit/music-player-webm-on-the-android-emulator-used-like-a-person/app-file-details-webm.png>)

![MKV File details](<https://monochromatic-lfs.aquaticat.workers.dev/db1e8a141f7842f73faf7dca14768092033780950260f6fd196e9577d024696c/doc/audit/music-player-webm-on-the-android-emulator-used-like-a-person/app-file-details-mkv.png>)

### 5. Restarting the app after force-stop lost the playing film's place, once restored an older track

Steps:
play `06 Riverbend.mkv`,
seek to 35 s,
leave with Home,
then `am force-stop dev.monochromatic.musicplayer` at 52.4 s of the film and start the app again.

What I saw:
the first such restart restored `08 Glass Meadow` paused at 0:15 (the selection from before this film),
not `06 Riverbend` at 0:52.
A later force-stop while `06 Riverbend` played restored `06 Riverbend` at **0:00**,
not at the playing position.
Each start logged `could not seal the selected track; keeping the stored selection`;
the keystore log said `keystore answer=Lost reason=sealed_file_missing`.
After `adb reboot` (a guest restart,
not a new emulator process) the app restored `06 Riverbend` paused at 0:36 correctly.
This is the same warning the packed-list audit recorded,
but here the place did not always come back;
whether the debug build or the emulator's keystore is the cause was not settled.

What a person expects:
the last film and its position to come back after leaving the app while it played,
even if the app process was stopped.

Code:
`SessionStore.kt` `processCapturedSave` sets `sealingFailed` when `TruePeakGain.sealSelected` answers null and `writeSession` then keeps the old stored selection and position;
`TruePeakGain.sealSelected` returns null until the private cache is unlocked and has a working generation.

![After the app restart that restored an older track](<https://monochromatic-lfs.aquaticat.workers.dev/dc481ea31365443607dfe67d3d587056e3787bef6c0e7bc88d525ac5d858da00/doc/audit/music-player-webm-on-the-android-emulator-used-like-a-person/app-after-restart.png>)

### Small observation: the Undo message is gone in about four seconds

`Moved 03 Paper Lanterns.webm to trash` was offered at 03:45:47.200 and the app logged
`undo expired, releasing copy` at 03:45:51.254.
A slow person who needs to read the message first can miss it;
this is the same in the rest of the app,
not new to films.

## Memory and processor time beside ordinary songs

**Written by Claude**:
single runs on a debug build on an emulator,
not interleaved,
with no synthetic load;
compare them only with each other.
App process CPU from `/proc/<pid>/stat` (utime+stime,
100 ticks/s),
PSS from `dumpsys meminfo`.

- Listing and measuring every level:
  the mixed nine tracks took 6.19 s
  (`PeakSweepService indexing 9 tracks` at 03:40:10.684 to `indexed 9 of 9` at 03:40:16.872),
  chiefly the 70 s,
  135 MB film;
  the nine ordinary control songs took 0.62 s
  (03:57:26.187 to 03:57:26.804).
- Same 10 s playing step:
  `01 Amber Lane.flac` used 1.00 CPU s at PSS 112.3 MB;
  `03 Paper Lanterns.webm` 0.79 CPU s at 113.5 MB;
  `06 Riverbend.mkv` 0.77 CPU s at 126.2 MB;
  control `01 Cedar Song.flac` 0.69 CPU s at 114.4 MB.
- The 135 MB MKV held about 28 MB native heap against about 15 to 16 MB for a song,
  about 13 MB more,
  matching a 6.5 s stretch of a 16 Mbps film;
  the small WebM stayed near the songs.
- Paused after listing:
  mixed library 121.9 MB PSS,
  Song Control 126.0 MB;
  one value each,
  and the 5 MB difference is not a speed or memory verdict.

## Crashes and long pauses

`dumpsys dropbox --print` held 42 entries:
`SYSTEM_TOMBSTONE`,
`SYSTEM_TOMBSTONE_PROTO_WITH_HEADERS` and `SYSTEM_BOOT`,
including tombstones at 03:21 and 03:31 before this app was installed (03:39) and later system ones.
No `data_app_crash`,
`data_app_anr` or entry naming `dev.monochromatic.musicplayer` appeared.
No crash or ANR was seen while using the app;
system tombstones were not opened one by one because the run's time ran out.

## Pictures

- [Melodic Reels listed with names, lengths and levels](<music-player-webm-on-the-android-emulator-used-like-a-person/app-melodic-list.png>)
- [After the chosen folder is indexed with audio permission](<music-player-webm-on-the-android-emulator-used-like-a-person/app-chosen-folder-with-index.png>)
- [Media notification for the WebM film](<music-player-webm-on-the-android-emulator-used-like-a-person/shade-playing.png>)
- [Notification Pause on the film](<music-player-webm-on-the-android-emulator-used-like-a-person/shade-film-paused.png>)
- [Trash message with Undo](<music-player-webm-on-the-android-emulator-used-like-a-person/app-trash-message.png>)
- [After Undo](<music-player-webm-on-the-android-emulator-used-like-a-person/app-after-undo.png>)
- [Files opens a WebM in Photos while the player is stopped](<music-player-webm-on-the-android-emulator-used-like-a-person/files-webm-open-stopped.png>)
- [After the emulator restart: the film at 0:36](<music-player-webm-on-the-android-emulator-used-like-a-person/app-after-emulator-reboot.png>)
- [Song Control library](<music-player-webm-on-the-android-emulator-used-like-a-person/app-song-control-list.png>)

## Not tried or not finished

- The audible difference between the two sound tracks of `07 Twin Voices.mkv` was not heard (`-no-audio` emulator);
  the log showed 48 kHz stereo output for it and the code chooses the first known audio track (`decode.rs` `first_track_known_codec(TrackType::Audio)`),
  as its unit test says.
- The full emulator process was not restarted;
  only `adb reboot` of the guest was tried.
- Only one film of some hundred megabytes was used;
  one 135 MB MKV.
- System tombstones in Dropbox were counted but not opened one by one.
- The measurement of memory and CPU was one run per step,
  not interleaved with a control in each round;
  treat it as indicative.
