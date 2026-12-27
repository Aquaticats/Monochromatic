# Music player 0.2.1-alpha.4 desktop used like a person (2026-12-27)

It cannot be declared publishable from this trial:
the first-start path stopped at the real folder chooser,
so File details,
restart and trash checks did not run,
and what stands against publication is only that those use paths remain untried here.

**Written by Claude.**
Trial of the release build of branch
`chore/music-player-0.2.1-alpha.4-the-desktop-app-used-like-a-person`
at commit `b005423517d74d7b74009a210ba1af12fe46a5a0`.
The requirements are the project's own,
from [changelog 0.2.1-alpha.4](../../package/music-player/changelog/0.2.1-alpha.4.md)
and decisions D188 and D189 in
[decisions](../../package/music-player/design/decisions.md).

## What was run

Two rented Google Cloud machines were used one at a time,
each destroyed by `mvm run-commit` at the end:
an `n2-standard-8` for the first run and a `c3-standard-8` for the second.
Both had no graphics card,
so the session used `monochromatic-nested-wayland-session` 0.7.1
with `--headless --gpu software`.
Each machine had its own HOME at `/run/mp/home`,
its own `XDG_RUNTIME_DIR=/run/mp`,
its own `WAYLAND_DISPLAY` and its own session bus at `/run/mp/bus`.
Every started program received all four variables,
and no socket path exceeded the 108-character limit.
Sound went to a private PipeWire daemon with a null sink named `mpnull`.
The owner's player and folders were never touched.

The build was `cargo build --release --locked` in
`package/music-player/desktop-app`.
The library was 300 files made with `ffmpeg` in four folders of 75 tracks:
FLAC,
MP3,
Opus,
M4A and WAV,
some with many tags,
some with none,
a front-cover picture,
names with commas,
`#` and Japanese letters,
four 900-second FLAC tracks for measuring,
and a final Opus track to trash.
The alpha.3 comparison binary came from the published
`music-player-0.2.1-alpha.3-linux-x64.tar.gz`
and matched the SHA-256 of the copy at `~/.local/bin/music-player`.

## 1. First start, folder choice, playback and restart

The first-start pane appeared with the headline
`No folder is open` and one `Folders` button
([first-start.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/first-start.png)).
The real GTK folder chooser opened from that button
([folder-chooser.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/folder-chooser.png)).
Pressing `Ctrl+L`,
typing `/run/mp/library` and Enter
left the chooser open with its completion list showing the four folders.
The driver's later Enter,
`Alt+S` and Escape did not close it
within the five seconds allowed,
so the run stopped before the list,
playback,
pause,
seek,
next,
previous,
search,
the four modes,
Settings,
quit and the restart check.
That stop was a driver navigation failure in the GTK chooser,
not an error shown by the player.
The player's own window stayed responsive and the chooser itself is a GTK window
drawn by the nested compositor.

## 2. File details

File details was reached in the side-by-side alpha.3 and alpha.4 runs
through the track menu key `D` on the first song,
`01 Haru no Uta, #1 日本語.flac`,
while the sweep measured the library
([file-details-alpha4.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/file-details-alpha4.png)).
The alpha.4 dialog showed the full tag set in columns:
Title,
Artist,
Album,
Album artist,
Track,
Disc,
Date,
Genre,
Format,
Bit rate,
Sample rate,
Channels,
Duration,
True peak,
Playback level,
File size,
Modified,
Created,
Picture,
Encoder,
Encoded by and further groups.
The old alpha.3 dialog showed only six facts in a narrow card
([file-details-alpha3.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/file-details-alpha3.png)).
The three-song sequence,
opening time within the 120 ms wait,
Escape,
Close,
click beside the card,
arrow keys,
PageDown,
End,
narrow and wide resizing,
dark and light switching,
and File details during active measurement and playback
were prepared in the driver but did not run,
because the first-start phase had stopped earlier.

## 3. Show in file manager

This check ran in the first machine's separate session,
on a private bus whose stock service files allowed Nautilus activation.
The song was `06 Quartet, #2 日本語.m4a`,
chosen because its name has a comma,
a `#` and Japanese letters.
Nautilus opened on the song's folder with that file selected:
its window title was `01 Alpha`,
its status bar read `“06 Quartet, #2 日本語.m4a” selected (75.5 kB)`,
and the tile was highlighted
([nautilus-selected.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/nautilus-selected.png)).
The player showed the notice
`Shown 06 Quartet, #2 日本語.m4a in your file manager`
([player-message-shown.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/player-message-shown.png)).
The notice and the window appeared about 7.8 to 8.1 seconds after the key,
because Nautilus was cold-started by D-Bus activation on that bus.
The player itself did not wait for that.

With no FileManager1 service on the compositor's private bus
and no `xdg-open` installed on the machine,
the track menu's Show in file manager showed the plain error card
`The file manager could not be started: xdg-open: No such file or directory (os error 2)`
([no-file-manager-message.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/no-file-manager-message.png)).
No extra window opened,
and a key pressed right after the answer produced a state line in 0.5 ms.

