# Android Emulator am start -N keeps ART compiling with debug information and leaves the app's main thread busy

The cause is starting the app with `am start -N`;
`-N` enables native debugging,
so ART compiles with debug information and the main thread stays busy for about 160 seconds.
This is no defect of Music Player;
start the component with `am start -n <package>/<activity>` instead.

Written by Claude,
from the ANR of 2026-12-26 and the trial of 2026-12-27.

## Symptom

A debug build of Music Player `0.2.1-alpha.3` (`1d3ae676adb`) was started on the Pixel 9 Pro Fold AVD with
`am start -N -n dev.monochromatic.musicplayer/.MainActivity`.
Android reported an ANR at 22:49:32 on PID 14602.
The main thread was `Runnable` in Compose recomposition,
schedstat `schedstat=( 362638024308 2207587208 40435 ) utm=24826 stm=11437 core=0 HZ=100`,
and the process CPU line read
`66% 14602/dev.monochromatic.musicplayer: 45% user + 21% kernel / faults: 16151551 minor 2 major`.
`uiautomator dump` timed out with "could not get idle" while a screenshot succeeded.

```text
# adb shell dumpsys dropbox --print data_app_anr, 2026-12-26 22:49:32, PID 14602
"main" prio=5 tid=1 Runnable
  at androidx.compose.runtime.GapComposer.validateNodeNotExpected(GapComposer.kt:2718)
  at androidx.compose.material3.ButtonKt.OutlinedButton(Button.kt:648)
  at dev.monochromatic.musicplayer.TransportDeckKt.variableWidthModeSegment(TransportDeck.kt:1250)
  at dev.monochromatic.musicplayer.TransportDeckKt.twoRowModeControl(TransportDeck.kt:1388)
  at dev.monochromatic.musicplayer.TransportDeckKt.modeControl$lambda$0$0$3(TransportDeck.kt:1547)
  at androidx.compose.runtime.CompositionImpl.recompose(Composition.kt:1244)
  at androidx.compose.ui.platform.AndroidUiFrameClock$withFrameNanos$2$callback$1.doFrame(AndroidUiFrameClock.android.kt:38)
  at android.view.Choreographer.doFrame(Choreographer.java:1285)
```

## Cause

`adb shell am help` prints `-N: enable native debugging`.
The debug APK of `1d3ae676adb` was built fresh on a rented machine with a fresh x86_64
`libmusicplayer_native.so` (sha256 `b16c2653ff9d5c68a10c682e22e5a9ee5b44a72ab59d08ebbd851d7dbd3e4af7`).
The AVD copy `paf3` stood on the cover display `1080 x 2424`,
with `long-lyrics.flac` and `lyrics.txt` in `/sdcard/Music`,
`READ_MEDIA_AUDIO` granted,
the notification dialog answered,
and the screen on the list showing `long-lyrics`,
`2:23 -18.0 dBTP`,
deck `0:00` and `0:00`.

`simpleperf record --app dev.monochromatic.musicplayer -g -f 200 --duration 6` during a `-N` run took 1226 samples:
99.19% on the main thread,
82.08% in `/apex/com.android.art/lib64/libart.so`,
and 13.68% in bionic `madvise` and `memset`.
The top libart symbols were `RegisterAllocationResolver::Resolve`,
`HEnvironment::CopyFrom`,
`RegisterAllocatorLinearScan::LinearScan::Run`,
`SsaLivenessAnalysis::ProcessEnvironment`,
`StackMapStream::Encode`,
`HGraph::HGraph`,
and `CodeGenerator::EmitEnvironment`.
ART is compiling methods with debug information on the main thread.

## Trial measurements

Each round restarted the app,
sampled `/proc/<pid>/task/<pid>/schedstat` and `/proc/<pid>/stat` every 2 s,
and ran one `uiautomator dump` at the end.

- Round 1,
  `am start -N -n`:
  main thread grew to `159.276 s` CPU by 01:21:25,
  2 minutes 45 seconds after start,
  then settled to about 16 ms per 2 s.
  Over the 300 s window it used `159.48 s` of main-thread CPU and process minor faults went from 91,149 to 30,785,912.
  The dump succeeded at 01:23:41.
- Round 1,
  `am start -n`:
  main thread used `0.61 s` over 178 s,
  process minor faults went from 34,279 to 45,072,
  and the dump succeeded.
- Round 1,
  `cmd device_state base-state 0` then `am start -n`:
  main thread used `1.14 s` over 179 s,
  minor faults went from 25,122 to 43,258,
  and the dump succeeded.
- Round 2,
  reversed order,
  60 s each:
  `base-state 0` then `am start -n` used `0.54 s` main CPU;
  `am start -n` used `0.53 s`;
  `am start -N -n` used `58.15 s` main CPU in 60 s,
  grew minor faults by 11,784,698,
  and its dump failed with `ERROR: null root node returned by UiTestAutomationBridge.`

The `-N` busy period has a fixed cost for this build:
it runs about 160 s and then stops.
It does not grow with time the app runs afterwards.

## What to type

```bash
adb shell am start -n dev.monochromatic.musicplayer/.MainActivity
```

Use `-N` only when native debugging is wanted,
and expect about 160 s of one busy core and about 30 million minor faults in this debug build before it settles.

## Upstream filing decision

This is our own launch command on our own emulator;
no upstream filing applies.
The Android emulator skill carries the matching rule `EAS`.
