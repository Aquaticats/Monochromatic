# Android recorded faults tried again on the released 0.2.1-alpha.6, 2026-12-28

Unapproved and non-final.
One writer run made this report and checked it itself;
nobody else has checked it,
and nobody has accepted or rejected it.
Nothing in the app was changed,
no issue was opened
and no mend is proposed.

## Result

All three recorded faults are still so on the released app:

1. After a trash action by touch,
   the first Tab is not `Undo`.
   On the unfolded screen it is `Open` and `Undo` is the fifteenth stop;
   on the folded cover it is the folder header and `Undo` is the fourteenth stop.
   After the keyboard route,
   the first Tab is the position slider and `Undo` is the ninth stop on both screens.
2. A "Could not analyze" notice for a plain-text `.flac`
   is still in the notification shade
   right after another folder is opened,
   after that folder is measured,
   and after the first folder is opened again.
3. Media Next during the short song waits eight seconds on the blocked song,
   and at the end of the short song the app waits eight seconds on it again.

## What ran

- The released file `music-player-0.2.1-alpha.6-android-x86_64.apk`
  from GitHub release `music-player-v0.2.1-alpha.6`,
  whose SHA-256 matched the release's `SHA256SUMS`.
- A private copy of the owned Pixel 9 Pro Fold AVD,
  named `player-android-recorded-faults-tried-again`,
  Android 17,
  headful on the host GPU,
  4096 MiB,
  four cores,
  without sound (`-no-audio`).
  It ran as the systemd user unit
  `player-android-recorded-faults-tried-again-emulator.service`,
  on adb port 5083 and console ports 5682 and 5683.
  Before any other `adb` command after boot,
  `adb emu avd path` answered the copy's path inside this run's scratch folder.
  It was shut down with `sync`,
  8 seconds,
  `sync`,
  then `adb emu kill`;
  the unit ended inactive.
  No process or unit started by this run is left.
- The test documents provider built from
  [`package/music-player/android-app/tools/test-documents-provider`](../../package/music-player/android-app/tools/test-documents-provider/README.md)
  and installed from its source,
  with invented audio files only.
  The trash test used the card folder `Trash Test` and invented FLAC files.
- Both "Time to take action" settings
  (`accessibility_interactive_ui_timeout_ms` and
  `accessibility_non_interactive_ui_timeout_ms`)
  were set to 120000 ms for the trash runs,
  and deleted again afterward.
  The app's notification and audio permissions were granted while the app was
  checked.
  The emulator had no sound output,
  so nothing could be heard on the computer;
  every statement below about what plays rests on logcat,
  the media session
  and the app's screen.

## 1. Undo from a keyboard after a trash action by touch: still so

### Steps

On the unfolded screen and on the folded cover,
a track of the card folder `Trash Test` was moved to trash by touch
and then by keys:

- Touch route:
  a long press on the track row,
  then a tap on `Move to trash`.
- Keys route:
  `Alt+2` focused the track list,
  then the Menu key opened the row menu,
  then the `t` access key ran `Move to trash`.

After each trash action,
Tab was pressed once at a time
and the focused element and its bounds were read from the accessibility tree
until `Undo`,
`Dismiss Undo message` and the root were reached.
Each case was run twice,
with another invented track each time.

### Stops after a touch trash

Unfolded screen,
both runs matched:
first Tab is `Open`;
`Undo` is stop 15;
the round has 16 focus stops before the root.

```text
# focus stops, unfolded screen, touch route
 1 Open
 2 rail letters
 3 folder column
 4 Search music
 5 Settings
 6 track list
 7 position slider
 8 Previous track
 9 Play
10 Next track
11 Repeat track
12 Play in order
13 Shuffle S
14 Shuffle all folders
15 Undo
16 Dismiss Undo message
17 root
```

Folded cover,
both clean runs matched:
first Tab is the folder header (`Folder: ...`);
`Undo` is stop 14;
the round has 15 focus stops before the root.

