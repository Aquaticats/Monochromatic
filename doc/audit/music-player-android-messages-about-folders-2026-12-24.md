# What the Android player says about folders, and providers that hang or leave things out, on 2026-12-24

One Claude Sonnet writer run made this report and checked it itself;
nobody else has checked it,
and nobody has accepted or rejected it.
Nothing in the app was mended.

## How it ran

The app is the debug build,
with its native library,
of commit `bb1a951b44f`.
The emulator is an AVD made for this run from the owned Pixel 9 Pro Fold settings
and the Google APIs system image of Android 17 (`x86_64-37.2_r08`,
no Play Store),
which allows `adb root`,
headful on the host graphics card,
without sound,
unfolded,
with a 1 GB virtual card of invented music.
Pictures stand in [`music-player-android-messages-about-folders-2026-12-24/`](music-player-android-messages-about-folders-2026-12-24/).

## What a person would notice, worst first

1. A folder behind a provider that leaves out the MIME type column cannot be opened at all.
2. A folder behind a provider that leaves out size and time shows no duration and no level,
   and is measured again at every start.
3. A provider's folder is named by its internal id,
   not by its name.

Everything else tried did what it should.

## Faults

### A provider without the MIME type column: "couldn't be read"

The test documents provider answered without the size,
time and MIME type columns (mode `bare`).
No list appears.
The screen says `The folder “writable” couldn't be read` and
`The app tries again when it comes back to the front, or you can open a folder.`,
also after a restart of the app.
The mend run for this step had recorded that the walk still needs the MIME type column.

