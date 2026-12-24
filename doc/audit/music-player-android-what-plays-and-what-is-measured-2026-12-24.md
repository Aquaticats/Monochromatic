# What plays and what is measured on the Android player, tried on an emulator on 2026-12-24

One Claude Sonnet writer run made this report and checked it itself;
nobody else has checked it,
and nobody has accepted or rejected it.
Nothing in the app was mended.

## How it ran

The app is the debug build,
with its native library,
of commit `858105ce27a`.
The emulator is an AVD made for this run from the owned Pixel 9 Pro Fold settings
and the Google APIs system image of Android 17 (no Play Store),
which allows `adb root`,
headful on the host graphics card,
without sound,
unfolded unless said.
All points ran on this one AVD,
not on a Play Store copy.
Its card is a 1 GB virtual card holding invented music.
Taps and keys were injected with `adb`.
Log lines are quoted from the emulator's `logcat`.

## What a person would notice, worst first

1. A full drive behind a documents provider is never called full.
2. A write-protected card is blamed on "the provider".
3. A notice about one folder stays while another folder plays.
4. Once,
   every track was measured again after a card came back.

The other steps tried did what they should.
"This drive is full."
was not reached.

## Faults

### A full drive behind a documents provider is never called full

The test documents provider's new mode `full` answers every open for writing with
`open failed: ENOSPC (No space left on device)`.

- A folder never written to:
  one notification,
  "The app can't add files to this folder."
  "Track levels and your place stay in this app,
  on this device.
  The system's reason:
  The provider refused the file."
- A folder written to before:
  "The app can no longer add files to this folder."
  "It still uses the track levels that are there.
  New ones,
  and your place,
  stay in this app until it can."
  Settings shows the first sentence.
- It came once,
  was not posted again at a restart while still full,
  and the Settings line went when there was room again.

