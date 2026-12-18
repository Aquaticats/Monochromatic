# Music Player repeats a desktop warning on each launch

## Reproduction and cause (2026-12-17T10:10:39-05:00)

The owner reported "I also keep seeing this" with the desktop notification "Cannot play a file".
Codex matched that report to a failed [HE-AAC measurement](symphonia-he-aac-sbr.md) during a library scan.
Starting playback was unnecessary.
In 0.1.16 the ledger in `package/music-player/desktop-app/src/unplayable_notification_logic.rs`
was an in-memory `HashSet<PathBuf>`.
Each restart therefore treated the same file as new.
A retry in the same run did the opposite and hid a changed file because the path still matched.

The owner chose "Notify once per unchanged file" and "notify again after it changes or recovers".
This supersedes the interpretation in the original desktop notification code.
The notification service and Android are outside this failure.

## Check repeated delivery on Linux

Use a private notification bus and a disposable player profile.
The desktop tests start a private `dbus-daemon`.
Run the notifier and controller tests in `package/music-player/desktop-app` through nextest.
The test `unplayable_history_survives_restart_and_releases_a_changed_file`
sends a failure for one file,
restarts the notifier and reports that file together with a new one.
In `80f8cbc0b41` the result was "2 files can't be played,
including first.mp4."
Only the new file belongs in that message.

Codex changed the controller to compare the path,
length and modification time of repeated failures.
The worker stages new warnings with `Ledger::prepare`.
Only a successful bus response leads to `Ledger::delivered`.
It saves opaque keys and fingerprints in `unplayable-notices.json` beside the session.
`unplayable_notification_history.rs` uses the same atomic replacement function as session saves.
If metadata is unavailable the player can remember the path only in the current process.
A refused notification can be tried again on a later launch.

## A cached peak does not prove recovery (2026-12-17T11:34:55-05:00)

Codex reproduced a second failure in the 0.1.19 candidate with the private notification recorder
of `monochromatic-nested-wayland-session` and a byte-identical copy of the original file.
Load it with FFmpeg available,
let the peak reach the cache,
then reopen the same profile without FFmpeg.
The file had not changed.
The app reported a decoder failure and then removed the row mark after reading a peak from the cache.
The saved warning count fell to zero.
The next launch would treat the file as new again.

In `b913ad31ef7` a sweep sends cached metadata as `SweepReport::Peeked`.
The window accepts `Update::CachedMeasures` for presentation without clearing the failed row.
A new measurement,
or a successful decoder open with a cached decision,
sends `Update::Measures`.
That evidence clears both the controller's report and the notification history.

## Check the running window (2026-12-17T11:54:30-05:00)

Codex repeated the following launches with a warm peak cache,
one profile,
the same MP4 and a private bus.
The notification recorder reported 1,
0,
0,
1 and 0 matching calls in order.

- Hide FFmpeg from the test app.
  The failed row and the notification both appear.
- Restart in the same environment.
  The row stays marked.
  No new warning appears.
- Restore FFmpeg.
  The player shows 3:26 and +3.7 dBTP and clears the saved warning on playback.
- Hide FFmpeg again.
  The row is marked and a new warning appears.
- Restart with FFmpeg still hidden.
  The row stays marked and the recorder sees no further warning.

One screenshot captured the surface before it was drawn.
Codex repeated the restart check with a visible-text condition and inspected the rendered row.
The recording service kept every test message off the real desktop.

## Skip a recovered file during analysis (2026-12-17T12:21:35-05:00)

Claude Sonnet flagged a recovery that could be lost when the listener changed tracks.
Codex reproduced it with the same MP4 and a second synthetic WAV on the same page.
With FFmpeg missing,
start the player and let the recorder accept the warning.
Reopen with FFmpeg available,
then press Ctrl+Right before the measurement finishes.
The worker wrote the completed decision to the cache but the saved warning count stayed at one.

In `e37a5c05ef5`,
`retire_pending_peak` keeps the result receiver when the listener changes songs.
`collect_previous_peaks` in `package/music-player/desktop-app/src/controller_measures.rs:65`
publishes the peak only when the file is still in the queue and its fingerprint matches.
It does not set the active gain.
Repeating the same interaction left zero warnings after one sequential scan.
The regression test covers completion before and after the skip,
and a changed file.
Switching to a different library drops a result for a file no longer in the queue.

## Change the file after a suppressed warning (2026-12-17T13:29:11-05:00)

Codex ran the public Linux x64 `music-player-v0.1.19` executable in the isolated window.
The failure,
restart,
recovery,
new failure and final restart matched the recorded sequence.
With FFmpeg still hidden,
Codex changed only the private copy's modification time using `touch --time=mtime`.
The private recorder received one warning at the next launch and none at the following launch.
The path,
size and contents were unchanged.
The original file and the personal session remained intact.

## Scope

Codex implemented and tested the player changes.
No upstream report applies to this application policy.
This record cites no owner acceptance of the new build.
