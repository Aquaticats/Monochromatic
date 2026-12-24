# The Android app's new start, permissions, messages and trash on an emulator, 2026-12-24

Unapproved and non-final.
One run made and checked these observations.
Nothing was mended.

The debug app was built from `feat/music-player-cache-in-the-music-folder`
(commit `fd0f7c3a977`) and run on a private copy of the Pixel 9 Pro Fold AVD,
Android 17,
headful on the host's graphics card,
without audio.
All music was invented.

## Faults, most noticeable first

### A song in Android's trash is listed in a chosen folder

Point:
songs in trash folders are no tracks.
**The app does not do what it should.**

Repeat it:

1. Put `Kept Tune.flac` and `.trashed-1900000000-Gone Delta.flac` in one folder of the phone.
2. Choose that folder in the app.

The app lists `Gone Delta` and measures it.
The system's documents provider answers `Gone Delta.flac` as the display name of that file,
and keeps the real name only in the document id:

```text
# content query of the folder's children, com.android.externalstorage.documents
document_id=primary:Music/Trash Test/.trashed-1900000000-Gone Delta.flac, _display_name=Gone Delta.flac
```

The inference from this answer and from `SafTreeSource` is that the walk compares the display name,
so its `.trashed-` rule never sees the prefix.

```text
# logcat of the run
12-24 00:05:07.452 I/SafTreeSource: scanned 2 audio files under .../tree/primary%3AMusic%2FTrash%20Test
12-24 00:05:07.670 I/MediaProvider: Open with lower FS for /storage/emulated/0/Music/Trash Test/.trashed-1900000000-Gone Delta.flac
```