```text
# focus stops, folded cover, touch route
 1 Folder: S
 2 Search music
 3 Open
 4 Settings
 5 track list
 6 position slider
 7 Previous track
 8 Play
 9 Next track
10 Repeat track
11 Play in order
12 Shuffle S
13 Shuffle all folders
14 Undo
15 Dismiss Undo message
16 root
```

### Stops after a keyboard trash

On both screens,
the trash menu closed with focus still on the track list.
The first Tab was the position slider,
`Undo` was stop 9,
and `Dismiss Undo message` was stop 10,
followed by the root at stop 11.

```text
# focus stops, unfolded screen, keys route
 1 position slider
 2 Previous track
 3 Play
 4 Next track
 5 Repeat track
 6 Play in order
 7 Shuffle S
 8 Shuffle all folders
 9 Undo
10 Dismiss Undo message
11 root
```

The folded cover had the same order of focus stops,
with the folded cover's bounds for the same controls.

The old record's statement that the first Tab lands on `Undo`
after the keyboard route was not seen on this release with these steps.
The touch fault itself is still so.

### Log lines

```text
# logcat, unfolded screen, touch, run 1
12-28 05:01:51.177 I/MusicPlayer: player host menu action=MOVE_TO_TRASH index=3
12-28 05:01:51.196 I/MusicPlayer: player host trash undo offered id=12acc0d4-... route=SAF_DELETE_WITH_COPY_BACK

# logcat, unfolded screen, keys, run 1
12-28 05:05:58.408 I/MusicPlayer: player host menu action=MOVE_TO_TRASH index=3
12-28 05:05:58.428 I/MusicPlayer: player host trash undo offered id=80f7531e-... route=SAF_DELETE_WITH_COPY_BACK

# logcat, folded cover, touch, run 3
12-28 05:12:29.599 I/MusicPlayer: player host menu action=MOVE_TO_TRASH index=0
12-28 05:12:29.648 I/MusicPlayer: player host trash undo offered id=399ad53f-... route=SAF_DELETE_WITH_COPY_BACK

# logcat, folded cover, keys, run 2
12-28 05:11:42.589 I/MusicPlayer: player host menu action=MOVE_TO_TRASH index=0
12-28 05:11:42.661 I/MusicPlayer: player host trash undo offered id=50002494-... route=SAF_DELETE_WITH_COPY_BACK
```

The second run of each case had the same focus sequence and its own
`player host trash undo offered` line.

### Pictures

