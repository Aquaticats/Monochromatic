# What the desktop player did on Windows when its sound output and a USB stick vanished, tried in a guest on 2026-12-25

**Written by Claude.**
Unapproved and non-final.
What holds now stands in the [desktop app's README](../../package/music-player/desktop-app/README.md#a-pulled-out-output).

## Round 1: 2026-12-25

**Written by Claude.**
Unapproved and non-final.
A Windows Server 2025 Standard Evaluation guest (4 vCPUs,
6 GiB,
`windows-desktop` image,
Administrator in session 1) on this computer's
libvirt,
with two QEMU USB audio cards (`usb-audio`,
one the USB headset)
as outputs and a QEMU USB disk (`usb-storage`,
NTFS,
24 silent WAV files of
120 seconds at E:)
as the stick.
The player was the release `x86_64`
Windows build of the branch merged with `main` at `9326636c539`
(sha256 `4d7e58ebb00d6b0f98f83862c4c9e697456d3cebec4652ee6959f876468256f1`).
Times are the guest's UTC log times;
the host's QMP calls give the moment
the device was pulled or plugged.

- Playing,
  USB headset pulled with another output present
  (detach 01:13:48.921):
  `cpal stream error error=The stream configuration is no longer valid and must be rebuilt.`
  at 01:13:49.327638,
  `what became of the sound output note=1 pulled=true` at 01:13:49.327884,
  `paused: the sound output was pulled out` at 01:13:49.327899,
  `playing` false at position 18.503492 at 01:13:49.329923,
  `the sound output was lost` at 01:13:49.336587,
  and `the sound output is open` at 01:13:50.438481 on the remaining output (1.10 s).
  The window showed paused at 0:18 and no message;
  Play at 01:15:17.627614
  went on at 18.503492.
- Playing,
  USB headset pulled with no other output
  (detach 01:16:05.980):
  two `cpal stream error error=The requested audio device is not available. It may have been disconnected.`
  at 01:16:06.225367,
  `note=2 pulled=true` at 01:16:06.227565,
  `paused: the sound output was pulled out` at 01:16:06.227585 at 4.803492,
  `the sound output was lost` at 01:16:06.230478,
  then `the sound output did not open cause=audio error: no default output device`
  at 01:16:07.313301,
  07.516381,
  07.720044,
  08.134212,
  08.972544,
  10.601009,
  13.891129,
  20.338910,
  33.243454 and 58.899181 (paused waits doubling to 60 s).
  After replug at 01:17:14.073 it opened at 01:17:50.174595;
  Play at 01:18:13.570814 resumed at 4.803492.
- Paused,
  USB headset pulled with no other output
  (paused at 01:19:59.477,
  detach 01:20:02.334):
  `note=2 pulled=true` at 01:20:02.416800,
  `the sound output was lost` at 01:20:02.417050,
  `playing` stayed false at 6.003492,
  and refusals of `no default output device`
  ran 01:20:03.476902 to 06.787903.
  Still paused,
  no message.
- Playing,
  another output chosen while the old one stays
  (default set at 01:22:08.743):
  `cpal stream error error=The stream configuration is no longer valid and must be rebuilt.`
  at 01:22:10.699761,
  `note=1 pulled=false` at 01:22:10.700840,
  `the sound output was lost` at 01:22:10.700935,
  `the sound output is open` at 01:22:11.758455,
  `playing` true throughout
  (73.8 s,
  then 74.107 s after 1.06 s,
  74.207 s at 01:22:11.806637).
- Paused,
  another output chosen while the old one stays
  (paused at 01:24:36.620,
  default set at 01:24:38.700):
  `note=1 pulled=false` at 01:24:41.797545,
  `the sound output was lost` at 01:24:41.797616,
  `the sound output is open` at 01:24:42.892362,
  `playing` stayed false at 6.303492.
- Playing,
  Windows Audio service restarted
  (restart at 01:25:16.639):
  `cpal stream error error=Failed to get current padding: Element not found.`
  at 01:25:17.578344,
  `the sound output was lost` at 01:25:17.578429,
  `the sound output is open` at 01:25:18.801777,
  no pause line,
  playing stayed true.
  A second playing run (restart at 01:28:22.794) instead logged
  `note=2 pulled=true` at 01:28:24.588183 and
  `paused: the sound output was pulled out` at 01:28:24.588193,
  pausing at 6.603492;
  the first retry at 01:28:25.678272 failed with
  `build stream: Error { kind: BackendError, message: Some("Failed to build audio client: Cannot change thread mode after it is set. (os error -2147417850)") }`
  and the next opened at 01:28:25.828661.
- Paused,
  Windows Audio service restarted
  (paused at 01:25:53.261,
  restart at 01:25:55.336):
  `note=2 pulled=true` at 01:25:56.780070,
  `the sound output was lost` at 01:25:56.780373;
  every retry from 01:25:57.840108 to 01:26:10.804358 failed with the same
  `Cannot change thread mode after it is set` error,
  and it opened at 01:26:23.653027;
  playing stayed false at 5.103492.
- Stick,
  playing and ejected in Explorer's own menu
  (Eject invoked 01:31:08.027760):
  `notice=UnmountRequested { mount_point: "E:\", system_waits: true, ... }` at 01:31:08.052149,
  `the drive is leaving; letting go of it root=E:\Music` at 01:31:08.052482,
  `let go of the drive; answering the system clear=true still_open=0 microseconds=781`
  at 01:31:08.052949;
  the drive was gone within 0.5 s;
  `Removed { mount_point: "E:\" }` at 01:31:08.797146
  and `the opened folder is gone; the list and the music in memory stay root=E:\Music`
  at 01:31:08.797975.
  The window showed "1 of 24 · Folder not there" and kept playing
  from memory at 93.9 s;
  track 01 ended at 01:31:35 and track 02 played from memory.
- Stick plugged in again at the same letter while playing
  (replug at 01:31:40.041):
  `Mounted { mount_point: "E:\" }` at 01:31:43.507145,
  `folder walk started root=E:\Music` at 01:31:44.998724,
  `folder walk finished tracks=24` at 01:31:45.004826,
  `warming sweep started tracks=23` at 01:31:45.008420 with 23 `skip: already exact` lines;
  playback went on at 8.6 s of track 02 (01:31:44.038).
- Stick pulled without ejecting while a song played (detach 01:32:38.968):
  `Removed { mount_point: "E:\" }` at 01:32:39.120727 (no `UnmountRequested`),
  `the drive is leaving; letting go of it root=E:\Music` at 01:32:39.121748,
  `the opened folder is gone; the list and the music in memory stay root=E:\Music`
  at 01:32:39.121779;
  playback went on from memory and track 03 started at 01:35:35.612400.

Faults this showed,
mends not made in this run:

- A Windows Audio service restart can be taken as a pulled-out output and pause.
  `output_cpal.rs` turns a failed device enumeration into an empty list
  (`unwrap_or_default`),
  which `pulled_out` reads as the opened device gone;
  the smallest mend is to pass an unreadable list as unknown and not pulled out,
  with a test that an unreadable list pauses nothing.
- After an Audio service restart or a default change,
  opening the default
  output through cpal's virtual default handle failed with
  `Cannot change thread mode after it is set` (cpal 0.18.2's default-device
  activation after endpoint notifications,
  cpal issue 1402).
  Resolving the current default to its concrete endpoint and opening that
  avoids the failure;
  the retry loop hid it when the next attempt landed.

Not tried in this run:
pulling while measuring,
the stick's eject while measuring,
plugging in at another letter,
starting the player before and after the stick is
plugged in,
paused stick cases,

## Round 3: 2026-12-26

**Written by Claude.**
Unfinished at the 2026-12-26 run deadline.
The same Windows Server 2025 guest,
this time a fresh VM mp-headphones-usb-r3 with two QEMU USB audio cards,
was given the branch build from run 51888525018
(sha256 b97bd8d8d86dba3e3cfd8a7eefbd337cbac37db164d7db268a067a4dd1f07650,
built from commit d18419e before the last small edit to default-change reading).
Times are the guest's UTC log times;
"to open" is from the `the sound output was lost`
line to the next `the sound output is open` line.

- Playing,
  Windows Audio service restarted three times:
  every restart logged `note=1 pulled=false`,
  then `note=2 pulled=false`,
  `the sound output was lost`,
  and `the sound output is open`;
  no `paused: the sound output was pulled out` line.
  Lost to open:
  1.149 s,
  1.104 s and 1.096 s.
  The window showed playing (pause button) and no message.
- Paused,
  Windows Audio service restarted twice:
  the same lines with no pause change;
  lost to open 1.099 s and 1.080 s.
  The window stayed paused at 0:07 and showed no message after recovery.
- Playing,
  default output changed to the other endpoint:
  `note=1 pulled=false`,
  lost at 03:29:21.860777,
  open at 03:29:22.953832 (1.093 s),
  playing stayed true,
  window showed playing at 0:08 and no message.
- Paused,
  default output changed:
  `note=1 pulled=false` twice,
  lost to open 1.056 s,
  stayed paused,
  no message.
- Quit while the service was stopped:
  the service was stopped at 03:31:08.711 while playing;
  `note=1 pulled=false`,
  `note=2 pulled=false` and lost at 03:31:09.448341;
  `CloseMainWindow()` was sent at 03:31:12.823 and the process was still present
  at 03:31:20.974,
  with the log ending at the lost line.
  Not diagnosed before the deadline.
- Headset pulled with and without another output,
  and plugged in again:
  the guest runs detached the wrong endpoint first and changed the default on a replug,
  so these three cases are not results for the pull rule.
  They remain to be run.

Not finished on the deadline:
the Windows Clippy and desktop-suite steps of the temporary workflow did not run
(that run ended at Clippy because the toolchain step installed no clippy component),
the Linux whole check did not run,
and the last edit,
which reads the default-change flag without writing it each loop
and lets `is_lost` see that flag,
was not rebuilt or tried.


## Round 4: 2026-12-26

**Written by Claude.**
Unfinished at the 2026-12-26 wall-clock deadline;
the four headset cases were taken over by another job,
so no headset result is recorded here.

- Windows build of commit `290898b9b55`
  (run 51894258834,
  sha256 bb01b527a808873ec1752d76caed14d073f8bc09a4b14d7f132d751d26644945)
  succeeded;
  its Clippy step failed on three `shadow-reuse` errors,
  mended in `26546a19364`.
- Quit while the audio service was stopped
  was never at fault:
  round 3's `CloseMainWindow()` came from another session
  and returned `False`,
  closing nothing.
  From the window's own session the process was gone in
  68 ms with the service stopped and the close sent at once,
  72 ms with the service stopped for two seconds,
  76 ms with the service stopped for two seconds and restarted 0.2 s after the close,
  132 ms and 146 ms with the service running.
  The process that stayed in round 3 was still inside its normal retry loop,
  logging `the sound output did not open cause=audio error: no default output device`.
- The default-change gap on the round-4 program was not measured before the deadline;
  the immediate first try is covered by tests of `Recovery::starting_ready` and `OutputKeeper`.
