# What the Android player did when its sound output was lost, tried in an emulator on 2026-12-25

Written by a Pi writer run on DeepSeek V4.1 Flash,
read by the coordinating session,
checked by nobody else.
Times are UTC,
so they read 2026-12-26.
What holds now stands in the [app's README](../../package/music-player/android-app/README.md#a-sound-output-lost-while-nobody-touched-the-app).
The rules it tests are the project's own:
D150 and D180 in [`design/decisions.md`](../../package/music-player/design/decisions.md),
and "A pulled-out output" and "A lost output" in
[`desktop-app/README.md`](../../package/music-player/desktop-app/README.md).

## Machine and build

- `gp-android-million-3`,
  Android Emulator 37.3.10.0 (build 16970787),
  headful on Xorg `:99` with `-gpu host` (Tesla T4),
  image `system-images;android-37.2;google_apis_ps16k;x86_64` (userdebug).
- Own AVD copy `vanish_out`,
  ports 5684 and 5685,
  adb server port 5084,
  `HOME` `/home/ubuntu/vanish/home`.
  `adb -P 5084 -s emulator-5684 emu avd path` answered
  `/home/ubuntu/vanish/home/.android/avd/vanish_out.avd`.
  It ran with `-memory 3072 -cores 4 -no-snapshot -no-boot-anim`
  and `-audio pa` (no `-no-window` and no `-no-audio`).
- Private PulseAudio 16.1 daemon on
  `unix:/home/ubuntu/vanish/run/pulse/native`
  with one null sink `emulator_out`;
  QEMU's stream appeared as its sink input.
  A `parec` recorder on `emulator_out.monitor` measured silence and sound.
- Release APK built from commit
  `d4166d6384bac7a52379592c0daf2c7bcbcbf252`
  (`applicationId` `dev.monochromatic.musicplayer`,
  sha256 `8a2f1a8c3de523a0f24ed894de5218e2141f8e3a6d218835b7d3f74d6c7b8632`)
  by a separate `mvm --backend gcloud run-commit` machine,
  destroyed after the build.
  Installed after uninstalling the older copy on the AVD copy;
  `READ_MEDIA_AUDIO` and `POST_NOTIFICATIONS` granted with `pm grant`.
- Library:
  two invented quiet sine tones in MediaStore,
  ids 20 and 21,
  first 8 kHz mono for one minute,
  then 48 kHz stereo for two minutes.
  The app logged `got Legacy, devIds = [2], perf = NO, burst = 960`
  for the 48 kHz stream and `burst = 160` for the 8 kHz stream.
- Times are UTC from logcat on the guest;
  audio recorder times were shifted by the measured 0.42 s guest-to-host offset.
  Position values are the app's milliseconds from `dumpsys media_session`.
  No status bar,
  personal name or music was used.

## What this image takes for a wired headset

The stock AVD copy took no switch event and had no `/sys/class/switch`.
`/vendor/etc/primary_audio_policy_configuration.xml` had no
`AUDIO_DEVICE_OUT_WIRED_HEADSET` or `AUDIO_DEVICE_OUT_WIRED_HEADPHONE` device port.
A root helper calling `IAudioService.setWiredDeviceConnectionState(3, 1)` was refused by
`APM failed to make available device 0x4 ... error=1` and
`createDevice: could not find HW module for device type 'AUDIO_DEVICE_OUT_WIRED_HEADSET'`.
`cmd audio` has no test command for wired connection state.
On this run's own AVD copy only,
we booted once with `-writable-system`,
ran `adb remount` after `adb root`,
rebooted,
added `Wired Headset` and `Wired Headphone` device ports and routes to
`/vendor/etc/primary_audio_policy_configuration.xml`,
and restarted `audioserver`.
Then the same root helper (`VanishAudio connect 3` and `disconnect 3`) drove
AudioService's own wired connection path:
`cmd audio get-connected-output-devices` listed `WIRED_HEADSET`
and `cmd audio get-current-output-device` returned it.

## Cases while playing

- **Wired headset connected while playing** (8 kHz tone,
  01:16:27 UTC tap,
  01:16:29.832 to 01:16:31.037 connect).
  Music went on playing:
  MediaSession stayed `PLAYING(3)`,
  position 9002 ms at 01:16:31.716 and 12004 ms at 01:16:34.718,
  UI showed Pause,
  no notification,
  and no engine line.
  The monitor was silent for 0.300 s,
  from 01:16:30.008 to 01:16:30.308,
  around `AudioSvc.DevInventory: device 0x4 now available` at 01:16:29.974.
  The AAudio stream stayed open and no `the output was disconnected` was logged.
- **Wired headset pulled while playing** (01:18:35 UTC).
  `AudioSvc.DevInventory: NOISY: adding 0x4` and
  `broadcast ACTION_AUDIO_BECOMING_NOISY` at 01:18:35.548;
  the app's MediaSession became `PAUSED(2)` at 01:18:35.678,
  0.130 s after the broadcast,
  at position 35471 ms;
  UI showed Play,
  no notification was posted.
  Sound ended at 01:18:35.882 (0.204 s after the pause state,
  0.334 s after the broadcast).
  Play at 01:18:42.3 made `PLAYING(3)` at position 35471 ms (35472 ms in the dump);
  sound was back from 01:18:42.171,
  0.273 s after the Play command.
- **Audio server killed as root and coming back** (48 kHz tone,
  `kill -9 $(pidof audioserver)` at 01:23:48.253).
  `AudioService.onAudioServerDied` logged;
  the app logged no `the output was disconnected`,
  no attempt,
  no pause and no notification.
  MediaSession stayed `PLAYING(3)`;
  sound stopped at 01:23:48.379 and returned at 01:23:49.028,
  a 0.649 s gap (0.775 s after the kill).
  `AudioTrack: restoreTrack_l(20): dead IAudioTrack, PCM, creating a new one from obtainBuffer()`
  then `restoreTrack_l(20): failed status -38, retries 10` at 01:23:48.756;
  the stream restored itself once the new audioserver was ready.
- **Audio server kept away 20 s while playing** (48 kHz tone,
  `setprop ctl.stop audioserver` at 01:20:30.709 and `start` at 01:20:50.247).
  `AudioTrack` logged `restoreTrack_l(18): failed status -32, retries 10, 9, 8, 7`
  about every 5.15 s;
  the app logged no `the output was disconnected`,
  no attempt,
  no pause and no notification.
  MediaSession stayed `PLAYING(3)`;
  UI showed Pause and position 0:01,
  not "No sound output".
  Sound stopped at 01:20:30.880 and returned at 01:20:50.991,
  a 20.111 s gap (0.744 s after the server returned).
  Position was 583 ms before the stop,
  1655 ms frozen during the outage,
  and 8129 ms after the return,
  so the decoded samples were kept and the track went on from where sound stopped.
- **Audio server kept away 65 s while playing** (extra probe,
  48 kHz tone).
  `setprop ctl.stop audioserver` at 01:24:21.700;
  sound stopped at 01:24:21.829;
  `AudioTrack` repeated `createTrack_l(18): AudioFlinger could not create track, status: -32 output 0`
  and `restoreTrack_l(18): failed status -32, retries 2` up to 01:25:02.943;
  `setprop ctl.start audioserver` at 01:25:26.357.
  Sound did not return through 01:25:35;
  MediaSession stayed `PLAYING(3)` at 1586 ms;
  the app logged no `the output was disconnected` and no attempt;
  UI showed Pause and no notification;
  `BrainPlayer` logged `position anchor 2836 ms differs from engine 1586 ms; resync`;
  `cmd media_session dispatch next` or `previous` opened a new stream (s#16,
  s#17) and sound returned.
- **Output changes while a track loads** (48 kHz tone,
  audioserver stopped at 01:27:12.592,
  track B tapped at 01:27:12.945/946).
  `RustEngine.load 21 play=true keepsCurrent=true` and `track start from=memory, read ahead`
  at 01:27:12.946;
  `AAudioStreamBuilder_openStream()` was only called at 01:27:19.034 and returned s#13 at 01:27:19.055,
  after audioserver was started at 01:27:18.512;
  the load waited 6.10 s;
  UI showed track A (1 of 2,
  0:01) meanwhile.
  Sound returned at 01:27:19.203;
  no `the output was disconnected`,
  no load failure and no notification.
  A load while the audio server is away blocks inside AAudio open until the server returns.

## Cases while paused

- **Wired headset connected while paused** (01:16:46 UTC).
  MediaSession stayed `PAUSED(2)` at 1100 ms before and after;
  monitor peak 1 (no sound);
  UI showed Play;
  no notification;
  `AudioSvc.DevInventory: not sending NOISY: state=1`.
- **Wired headset pulled while paused** (01:18:54 UTC).
  MediaSession stayed `PAUSED(2)` at 38770 ms before and after;
  `broadcast ACTION_AUDIO_BECOMING_NOISY` at 01:18:54.740;
  no sound and no notification.
  Play at 01:19:01.5 gave `PLAYING(3)` at 38770 ms (38771 ms),
  and sound was back from 01:19:01.364,
  0.276 s after Play.
- **Audio server killed and coming back while paused** (48 kHz tone,
  kill at 01:23:59.143).
  MediaSession stayed `PAUSED(2)` at 974 ms before and after;
  no engine line and no notification;
  `AudioTrack: restoreTrack_l(18): dead IAudioTrack ...` at 01:23:59.179;
  Play at 01:24:05.678 gave `PLAYING(3)` at 977 ms,
  sound from 01:24:05.461,
  0.216 s after Play.
- **Audio server kept away 20 s while paused** (48 kHz tone,
  stop at 01:20:44.775 and start at 01:21:04.518).
  MediaSession stayed `PAUSED(2)` at 849 ms before and after;
  no sound and no notification;
  `AudioTrack` retried `retries 10, 9, 8, 7`;
  Play after the return gave `PLAYING(3)` at 850 ms and sound from 01:21:14.552.
- **Output changes while a track loads while paused** (48 kHz tone,
  paused at 872 ms,
  audioserver stopped at 01:27:48.375,
  track B tapped at 01:27:49.172).
  `RustEngine.load 21 play=true keepsCurrent=true` waited for the server (back at 01:27:54.250);
  mid-wait MediaSession read `PLAYING(3)` 1269 ms while UI still showed A (1 of 2,
  0:00) and no sound;
  AAudio opened s#15 at 01:27:54.782 and sound was back at 01:27:54.940;
  B then played from its start (position 2950 ms at 01:27:59).
  No `the output was disconnected`,
  no notification.

## One fault seen, and the mend

Round 1 found that after the audio server was away for 65 s the stream stopped producing sound,
never recovered,
and the app stayed `PLAYING(3)`.
This emulator's primary output has no low-latency mix port,
so AAudio fell back to Legacy (`perf = NO`);
no `AAudioStream_ERROR` arrived,
so the Rust worker never started `Recovery`.
The mend adds one relaxed atomic add at the top of the output's callback
(`Control::callback_asks`),
with no lock,
no clock and no allocation there.
`tend_output` watches that count while a track plays,
and when an open output has not asked for samples for one second
(`NOT_ASKED_FOR_SAMPLES_FOR_LOSS`),
it raises the stream's lost flag so the existing `note_lost` path closes it,
settles,
opens again with growing waits,
and tells once through `output_failures`.
A paused stream is told apart by the play gate,
a draining stream by `decode_done` or `ended`,
and a stream stalled on a slow drive by the callback still asking for blocks
(with silence while the ring is empty),
so none of those three is called lost.
Tests for each case are in `rust/src/engine_worker_lost_output_tests.rs`.

## Round 2: the same outages with the mend

On the machine `mp-output-emu` (same image,
own AVD `vanish_out`,
emulator-5684,
release APK sha256 `9191a88cecc4f0a06cceed8184c203ded762d2269fa5c67e1e1870a6ebb15795`)
both outages were run again with the round 1 script.

- **Audio server away 20 s while playing.**
  `setprop ctl.stop audioserver` at 02:35:05.057;
  sound stopped at 02:35:05.181.
  `AAudioStream_close(s#5) called` at 02:35:06.532 (1.016 s after the stop:
  the mend noticed the lost output);
  the close blocked until the server returned at 02:35:24.810 and
  `AAudioStream_close(s#5) returned 0` at 02:35:29.743.
  The app then logged `the output was disconnected` and `AAudioStreamBuilder_openStream()` returned s#6 at 02:35:29.752;
  sound was back at 02:35:29.865,
  0.574 s after the server returned.
  MediaSession stayed `PLAYING(3)`;
  at 02:35:15.000 UI showed `Pause` and position 2304 ms,
  notifications were empty,
  and the position moved on after the return (6056 ms at 02:35:36).
  The sound came back by itself.
- **Audio server away 65 s while playing.**
  `setprop ctl.stop audioserver` at 02:32:22.127;
  sound stopped at 02:32:22.262.
  `AAudioStream_close(s#2) called` at 02:32:23.167 (1.040 s after the stop);
  the close blocked for 60 s and returned at 02:33:23.523,
  where `the output was disconnected` was logged.
  The server was started at 02:33:26.999;
  `AAudioStreamBuilder_openStream()` returned s#3 at 02:33:27.324 and sound was back at 02:33:27.448,
  0.449 s after the server returned.
  MediaSession stayed `PLAYING(3)`;
  at 02:32:31.673 UI showed `Pause` with position 1642 ms and no notification;
  the position moved on after the return (6468 ms in the next snapshot).
  The sound came back by itself.
- **Audio server away 20 s and 65 s while paused.**
  MediaSession stayed `PAUSED(2)` (860 ms and 872 ms before and after),
  UI showed `Play`,
  no notification appeared and no lost-output line was logged;
  Play after the return gave `PLAYING(3)` and sound (captured from 02:38:01.182 and 02:36:58.895).
  A paused stream is never called lost.

In both playing runs the close of the dead stream itself blocked on AAudio
(until the server returned in the 20 s run,
and for its 60 s timeout in the 65 s run),
so the worker did not reach the refusal attempts or the five-second telling while the server was away;
because the open after the close then succeeded,
`no sound output` was never logged and no notification was shown.
That is what the person saw:
the player stayed in its playing state with a Pause button and a frozen position,
and the sound returned by itself after the server came back.

## One second before the pause

The 1 s `SETTLE_AFTER_LOSS` was long enough in every measured wired pull:
the becoming-noisy pause arrived 0.130 s after the system broadcast.
The mend's one second is a choice of the coordinating session.
**Written by Claude.**

## What this run did not show

- A Bluetooth headset was not produced in reasonable time:
  `cmd bluetooth_manager enable` reached `STATE_ON` and
  `dumpsys bluetooth_manager` reported `A2DP` with `active_a2dp_devices: []`;
  no remote A2DP device existed for the virtual controller to remove.
- In the playing server outages the telling path (`output_failures` and the
  `No sound output` notice) was not reached because AAudio's close blocked until the open could succeed;
  its tests are in `rust/src/engine_worker_lost_output_tests.rs`.
- No owner phone,
  Mac or Windows laptop was touched (D180).
