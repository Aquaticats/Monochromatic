# Music player 0.2.1-alpha.4 desktop used like a person (2026-12-27)

It cannot be published yet:
eight `music-player-desktop-e2e` checks failed on the merged build,
and the hand-driven File details close and click-beside cases,
the trash Undo cases and the quit-and-restart case did not finish.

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
The failures were:

- `states/reading` timed out waiting for the reading state.
  Its failure evidence shows the layout state with `deck_disabled` true but `first_run_title` empty,
  and no state line with `Reading your library`.
- `music-folder-cache/step-1-hidden-folder-and-music-untouched` read only `01 One` as the title list,
  although the session log shows the pointer moved to `02 Two` on the row below.
  Four titles were missing.
- `music-folder-cache/step-2-restart-list-files-and-no-open-before-play` expected the one-title list of step 1
  and found all five titles after the restart.
- `music-folder-cache/no-carry-over-from-private-cache` found no log line
  `deleted legacy plain peak cache file`.
  That phrase exists only in the end-to-end source,
  not in `package/music-player/desktop-app/src`;
  commit `c8758d79947` removed code that served older versions.
- `music-folder-cache/step-5-readonly-list-play-and-responsive` and
  `music-folder-cache/step-5-readonly-settings-line` found no failed facts write and no Settings line.
  The session ran as root,
  which can write into the read-only folder,
  so the runbook's `setpriv` bounding of `dac_override` was not applied.
- `music-folder-cache/step-6-kill-keeps-written-levels` and
  `music-folder-cache/step-6-restart-measures-only-the-rest` found no level written into the facts file
  before SIGKILL landed while measuring 2000 tracks.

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
and the driver stopped trying to click it.
The third song with a comma,
`#` and Japanese letters in its name,
the click-beside close,
the trash move with its two Undo ways,
and the quit in the middle of a song with restart
were therefore not driven in this round.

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
