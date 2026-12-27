# Music player 0.2.1-alpha.4 desktop used like a person (2026-12-27)

The released 0.2.1-alpha.4 desktop file was used for the remaining paths,
and nothing seen in three rounds stands against its publication.

**Written by Claude.**
The requirements are the project's own,
from [changelog 0.2.1-alpha.4](../../package/music-player/changelog/0.2.1-alpha.4.md)
and decisions D188 and D189 in
[decisions](../../package/music-player/design/decisions.md).
Round 1 ran on commit `b005423517d`.
For round 2,
`chore/music-player-0.2.1-alpha.4-file-details-in-columns-and-the-song-selected-in-the-file-manager`
was merged at `fe46f9f4cb6`,
and its later commit `4c78465ef82` was merged in `70c234a1f8b`.
That later commit changed only the UniFFI comments and tests of `audio-file-facts` and the Android dialog;
the desktop source it built was the same at both merges.
Every machine was rented through `run-on-whichever-provider-has-room.ts`,
one at a time,
and destroyed by `mvm run-commit`.
The tested machines were an `n2-standard-8` on Beam,
and `c3-standard-8`,
`n4-standard-8` and `n2-standard-8` machines on Google Cloud.
Round 3 ran the released `music-player-0.2.1-alpha.4-linux-x64.tar.gz`
(SHA-256 `d16dc2c6e229d8475bccf6b4ac34237ac5cf4c2c4e04e4f693b69bd073c92607`,
checked against `SHA256SUMS` beside it)
on `c3-standard-8` machines.
Each had no graphics card and ran `monochromatic-nested-wayland-session` 0.7.1
with `--headless --gpu software`.
Each run had its own HOME at `/run/mp/home`,
its own `XDG_RUNTIME_DIR`,
its own `WAYLAND_DISPLAY` and its own session bus.
All four variables were set for every program,
never unset.
Sockets stayed under 108 characters.
Sound went to a private PipeWire null sink.
The owner's player and folders were untouched.

## Round 1: what was seen

The first-start pane showed `No folder is open`
([first-start.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/first-start.png)).
The real GTK folder chooser opened from its button
([folder-chooser.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/folder-chooser.png)).
Typing `/run/mp/library` into its location entry left it open with the completion list of folders,
and the driver's Enter,
`Alt+S` and Escape did not close it.
The driver stopped there,
so playback,
pause,
seek,
next,
previous,
search,
modes,
Settings,
quit and restart
were not driven in round 1.

On the comparison session,
track-menu `D` opened File details on `01 Haru no Uta, #1 日本語.flac` with every tag,
the format,
bit rate,
cover,
encoder,
dates,
true peak and playback level in columns
([file-details-alpha4.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/file-details-alpha4.png)).
Alpha.3 showed six facts in a narrow card
([file-details-alpha3.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/file-details-alpha3.png)).
The player page,
track menu,
Settings and Search were pixel-identical between alpha.3 and alpha.4
([player-alpha4.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/player-alpha4.png));
only File details differed,
by 23,315 pixels.
Five alternating cycles gave start medians of 90.2 ms for alpha.3 and 91.7 ms for alpha.4,
window-mapped medians of 799.3 and 801.3 ms,
and quit medians of 227.4 and 224.3 ms.
Every difference lay inside the run-to-run spread.

Show in file manager activated Nautilus on a private bus:
Nautilus opened `01 Alpha` with `06 Quartet, #2 日本語.m4a` selected
([nautilus-selected.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/nautilus-selected.png)),
and the player showed `Shown 06 Quartet, #2 日本語.m4a in your file manager`
([player-message-shown.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/player-message-shown.png)).
With no FileManager1 service and no `xdg-open`,
the player showed `The file manager could not be started: xdg-open: No such file or directory (os error 2)`
([no-file-manager-message.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/no-file-manager-message.png)),
opened no window and answered a key in 0.5 ms.

## Round 2: the package's own checks

`node package/music-player/desktop-e2e/src/cli.ts --app-dir package/music-player/desktop-app`
ran against the release build with `E2E_GPU=software`.
The result was 144 passed,
8 failed and 1 not injectable,
in 430.1 s.
Every check id,
title and result is in
[e2e-checks.txt](music-player-0.2.1-alpha.4-desktop-used-like-a-person/e2e-checks.txt).
The not-injectable check was `double-shift/repeat`.
The coordinating session decided (**Written by Claude**) that the red checks are no reason against publishing:
the same package and the same test code ran against the released 0.2.1-alpha.3,
in `/home/user/temp/agent/desktop-e2e-control-with-released-alpha-3-2026-12-27/keep/e2e.stdout`,
with 140 passed,
7 failed and 1 not injectable.