![Without the type column](https://monochromatic-lfs.aquaticat.workers.dev/5d2993acb887d76fc82d603ceb89bfdd55deee6c871aae232587f77331c80b85/doc/audit/music-player-android-messages-about-folders-2026-12-24/provider-without-type-column.png)

```text
# logcat
07:45:44.129 W/SafTreeSource: java.lang.IllegalArgumentException: column 'mime_type' does not exist. Available columns: [document_id, _display_name]
```

To repeat:
open the picker on the test provider's `writable` folder,
tap `USE THIS FOLDER`,
set the root to `bare`,
tap `ALLOW`.

### A provider without size and time: no levels, measured at every start

With the MIME type column kept and size and time left out (mode `sizeless`),
the list shows,
and no row has a duration or a level.
The app decodes all three tracks,
says it indexed them,
and does so again after a restart.

![Without size and time](https://monochromatic-lfs.aquaticat.workers.dev/8d4cc592c1c775988ff898481938a1a50f225d6465fae0175fc5a6a8926c589b/doc/audit/music-player-android-messages-about-folders-2026-12-24/provider-without-size-and-time.png)

```text
# logcat
07:47:14.665 I/PeakSweep: PeakSweepService indexing 3 tracks fresh=3 retried=0 of 3
07:47:14.673 W/MusicFolderMeasuring: a track's size and time could not be read
07:47:14.682 I/PeakSweep: PeakSweepService indexed 3 of 3 tracks
```

From reading the code,
not from a probe:
the query in `MusicFolderMeasuring.kt` reads the answer's columns by position,
so a column left out makes the read fail.

To repeat:
as for the MIME type column,
with mode `sizeless`.

### A provider's folder is named by its id

The provider calls its folders "Writable music" and "No-create music".
The app shows `writable` and `nocreate`,
as the title over the list and in
`The app may no longer read the folder “nocreate”`.
The system's storage gives ids that hold the folder's name,
so a card folder is named rightly.
What a provider with unreadable ids would show was not tried.

![Named by its id](https://monochromatic-lfs.aquaticat.workers.dev/ff8c2e0829d3edce559b966c528e1917c873852b040c71c5a3c313e579e6eaf9/doc/audit/music-player-android-messages-about-folders-2026-12-24/access-taken-away-folder-named-by-its-id.png)

## Write-protected card (works)

The card was remounted read only with `mount(2)` before the app's data was cleared,
then `Card Album` on it was opened.
The notification says "This card is write-protected.",
with "Track levels and your place stay in this app.
To keep them with your music,
slide the lock on its side and insert it again."

![Write-protected card](https://monochromatic-lfs.aquaticat.workers.dev/561b8d3af02aa5111548c73800a1230b45e8024d2d3ba1e7d40d9ea0da1e2cdc/doc/audit/music-player-android-messages-about-folders-2026-12-24/write-protected-card.png)

```text
# logcat
07:24:19.842 I/ReadOnlyFolder: read-only folder notification posted situation=CARD_WRITE_PROTECTED
```

What the app could see,
from the app process's own table of mounts:
`/mnt/media_rw/0000-0000` `vfat ro`,
while `/storage/0000-0000` `fuse` still says `rw`.
The volume list still said `mounted`,
so the table of mounts is what told it.

Not reached:
a card whose block device is read only from the start.
With `blockdev --setro` this image left the volume `unmountable`,
so what a phone does with a locked card is not shown.

## A card that turns read only while playing (works)

`Card Album`,
written to before,
was playing when the card was remounted read only
and another track was chosen.
One notification:
"The app can no longer add files to this folder."

![Card turned read only](https://monochromatic-lfs.aquaticat.workers.dev/20f2f22ad202916376e2efbae0c34227554025aa0c0cc4af20ef9ad3474ac81e/doc/audit/music-player-android-messages-about-folders-2026-12-24/card-turned-read-only-while-playing.png)

```text
# logcat
07:26:52.607 I/ReadOnlyFolder: read-only folder notification posted situation=FOLDER_COULD_BE_WRITTEN_BEFORE
```

## A notice leaves with its folder (works)

Three ways were tried,
each with the app's notification gone from the shade afterwards:

- The write-protected notice,
  after a folder on the phone that takes files was opened.
- "The app can no longer add files to this folder."
  of the test provider's folder,
  after `Other Album` on the card was opened.
- "Files from Probe Files can be played,
  but not added to.",
  after access to that folder was cleared in App info and the app came to the front.

![Gone after another folder](https://monochromatic-lfs.aquaticat.workers.dev/c4e8d57aac0d265e0c2d059fba1d65d7b409cffd141a6c9d0e02c854d2f96f6d/doc/audit/music-player-android-messages-about-folders-2026-12-24/notice-gone-after-another-folder.png)

## "This drive is full." and its end (works)

The test provider's `writable` folder,
never written to,
answered every write with `ENOSPC`.
The notification says "This drive is full."
and Settings shows the same line.
With room again,
the app was sent to the background and brought back:
the facts file was written,
the Settings line was gone and so was the notification.

![This drive is full](https://monochromatic-lfs.aquaticat.workers.dev/c4499431c4ffcfa8159d507034e14249d0fa11baea3aefd0e9522f4239df803e/doc/audit/music-player-android-messages-about-folders-2026-12-24/this-drive-is-full.png)

```text
# logcat
07:27:52.289 I/ReadOnlyFolder: read-only folder notification posted situation=FULL_DRIVE
07:28:21.932 I/MusicPlayer: the app is in front; a rescan follows
```

## A provider that hangs (works)

The `writable` folder was opened,
then the provider was set to answer no query and to fail every open at once (mode `mute`).

- The first tapped track:
  after about eight and a half seconds,
  "Could not play 01 Quiet Start.flac." "Its file could not be opened.",
  with no folder named.
- The next tap:
  the same words at once.
- A card unmounted just before a tap:
  "Could not play 01 Birch Tone.flac." "The folder “Other Album” couldn't be read."

[Film: the second tap](music-player-android-messages-about-folders-2026-12-24/tap-while-the-provider-answers-nothing.mp4)
and [film: the unmounted card](music-player-android-messages-about-folders-2026-12-24/tap-on-an-unmounted-card.mp4).

```text
# logcat
07:32:18.831 W/MusicPlayer: track could not be opened reason=UNREADABLE origin=TAP
07:32:27.361 W/LimitedProviderCalls: no answer in 8000 ms about content://dev.probe.files.docs/tree/writable; going past it
07:33:54.648 W/MusicPlayer: track could not be opened reason=UNREADABLE origin=TAP
```

## The media Play key and a hanging folder (works)

The app's process was killed,
its held list and saved place and the folder's cache files removed,
the provider set to `mute`,
and the media Play key sent.
The notification "Resuming playback" showed,
left after eight seconds,
and nothing started.

![Resuming playback](https://monochromatic-lfs.aquaticat.workers.dev/dccab47289dbe8e2b2dba820da2c2533abcac03941a8b7c819d296ae68b90e00/doc/audit/music-player-android-messages-about-folders-2026-12-24/play-key-resuming-playback.png)

```text
# logcat
07:44:03.655 I/PlatformSessionCallback: onPlaybackResumption playback=true
07:44:11.663 I/BrainPlayer: ignoring the play after an empty resumption
```

## Ids that spell no path (works, for this device's own place)

The provider gave ids holding the path as hexadecimal (mode `opaque`).
A track was paused at 0:14,
then the app was stopped and its held list and own saved place removed.
At the next start the rows had their levels,
the track was back paused at 0:14,
and nothing was measured.

![Place and levels back](https://monochromatic-lfs.aquaticat.workers.dev/fab71639c9946e9ce6d79ca085939ab08a64cf0c54c46512a1c9bba40b41bb87/doc/audit/music-player-android-messages-about-folders-2026-12-24/opaque-ids-place-and-levels-back.png)

```text
# logcat
07:40:36.424 I/MusicPlayer: last place of the folder: restored=true fromFolder=true keptSealed=false
07:40:36.443 I/PeakSweep: PeakSweepService not started readable=true work=0
```

After all app data is cleared the levels come back and the place does not,
with opaque ids and with plain ones.
That is what the code says it does,
not a fault:
`open_listening` in `truepeak-core` reads only this installation's own listening file.
The step this run was given expected the place to come back.

## The background run measures one new track (works)

A folder on the card was measured,
the app killed,
one file added and made known to the media index,
and the periodic job forced after the emulator's clock was moved forward.

```text
# logcat
12-28 07:49:39.311 I/PeakSweep: PeakSweepWorker swept 1/1 tracks (measured=1 cached=0 skipped=0 failed=0)
12-28 07:49:39.311 I/PeakSweep: PeakSweepWorker finished branch=SWEPT_COMPLETE stopped=false
```

The folder's facts file grew.
That no folder walk ran is read from the log naming one track:
the system storage provider's calls cannot be counted.
The run before it,
with nothing new for the media index,
logged `PeakSweepWorker skipped: the folder's media index mark is unchanged`.

## Not shown by this run

- A card locked by its switch,
  as said under the write-protected card.
- "This drive is full."
  for a folder written to before,
  and on a really full card.
- A provider that answers empty values instead of leaving columns out.
- A physical phone or card,
  a folded screen,
  dark theme,
  TalkBack.
- Each case was tried once.
