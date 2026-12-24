# Calls, headphones and cards on the Android player, tried on an emulator on 2026-12-24

One Claude Sonnet writer run made this report and checked it itself;
nobody else has checked it,
and nobody has accepted or rejected it.
Nothing in the app was mended.

## How it ran

The app is the debug build,
with its native library,
of commit `bb1a951b44f`.
The emulator is a private copy of the Pixel 9 Pro Fold AVD (Android 17,
Play Store image,
unfolded),
headful on the host graphics card,
without sound,
with a virtual SD card of invented music.
It ran on console port 5680,
not 5580:
an adb server of another run looks for emulators on every port from 5554 through 5585.
Calls were emulator calls (`adb emu gsm call`),
media keys `input keyevent`,
a pulled card `sm unmount`.
A copy of the test documents provider,
changed for this run only,
could also open a track late,
fail a read with `EIO`
and hold back a read.
Its changes are not in the repository.
The host was busy with other work the whole time.

## What a person would notice, worst first

1. The app is sometimes closed when the card is pulled while the card's tracks are measured.
2. A track whose read fails while it plays is said to have failed to open.
3. A seek into the part that cannot be read leaves the player counting as playing,
   at a standing position,
   for about eight seconds.

## Faults

### The app is closed when the card is pulled during measuring

Twice in five pulls,
with no folder chosen (the media library),
while the card's tracks are measured,
Android killed the app.
One kill came with a track on the phone tapped in the same command,
so the tap was lost;
the app started again by itself with that track paused.
The other came with nothing playing.
In both,
Android's volume service found card files open in the app and interrupted it,
and the app never logged that the volume was leaving.
The three other pulls logged it and survived,
with two to four files closed.
One pull during measuring with a folder of the card chosen also survived.

In one of the two kills the app may not have been told in time:
the first log line with the volume's state `ejecting` comes after the kill.
Whether a physical card or a quieter machine gives the app more time is not shown.

[Film](music-player-android-calls-headphones-and-cards-2026-12-24/app-killed-as-card-pulled-while-measuring.mp4)

```text
# logcat
07:31:12.097 vold    : Found symlink /proc/21421/fd/135 referencing /storage/C26F-4070/Music/Lantern Field/15 Lantern 15.opus
07:31:12.109 vold    : Sending Interrupt to pid 21421 (tic.musicplayer, /system/bin/app_process64)
07:31:12.143 Zygote  : Process 21421 exited due to signal 2 (Interrupt)
07:31:12.149 MediaStore: Examining volume public:253,80 with name c26f-4070 and state ejecting
```

To repeat:
put many long unmeasured tracks on the card,
clear the app's data,
allow the media permission,
start it,
and unmount the card a few seconds into the measuring.
Try several times.

### A failed read is worded as a failed opening

The track had played for about two seconds when its read failed.
The notification says `Could not play track-proxy.flac.` `Its file could not be opened.`