![The chosen folder lists Gone Delta](https://monochromatic-lfs.aquaticat.workers.dev/6a948a34a40f2eaff7ae72dea99b28c3a285a5bade85c8a1b35fb99902c8844a/doc/audit/music-player-android-the-new-start-on-an-emulator-2026-12-24/android-trashed-song-listed-in-chosen-folder.png)

The file was named by hand,
in the form Android gives a trashed file.
A file trashed by another app was not tried.

### With TalkBack, the Undo message goes while TalkBack's focus is on Undo

Point:
focus inside the Undo message holds its time.
**The app does not do what it should with TalkBack.**

Repeat it:

1. Turn TalkBack on.
2. Move a track to the trash.
3. Touch `Undo` once,
   so that TalkBack's focus rests on it,
   and wait.

In one pass the message was gone 12 s after the trash action,
with TalkBack's focus on `Undo` from the second second.
Another pass also lost the message while the focus was there.
TalkBack's focus then jumps to an empty part of the screen.
How long the message stays under TalkBack without that focus was not measured.

```text
# logcat of the run
12-24 00:18:47.843 I/MusicPlayer: player host menu action=MOVE_TO_TRASH index=0
12-24 00:18:59.812 I/MusicPlayer: player host undo expired, releasing copy id=8aae00a0-...
```

![Left: TalkBack focus on Undo. Right: the message is gone](https://monochromatic-lfs.aquaticat.workers.dev/0a50846fa788427edcb121b82932c790ee3bbedd54aae1d0254b5dc8e749f711/doc/audit/music-player-android-the-new-start-on-an-emulator-2026-12-24/talkback-undo-goes-while-focused.png)

The inference from `FeedbackOverlay.kt` is that only input focus and hovering hold the message,
and TalkBack's focus is neither.

### Pulling the drive out posts "The app can no longer add files to this folder."

Point:
which messages come as a system notification.
**The app does not do what it should.**

Repeat it:

1. Choose a folder on the memory card,
   with notifications allowed.
2. Take the card out while the app is open (`sm unmount`).
3. Tap a track.

The snackbar says the file could not be opened,
and the system also gets the read-only folder notice for a folder that could be written before.
That notice's title is "The app can no longer add files to this folder.",
and its body says the app still uses the levels that are there
(both read in `ReadOnlyFolderNotice.kt`;
the posted card was not photographed).

```text
# logcat of the run
12-24 00:14:07.071 I/ReadOnlyFolder: read-only folder notification posted situation=FOLDER_COULD_BE_WRITTEN_BEFORE
12-24 00:14:07.090 W/MusicPlayer: track could not be opened reason=UNREADABLE origin=TAP
```

While the app stays open,
the list of the removed card also stays on screen until something is tapped.
After a restart it says the folder could not be read:

![The folder could not be read](https://monochromatic-lfs.aquaticat.workers.dev/820a8791ce7422459c64d63467aa0cfe7e1b957b6296492a3c91d85fd05d5b5f/doc/audit/music-player-android-the-new-start-on-an-emulator-2026-12-24/drive-out-after-restart.png)

### A keyboard cannot reach Undo in the default time

Point:
focus inside the Undo message holds its time.
The hold works;
reaching it does not.

Undo took 17 Tab presses after a trash action from the track menu.
With the message's default time it cannot be reached by hand
(a judgement;
with a 20 s setting and one Tab each 2.5 s it was gone at the eighth press).

**Corrected at 2026-12-24T01:20:00-05:00:**
the run that mended the TalkBack fault could not repeat this.
There the first Tab after a trash action lands on Undo,
with and without its mend,
and 17 presses are a full round back to Undo.
Its report counts by key and by finger,
on the unfolded screen of the same emulator image.

With "Time to take action" set to 15 s,
Undo with keyboard focus stayed 36 s,
the close button held it for 16 s more,
and after focus left it was still there after 8 s and gone after 18 s.
Enter on Undo brought the track back.

![Undo with a focus ring](https://monochromatic-lfs.aquaticat.workers.dev/182c58574f881c1d23a958ad6e251c9190a4cb8fe0fda648db221fec22cc1a7e/doc/audit/music-player-android-the-new-start-on-an-emulator-2026-12-24/undo-held-with-keyboard-focus.png)

### TalkBack and Tab stop on empty, unnamed areas when there is no track

Point:
what TalkBack reads.
**The app does not do what it should.**

On a first start TalkBack's first focus is the empty strip where the folder letters go,
and the next swipe lands on the empty folder column,
before the title.
Tab stops on the same two areas.

![TalkBack focus on an empty strip](https://monochromatic-lfs.aquaticat.workers.dev/01301280f757840ce453e9518eab1afdd1e02f6d12a1b36e39ada8690d246245/doc/audit/music-player-android-the-new-start-on-an-emulator-2026-12-24/talkback-focus-on-empty-column.png)

```text
# logcat of the run
12-24 00:16:01.301 I/MusicPlayer: first-run state=NOT_ASKED allowAccess=RequestPermission
```

The words TalkBack speaks were not captured.

### The play-order buttons appear in one broken row and jump into two

Point:
the first start,
watched frame by frame.
**Something appears for a moment and goes again.**

While the screen fades in,
`Repeat`,
`In order`,
an unlabelled sliver and `Shuffle all` stand in one row.
Then the panel grows and they stand in two rows.
Seen after clearing the app's data and after a plain cold start.

![Three frames of the controls](https://monochromatic-lfs.aquaticat.workers.dev/005ade65bc1c055c7b30c7da487f94af40c650ac35507462688e60b7f9551798/doc/audit/music-player-android-the-new-start-on-an-emulator-2026-12-24/play-order-buttons-rearrange-at-start.png)

```text
# logcat of the run
12-23 23:59:52.559 I/ActivityTaskManager: Displayed dev.monochromatic.musicplayer/.MainActivity for user 0: +1s971ms
```

### Track levels blink when the drive comes back

Point:
a drive taken out and put back.
The tracks come back by themselves,
but their second lines appear,
vanish for about a tenth of a second
and appear again.

![Three frames of one row: with, without, with](https://monochromatic-lfs.aquaticat.workers.dev/47d0d0e78373f2db7e922979000dbe2755c6ee38c877f1c24c2f598906282823/doc/audit/music-player-android-the-new-start-on-an-emulator-2026-12-24/levels-blink-when-drive-returns.png)

```text
# logcat of the run
12-24 00:14:23.081 I/MusicPlayerSearch: search library replaced generation=2 tracks=2
12-24 00:14:23.285 I/SafTreeSource: scanned 2 audio files under .../tree/0000-0000%3AMusic%2FCard%20Album
```

### The notification question opens without a press

Point:
no permission is asked before something is pressed.
After access was allowed in Android's settings,
merely opening the app again opened the notification question,
as measuring began.
The app's README describes this as the one ask of D107,
so whether it is a fault is for the owner to say.
On a first start with nothing allowed,
no question opened.

![The notification question over the library](https://monochromatic-lfs.aquaticat.workers.dev/84e3085ecaa346e699aa8f26f6f59cea696ec4e70699ade96a5bed8f15f7152a/doc/audit/music-player-android-the-new-start-on-an-emulator-2026-12-24/notification-question-without-a-press.png)

```text
# logcat of the run
12-24 00:02:56.079 I/MusicPlayer: first-run state=SYSTEM_NO_AUDIO allowAccess=OpenAppSettings
```

### Smaller

- When the last track's file is deleted,
  one frame shows the switched-off controls with the old time `0:01 / 1:40` before `0:00 / 0:00`.

## What works

### The first start and its message

With nothing allowed the player opens with its header and switched-off controls,
and the message stands where the tracks will be.

![Choose your music](https://monochromatic-lfs.aquaticat.workers.dev/e3a688a69c1af10a46e56fad5f01e31bb2b0fee73e6f58125e6bca1de6f793d8/doc/audit/music-player-android-the-new-start-on-an-emulator-2026-12-24/first-start-message.png)

```text
# logcat of the run
12-23 23:59:52.901 I/MusicPlayer: first-run state=NOT_ASKED allowAccess=RequestPermission
```

### Allow access: denied, denied for good, allowed

The message changes once after a refusal,
without flicker.
After the second refusal the next press opens the app's page in Android's settings.
Access allowed there is seen on return.

![The device music library cannot be read](https://monochromatic-lfs.aquaticat.workers.dev/aab2a144d3dc0cc21dccb375c8b5459cf69eed333b3534b77d7c1432bdf5af37/doc/audit/music-player-android-the-new-start-on-an-emulator-2026-12-24/access-refused-message.png)

```text
# logcat of the run
12-24 00:01:14.397 I/MusicPlayer: first-run state=DECLINED allowAccess=RequestPermission
12-24 00:01:45.861 I/MusicPlayer: first-run state=DECLINED allowAccess=OpenAppSettings
12-24 00:01:52.861 I/MusicPlayerAccess: opening app settings for audio access
12-24 00:02:55.962 I/MusicPlayer: first-run state=PLAYER allowAccess=OpenAppSettings
```

### A folder without audio, and the last track deleted

Both show "No audio found in <name>" and "Open a folder".

![Empty Folder](https://monochromatic-lfs.aquaticat.workers.dev/30d20a8d85231a0ef17890bd4841897f2b93242681f2582af32a9453efd37b64/doc/audit/music-player-android-the-new-start-on-an-emulator-2026-12-24/folder-without-audio.png)

![Amber Album after its last file was deleted](https://monochromatic-lfs.aquaticat.workers.dev/76facf63c4f01e8b6b8c5018e4695429ce6f20bc80b7c4561401f64cb1b2bb73/doc/audit/music-player-android-the-new-start-on-an-emulator-2026-12-24/last-track-deleted.png)

```text
# logcat of the run
12-24 00:04:31.893 I/MusicPlayer: first-run state=FOLDER_NO_AUDIO allowAccess=OpenAppSettings
12-24 00:11:40.069 I/MusicPlayer: first-run state=FOLDER_NO_AUDIO allowAccess=RequestPermission
```

### Cover, unfolded, half folded, landscape, largest font

The first-start message was looked at at font scale 2 unfolded,
on the cover,
on the cover in landscape and half folded.
No text of it is cut or crosses the hinge.
On the cover in landscape the controls column scrolls to its hidden buttons.

![Unfolded, cover, cover landscape, half folded](https://monochromatic-lfs.aquaticat.workers.dev/ce69cff0ca959fe99baf62fe9e8f6d1372f18014058d0a5addb95f1d6aaf91f3/doc/audit/music-player-android-the-new-start-on-an-emulator-2026-12-24/largest-font-in-four-shapes.png)

Layout writes no log line,
so the picture is the evidence.

### The Permissions page

It said what was true after notifications were refused,
allowed in Android's settings,
and after music access was taken away there.
The chosen folder kept its tracks and the saved place after that refusal.

![Music: Not allowed; Notifications: Allowed](https://monochromatic-lfs.aquaticat.workers.dev/ef6c07c89938208ef6d30c972f24cc11ee7196f5c17abec0e15c8d3dee126144/doc/audit/music-player-android-the-new-start-on-an-emulator-2026-12-24/permissions-page-music-revoked.png)

```text
# logcat of the run
12-24 00:10:12.242 I/PermissionsPage: press kind=NOTIFICATIONS destination=NOTIFICATION_SETTINGS
12-24 00:10:22.440 I/PermissionsPage: permissions read music=true notifications=true
12-24 00:10:56.331 I/PermissionsPage: permissions read music=false notifications=true
```

### A removed track is told by the system, and denied means nothing

With notifications allowed,
deleting the selected track's file posted "Track removed",
"01 Quiet Start.flac was removed from the folder.",
in the channel "Playback problems",
and nothing in the app
(read with `dumpsys notification`):

```text
# dumpsys notification --noredact, the app's record
id=4207 flags=AUTO_CANCEL channel='playback-problems'
android.title=String (Track removed)
android.text=String (01 Quiet Start.flac was removed from the folder.)
```

With notifications denied nothing was posted and nothing took its place:

```text
# logcat of the run
12-24 00:11:39.840 W/SystemNotices: a notice is not posted kind=SELECTED_TRACK_REMOVED reason=PERMISSION_DENIED
```

![The same screen: no message in place of the notification](https://monochromatic-lfs.aquaticat.workers.dev/76facf63c4f01e8b6b8c5018e4695429ce6f20bc80b7c4561401f64cb1b2bb73/doc/audit/music-player-android-the-new-start-on-an-emulator-2026-12-24/last-track-deleted.png)

### Trash folders in the device library

Of files in `.Trash-1000`,
`.Trashes`,
`$RECYCLE.BIN` and a `.trashed-` name,
none showed;
`Kept Tune` did.
In the chosen folder the three trash folders did not show either.

![Trash Test with one track](https://monochromatic-lfs.aquaticat.workers.dev/475b879c7d2c8820586b48137c6510b66d7d1bbcc63e9ea37a55de76da2119d4/doc/audit/music-player-android-the-new-start-on-an-emulator-2026-12-24/trash-hidden-in-device-library.png)

No log line names a skipped trash file;
the picture is the evidence.

### Move to trash and Undo

The track left the list and the folder,
and Undo brought both back.

![All tracks listed again](https://monochromatic-lfs.aquaticat.workers.dev/eac619ab1591d720347d30111361bd4ba0fd8c56b7e1f581fd2e9765a0117b12/doc/audit/music-player-android-the-new-start-on-an-emulator-2026-12-24/track-back-after-undo.png)

```text
# logcat of the run
12-24 00:06:19.668 I/MusicPlayer: player host undo finished state=RESTORED id=2c61f083-...
```

## Not tried

- A physical phone,
  sound,
  and a physical drive:
  the card was the emulator's,
  unmounted by command.
- TalkBack's spoken words,
  and TalkBack on the message's buttons.
- The inner screen turned to landscape,
  and states other than the first start in the other shapes.
- Android 12 or lower.
- The sound-output,
  keystore and last-track-not-reopened notices.
- A trash folder chosen on purpose.
- A refusal's effect on parts other than the chosen folder's list.
