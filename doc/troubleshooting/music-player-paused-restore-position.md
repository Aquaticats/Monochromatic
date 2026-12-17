# The desktop deck shows zero after restoring a short paused position

## Observation (2026-12-17T10:18:43-05:00)

Codex noticed the mismatch while [restoring the saved library](music-player-test-session-overwrite.md).
The owner approved the restart. This record cites no owner acceptance of the subsequent changes.
The installed player saved 1.408 seconds. Its new window logged zero.

## Why the update was lost

In `package/music-player/desktop-app/src`,
`ui_progress.rs:253` to `264` immediately paints the track change and pause,
and primes the 250 ms update limit.
`launcher/taskbar_state.rs:322` on 0.1.16 classified a forward step up to `SEEK_JUMP_SECS` (2 seconds)
as a normal playback tick even when paused.
`ui_progress.rs:239` to `249` then held it.
There was no later playback tick to correct the display.

## Check the real window (2026-12-17T10:58:25-05:00)

Codex created a 15-second silent WAV and disposable profiles in a private nested Wayland session.
Select the file in the saved profile, set Repeat and `position_secs` to 1.408, then reopen without arguments.
Compare the controller's `position update emitted` with `ui_state` and the visible slider.
Quit normally with Ctrl+Q, check the stored position, then repeat with 4.5 seconds as a control.

The installed 0.1.16 emitted 1.408, logged `seek bar tick held for the rate limit` and showed 0:00.
It saved 1.4079818594104307 seconds on exit.
At 4.5 seconds the window showed 0:04.
This distinguishes a stale display from a lost position.

The new test in `d118041aabb` failed on the small paused change.
In `5f91db72036` Codex changed the classifier to treat a changed position while paused as a seek.
The window then reported 1.408 and 4.5 seconds and showed 0:01 and 0:04 with matching slider positions.
All 38 focused progress tests passed, including the unchanged-position and playing controls.
The player owns the classification. No upstream filing applies.

## A saved track that no longer opens (2026-12-17T12:21:35-05:00)

During the [decoder recovery check](music-player-repeated-unplayable-notification.md),
Codex saw a separate defect.
If the saved MP4 could not open, the existing skip policy selected a 15-second WAV.
The deck carried the MP4's 97.5-second resume position to that different file.

In `e37a5c05ef5` the restore branch of
`package/music-player/desktop-app/src/controller/command_dispatch.rs:505`
checks `self.queue.current_index() == saved_position` with a present saved index before seeking.
With FFmpeg absent, the alternate track then started paused at zero.
With FFmpeg available, the MP4 still restored at 97.5 seconds.
Codex verified both in the isolated desktop and tested the fallback in the controller.
This record cites no owner acceptance of the build.

## Installed Linux update (2026-12-17T16:16:29-05:00)

The owner authorized interruptions for this session.
Codex closed the paused 0.1.16 window normally after checking its saved state.
The session file before and after exit matched byte for byte.
The desktop launcher started the published 0.1.19 executable.
The restored window kept the selected track, Repeat mode, screen, size and position.
The settled `ui_state` now reported 1.408 seconds, matching `position_secs` in the session file.
The 0.1.16 window had reported zero on that same session.
Codex verified the restore. This record cites no owner assessment of the desktop update.
