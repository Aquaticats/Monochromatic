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
The app was built with `ANDROID_HOME` set and `RUSTUP_TOOLCHAIN=nightly-2026-12-24`;
without them `build.native` stops.

## What a person would notice, worst first

1. Opening a folder that shows no saved place,
   while music plays,
   leaves the old track playing with no name on screen
   and no media notification.
2. Access taken away while the app measures brings a notification that says sound files could not be decoded.
3. One file that never opens stops the measuring of its folder,
   and `Analyzing true peak` stays.
4. Play on a never-opening track with nothing loaded shows no sign for eight seconds.
5. After a card comes back,
   levels measured just before it left are measured again.

Access taken away and given back,
a card pulled and put back,
and the old track going on behind a hanging one otherwise did what they should.
The full card and the read-only card are not shown by this run.

## Access taken away

### A measuring run that loses access tells of files that could not be decoded (fault)

With `Measure Album` (sixty tracks on the card) being measured and one of them playing,
access was cleared in Android's App info,
Storage,
`Clear access`.
The measuring went on,
each remaining file failed to open,
and the system then showed `Could not analyze 42 files, including 19 Slow Tide.opus.`
`They could not be decoded. The app tries again when your library changes.` Both sentences are wrong:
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
  on coming back the screen says `The app may no longer read the folder “Measure Album”`,
  `Access to it was taken away. Open the folder again to go on where you were.` and `Open a folder`.
  No `Track removed` and no `No audio found` were shown.
  The old list stayed on screen for about a second and a half first
  (`the app is in front` 03:49:04.047,
  `its library closes` 03:49:05.548).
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

## A track that never opens

The test documents provider's `hang` root in mode `open` blocked the opening of `track-blocked.flac`.
`track-a-short` (12 s) stood before it,
`track-ok1` (ten minutes) after it.

### Pressing Play with nothing loaded shows no waiting sign (fault)

With `track-blocked` shown paused at 0:00 and no track loaded,
Play was pressed.
For eight seconds nothing on screen changed:
no circle on the row,
the button unchanged.
Then the message came.

[Film](music-player-android-card-access-and-hanging-track-2026-12-24/play-blocked-track-with-nothing-loaded.mp4)

```text
# logcat
04:06:09.243 I/RustEngine: RustEngine.load hang%2Ftrack-blocked.flac play=true keepsCurrent=false
04:06:17.244 W/MusicPlayer: track could not be opened reason=TIMED_OUT origin=TAP
```

To repeat:
force stop,
start with no saved track,
tap the blocked track,
wait for the message,
press Play.

### One file that never opens stops the measuring of the folder (fault)

While the blocked file could not be opened,
the notification `Analyzing true peak`,
`0 of 5` stayed,
and no row showed a level,
also minutes later and in a new process of the app.
After the provider was restarted the other rows had their levels.
The provider is a test one whose blocked calls hold its own threads,
so whether one blocked file or those held threads stopped the other files is not separated here;
it was already so on the first opening,
before any track was tapped.

To repeat:
set the provider's `hang` root to `open`,
open it,
and watch the notification shade.

### What works

- An ordinary tap on a track that opens at once shows no circle in any frame of the film.
- Tapping the blocked track shows the circle on its row,
  the old track goes on and its time advances
  (media session 8187 ms,
  then 14209 ms).
  After eight seconds:
  `Could not play track-blocked.flac.` `The music library did not answer.`
  and the old track still plays.