![First Tab on Open after touch on the unfolded screen](https://monochromatic-lfs.aquaticat.workers.dev/7d5252baab266c305265ea6fd990dcb9aa6f18bdedc02280d7c547341e308daa/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f1-unfolded-touch-first-tab.png)
![Undo focused after touch on the unfolded screen](https://monochromatic-lfs.aquaticat.workers.dev/cf6013029f4a7130442a9679625c2b608e691bc82e18988354d0ebb2614efb67/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f1-unfolded-touch-undo.png)
![First Tab on the position slider after keys on the unfolded screen](https://monochromatic-lfs.aquaticat.workers.dev/539bedfbb7cae2bf48dff07f224ae5ca74a99db4b4dfcbd32441956acd05011f/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f1-unfolded-keys-first-tab.png)
![Undo focused after keys on the unfolded screen](https://monochromatic-lfs.aquaticat.workers.dev/f671476a81d3032273ad09650d45cb865abc55142aaf6862c4cb42e0473ebb19/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f1-unfolded-keys-undo.png)
![First Tab on the folder header after touch on the folded cover](https://monochromatic-lfs.aquaticat.workers.dev/9647d8b2f497acc9e430ef98c262fb21b80de873840f75ed468d0aa1604fd8c8/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f1-folded-touch-first-tab.png)
![Undo focused after touch on the folded cover](https://monochromatic-lfs.aquaticat.workers.dev/9c5eb51d2b454e3c76e95159fce9eba6b50707336933bfdc34c11e32d6206d45/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f1-folded-touch-undo.png)
![First Tab on the position slider after keys on the folded cover](https://monochromatic-lfs.aquaticat.workers.dev/ddb88179c42239ce9f7d46bc22d995ff1d597d23859f0ea77450d390f486f31e/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f1-folded-keys-first-tab.png)
![Undo focused after keys on the folded cover](https://monochromatic-lfs.aquaticat.workers.dev/9043d3a16fe37688eef12d8a097b74b244c151dd1bfc6ebaa79ec5fb71e3175c/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f1-folded-keys-undo.png)

## 2. A "Could not analyze" notice stays after another folder is opened: still so

### Steps

The test provider's `writable` root was opened as `Writable music`
with a plain-text file named `track-text.flac` beside good FLAC files,
and once its measuring finished the shade held:

- `Could not analyze track-text.flac.`
- `No sound could be read from it. The app tries again when your library changes.`

The app's data was cleared between runs.
The other folder was the provider's `nocreate` root,
`No-create music`,
holding 26 good FLAC files in the first run
and 226 in the next runs,
among them files the app had not measured before.
The notification shade was opened and read
at three moments:

1. right after switching to the other folder,
   while its measuring was still running,
2. after that folder's measuring pass finished,
3. after opening the first folder again,
   and again after its pass finished.

### What the shade showed

- Run 1:
  `Writable music` first,
  then `No-create music`.
  The notice was present in the shade after the first folder,
  after the switch to `No-create music`,
  after that folder's pass finished,
  after opening `Writable music` again,
  and after its pass.
- Run 2:
  `Hanging music` first,
  then `No-create music`.
  Right after the switch the shade showed `Analyzing true peak` at
  `40 of 226` and `55 of 226`
  together with `Could not analyze track-text.flac.` and its text.
  After the 226-track pass finished the progress notification was gone,
  and the analysis notice was still in the shade.
  After opening `Hanging music` again,
  and after its pass,
  the notice was still there.
- Run 3:
  `Writable music` first,
  with a second plain-text file added as `track-text2.flac`,
  then `No-create music`.
  The shade held
  `Could not analyze 2 files, including track-text.flac.`
  with `No sound could be read from them. The app tries again when your library changes.`
  right after the switch (with `Analyzing true peak` at `40 of 226` and `55 of 226`),
  after the 226-track pass finished,
  and after opening `Writable music` again.

The notice itself was produced in every run,
and it was still in the shade at every checkpoint.
The fault is still so.

### Log lines

```text
# logcat, run 1, Writable music and then No-create music
12-28 05:32:50.450 W/PeakSweep: PeakSweepService could not decode 1 files
12-28 05:32:50.453 I/PeakSweep: analysis failure notification files=1 posted=true
12-28 05:33:43.314 I/PeakSweep: PeakSweepService indexing 26 tracks fresh=26 retried=0 of 26
12-28 05:33:44.102 I/PeakSweep: PeakSweepService indexed 26 of 26 tracks
12-28 05:33:44.105 I/PeakSweep: PeakSweepService pass 1 finished completed=true again=false

# logcat, run 2, Hanging music and then No-create music
12-28 05:37:01.982 W/PeakSweep: PeakSweepService could not decode 1 files
12-28 05:37:01.985 I/PeakSweep: analysis failure notification files=1 posted=true
12-28 05:37:55.304 I/PeakSweep: PeakSweepService indexing 226 tracks fresh=226 retried=0 of 226
12-28 05:38:02.816 I/PeakSweep: PeakSweepService indexed 226 of 226 tracks
12-28 05:38:02.853 I/PeakSweep: PeakSweepService pass 1 finished completed=true again=true

# dumpsys notification, run 2, right after the switch
android.title=String (Analyzing true peak)
android.text=String (40 of 226)
android.title=String (Could not analyze track-text.flac.)
android.text=String (No sound could be read from it. The app tries again when your library changes.)
```

### Pictures

![The analysis notice after the first folder is measured](https://monochromatic-lfs.aquaticat.workers.dev/b96f820d3e629ae391b9e119d727187b172f3d498b6a0b2366b56442859dbc54/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f2-first-notice-shade.png)
![The analysis notice beside Analyzing true peak 40 and 55 of 226 right after the switch](https://monochromatic-lfs.aquaticat.workers.dev/6e60aec09c174082b54437238b582e52699c17d0aac3f912cbc5d996761a3a4b/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f2-right-after-switch-shade.png)
![The analysis notice still in the shade after the other folder is measured](https://monochromatic-lfs.aquaticat.workers.dev/df4776b15e2885462c7482cfee29868bd4bc6538686659b0e2c9f5648da804b8/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f2-other-measured-shade.png)
![The analysis notice still in the shade after opening the first folder again](https://monochromatic-lfs.aquaticat.workers.dev/78c11f178e02783f8a0d8998dbd3fabd915912cd2102d776adc2970d1dbc5a4c/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f2-first-again-shade.png)

## 3. A song that never opens is waited for twice: still so

### Steps

The provider's `hang` root in mode `open` blocks `openDocument` for
`hang/track-blocked.flac`.
The folder held `track-a-short.flac` (12 seconds),
`track-blocked.flac`
and `track-ok1.flac`.
The app was started with the hang mode already `open`,
so the blocked file was never read into memory.
`track-a-short` was tapped,
and 1.2 seconds later the media Next key (`KEYCODE_MEDIA_NEXT`) was pressed.
Two clean runs were made.

### What happened in both clean runs

The logcat times below are from the two runs:

- First wait:
  media Next loads `hang%2Ftrack-blocked.flac` and waits.
  In run 3 the wait ran from `05:24:02.589` to `05:24:10.590` (8.001 seconds),
  and in run 5 from `05:28:05.674` to `05:28:13.675` (8.001 seconds).
  It ends with `track could not be opened reason=TIMED_OUT origin=FORWARD`.
- Second wait:
  when `track-a-short` ends,
  the app logs `track ended; advancing`
  and loads `hang%2Ftrack-blocked.flac` again.
  In run 3 the wait ran from `05:24:13.482` to `05:24:21.483` (8.001 seconds),
  and in run 5 from `05:28:16.397` to `05:28:24.406` (8.009 seconds).
  It ends with `track could not be opened reason=TIMED_OUT origin=NATURAL_END`.
- At each timeout the notification shade gets
  `Could not play track-blocked.flac.`
  with `The music library did not answer.`
  from the app's unplayable-files notification.
  No in-app message was seen on the screen at either timeout;
  the deck stayed as described below.
  `track-ok1` was not played.

### What plays, what is heard, and what the screen says

- During the first wait:
  `track-a-short` keeps playing.
  The media session reports `PLAYING`,
  description `track-a-short`,
  and its position advances through the wait
  (1.3 s,
  3.1 s,
  6.1 s,
  9.1 s in the samples).
  The deck shows `T / track-a-short`,
  a filled progress bar whose time advances
  (for example `0:03`,
  `0:06`,
  `0:09`,
  `0:11` of `0:12`),
  and the Pause button.
  A thin circular indicator appears at the far right edge of the
  `track-blocked` row and is clipped by the window edge.
  Because the emulator has no sound output,
  nothing was heard on the computer;
  what would be heard is the short song still playing.
- During the second wait:
  the short song has reached its end.
  The deck shows `T / track-a-short`,
  `0:12` of `0:12`,
  a full progress bar and the Play button (not Pause).
  The media session still reports `PLAYING` with description `track-a-short`
  at a clamped position around 12000 ms,
  while the engine starts no new track.
  The circular indicator is whole at the far right edge of the
  `track-blocked` row.
  The app is playing nothing during this wait,
  so what would be heard is silence.
  At its timeout the app stays on `track-a-short` at `0:12` with Play.
- In one extra run,
  media Next was pressed at `0:09` of the short song.
  The short song ended during the first wait (`track ended while another opens`),
  and the app did not start a second wait.
  The two waits in a row need media Next early enough in the short song.

### Log lines

```text
# logcat, run 3
12-28 05:24:02.589 I/RustEngine: RustEngine.load hang%2Ftrack-blocked.flac play=true keepsCurrent=true
12-28 05:24:10.590 W/RustEngine: could not open a descriptor for ...hang%2Ftrack-blocked.flac: TimedOut
12-28 05:24:10.590 W/MusicPlayer: track could not be opened reason=TIMED_OUT origin=FORWARD
12-28 05:24:10.993 I/UnplayableFiles: unplayable files notification files=1 posted=true
12-28 05:24:13.482 I/MusicPlayer: track ended; advancing
12-28 05:24:13.482 I/RustEngine: RustEngine.load hang%2Ftrack-blocked.flac play=true keepsCurrent=true
12-28 05:24:21.483 W/RustEngine: could not open a descriptor for ...hang%2Ftrack-blocked.flac: TimedOut
12-28 05:24:21.483 W/MusicPlayer: track could not be opened reason=TIMED_OUT origin=NATURAL_END
12-28 05:24:21.887 I/UnplayableFiles: unplayable files notification files=1 posted=true

# logcat, run 5
12-28 05:28:05.674 I/RustEngine: RustEngine.load hang%2Ftrack-blocked.flac play=true keepsCurrent=true
12-28 05:28:13.675 W/RustEngine: could not open a descriptor for ...hang%2Ftrack-blocked.flac: TimedOut
12-28 05:28:13.675 W/MusicPlayer: track could not be opened reason=TIMED_OUT origin=FORWARD
12-28 05:28:14.078 I/UnplayableFiles: unplayable files notification files=1 posted=true
12-28 05:28:16.397 I/MusicPlayer: track ended; advancing
12-28 05:28:16.397 I/RustEngine: RustEngine.load hang%2Ftrack-blocked.flac play=true keepsCurrent=true
12-28 05:28:24.406 W/RustEngine: could not open a descriptor for ...hang%2Ftrack-blocked.flac: TimedOut
12-28 05:28:24.406 W/MusicPlayer: track could not be opened reason=TIMED_OUT origin=NATURAL_END
12-28 05:28:24.809 I/UnplayableFiles: unplayable files notification files=1 posted=true
```

### Pictures

![First wait: short song at 0:03 with Pause](https://monochromatic-lfs.aquaticat.workers.dev/79b8af4727fc469fdd1c354225e607d0c364651c852d5faa1cea658cac8b5365/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f3-wait1-early.png)
![First wait: short song at 0:06 with Pause and the edge indicator on the blocked row](https://monochromatic-lfs.aquaticat.workers.dev/f26e2314331072faf2848483b89d24a8db42b48ca245f35816af60fc5a58977c/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f3-wait1-late.png)
![First wait timeout: short song at 0:11 with Pause](https://monochromatic-lfs.aquaticat.workers.dev/078dff478c0ca0088dc7fc985cda548df41315a8dc5449996ef52c8428b77df2/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f3-wait1-timeout.png)
![Second wait: short song ended at 0:12 with Play](https://monochromatic-lfs.aquaticat.workers.dev/ab2bd47981c88db27f462b9d38dc884e80926af7c7120a21fe431ca7284f2d01/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f3-wait2-early.png)
![Second wait: 0:12 with Play and the circular indicator at the blocked row's right edge](https://monochromatic-lfs.aquaticat.workers.dev/8604c0c249477eb0c00ba3063112b74f87b10c6d2a53379491f7339610ffc817/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f3-wait2-mid.png)
![Second wait timeout: 0:12 with Play](https://monochromatic-lfs.aquaticat.workers.dev/15700ba09906a7e306acd8d5dbc1dd02443a048dc0ca20feff9859c205469c89/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f3-wait2-timeout.png)
![After the second wait: still 0:12 with Play](https://monochromatic-lfs.aquaticat.workers.dev/15700ba09906a7e306acd8d5dbc1dd02443a048dc0ca20feff9859c205469c89/doc/audit/music-player-android-recorded-faults-on-0-2-1-alpha-6-2026-12-28/f3-after-second.png)

## Not tried

- A physical phone,
  a real finger,
  real audio output
  and anything actually heard.
- TalkBack's speech for the Undo or analyze notices.
- Android versions other than 17.
- Formats other than a plain-text `.flac` for the analyze notice.
- Media Next pressed at other points of the short song
  beyond the early press and the one late press reported above.
