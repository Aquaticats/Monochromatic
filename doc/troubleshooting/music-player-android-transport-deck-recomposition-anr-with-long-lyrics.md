# Music Player for Android transport-deck recomposition ANR with a long lyrics tag, not reproduced on a fresh AVD

Written by Claude,
from the ANR record of 2026-12-26 and the emulator repetition of 2026-12-27.

Tool under test:
Music Player for Android `0.2.1-alpha.3`,
debug build of commit `1d3ae676adb`,
on the Pixel 9 Pro Fold AVD with Android API 37,
cover display upright at `1080 x 2424`.

Surface trigger in the record:
one or more tracks in the Music folder,
including `long-lyrics.flac` (2.3 MB,
2:23,
256 KiB `LYRICS` tag) beside `lyrics.txt`,
with the notification permission dialog answered and the folder chooser opened at the root.

Failure mode:
the main thread recomposes `TransportDeck` continuously and Android raises an ANR.

## Symptom

On 2026-12-26 the process `14602` was created at 22:39:17.
At 22:42:19 the app asked for the notification permission at the first analysis with `total=3`.
The dialog was answered "Don't allow" at 22:42:54 and the app logged `notification permission granted=false`.
The folder chooser was opened at 22:43:28 through `Open`,
showed `Can't use this folder` for the root,
was closed with `BACK`,
and the list was swiped at 22:44:14.
The folder `content://com.android.externalstorage.documents/tree/primary%3AMusic` was chosen at 22:48:05.
At 22:49:32 Android reported an ANR.

`uiautomator dump` timed out with "could not get idle" at 22:44:14 and 22:45:18,
while a plain screenshot succeeded.
The app's process CPU line from 22:47:18 to 22:49:30 read:

```text
  66% 14602/dev.monochromatic.musicplayer: 45% user + 21% kernel / faults: 16151551 minor 2 major
```

The main-thread schedstat at the ANR was:

```text
  | state=R schedstat=( 362638024308 2207587208 40435 ) utm=24826 stm=11437 core=0 HZ=100
```

That is 362.6 s of main-thread CPU between process creation at 22:39:17 and the ANR at 22:49:32.
The main thread was `Runnable` and held only the Compose composition lock and the shared mutator lock.

### ANR stack

```text
# adb shell dumpsys dropbox --print data_app_anr, entry 2026-12-26 22:49:32, PID 14602
"main" prio=5 tid=1 Runnable
  at androidx.compose.runtime.GapComposer.validateNodeNotExpected(GapComposer.kt:2718)
  at androidx.compose.runtime.GapComposer.start-AzEfcrM(GapComposer.kt:1331)
  at androidx.compose.runtime.GapComposer.startDefaults(GapComposer.kt:415)
  at androidx.compose.material3.ButtonKt.OutlinedButton(Button.kt:648)
  at dev.monochromatic.musicplayer.TransportDeckKt.variableWidthModeSegment(TransportDeck.kt:1250)
  at dev.monochromatic.musicplayer.TransportDeckKt.twoRowModeControl(TransportDeck.kt:1388)
  at dev.monochromatic.musicplayer.TransportDeckKt.modeControl$lambda$0$0$3(TransportDeck.kt:1547)
  at androidx.compose.runtime.GapComposer.doCompose-aFTiNEg(GapComposer.kt:2681)
  at androidx.compose.runtime.GapComposer.recompose-aFTiNEg$androidx_compose_runtime_runtime(GapComposer.kt:2606)
  at androidx.compose.runtime.CompositionImpl.recompose(Composition.kt:1244)
  - locked <@addr=0x2359e98> (a java.lang.Object)
  at androidx.compose.runtime.Recomposer.performRecompose(Recomposer.kt:1355)
  at androidx.compose.ui.platform.AndroidUiFrameClock$withFrameNanos$2$callback$1.doFrame(AndroidUiFrameClock.android.kt:38)
  at android.view.Choreographer.doFrame(Choreographer.java:1285)
  at android.os.Handler.dispatchMessageImpl(Handler.java:135)
  at android.app.ActivityThread.main(ActivityThread.java:9884)
```

The listed line numbers are the stack printed by the ANR dump;
`TransportDeck.kt` in commit `1d3ae676adb` has the same `modeControl`,
`twoRowModeControl`,
and `variableWidthModeSegment` code as the alpha.4 branch.

## What was repeated

The debug APK was built on a rented Google Cloud machine from commit `1d3ae676adb`
with a fresh x86_64 `libmusicplayer_native.so` from `cargo ndk --platform 26 build --release`,
sha256 `b16c2653ff9d5c68a10c682e22e5a9ee5b44a72ab59d08ebbd851d7dbd3e4af7`.

A fresh AVD copy (`paf3`) from `Pixel_9_Pro_Fold.avd` booted headful on the host GPU,
folded with `adb emu fold` to the cover display at `1080 x 2424`,
density 390,
font scale 1.0.
The worktree debug APK of the earlier round had stale 2026-12-21 native libraries;
this APK was built fresh and installed after `pm clear`.

The following runs were made:

- MediaStore run,
  matching the record's startup:
  `/sdcard/Music` held `long-lyrics.flac`,
  `no-tags.flac`,
  `twenty-facts.flac`,
  and `lyrics.txt`.
  `pm grant dev.monochromatic.musicplayer android.permission.READ_MEDIA_AUDIO` preceded `am start`.
  Logcat matched the record:
  `view_registration: android cache view registered unit=external_primary files=3`,
  `PlaybackService streamed 3 tracks (RestoredSavedSession)`,
  `asking for the notification permission at the first analysis total=3`.
  The notification dialog was answered at device `(540, 1493)` ("Don't allow"),
  `Open` was tapped at `(822, 210)`,
  the root showed `Can't use this folder`,
  `BACK` returned to the app,
  and the list was swiped from `540,800` to `540,350` over 300 ms.
- One-song SAF run,
  matching the summary's one-song state:
  only `long-lyrics.flac` and `lyrics.txt` were in `/sdcard/Music`,
  the app was uninstalled and reinstalled,
  and the folder was chosen through the picker
  (`Open a folder`,
  `Music`,
  `USE THIS FOLDER`,
  `ALLOW`).
  Logcat read `folder chosen`,
  `PlaybackService loaded 1 tracks from picked folder`,
  and the list showed `long-lyrics` with `2:23 -18.0 dBTP`,
  deck `0:00` and `0:00`.
- `uiautomator dump` was run once on the loaded screen (it took 2.15 s and succeeded).

The original logcat shows three tracks,
not one:
`search fed a batch of 3`,
`PlaybackService reconciled 3 tracks`,
and
`PlaybackService loaded 3 tracks from picked folder` at 22:49:50.
The one-song state was measured separately in the SAF run.

## Measurements

The main thread's `/proc/<pid>/task/<pid>/schedstat` and process `/proc/<pid>/stat` were sampled every 2 s
by `/home/user/temp/agent/player-android-main-thread-busy-for-minutes-in-the-play-controls-scratch/monitor_main.sh`.

### MediaStore run (PID 9424)

- At 00:45:12,
  4 s after `am start`,
  main-thread CPU was 1.103 s cumulative.
- At 00:45:14 it was 1.264 s (+160 ms over 2 s),
  at 00:45:16 1.281 s (+17 ms),
  at 00:45:18 1.283 s (+1.9 ms),
  and then 1.0 to 1.7 ms per 2 s until 00:47:36.
- During `BACK` and the swipe (00:45:42 to 00:45:46) it rose by 143 ms,
  143 ms,
  and 59 ms in three samples,
  then returned to 1 to 2 ms per 2 s.
- Process minor faults rose from 37,235 at start to 53,082 at 00:47:36,
  about 16,000 over 150 s.
- The `uiautomator dump` added 3.49 ms to the main thread during the 2.15 s dump
  and 3.57 ms over the following 4 s.

### One-song SAF run (PID 5946)

- The folder load and first frame at 00:42:28 added 277 ms to the main thread.
- Steady samples from 00:42:30 to 00:43:27 were 1.0 to 4.5 ms per 2 s.
- Process minor faults rose from 40,323 at 00:42:26 to 56,721 at 00:43:27,
  about 16,000 over 61 s.
- No `Choreographer` skipped-frame line and no `Davey` line occurred after startup.

### Comparison with the record

The record's process had 16,151,551 minor faults and 362.6 s of main-thread CPU
before the 22:49:32 ANR,
while the fresh emulator had about 16,000 faults and 1.5 to 1.8 s
of cumulative main-thread CPU after two to three minutes.
No ANR,
no `am_anr`,
no skipped frames,
and no continuous recomposition appeared in either run.

## Root cause

Not established.
No code change was made for this report,
and no failing test was found because the busy loop did not reproduce.

The earlier composition probe in commit `4fae6ce1aff` counted `modeControl` and segment compositions
over widths 320 to 480 dp,
443.07693 dp,
font scales 1.0 to 2.0,
and six list states;
it settled at worst one body and 16 segments per width or font change.
Those temporary counters,
their `DeckProbe` logs,
and the probe test were removed in commit `adcc74cf8f8`.

The hypotheses tested and not confirmed in the fresh AVD run were:
the 256 KiB lyrics tag,
the MediaStore list with three tracks,
the one-song SAF list,
the notification permission dialog,
the folder chooser root refusal and `BACK`,
and the `uiautomator dump` accessibility pass.

## What stays open

The original AVD was not fresh:
it carried app data and a MediaStore cache from earlier hours of the same session,
and the record's app was started with `am start -N` (`--no-window-animation`)
after `cmd device_state base-state 0`,
while the repetition used `adb emu fold` and plain `am start`.
Whether that saved state or the device-state emulation is required is untested.

The release APK was not rebuilt fresh in this hour;
the earlier round measured the release build of `6a4a6b440ad` as quiet.

On this user-build emulator `simpleperf record -p` failed with `Permission denied`,
and `run-as dev.monochromatic.musicplayer kill -3` wrote to tombstoned (`trace_00`),
which `adb shell` cannot read.
`simpleperf record --app dev.monochromatic.musicplayer` remains the next capture method
when the loop is seen,
because its help says it profiles a debuggable app through `run-as`.

## Upstream filing decision

This is our own app,
not an external tool;
no upstream filing applies.