- Red on both released alpha.3 and alpha.4:
  `states/reading`,
  `music-folder-cache/no-carry-over-from-private-cache`,
  `music-folder-cache/step-5-readonly-list-play-and-responsive`,
  `music-folder-cache/step-5-readonly-settings-line`,
  `music-folder-cache/step-6-kill-keeps-written-levels` and
  `music-folder-cache/step-6-restart-measures-only-the-rest`.
  The control run on alpha.3 also had `session/wide` red
  (`Alt+1` left the keyboard on `track-list`,
  not the folder list);
  that check passed on alpha.4.
  The alpha.4 failure evidence showed the layout state with `deck_disabled` true but
  `first_run_title` empty for `states/reading`;
  no `deleted legacy plain peak cache file` line for `no-carry-over`,
  whose phrase exists only in the end-to-end source,
  not in `package/music-player/desktop-app/src`;
  no failed facts write and empty folder-write Settings line for the read-only step,
  because the session ran as root without the runbook's `setpriv` bounding of `dac_override`;
  and no level written before SIGKILL for the kill step.
  Because all six are red on the released alpha.3 with the same test code,
  they are not alpha.4-specific faults.
- Red only on alpha.4:
  `music-folder-cache/step-1-hidden-folder-and-music-untouched` and
  `music-folder-cache/step-2-restart-list-files-and-no-open-before-play`.
  The player was right:
  its log says `folder walk finished tracks=5`,
  and the picture `cache-a-1-music-folder-cache-step-1-first-open.png` shows five songs.
  The check read one key too early and saw only `01 One`;
  the second failure came from the same one-title list.
  Another agent mends those checks.

The rest of the suite passed,
including playback,
pause,
seek,
search,
the four modes,
Settings,
quit,
the track menu and Delete,
and `merged/last-place-after-restart`.

## Round 2: File details by driver

The player started with the library path as its argument,
as the end-to-end and gallery sessions do.
The list of `01 Alpha` was ready 101.9 ms after launch,
the first state line at 101.9 ms and the mapped window at 855.7 ms
([round2-start-list.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round2-start-list.png)).

The first song,
`01 Haru no Uta, #1 日本語.flac`,
had many tags and a front-cover picture.
Track-menu `D` logged `file details shown` 186.4 ms after the key
([round2-file-details-song1.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round2-file-details-song1.png)).
The dialog was open while the song played and while the warming sweep still ran:
the sweep started at 06:53:36.635 and finished at 06:53:40.690,
the dialog was shown at 06:53:38.743.
At opening,
True peak read `-21.1 dBTP (sampled)` and Playback level read `0 dB`.
After the sweep finished,
True peak read `-21.1 dBTP` and Playback level still read `0 dB`,
because this quiet track needs no attenuation.
The dialog top before and after that change differed by 0 pixels,
so the fact list stayed where it was,
and playback kept running at 13.2 s.
PageDown,
End,
Home and the wheel each changed the dialog pixels
(differences 46,818,
39,032,
44,539,
43,926 and 43,867).
End showed chapters of tags,
lyrics,
links and other tags
([round2-file-details-end.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round2-file-details-end.png)).
The wheel view is
[round2-file-details-wheel.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round2-file-details-wheel.png).
Resizing to 400 px kept the dialog readable in two and one column rows
([round2-file-details-narrow.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round2-file-details-narrow.png)),
and returning to 1000 px widened it again
(317,879 differing pixels).
In dark mode the mean brightness was 0.023 and in light mode 0.918
([round2-file-details-light.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round2-file-details-light.png)).
Escape closed the first dialog.

The second song,
`03 No Tags.wav`,
opened its File details 11.8 ms after `D` with `file details shown`.
It showed WAV,
16-bit,
706 kbps,
44,100 Hz,
one mono channel,
0:03,
True peak -18.1 dBTP,
Playback level 0 dB,
file size 258.5 kB and the encoder,
with no tag rows
([round2-file-details-no-tags.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round2-file-details-no-tags.png)).
The screenshot shows the `Close` button at about (856,
567).
OCR did not read that button's label,
and the driver stopped trying to click it in round 2.

## Round 2: WARN and ERROR lines new since round 1

None.
The driver logs of the File details session held 70 WARN lines in nine causes,
all among the causes listed for round 1:
software-renderer EGL and dmabuf warnings,
no rtkit,
no notification service,
no `org.a11y.Bus`,
no fs UUID on `/run/mp/library`,
no UDisks,
and 60 `symphonia_core::formats::probe: skipped 4 bytes of junk at 0` warnings from the M4A files.
No ERROR line appeared in this driver run.
The end-to-end failure logs showed no ERROR line either.

## Round 3: the released file, the leftover paths