![Circle](https://monochromatic-lfs.aquaticat.workers.dev/df4f139142992e321ce1637a2a61600eb7ec6c863856560aab8663cb66c116e5/doc/audit/music-player-android-card-access-and-hanging-track-2026-12-24/circle-and-old-track-goes-on.png)
![Message](https://monochromatic-lfs.aquaticat.workers.dev/780eca7f4f8a5b96d7be14d236941d35199d11e57fc9f50187569eaa31f5689e/doc/audit/music-player-android-card-access-and-hanging-track-2026-12-24/message-old-track-still-plays.png)

[Film](music-player-android-card-access-and-hanging-track-2026-12-24/ordinary-taps-no-circle-then-blocked-track.mp4)

```text
# logcat
04:02:06.423 I/RustEngine: RustEngine.load hang%2Ftrack-blocked.flac play=true keepsCurrent=true
04:02:14.425 W/MusicPlayer: track could not be opened reason=TIMED_OUT origin=TAP
```

- Previous from `track-ok1` and the end of `track-a-short`,
  both with the blocked track next:
  the old track stayed (`origin=BACKWARD`,
  `origin=NATURAL_END`).
  The media session's name and position belonged together in every reading.
- While it waited:
  pause and seek acted on the old track;
  a tap on another row played that one;
  a tap on the playing row dropped the opening without a message.
- A `.flac` file of plain text:
  the old track went on,
  `Could not play track-text.flac.` `Its file could not be opened.` (`reason=UNREADABLE`).
- With no saved track,
  tapping the blocked one left it paused at 0:00 (`keepsCurrent=false`).
- At the largest font,
  rotated,
  the message is whole;
  it lies over part of the list.

![Largest font](https://monochromatic-lfs.aquaticat.workers.dev/f185c8d243c5746c5822ec46b9b6c97e6a4a89e5fd398e5efe664bbdbc144077/doc/audit/music-player-android-card-access-and-hanging-track-2026-12-24/message-whole-at-largest-font.png)

### Smaller things seen

- The message leaves by itself after about five seconds.
- The circle sits about 2 dp from the window's right edge;
  a rounded screen may clip it.
- The notification for a failed track that nobody tapped still words it
  `The music library did not answer in time. Try again in a moment.`,
  unlike the message in the app.
- The keyboard's media Previous key restarted the playing track,
  while the Previous button went to the track before.
- The media Next key during `track-a-short` waited on the blocked track;
  at the end of `track-a-short` the app tried the blocked track again,
  so there were two eight-second waits in a row.

## A card pulled out (works; one waste)

Pulled with `sm unmount public:253,80`,
put back with `sm mount`,
with the folder on the card.
In every case no message was shown and no notification about the card was posted by the app.

- While a 40 minute WAV played (six seconds after its start) and while a 90 s MP3 played:
  the music went on,
  position advancing,
  and was still going after the card came back.
  The track was already whole in memory.
- While a new track was opening:
  the tap and the pull were sent in one command.
  The engine had started the new track 140 ms before the card went,
  and it stood paused at 0:00 with its name;
  after the card came back,
  Play played it.
  A pull before the engine took the track over could not be staged:
  a card file opens in milliseconds.
- With the app in the background:
  the track played on and was consistent on return.
- While the app measured 62 tracks:
  the playing track went on;
  no notice of files that could not be decoded.
  `a failed write says nothing: the chosen folder is not there`.

![Pulled as a track opened](https://monochromatic-lfs.aquaticat.workers.dev/6d6ff51556c98c9d509eb68f8e7f5eea51925cb3a0b7b4abb788ca1daa7a6f54/doc/audit/music-player-android-card-access-and-hanging-track-2026-12-24/card-pulled-as-a-track-opened.png)
![Pulled while measuring](https://monochromatic-lfs.aquaticat.workers.dev/bdb5cb66a77964d5dfb579452d4a5b9d3c6ebea065725664bc146509223ce83a/doc/audit/music-player-android-card-access-and-hanging-track-2026-12-24/card-pulled-while-measuring.png)

```text
# logcat
04:10:03.806 I/RustEngine: RustEngine.load ...Card%20Album%2F04%20Cobalt%20Endless.wav play=true keepsCurrent=true
04:10:03.981 I/LeavingVolume: a volume is leaving; files being closed=1
04:12:27.274 I/MusicFolderNotices: a failed write says nothing: the chosen folder is not there
```

### All tracks are measured again when the card comes back (waste)

The card left as the measuring of 62 tracks ended (`indexed 62 of 62 tracks`),
before the levels were written.
The rows kept their levels while the card was out,
and when it came back the app measured all 62 again (`indexing 62 tracks fresh=62 retried=0 of 62`).

To repeat:
open a card folder of many unmeasured tracks,
pull the card just before the progress ends,
put it back.

## All of it in a row, as a person might

### Opening a folder that has no saved place leaves the old track playing, unnamed (fault)

While a card track played,
`Open` was used to open a folder the app had not played from (`Phone Album`).
The new list appeared,
the old track went on playing,
and the deck showed no name and `0:00` of `0:00`,
with a Pause button.
The media session was empty (`state=NONE`) and the media notification was gone,
so from outside the app there was no way to see or stop what was playing.
The app's Pause button did stop it.
Seen twice:
`Measure Album` to the test provider's folder,
and `Card Album` to `Phone Album`.
Opening a folder that did have a saved place stopped the old track and showed that place,
paused.

![The unnamed track](https://monochromatic-lfs.aquaticat.workers.dev/6ed6f438489981370d4ce7772500b393fc1355915e738f35d6ca12ac2652928a/doc/audit/music-player-android-card-access-and-hanging-track-2026-12-24/old-track-plays-unnamed-after-opening-another-folder.png)

[Film](music-player-android-card-access-and-hanging-track-2026-12-24/opening-an-unplayed-folder-while-music-plays.mp4)

```text
# logcat (the engine's position goes on after the new folder is open)
04:19:10.846 D/BrainPlayer: position anchor 87740 ms differs from engine 88993 ms; resync
04:19:12.098 D/BrainPlayer: position anchor 88993 ms differs from engine 90240 ms; resync
```

To repeat:
play any track,
press `Open`,
choose a folder never played from.

### The rest of the pass (works)

Home,
`Clear access`,
back:
the words.
`Open a folder`,
`Allow`:
the same track at its place,
paused.
Play;
card pulled:
it went on without a message;
card back:
still going.

### With TalkBack on (the messages show; what is spoken is not established)

TalkBack's touch exploration was on (its green focus is in the film).
`Could not play track-text.flac.` and `Could not play track-blocked.flac.` appeared as without it,
and each left after about four seconds,
with TalkBack's focus never on it.
The emulator had no sound,
and TalkBack's `Display speech output` showed nothing in the recording,
so this run does not show whether either message is read out.

[Film](music-player-android-card-access-and-hanging-track-2026-12-24/messages-with-talkback-on.mp4)

```text
# logcat
04:21:29.318 W/MusicPlayer: track could not be opened reason=UNREADABLE origin=TAP
04:21:44.574 W/MusicPlayer: track could not be opened reason=TIMED_OUT origin=TAP
```

## Not shown by this run

### A read-only card

The emulator's image is a Play Store one:
`adb root` answers `adbd cannot run as root in production builds`,
so nothing could be remounted.
Starting the emulator with a write-protected card image did not help:
the emulator put a writable overlay over it,
the card was mounted `rw`,
and writes to it succeeded.

### A full card and its message

On a full 1 GB card and on a full 64 MB card the guest's low-memory killer killed processes over and over,
the app among them
(`lowmemorykiller: Kill ... reason: min watermark is breached even after kill`),
with most of the memory counted as available;
on the 64 MB card it went on while the app was force-stopped.
So `This drive is full.` was never reached,
and whether it leaves the shade once there is room was not tried.
Why the guest does that was not looked into.

### Also not tried

- The folder picker was checked to start in the lost folder;
  a physical phone,
  a physical card
  and a rounded screen were not used.
- Access cleared while measuring was tried once;
  the card cases once each.
