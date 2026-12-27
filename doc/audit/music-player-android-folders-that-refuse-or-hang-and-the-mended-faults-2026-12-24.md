# Android folders that refuse or hang, and the mended faults, on an emulator, 2026-12-24

Unapproved and non-final.
One run made and checked these observations.
Nothing was mended.

The debug app was built from commit `dfb7b57dd22`
and run on a private copy of the Pixel 9 Pro Fold AVD,
Android 17,
unfolded,
headful on the host's graphics card,
without audio.
The memory card was a 64 MiB vfat image,
taken out with `sm unmount` and put back with `sm mount`.
All music was invented.
TalkBack's gestures were made with the emulator console's touch events;
its spoken words were not heard.

## What a person would notice, most first

1. Pulling the card out while a song plays,
   or while the app measures,
   closes the app.
2. After access to the folder is cleared in Android's settings,
   the app says the folder holds no audio and that a track was removed.
3. A tap on a file that never opens stops the music,
   leaves the other track's time on screen and shows a cut-off message.
4. "This drive is full."
   stays in the notification shade after there is room.
5. After a trash action made by touch,
   a keyboard reaches `Undo` only at the fifteenth Tab.
6. One Tab stop at a first start shows no focus.

The other faults of the new start are gone:
the trashed song,
the message going from under TalkBack's focus,
the false message for a pulled drive,
TalkBack's empty stops,
the jumping play-order buttons,
the blinking levels and the old time.
The list and levels of a folder whose listing hangs,
fails or comes late stay,
and a refusing or full folder is reported truthfully and once.

## The faults of the new start

These are the faults of [the new start audit](music-player-android-the-new-start-on-an-emulator-2026-12-24.md).

### Song in Android's trash, in a chosen folder: gone

The folder held `Kept Tune.flac` and `.trashed-1900000000-Gone Delta.opus`.
Only `Kept Tune` is listed.

