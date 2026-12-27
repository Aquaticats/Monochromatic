# Android 17 on a Pixel 6: the audio hardening shell command is `set-hardening`, not the documented `set-enable-hardening`, and `cmd media_session volume --set` from the shell can change nothing

Unapproved and non-final.
Written 2026-12-02T21:20-05:00 by the session that checked whether the music player can target API 37,
from what it ran on the owner's Pixel 6 that evening.
Why the volume command changes nothing was traced on 2026-12-27
in [a page of its own](android-ignores-a-volume-command-from-adb-without-an-error.md);
why the documented command has another name is not traced.

## Symptom

On a Pixel 6 (`oriole`) running Android 17 (`ro.build.version.sdk` 37,
`sdk_full` 37.0),
the page
[Background audio hardening](https://developer.android.com/about/versions/17/changes/bg-audio#:~:text=set-enable-hardening)
names the test command `adb shell cmd audio set-enable-hardening <enable|disable|throw>`,
while the device's own help text (`adb shell cmd audio help`) lists:

```text
  set-hardening <1|enable|0|disable|throw>
    Enables (1), disables (0) or throws on audio hardening enforcement
  clear-hardening
    Clears the hardening override, returning to default behavior
```

`set-hardening enable` printed `calling AudioManager.setHardeningOverride(HARDENING_ENABLE)` and set
`mHardeningOverride=2` in `dumpsys audio`;
`clear-hardening` printed `calling AudioManager.setHardeningOverride(HARDENING_DEFAULT)` and set it back to `0`.

With the override cleared,
`adb shell cmd media_session volume --stream 3 --set 10` printed `will set volume to index=10` and changed nothing:
`--get` still answered `volume is 2`,
and the `## Hardening enforcement` section of `dumpsys audio` gained one line per attempt:

```text
12-02 21:16:39:108 AudioHardening volume control for api 100 would be ignored for com.android.server.media (2000), level: partial usage: 0 exemption: 2
```

An earlier `--set 2` on the same device in the same session took effect,
with the same kind of line logged at 21:15:32,
so the two calls were not told apart by what this session saw.

## Root cause

The volume command:
the audio hardening is not what drops it,
which this page first guessed.
An app-op check before it refuses the package name the command passes,
as [the page about that command](android-ignores-a-volume-command-from-adb-without-an-error.md) shows from the source and an emulator.
Why one volume change landed that evening and the next two did not is unknown.

The documented command name:
not traced.

## Verification

Device:
Pixel 6,
Android 17,
API 37,
on 2026-12-02 about 21:15 to 21:17 local time.

- Works:
  `cmd audio set-hardening enable`,
  `cmd audio clear-hardening`,
  `cmd media_session dispatch play` and `dispatch pause`,
  and `input keyevent KEYCODE_VOLUME_UP` (eight presses took media volume from 2 to 10,
  `Muted: false`).
- Did not work:
  `cmd audio set-enable-hardening` is not in the help text (not run);
  `cmd media_session volume --stream 3 --set 10` twice after the override was cleared.

## The music player's `targetSdk` 37 probe on this device

The music player ran this check on 2026-12-02T21:15:32 to 21:17-05:00,
with the installed 0.1.13 app (Android 17,
API 37,
`targetSdk` 36) and `cmd audio set-hardening enable`,
which applies the API 37 background-audio rules to every app whatever its target:

- playback started by a media key while the app was visible kept advancing for 20 s on the home screen;
- it paused from the background,
  and resumed from the background on a media key after 20 s paused;
- the app held a `mediaPlayback` foreground service (media3),
  and `dumpsys audio` logged no `AudioHardening` line for the app,
  while its section did log lines for the shell's volume calls,
  so the probe can show a block.

The owner heard the background playback.
Not covered then:
the next track starting by itself at a track's end in the background,
and the notification or lock screen buttons after the process was killed.
The first was checked on the same device on 2026-12-03 and works;
the second is the playback resumption of
[the media3 record](music-player-android-media3-playback-resumption-requirements.md).
So `targetSdk` moves to 37,
and `package/music-player/android-app/app/build.gradle.kts` carries the value and its reason.
Audio focus regained after a call was ruled out of scope by the owner (D140).
The phone was restored:
playback paused,
the hardening override cleared (`mHardeningOverride=0`),
media volume 10.

## Verified workarounds

- Use `set-hardening` and `clear-hardening`;
  read `mHardeningOverride` in `dumpsys audio` to confirm (2 enabled,
  0 default).
  Tradeoff:
  none seen beyond the name.
- Set a media volume with `cmd audio set-volume 3 <index>` instead of `cmd media_session volume --set`,
  and read it back.
  Tradeoff:
  tried on an emulator with Android 17,
  not on this phone.
- Or with volume key events.
  Tradeoff:
  a key event changes the stream the system routes volume keys to (media on this Pixel while media was paused),
  so read the result with `--get` afterwards.

## What does not work

Grepping `dumpsys audio` for `AudioHardening` lines that name an app is a valid probe:
the section did record lines (for `com.android.server.media`),
so an app absent from it was not blocked.
Reading `logcat -T` with a device time built inside `adb shell date +'%m-%d %H:%M:%S.000'` failed,
because the quoted format reached the device shell split (`date: Max 1 argument`);
quote the whole remote command once.

## Upstream filing decision

Not filed.

1. Upstream's fault:
   unknown;
   the documentation may describe a later build than the one on this device.
2. to 6.
   not evaluated,
   because constraint 1 is open and the source was not read.

No draft is kept.