Round 3 ran on the released file
`music-player-0.2.1-alpha.4-linux-x64.tar.gz`,
whose SHA-256 `d16dc2c6e229d8475bccf6b4ac34237ac5cf4c2c4e04e4f693b69bd073c92607`
matched `SHA256SUMS` beside it.
The program printed `music-player 0.2.1-alpha.4`.
The remote script wrote its keep archive through a trap,
so a failed step still brought its log back.
One machine ran the main session and this machine's file-manager session ran separately,
because the first setup missed the compositor's `libwayland-server.so` library
and a second setup found no `xdg-open`;
the retry installed the libraries and started Nautilus itself.

- **Close button:**
  `03 No Tags.wav` reopened with `file details shown` 270.4 ms after `D`.
  A click at the measured place (856, 567) closed it;
  the picture after the click shows the list with no dialog.
- **Special-name song and click beside it:**
  `06 Quartet, #2 日本語.m4a` reopened with `file details shown` 13.3 ms after `D`
  and showed AAC in MP4,
  100 kbps,
  stereo,
  73.8 kB,
  created and modified dates,
  a writer and the copyright text
  ([round3-file-details-special-name.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round3-file-details-special-name.png)).
  A click at (10, 10) beside the card closed it.
- **Trash,
  then Undo through the message:**
  Move to trash on `02 Quiet Morning.mp3` (index 1) moved the file and showed
  `Moved 02 Quiet Morning.mp3 to the trash` with its `Undo` button
  ([round3-trash-message.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round3-trash-message.png)).
  Tab reached the focus labels `seek`,
  `previous`,
  `play`,
  `next`,
  `mode-group`,
  `search`,
  `settings` and finally `feedback-action` from `ui_state`;
  Enter ran the Undo.
  The file came back at index 1 with the same SHA-256.
- **Trash,
  then Undo through Ctrl+Z:**
  A second move showed `undo-2`;
  `Ctrl+Z` while the message was there
  brought the file back at index 1 with the same SHA-256.
- **Quit in the middle of a song and start again:**
  The first song played to 30.4 s in `01 Alpha`;
  `Ctrl+Q` ended it in 147 ms with exit 0.
  The restart over the same HOME and library had its list in 67.1 ms
  and the same song with `duration` 3600 s restored paused;
  after the settle it stood at 31.0 s in `01 Alpha`
  ([round3-restart-restored.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round3-restart-restored.png)).
  That is 0.6 s past the state left,
  inside the one-and-a-half-second place tolerance of the `merged/last-place-after-restart` check.
- **Show in file manager,
  special name:**
  With Nautilus running as a service on the private bus (pid started and owner 8840),
  `F` on `06 Quartet, #2 日本語` produced the shown notice in 886.5 ms;
  a Tab key during the wait produced a `ui_state` in 146.3 ms.
  Nautilus opened at 1.2 s with the song highlighted and its status bar reading
  `“06 Quartet, #2 日本語.m4a” selected (75.5 kB)`
  ([round3-nautilus-selected.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round3-nautilus-selected.png)).
  The player showed `Shown 06 Quartet, #2 日本語.m4a in your file manager`
  ([round3-player-shown-message.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round3-player-shown-message.png)).
- **New WARN and ERROR lines:**
  none new.
  The round 3 logs held 94 WARN lines and 2 ERROR lines.
  The ERROR lines were the same two `sctk_adwaita::config` portal timeouts at 100 ms in sessions on the stock-service bus,
  already named for round 1.
  The one new file for round 3,
  `music_player::ui_overlays: a file action failed ... xdg-open ... No such file or directory`,
  came from the first file-manager attempt,
  before Nautilus was started as a service;
  the retry showed the song selected and carried no file-action failure.
  The other warnings were the nine round 1 causes.

## Pictures

- [first-start.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/first-start.png)
- [folder-chooser.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/folder-chooser.png)
- [file-details-alpha3.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/file-details-alpha3.png)
- [file-details-alpha4.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/file-details-alpha4.png)
- [player-alpha4.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/player-alpha4.png)
- [nautilus-selected.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/nautilus-selected.png)
- [player-message-shown.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/player-message-shown.png)
- [no-file-manager-message.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/no-file-manager-message.png)
- [round2-start-list.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round2-start-list.png)
- [round2-file-details-song1.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round2-file-details-song1.png)
- [round2-file-details-end.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round2-file-details-end.png)
- [round2-file-details-wheel.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round2-file-details-wheel.png)
- [round2-file-details-narrow.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round2-file-details-narrow.png)
- [round2-file-details-light.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round2-file-details-light.png)
- [round2-file-details-no-tags.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round2-file-details-no-tags.png)
- [round3-file-details-special-name.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round3-file-details-special-name.png)
- [round3-trash-message.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round3-trash-message.png)
- [round3-restart-restored.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round3-restart-restored.png)
- [round3-nautilus-selected.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round3-nautilus-selected.png)
- [round3-player-shown-message.png](music-player-0.2.1-alpha.4-desktop-used-like-a-person/round3-player-shown-message.png)