![The notification after a failed read](https://monochromatic-lfs.aquaticat.workers.dev/bfa109e94c743e2d8969ae5850f3f890da0c3119764777330e99ba596304e14c/doc/audit/music-player-android-calls-headphones-and-cards-2026-12-24/read-failed-notification.png)

To repeat:
play a track from a provider whose reads fail partway through the file,
and pull no card.

### A seek into an unreadable part stands for about eight seconds

After the seek the position stayed at the old second,
with the media session still `PLAYING`,
while the read ahead was tried again once a second.
Then the seek was refused,
the player paused,
and after about a second and a half the next track played.

```text
# logcat
07:21:58.559 MusicPlayer: seek rejected cause=decode error: I/O error (os error 5)
07:21:59.565 MusicPlayer: the file could not be read; pausing, not ending cause=decode error: I/O error (os error 5)
07:22:01.195 RustEngine: RustEngine.load hang%2Ftrack-z-after.flac play=true keepsCurrent=false
```

## Calls and a media key while a track opens (works)

With the blocked track never opening,
a playing track paused for the call,
went on after it,
and the blocked track never played.
A paused track stayed paused.
The message came about eight seconds after the tap.

![Playing track goes on after the call](https://monochromatic-lfs.aquaticat.workers.dev/0aef13e4a0981e11d9ca1212aeb1360fc241fc3abd95d63b56a81d09a9d1e227/doc/audit/music-player-android-calls-headphones-and-cards-2026-12-24/call-while-a-track-opens.png)
![Paused track stays paused after the call](https://monochromatic-lfs.aquaticat.workers.dev/628e4389d360961f32c7cfa7fe488396a6f6abece13de14047f39f631c1ae669/doc/audit/music-player-android-calls-headphones-and-cards-2026-12-24/paused-track-stays-paused-after-call.png)
![The message while the old track goes on](https://monochromatic-lfs.aquaticat.workers.dev/9565bd8be852ef7a3be8e8f79c66b3be3f6ef61e8828ca1356a53fe00cba6ad8/doc/audit/music-player-android-calls-headphones-and-cards-2026-12-24/message-old-track-goes-on.png)

[Film](music-player-android-calls-headphones-and-cards-2026-12-24/call-while-a-track-opens.mp4)

```text
# logcat
07:19:35.440 RustEngine: RustEngine.load hang%2Ftrack-blocked.flac play=false keepsCurrent=true
07:19:36.429 AudioManager: dispatching onAudioFocusChange(-2) to ...RustEngine
07:19:39.847 AudioManager: dispatching onAudioFocusChange(1) to ...RustEngine
07:19:43.441 MusicPlayer: track could not be opened reason=TIMED_OUT origin=TAP
```

With auto-play off and a track that did open during the call (five seconds late),
the new track took over paused,
and nothing played after the call.

![The late track arrives paused](https://monochromatic-lfs.aquaticat.workers.dev/a2c778fefdb8357e1acf1918e54a8836152a4e7af6142ea3f7350c11c90f353d/doc/audit/music-player-android-calls-headphones-and-cards-2026-12-24/opened-during-call-arrives-paused.png)

The media Play key while a track was opening gave one `RustEngine.load`,
and the new track played when it arrived.

![The new track plays after the media key](https://monochromatic-lfs.aquaticat.workers.dev/1642d4750be6797997161b3369ad552f6f04e6bd70c5ccff536027f789336ae2/doc/audit/music-player-android-calls-headphones-and-cards-2026-12-24/media-play-while-a-track-opens.png)

```text
# logcat
07:20:23.441 RustEngine: RustEngine.load hang%2Ftrack-blocked.flac play=false keepsCurrent=true
07:20:28.515 RustEngine: track start gain source=table gain=1.0
```

## A read that fails with no card pulled (works, but for the words)

The player paused at the failure and loaded the next track 1.6 seconds later,
with a notification naming the file.

![The next track plays](https://monochromatic-lfs.aquaticat.workers.dev/16ccc9f5a7bd505ec6cd81f52c553797a32662d7483c6721173c64de66d4f242/doc/audit/music-player-android-calls-headphones-and-cards-2026-12-24/read-failed-next-track-plays.png)

[Film](music-player-android-calls-headphones-and-cards-2026-12-24/read-failed.mp4)

A read that already failed while the track was being opened left the track unplayed,
with the track before still loaded.

## Tapping the shown row while another track opens (works as far as staged)

The held back read landed in the opening check,
before the engine's worker had the new track.
Tapping the shown row dropped the opening,
and the old track stayed at its second.

![The shown track stays](https://monochromatic-lfs.aquaticat.workers.dev/ba62fe2271f0ed0a605d011ec08d190775ed0f99e305896d7e93c604f3c9f041/doc/audit/music-player-android-calls-headphones-and-cards-2026-12-24/shown-row-tapped-while-another-opens.png)

```text
# logcat
07:22:50.037 RustEngine: RustEngine.cancelOpening
07:22:51.411 RustEngine: dropping the answer of a stale load generation=3
```

## A card pulled while a card track plays (works)

A 40 minute WAV pulled within a second or two of its start paused,
kept its place
and did not move to another track.
After the card came back Play went on from there,
and a force stop and start showed the same track paused at that place.

![Paused at its place with the card out](https://monochromatic-lfs.aquaticat.workers.dev/535482689a73604586e58410ebf07362f0a39950a5aba99b686ddcd429ac1af8/doc/audit/music-player-android-calls-headphones-and-cards-2026-12-24/card-pulled-track-paused.png)
![After a force stop and start](https://monochromatic-lfs.aquaticat.workers.dev/b8027bc7b1f63fbb0c7fd7970021647f0c70b5a5dad5d215bd9717edaf881b48/doc/audit/music-player-android-calls-headphones-and-cards-2026-12-24/five-minutes-after-restart.png)

[Film](music-player-android-calls-headphones-and-cards-2026-12-24/card-pulled-track-paused.mp4)

```text
# logcat
07:28:16.905 LeavingVolume: a volume is leaving; files being closed=1
07:28:23.635 RustEngine: RustEngine.load C26F-4070%3AMusic%2FGlass%20Orchard%2F01%20Glass%20Orchard.wav play=false keepsCurrent=false
```

Once the whole file was in memory,
the track went on through the pull,
also right after a seek.

A phone track tapped in the same command as the unmount played,
when nothing was being measured.

![The phone track plays with the card out](https://monochromatic-lfs.aquaticat.workers.dev/a31119e9ad7d592ef2175433cf9372e52081e0042818d0ef2021e51233127559/doc/audit/music-player-android-calls-headphones-and-cards-2026-12-24/five-minutes-phone-track-as-card-pulled.png)

```text
# logcat
07:34:46.903 RustEngine: RustEngine.load 102 play=true keepsCurrent=true
```

## A card that comes back keeps its levels (works)

With measuring done and nothing playing,
the card was unmounted and mounted again:
the levels stayed on the rows and nothing was decoded.

![Levels after the card came back](https://monochromatic-lfs.aquaticat.workers.dev/30b5e7ee5f068ab281a10734837878f6b6ed72d0971d43281541642cd7c1f709/doc/audit/music-player-android-calls-headphones-and-cards-2026-12-24/card-back-levels-kept.png)

```text
# logcat
07:27:40.830 PeakSweep: PeakSweepService not started readable=true work=0
```

Access was then cleared as a measuring run ended,
the folder opened again,
and the card pulled during the run that followed.
When it came back 71 tracks of 155 were decoded:
the 95 of that run less the 24 whose levels were held in memory.
A run for 2 more tracks followed;
why those 2 were left was not looked into.

![The words when access is cleared](https://monochromatic-lfs.aquaticat.workers.dev/18eda83f6107a41b2c665d0539285233d8d768c259c97457ce58946438067100/doc/audit/music-player-android-calls-headphones-and-cards-2026-12-24/access-cleared.png)

```text
# logcat
07:26:09.124 PeakSweep: PeakSweepService indexing 95 tracks fresh=95 retried=0 of 155
07:26:21.369 LeavingVolume: a volume is leaving; files being closed=2
07:26:21.564 MusicPlayer: the music folder facts could not be written; they are kept in memory kind=PermissionDenied kept=24
07:26:29.642 PeakSweep: PeakSweepService indexing 71 tracks fresh=71 retried=0 of 155
07:27:06.660 PeakSweep: PeakSweepService indexing 2 tracks fresh=2 retried=0 of 155
```

## All of it in a row

A card track,
a call,
media pause,
play,
next and previous,
a phone track tapped as the card was pulled,
home and back,
the test provider's folder,
a call over a track that never opens,
the card folder,
a pull of the long track,
play,
pause,
and a force stop and start.
Everything did what it should.
The media session was read after each step;
the films of this pass were not finished when the emulator was shut down and are lost.

## Not shown by this run

- **Headphones pulled.**
  The emulator's guest has no headphone switch (`getevent` lists only `SW_LID`),
  `adb emu event send EV_SW:SW_HEADPHONE_INSERT` changed nothing in `dumpsys audio`,
  and the shell may not send `AUDIO_BECOMING_NOISY`.
- **The choice withdrawn while the engine's worker holds the new track.**
  The provider could not stall a read at that point:
  the file is already read in the opening check.
- **What the notification and the next launch name** after the shown row was tapped.
- **A pull before a card track was opened**:
  card files open too fast to stage it.
- A physical phone,
  a physical card
  and a rounded screen.
- Apart from the pulls during measuring,
  each case was tried once.