![Trash Test lists only Kept Tune](https://monochromatic-lfs.aquaticat.workers.dev/f33f575fa5df4f54238017d41ab8cc6cb4bdfa196f5a2f0c36ae3e59abfd4e9b/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/trash-folder-lists-one-song.png)

```text
# logcat
12-24 01:49:55.556 I/SafTreeSource: scanned 1 audio files under .../tree/primary%3AMusic%2FTrash%20Test
```

### TalkBack's focus on Undo: the message stays

The message stayed 32 s and more while TalkBack's focus was on `Undo`,
and went after the focus left.

![Three frames with TalkBack focus on Undo, one after it left](https://monochromatic-lfs.aquaticat.workers.dev/d50ec7924e40172b3a3aa1ca84f2c29c290a3bad0f0bcb24811dd6efd525b161/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/talkback-focus-holds-undo.png)

```text
# logcat
12-24 01:53:59.881 I/MusicPlayer: player host trash undo offered id=0e0ae4f2-...
12-24 01:54:43.806 I/MusicPlayer: player host undo expired, releasing copy id=0e0ae4f2-...
```

### Pulling the drive out: no false message

With the app open and nothing playing,
the card was taken out and a track tapped.
The app said it could not read the folder,
and posted no read-only notification.

![The message names the folder that cannot be read](https://monochromatic-lfs.aquaticat.workers.dev/3a02e38b60d855c8dc195e07cf22ed7a4e1c3191a656e2b0003050afc5723f49/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/card-out-track-tapped.png)

```text
# logcat
12-24 01:48:25.071 I/MusicFolderNotices: a failed write says nothing: the chosen folder is not there
12-24 01:48:25.127 W/MusicPlayer: track could not be opened reason=UNREADABLE origin=TAP
```

### Undo from a keyboard: mended after keys, not after touch

After a trash action made with keys,
the menu key and then `t`,
the first Tab lands on `Undo`.

![The first Tab after a trash action made by keys lands on Undo](https://monochromatic-lfs.aquaticat.workers.dev/4dcfa66dd3711407fd2d9ecf6722a06ceba9b029c966e21b47a00db6b3034357/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/keyboard-first-tab-after-a-key-trash.png)

After the same action made by touch,
a long press and then `Move to trash`,
the first Tab lands on `Open`,
and `Undo` is the fifteenth stop.
This was counted with "Time to take action" set to two minutes.

![Eighteen Tab presses after a trash action made by touch](https://monochromatic-lfs.aquaticat.workers.dev/a488175044719f99db828e04e1fe3188f5f628a60572654c37b000f55afb5988/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/keyboard-tabs-after-a-finger-trash.png)

```text
# logcat
12-24 01:52:46.255 I/MusicPlayer: player host trash undo offered id=3848c2cb-...
```

The report of the run that mended it says the first Tab lands on `Undo` after either route.
That was not seen after touch here.

### Empty areas at a first start: gone for TalkBack

TalkBack stopped on the title,
`Open`,
Search,
Settings,
the message,
`Allow access`,
`Open a folder`
and the player's controls.
No stop was on the empty letter strip or folder column.
The picture shows the second half of the walk.

![TalkBack stops on a first start, from Open a folder to Next](https://monochromatic-lfs.aquaticat.workers.dev/59a70479fbb335c1103564e2d3f6a4273f37e8b10fc7c131beab94d549ba72e0/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/talkback-stops-at-first-start.png)

Tab has one stop in each round,
between `Open a folder` and `Open`,
where no focus is drawn and TalkBack's box does not move.
What holds the focus there was not established.

![Eight Tab presses on a first start, one with no visible focus](https://monochromatic-lfs.aquaticat.workers.dev/979890511fc7e7741d99488b671ce9f4d16bd8768c159a95d5a62b68ac5b4310/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/tab-stops-at-first-start.png)

```text
# logcat
12-24 01:36:56.434 I/MusicPlayer: first-run state=NOT_ASKED allowAccess=RequestPermission
```

### Play-order buttons at the start: two rows from the first frame

No frame showed them in one broken row.
The film of one start with cleared data was looked at.

![Frames of a first start with the play-order buttons in two rows](https://monochromatic-lfs.aquaticat.workers.dev/b745f48c16b391d20020d28b96a0ecccc6616e8e9e96a10bfa2903cb5c1f3b2c/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/first-start-frames.png)

```text
# logcat
12-24 01:36:56.434 I/MusicPlayer: first-run state=NOT_ASKED allowAccess=RequestPermission
```

### Levels when the drive comes back: no blink

With the list still on screen,
putting the card back changed nothing on screen.
After a restart without the card,
the names came first and the levels after them,
once,
and they stayed.

![The track row as the card returns: name, then name with level](https://monochromatic-lfs.aquaticat.workers.dev/cf512721dba459bba465ad7fc1567516d654d3ddd5d035fe8026160f15ce16fd/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/track-row-when-the-card-returns.png)

```text
# logcat
12-24 01:47:49.715 I/MusicPlayerSearch: search library replaced generation=2 tracks=3
```

### Old time after the last track is deleted: gone

The time row went from `0:08 / 10:00` straight to `0:00 / 0:00`.

![The time row goes from 0:08 of 10:00 to 0:00 of 0:00](https://monochromatic-lfs.aquaticat.workers.dev/0c972e7258924230a857e9f29fc5fb0da14722660a3a9bbdcd08cc8026e0bb33/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/time-when-last-track-is-deleted.png)

```text
# logcat
12-24 01:50:10.213 I/SafTreeSource: scanned 1 audio files under .../tree/primary%3AMusic%2FTrash%20Test
```

The `scanned 1` of that line is the line before the delete was read;
the picture is the evidence.

The notification question that opens without a press was not looked at:
the owner decides about it.

## A card pulled out while it plays

### The app closes to the home screen

#### The app does not do what it should

Repeat it:

1. Choose a folder on the memory card.
2. Play a long track.
3. Take the card out (`sm unmount`).

The music stops,
the app disappears and the home screen is shown,
with no message.
Android starts the playback service again in the background.
Opening the app shows that the folder could not be read.
The same unmount with nothing playing and nothing being measured left the app open.

![The home screen after the card was pulled while a song played](https://monochromatic-lfs.aquaticat.workers.dev/2f920a98e55fa59ab7d0e2b4cde7d95a2e57c3734d0e63be86b522f6098dcf14/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/card-pulled-while-playing-home-screen.png)

```text
# logcat
12-24 01:46:54.131 W/vold: Found symlink /proc/14224/fd/145 referencing /storage/CEAD-B0B7/Music/Card Album/Long Drone.flac
12-24 01:46:54.141 W/vold: Sending Interrupt to pid 14224 (tic.musicplayer, /system/bin/app_process64)
12-24 01:46:54.178 I/ActivityManager: Process dev.monochromatic.musicplayer (pid 14224) has died: fg  TOP
```

Android's volume service ends the process that still holds a file on the card open.
The same log shows the `ejecting` broadcast 650 ms before the interrupt.
That the app can close the file in that time is an inference that was not tried,
and a card pulled by hand on a phone was not tried.

## A folder whose app hangs, errors or answers late

The folder was served by [the test documents provider](../../package/music-player/android-app/tools/test-documents-provider/README.md).
For this run a scratch build of it could also answer a hanging call with an exception,
or answer it after 60 s.

### Listing never answers, answers after a minute, or fails: the list and levels stay

With each of the three,
a fresh start showed the list with its levels,
a tap started a track,
and Back closed the app.
`am start -W` reported 1.3 to 1.6 s.
With the one-minute answer the track was at 1:08 and playing with the list unchanged,
68 s after the start.
No log line shows whether the late answer had arrived by then.

![The list and levels of a folder whose listing hangs, a track at 1:08](https://monochromatic-lfs.aquaticat.workers.dev/dc4b46f5559330027a49a8ddb12f3e2c988456d07ac819adac9c74a6c4c78073/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/hanging-listing-list-levels-and-music-stay.png)

```text
# logcat
12-24 01:57:07.617 I/MusicPlayer: PlaybackService streamed 3 tracks (RestoredSavedSession)
12-24 01:57:12.847 I/RustEngine: track start gain source=table gain=1.0
```

The load average of the computer was above 50,
so the start times are context only.

### A file that never opens: the tap is answered after 8 s, with two faults

#### The app does not do what it should

Repeat it:

1. Play a long track of the folder.
2. Set the provider to hang on opening `track-blocked.flac`.
3. Tap `track-blocked`.

After 8 s a message says the track could not be played,
and the player is paused.

- The music does not go on:
  the player stops on the track that never opened.
- The player shows `0:26 / 10:00` under `track-blocked`.
  The time is that of the track that was playing,
  which the media session kept counting during the 8 s.
  Whether it could be heard during them was not established.
- The second line of the message is cut off:
  "The music library did not answer in tim…".

![The message is cut off and the player shows 0:26 under a track that never opened](https://monochromatic-lfs.aquaticat.workers.dev/7fabce73e2ff8edd10eeae905a74e3de8d8c6a5e9b123ce180b128e873ff7f14/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/tap-on-a-file-that-never-opens.png)

```text
# logcat
12-24 02:00:18.908 I/RustEngine: RustEngine.load hang%2Ftrack-blocked.flac play=true
12-24 02:00:26.912 W/MusicPlayer: track could not be opened reason=TIMED_OUT origin=TAP
```

Tapping another track afterwards played it.

## A folder that takes no writes, a full card, and access taken away

### Access taken away in Android's settings: the app says the folder holds no audio

#### The app does not do what it should

This is the most serious thing seen about a folder.

Repeat it:

1. Choose a folder with music and leave the app open behind.
2. In Android's settings,
   open App info,
   Storage & cache,
   and press `Clear access`.
3. Come back to the app.

The app says "No audio found in Card Album"
and that the folder "was checked completely and contains no supported audio files".
It also posts the notification "Track removed",
"Long Drone.flac was removed from the folder.".
Neither is true:
the folder still held its 55 audio files.

![After Clear access the app says the folder holds no audio](https://monochromatic-lfs.aquaticat.workers.dev/74afc124468dd6fff9489ab6028652a29d82d0394f2f8aadcbbc4aa5090e9204/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/access-cleared-says-no-audio.png)

```text
# logcat
12-24 02:10:53.671 I/MusicPlayer: first-run state=FOLDER_NO_AUDIO allowAccess=RequestPermission
```

After a force stop and a new start the app shows the first-start message,
with nothing about the folder it had.

### A folder that stopped taking files: one true message

The provider was set to refuse writes after the app had written there,
and a file was added.
One notification said "The app can no longer add files to this folder.",
and the list and levels stayed.
A second start posted none again.
Whether the record reached the folder after writes worked again,
and what Settings showed,
was not checked.

![The list and levels of a folder that stopped taking files](https://monochromatic-lfs.aquaticat.workers.dev/6da3714d6a0b482b9caf64f3b1420c9ff8407205f0235e1fffde36c21bf7940b/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/refusing-folder-list-stays.png)

```text
# logcat
12-24 02:01:36.899 W/MusicPlayer: ... the music folder facts could not be written; they are kept in memory kind=PermissionDenied kept=1
12-24 02:01:36.919 I/ReadOnlyFolder: read-only folder notification posted situation=FOLDER_COULD_BE_WRITTEN_BEFORE
```

### A full card: one true message, which stays after room is made

With fifty new tracks and no byte free,
the app posted "This drive is full."
once,
and coming back to the app posted nothing more.

![The notification of a full card](https://monochromatic-lfs.aquaticat.workers.dev/9602cff735830f498b6755d71a78fb38c6bd5ea00e36777979e945b4beefbbf4/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/full-card-notification.png)

After room was made and the app came to the front,
the levels were written to the card with no further step.
**The notification stayed in the shade**,
still saying the drive is full.

![The full-drive notification still in the shade after room was made](https://monochromatic-lfs.aquaticat.workers.dev/71bd738dedc1d6f3e5b9ee1891d540cb1c89fd03f5ffe41b1da0f6e52a769ddd/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/full-card-notification-stays-after-room.png)

```text
# logcat
12-24 02:08:56.843 W/MusicPlayer: ... the music folder facts could not be written; they are kept in memory kind=StorageFull kept=50
12-24 02:08:56.874 I/ReadOnlyFolder: read-only folder notification posted situation=FULL_DRIVE
12-24 02:09:32.291 I/MusicPlayer: the app is in front; a rescan follows
```

A card with no byte free did not fail a write as long as the record still fitted its block,
and then no message came,
rightly.

A read-only card,
and a card that turns read-only while the app runs,
were not tried:
the emulator's image gives no root to remount it.

It closes while the app measures,
too,
with nothing playing:
the files being measured are open.

![The home screen after the card was pulled while the app measured](https://monochromatic-lfs.aquaticat.workers.dev/261e3e199168c3f58c47bf90b57c7ba37c0a06432c85a750b70faef50cfc709d/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/card-pulled-while-measuring-home-screen.png)

```text
# logcat
12-24 02:13:25.919 W/vold: Found symlink /proc/4171/fd/148 referencing /storage/CEAD-B0B7/Music/Slow/slow11.flac
12-24 02:13:25.953 W/vold: Sending Interrupt to pid 4171 (tic.musicplayer, /system/bin/app_process64)
12-24 02:13:25.969 I/ActivityManager: Process dev.monochromatic.musicplayer (pid 4171) has died: fg  TOP
```

With the card back,
the app opened on the folder,
listed it and measured again from the start;
no file had been finished before the pull.

![The app opened again with the card back](https://monochromatic-lfs.aquaticat.workers.dev/a62aab53fc1e6fbf8477db311c826fa8dedd17985ddbddb0ba46780897a1977c/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/card-back-after-the-app-closed.png)

Playback moving by itself onto a track that is not there was not reached with a card:
the app is closed at the pull,
before any next track.

## The cover, with the message and Undo, TalkBack on

The cover screen is 1080x2424.
The message stands above the player's controls,
whole,
with `Undo` and the close button.
TalkBack's focus stayed on the folder title,
and the message went after 10 s,
as it should with the focus elsewhere.

![The cover screen with the trash message and Undo, TalkBack on](https://monochromatic-lfs.aquaticat.workers.dev/2d44cd11179b0491996734249c722f8fe799431473128f41412cfda2e5ca6ab6/doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24/cover-message-and-undo-with-talkback.png)

```text
# logcat
12-24 02:14:39.568 I/MusicPlayer: player host trash undo offered id=0221b6fa-...
12-24 02:14:49.660 I/MusicPlayer: player host undo expired, releasing copy id=0221b6fa-...
```

Whether TalkBack's focus on `Undo` holds the message on the cover was not tried:
the emulator's touch events did not move TalkBack's focus on the cover screen.

## Not tried

- A physical phone,
  a physical card and anything heard.
- A read-only card,
  and a card that turns read-only while the app runs.
- A folder of the provider that lets nothing be created,
  and a provider that hangs on a file's size.
- Android 12 or lower:
  the images on this computer are Android 16 and 17,
  and only Android 17 was run.
- TalkBack's focus on the message on the cover.