![Folder never written](https://monochromatic-lfs.aquaticat.workers.dev/02bd911f6a6e32addbf83179f42584f9507fbd8fb966df90cb8847f0f1c5ddd6/doc/audit/music-player-android-what-plays-and-what-is-measured-2026-12-24/full-provider-folder-never-written.png)
![Settings line](https://monochromatic-lfs.aquaticat.workers.dev/4b579698538ec9b508dc7906da6b6074ac0160ec490c4cfcda0cf2f09dadab12/doc/audit/music-player-android-what-plays-and-what-is-measured-2026-12-24/settings-line-full-provider.png)

```text
# logcat
05:52:07.767 W/MusicPlayer: the music folder facts could not be written; ... kind=StorageFull kept=2
05:52:07.775 I/ReadOnlyFolder: read-only folder notification posted situation=ANYTHING_ELSE
05:52:59.234 I/ReadOnlyFolder: read-only folder notification posted situation=FOLDER_COULD_BE_WRITTEN_BEFORE
```

From reading the code,
not from a probe:
`readOnlyFolderWriteErrorKindOf` in `ReadOnlyFolderWriteFailureFacts.kt`
returns a refused write for any `FileNotFoundException` before it looks at the full-card code,
and `FULL_DRIVE` in `core/ReadOnlyFolderWriteFailure.kt` needs a count of free bytes,
which is read only for the system's own storage provider.

To repeat:
set the provider's `writable` root to `full`,
open it,
wait for the measuring.

### A write-protected card is blamed on "the provider"

The card was remounted read-only,
and a folder never written to was opened.
One notification:
"The app can't add files to this folder."
with "The system's reason:
The provider refused the file."
The card is write-protected,
which the text does not say.
No second notification came at the next start.

![The notification](https://monochromatic-lfs.aquaticat.workers.dev/cd95c24275c42acd3634b06a9239cd8765e5fc9a84f422948138a48dc69a8f59/doc/audit/music-player-android-what-plays-and-what-is-measured-2026-12-24/write-protected-card-from-the-start.png)

```text
# logcat
05:59:31.947 W/MusicPlayer: the music folder facts could not be written; ... kind=PermissionDenied kept=3
05:59:31.967 I/ReadOnlyFolder: read-only folder notification posted situation=ANYTHING_ELSE
```

To repeat:
remount the card read-only,
clear the app's data,
open a card folder.

### A notice about one folder stays while another folder plays

"The app can no longer add files to this folder.",
posted for the test provider's folder,
was still in the shade while a card folder that takes files was open and playing.
"This folder" then points at the wrong one.
The provider had been set to take writes again,
but that folder was not opened again.
Seen once,
in the pass in a row.

### All tracks measured again after a card came back, once

Order:
access to `Measure Album` (62 tracks) was cleared while it was measured,
the folder was opened again,
and the card was unmounted while the rest were being measured.
When it came back all 62 were decoded again,
over half a minute.
The line that counts held levels just after the pull says `kept=4`.

```text
# logcat
05:36:30.050 I/PeakSweep: PeakSweepService indexing 11 tracks fresh=11 retried=0 of 62
05:36:33.723 W/MusicPlayer: the music folder facts could not be written; they are kept in memory ... kept=4
05:36:39.656 I/PeakSweep: PeakSweepService indexing 62 tracks fresh=62 retried=0 of 62
```

A repeat by the earlier audit's steps,
with app data cleared and the pull at 54 of 62,
did not do this:
the pass for all 62 ended within a tenth of a second,
and then only the 8 not yet measured were decoded.

```text
# logcat
05:39:50.524 I/PeakSweep: PeakSweepService indexing 62 tracks fresh=62 retried=0 of 62
05:39:50.545 I/PeakSweep: PeakSweepService indexed 62 of 62 tracks
05:39:52.173 I/PeakSweep: PeakSweepService indexing 8 tracks fresh=8 retried=0 of 62
```

## The earlier faults, tried again

### What plays

- Opening another folder never played from,
  while a card track played:
  the music stopped,
  no name stayed,
  the media session was empty and the media notification gone.
  Tried with a folder on the phone.
  [Film](music-player-android-what-plays-and-what-is-measured-2026-12-24/open-another-folder.mp4)
- Opening the same folder again:
  the music went on,
  with its name and time.
- Play with nothing loaded on a track that never opens:
  the circle shows on its row,
  and goes when the message comes.
  [Film](music-player-android-what-plays-and-what-is-measured-2026-12-24/play-blocked-with-nothing-loaded.mp4)
- The media Previous key at 12 seconds,
  and the notification's Previous button:
  both went to the track before.
- A track the player moved to by itself and could not open:
  the notification says "Could not play track-blocked.flac."
  "The music library did not answer."
- The circle is whole and clear of the edge:
  about 4 dp unfolded,
  clear also folded and at the largest font.

![Another folder](https://monochromatic-lfs.aquaticat.workers.dev/340c01dbc78ab3893c876df334b94186af1f8d99ea1a9d47ee017895ada73a06/doc/audit/music-player-android-what-plays-and-what-is-measured-2026-12-24/another-folder-stops-the-track.png)
![Circle](https://monochromatic-lfs.aquaticat.workers.dev/4dd33a2a016f4a43de4a4cde9a85fc355054b8385987c270a1527704a9f3dbfe/doc/audit/music-player-android-what-plays-and-what-is-measured-2026-12-24/play-with-nothing-loaded-circle.png)
![Folded](https://monochromatic-lfs.aquaticat.workers.dev/6d7d5574eee8745fecea64e41f469c5b8b960dfa84e6ca9d220eac80fc1c353d/doc/audit/music-player-android-what-plays-and-what-is-measured-2026-12-24/circle-folded.png)
![Notification](https://monochromatic-lfs.aquaticat.workers.dev/ff0814e03936a8bc29088a10a243b43c3d9e8b693545b69d007ffd19831b8e4d/doc/audit/music-player-android-what-plays-and-what-is-measured-2026-12-24/notification-for-a-track-nobody-tapped.png)

```text
# logcat
05:42:16.366 I/RustEngine: RustEngine.unload
05:46:08.480 I/RustEngine: RustEngine.load hang%2Ftrack-blocked.flac play=true keepsCurrent=false
05:44:33.864 I/RustEngine: RustEngine.load ...Card%20Album%2F01%20Cobalt%20Endless.wav play=true
05:47:19.881 W/MusicPlayer: track could not be opened reason=TIMED_OUT origin=BACKWARD
```

### What is measured

- Access cleared while measuring:
  no "could not be decoded" notice,
  only the screen's words.
  Opened again,
  the rest was measured.
- A file that never opens:
  passed after 8 seconds,
  the other rows had levels,
  the progress notification left,
  no "Could not analyze" for it.
- After the provider was restarted the blocked track was measured.
- A `.flac` of plain text still gets its "Could not analyze" notice.
  That notice stays after another folder is opened.

![Access taken](https://monochromatic-lfs.aquaticat.workers.dev/dad7fb3b0d0d1e1ed827ddbdfe8498b5a62247da17b5d929c35bcf73d4eee58e/doc/audit/music-player-android-what-plays-and-what-is-measured-2026-12-24/access-taken-away-while-measuring.png)

```text
# logcat
05:45:31.375 W/PeakSweep: ...FileNotReached: ...hang%2Ftrack-blocked.flac did not answer in 8000 ms
05:45:31.378 I/PeakSweep: PeakSweepService indexed 3 of 3 tracks
05:48:11.393 I/PeakSweep: PeakSweepService indexing 1 tracks fresh=1 retried=0 of 3
```

## A card that becomes read-only while the app runs

With a card folder open and playing,
the card was remounted read-only and another track chosen.
One notification,
"The app can no longer add files to this folder.",
which is true;
further track changes added none,
and none came at the next start.

![The notification](https://monochromatic-lfs.aquaticat.workers.dev/34011789f4262cfc0096a46af54554dbbcfa08153251b18cd783001a855a9596/doc/audit/music-player-android-what-plays-and-what-is-measured-2026-12-24/card-became-read-only.png)

```text
# logcat
05:57:28.782 I/ReadOnlyFolder: read-only folder notification posted situation=FOLDER_COULD_BE_WRITTEN_BEFORE
```

`mount -o remount,ro` answered `Invalid argument` on this card,
so the remount was done by a few lines of C calling `mount(2)` with `MS_REMOUNT | MS_RDONLY`.

## What TalkBack reads

TalkBack's log level was set to verbose by writing its preference `pref_log_level`.
Injected taps activate a control at once,
so this shows what is read on activation and on change,
not what a swiping person hears.

- A row whose track is opening:
  "Opening.
  track-blocked.
  0:30 −18.1 dBTP.
  Button".
  It came when Play or the row was activated with nothing loaded.
  In one trial it was read 8 seconds after the tap,
  behind "Media control.
  track-blocked".
- "Could not play track-blocked.flac.
  The music library did not answer..
  Dismiss message.
  Button"
- "Could not play track-text.flac.
  Its file could not be opened..
  Dismiss message.
  Button"
- The notification for a folder that takes no more files,
  when the shade was opened:
  "The app can no longer add files to this folder..
  It still uses the track levels that are there.
  New ones,
  and your place,
  stay in this app until it can."
- In Settings,
  Tab reads "Learn more.
  Button";
  the line's own words were not reached that way.

```text
# logcat
06:01:58.035 V/talkback: SpeechControllerImpl: Speaking fragment text="Opening. track-blocked. ..."
06:02:35.813 V/talkback: SpeechControllerImpl: Speaking fragment text="Could not play track-text.flac.
```

## All of it in a row

A card track,
Home and back,
the card pulled and put back,
the test provider's folder,
a good track,
then the blocked one over it.
The music went on through the pulled card without a message;
opening the other folder stopped it;
the message for the blocked track came while the good one went on.
The only thing amiss was the stale folder notice.
Opening that folder showed "Could not play" for its saved track,
the plain-text one,
which nobody had tapped.

![Over a playing track](https://monochromatic-lfs.aquaticat.workers.dev/365fa66ebeb3b626553f061f30a94576176b85ad288f825347b2c4bdb07baeca/doc/audit/music-player-android-what-plays-and-what-is-measured-2026-12-24/did-not-answer-while-another-plays.png)

## Not shown by this run

- "This drive is full."
  needs the system's own storage to be full.
  A small memory file system mounted over one card folder did not show through the phone's file layer,
  and a really full card was not tried,
  since it got the app killed in the earlier audit.
- A parent of the playing folder,
  and a long title beside the circle.
- A "Could not analyze" notice left by an older build,
  gone after an update.
- What TalkBack says at the moment a notification is posted.
- A physical phone,
  a physical card,
  a rounded screen.
- Each case was tried once.
