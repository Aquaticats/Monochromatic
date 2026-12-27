# Music player: a song that never answers in the running player (2026-12-26)

This is **written by Claude**.
Trial of the release build of `fix/music-player-desktop-app-a-song-that-never-answers-does-not-hold-the-player`
at commit `671863576d214b3af8a9689774c16299ed8cf28c` on a rented n2-standard-8 machine in northamerica-northeast2.
The player ran headless in `monochromatic-nested-wayland-session` 0.7.1 (1000 by 800,
software renderer),
with a private bus and PipeWire null sink,
and its log gave every time.
The folder was a pass-through FUSE mount of four WAV files:
`01-before` (3 s),
`02-hung` (6 s),
`03-other` (4 s) and `04-long` (40 s).
While a control file named `hang_read 02-hung.wav`,
every read of that song slept;
`all_hang` made every call sleep.
By hand first:
`cat` of the hung song timed out at 2 s,
`cat` of another song exited 0,
`ls` listed four files and `ls` under `all_hang` timed out at 2 s.
The trial script is `trial4.py` in the round's scratch folder (not in the repository).
A second trial with fixed click points produced the numbers below;
the first trial's rows moved by a supporting line,
which is named where it matters.

## What was seen

- **(a) a song plays,
  click the hung song**.
  Window 1012 ms after start;
  click on 01-before emitted `now-playing` after 21 ms and position after 356 ms.
  A click on 02-hung while 01-before played showed the notice after 2008 ms:
  `feedback message shown in the window id=notice-2 kind=Notice duration_ms=6920`.
  The picture beside this record is that notice:
  "The folder “fuse” is not answering yet.
  It opens by itself when its drive answers."
  Space (Pause) emitted `"playing":false` after 11 ms.
  A click on 03-other then emitted `now-playing` after 21 ms and position 0.2 s after 361 ms.
  The driver's FUSE event wait matched no line (a script fault),
  but the 2008 ms notice and the log's wait agree that the read never answered.
- **(b) the song before the hung one plays to its end**.
  Click on 01-before emitted `now-playing` after 22 ms.
  The sink recording has sound from 0.25 s to 3.25 s after the click (3.0 s,
  amplitude 9,000) and silence after it.
  The log has `decoder reached the end of the track; playing out the ring queued_frames=0` at 07:18:07.867,
  3.59 s after the click,
  and `feedback message shown in the window` at 07:18:09.914,
  2.05 s after that line.
  For the ten seconds after the end no further `ui_state` line appeared:
  the deck stayed on 01-before and the window showed the notice.
- **(c) the read answers again after a minute;
  Play opens the song**.
  Click on 02-hung showed the notice after 2016 ms;
  Pause emitted `"playing":false` after 10 ms.
  After 60 s with the read hung,
  removing the control file did not open the song by itself (`now-playing` did not come).
  Space (Play) then emitted `now-playing` with `current_index` 1 after 11 ms and position 0.2 s after 279 ms.
- **(d) the hung song is the last start place**.
  A saved place was made by opening the Music folder (a symlink to the FUSE mount) with no argument,
  playing 02-hung and closing:
  the session held `source_root` `/var/tmp/trial/home/d/Music`,
  `last_place` track `5888217f7b2600c4` at 4.55 s,
  and its sealed name.
  This is the place the session file holds after that quit,
  for the commit built above.
  With reads of 02-hung hung,
  the restart opened the window after 738 ms,
  projected rows=4 at once and emitted `now-playing` 01-before `current_index` 0 after a click on its row,
  21 ms later;
  its position advanced and the decoder reached its end 2.97 s later.
  Restore's own read of 02-hung was not matched by the script's FUSE event wait.
- **(e) while a song hangs,
  the window is closed**.
  Window 1011 ms;
  click on 02-hung showed the notice after 2.0 s.
  Closing the window removed the toplevel at 07:20:20.916 and stopped the worker threads at 07:20:20.93,
  but the `music-player` process was still there 10 s later.
  The compositor logged `no hosted toplevel available for graceful close; scheduling forced shutdown`
  20 s after the close and ended it.
  The section "Why the process stays" says what holds it:
  the kernel,
  not the player.
- **(f) the whole folder hangs,
  every call**.
  Same saved place as (d) (`source_root` `/var/tmp/trial/home/f/Music`,
  same track hash and 4.55 s),
  then `all_hang` before the restart.
  The window came after 697 ms. No `the library screen was projected rows=` line came in 8 s:
  the list did not come.
  A click on the empty track pane emitted nothing,
  so no song played.
  The trial looked for a notice and saw none.
  The message for a folder that does not answer at a start stands in the middle of the list pane,
  not in a notice (`src/first_run.rs`):
  "The folder “Music” is not answering yet.",
  after two seconds,
  when the log has the pane projected again (07:20:53.056,
  start 07:20:51.03).
  Closing the window left the `music-player` process alive beyond 10 s as in (e);
  the session file still held the same saved place afterwards.

## Why the process stays

A second trial on 2026-12-26 at 02:49 (UTC-05:00) read the state of every thread of the leftover process
one second and eight seconds after the window was closed
(`fix/music-player-desktop-app-a-song-that-never-answers-does-not-hold-the-player` at its state of 02:24,
Linux 7.0.0 on Google Cloud):

- In (e) and in (f) the player's main thread was a zombie after one second:
  the player had ended.
  One thread was left.
- In (e) it was the reader of the hung song,
  in `open`:
  `fuse_open`,
  `invalidate_inode_pages2`,
  `__folio_lock`.
- In (f) it was the look at the folder,
  in `getdents64`:
  `fuse_readdir`,
  `request_wait_answer`.
- Neither wait can be broken off,
  also not by `SIGKILL`.
  A `cat` of the same song under `all_hang` was still there six seconds after `SIGKILL`,
  in `request_wait_answer`,
  and an `ls` of the folder stood for nine minutes with `SIGKILL` pending.
  All of them were gone as soon as the drive answered.
  A `cat` that hung only in a read was gone after 10 ms.

So a process that asked such a drive something stays in the process list until the drive answers
or its connection is ended,
whatever program it is.
The player's window,
sound and place are done by then,
and its name on the session bus is given up,
so a new start opens a window of its own.

## What the trial's script got wrong

- Its wait for a FUSE event matched nothing;
  the times of the notice and the logs stand.
- In (a) and (c) `playing` prints `None` because the script read from after the line had arrived;
  the times of `now-playing` and of the position are complete.