## 4. Trash and undo

The trash check did not run,
because the first-start phase stopped at the folder chooser before the shared
HOME could be used by the later phase.
The private HOME was prepared with a freedesktop trash folder,
but no move to trash or undo was exercised in this trial.

## 5. What changed from 0.2.1-alpha.3 outside the changelog

On the same 1000 by 800 dark window and the same library,
the player page,
track menu,
Settings page and Search page
were pixel-identical between alpha.3 and alpha.4
(`compare -metric AE` reported 0 differing pixels for each pair).
The File details dialog differed by 23,315 pixels,
which is the change the changelog describes.
No other movement,
disappearance,
flicker or slow-down was seen
in the screens compared:
[player-alpha4.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/player-alpha4.png).

Start and quit times were taken in turns,
five cycles each,
with the alpha.3 and alpha.4 order alternating.
Start is the time from process spawn to the first `queue projected` or
folder state line;
quit is the time from `Ctrl+Q` to the process exit.
All values are milliseconds.

- alpha.3 start:
  90.1,
  90.2,
  90.2,
  92.1,
  92.2;
  median 90.2.
- alpha.4 start:
  89.9,
  91.2,
  91.7,
  92.5,
  92.7;
  median 91.7.
- alpha.3 window mapped:
  794.6,
  795.4,
  799.3,
  810.8,
  824.9;
  median 799.3.
- alpha.4 window mapped:
  794.2,
  798.2,
  801.3,
  814.6,
  815.2;
  median 801.3.
- alpha.3 quit:
  200.3,
  214.5,
  227.4,
  230.1,
  231.0;
  median 227.4.
- alpha.4 quit:
  209.0,
  209.4,
  224.3,
  226.9,
  231.5;
  median 224.3.

The differences are within the run-to-run spread of the five cycles,
so no start or quit difference was shown.

## 6. WARN and ERROR lines of the whole time

The complete list,
from all 16 session logs of the first machine
(765 WARN or ERROR occurrences in the second run had the same causes):

- `WARN smithay::backend::egl::error: Erroneous EGL call didn't set EGLError`,
  48 times:
  the headless compositor rendered on the software rasterizer,
  as the compositor's known EGL warning records.
- `WARN nested_wayland_session::gpu_device: headless: the EGL device is a software rasterizer, not a GPU`,
  16 times:
  the rented machines had no GPU.
- `WARN nested_wayland_session::backend_parts: dmabuf: no render node available, falling back to v3`,
  16 times:
  same software-renderer cause.
- `WARN music_player::thread_priority: rtkit refused the decode thread priority; keeping normal priority`,
  16 times:
  the private bus had no `org.freedesktop.RealtimeKit1` service;
  the player kept normal priority.
- `WARN music_player::analysis_notification_worker: analysis progress indicator unavailable`,
  16 times:
  the compositor's private bus offers no `org.freedesktop.Notifications`,
  so measuring ran without a notification indicator.
- `WARN monochromatic_fs_id::resolving_an_identity: ... no fs-uuid: findmnt printed no UUID`,
  12 times plus 4 times on the HOME path:
  the private `/run` and overlay filesystems
  have no UUID;
  the warning says the identity may change after a reboot.
- `WARN monochromatic_drive_unmount_notice: cannot tell when the drive goes`,
  13 times with `UDisks has no filesystem mounted at /run`,
  and 3 times with `UDisks does not answer ... ServiceUnknown`:
  the private bus had no UDisks service.
- `WARN symphonia_core::formats::probe: skipped 4 bytes of junk at 0`,
  720 times:
  every one of the 60 M4A files made by `ffmpeg` produced this
  probe warning once per scan pass;
  the files decoded and played.
- `WARN ... zbus::proxy: Failed to populate properties cache via GetAll ... org.a11y.Bus ... ServiceUnknown`,
  16 times:
  the private bus serves no accessibility bus.
- `WARN music_player::ui_overlays: a file action failed` with
  `error=Spawn("xdg-open: No such file or directory (os error 2)")`,
  once:
  the deliberate no-file-manager check found no `xdg-open`.
- `ERROR sctk_adwaita::config: XDG Settings Portal did not return response in time: timeout: 100ms, key: color-scheme`,
  twice,
  both in the one session that used the private bus with stock service files
  so Nautilus could activate;
  that bus had a portal service entry that did not answer in SCTK's 100 ms.
  The app's `MUSIC_PLAYER_COLOR_SCHEME` override still gave it the dark scheme.

No ERROR line came from the player program itself.

## What is unfinished

The use paths not completed here are:
choosing the folder through the real GTK chooser,
the subsequent playback,
seek,
next,
previous,
search,
modes,
Settings and quit
sequence,
the restart list and kept song position,
the three-song File details sequence and its close/scroll/resize/theme cases,
and the trash move with undo.
The File details dialog did open and show its alpha.4 facts
in the alpha.3 comparison session,
and the file-manager selection,
no-file-manager message,
alpha.3 screen comparison and the five paired start/quit timings
did run as recorded here.
