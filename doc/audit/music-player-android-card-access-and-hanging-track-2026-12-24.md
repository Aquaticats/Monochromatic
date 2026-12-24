# Card access and a hanging track on the Android player, tried on an emulator on 2026-12-24

One Claude Sonnet writer run made this report and checked it itself;
nobody else has checked it.
Nothing was mended.
The app is the debug build,
with its native library,
of commit `ecafe8a553f`.
The emulator is a private copy of the Pixel 9 Pro Fold AVD (Android 17,
unfolded),
headful,
without sound,
with a virtual SD card of invented music.
Pictures stand in [`music-player-android-card-access-and-hanging-track-2026-12-24/`](music-player-android-card-access-and-hanging-track-2026-12-24/);
log lines are quoted here.

## Access taken away

### A measuring run that loses access tells of files that could not be decoded (fault)

With `Measure Album` (sixty tracks on the card) being measured and one of them playing,
access was cleared in Android's App info,
Storage,
`Clear access`.
The measuring went on,
each remaining file failed to open,
and the system then showed `Could not analyze 42 files, including 19 Slow Tide.opus.`
`They could not be decoded. The app tries again when your library changes.`
Both sentences are wrong:
the files are sound and the app may no longer read them.

![The false notice](https://monochromatic-lfs.aquaticat.workers.dev/cc5ee00f0a8a72365df36a02b53a21aac2904def236418f698febb5378f540af/doc/audit/music-player-android-card-access-and-hanging-track-2026-12-24/access-taken-away-while-measuring-false-notice.png)

```text
# logcat
W/LibraryRoot: remembered root content://.../tree/B551-C76E%3AMusic%2FMeasure%20Album has no live read grant
W/PeakSweep: true-peak measure failed for content://.../Measure%20Album%2F19%20Slow%20Tide.opus; leaving it uncached
W/PeakSweep: PeakSweepService could not decode 42 files
I/PeakSweep: analysis failure notification files=42 posted=true
```

The notice stayed after the folder was opened again and the same files were being measured
(`PeakSweepService starting fresh=18 retried=42`),
and was still in the shade after that pass.

To repeat:
clear the app's data,
open a card folder of many long tracks,
tap one,
and within ten seconds clear the access;
open the notification shade.

### The words and the way back (works)

- Cleared while the app was in the background and paused:
  on coming back the screen says
  `The app may no longer read the folder “Measure Album”`,
  `Access to it was taken away. Open the folder again to go on where you were.` and `Open a folder`.
  No `Track removed` and no `No audio found` were shown.
- After a force stop,
  with the media permission granted:
  the same words,
  and the phone's own library did not appear.
- `Open a folder` started the picker in `Measure Album`.
  After `USE THIS FOLDER` and `Allow` the list,
  the levels,
  the selected track and its position were back
  (`last place of the folder: restored=true fromFolder=true keptSealed=false`).
- Cleared while a track played:
  the music went on until the app came to the front,
  then stopped and the same words were shown.
  For about a second and a half after coming back the old list was still on screen.

![The words](https://monochromatic-lfs.aquaticat.workers.dev/03f0f8e7401d946dc38a1e5a8f735f40f828fa39f7c049083fa72ce44c8654ec/doc/audit/music-player-android-card-access-and-hanging-track-2026-12-24/access-taken-away-says-so.png)
![Folder opened again](https://monochromatic-lfs.aquaticat.workers.dev/0b7bf60f11ea5a98ac431f2141fd80a95ce0db2ca5178a222704aff1c56a596d/doc/audit/music-player-android-card-access-and-hanging-track-2026-12-24/folder-opened-again-track-and-position-back.png)

```text
# logcat
W/MusicPlayer: the chosen folder may not be read any more; its library closes
I/MusicPlayer: first-run state=FOLDER_ACCESS_TAKEN allowAccess=RequestPermission
```

### The ring at the window's edge (drawn; its look is for the owner)

On the first start six presses of Tab reach the player's own root,
whose bounds are the whole window,
and a thin ring is drawn just inside the edge,
over the status bar area,
in both themes.
The emulator's screenshot has square corners,
so what a rounded screen cuts off is not shown.
The status bar's contents are painted over in these two pictures.

![Light](https://monochromatic-lfs.aquaticat.workers.dev/0b15070bfd754c49e6f764808949e4572e62a0caf5f4fc1f29f757a9feaaf055/doc/audit/music-player-android-card-access-and-hanging-track-2026-12-24/tab-stop-ring-light.png)
![Dark](https://monochromatic-lfs.aquaticat.workers.dev/e913b7b6dabf28cfbd00dde3b8d27352f21620217913565218ad5f7679b2f7ff/doc/audit/music-player-android-card-access-and-hanging-track-2026-12-24/tab-stop-ring-dark.png)
