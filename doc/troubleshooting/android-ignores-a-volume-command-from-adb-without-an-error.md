# Android 17 on a Pixel 6 ignores `cmd media_session volume --stream 3 --set` from adb without an error, and its own log says `would be ignored`

Unapproved and non-final.
**Written by Claude** on 2026-12-27,
from the device lines the coordinating session recorded that day and from the AOSP source of
`android-17.0.0_r1`.
No owner acceptance is cited.
The emulator half of the test was not finished (see "What was not run").
Related:
[the earlier reading of the same device](android-17-audio-hardening-shell-commands-on-a-pixel-6.md),
which left the root cause untraced.

## Symptom

On a Pixel 6 running Android 17 (SDK 37),
`adb shell cmd media_session volume --stream 3 --set 0` printed no error,
and `dumpsys audio` showed:

```text
setStreamVolume(stream:STREAM_MUSIC index:0 flags:0x0 oldIndex:15) from com.android.server.media
AudioHardening volume control for api 100 would be ignored for com.android.server.media (2000), level: partial usage: 0 exemption: 2
```

No `VOLUME_CHANGED` followed.
The volume stayed 15 until the person pressed a volume key,
which moved it from 15 to 14.
A later `--set 15` also changed nothing:
the volume stayed 0.
Earlier the same command had taken effect on that phone;
what changed is not known.

## Root cause

The source trace covers the release branch `android17-release`
(head `94b4c163b7dfe5ce3607f7bb8456f9573f7de57d`,
tag `android-17.0.0_r1`) and `android17-qpr2-release`
(head `008444ab4b0b846a884dcbe6de97d8d5cd4e7451`,
tag `android-17.0.0_r2`).
The same message format is in both;
qpr2 removes the `hardeningPartialVolume` and `hardeningStrict` flag reads
from `HardeningEnforcer` and renames its tag,
and keeps the volume logic described here.

### The command reaches AudioService with the shell's uid

`cmd media_session volume` runs `MediaSessionService.onShellCommand`
([MediaSessionService.java:1641-1650](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/media/MediaSessionService.java#L1641-L1650)),
which makes a `MediaShellCommand` with the package name of the calling uid.
`MediaShellCommand.runVolume` calls `VolumeCtrl.run`,
and `VolumeCtrl` passes the Java package name of its own class as the
`callingPackage`
([VolumeCtrl.java:151-153](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/media/VolumeCtrl.java#L151-L153)):

```java
final String pack = cmd.getClass().getPackage().getName();
if (mode == VOLUME_CONTROL_MODE_SET) {
    audioService.setStreamVolume(stream, volIndex, flag, pack/*callingPackage*/);
```

That is why the event and the hardening line say `from com.android.server.media`
and `(2000)`:
the package name is the Java package of `VolumeCtrl`,
while `Binder.getCallingUid()` is still the `cmd` process's uid 2000 (shell),
because nothing cleared the calling identity.

### What `AudioHardening` decides, and what each printed word means

`AudioService.setStreamVolumeWithAttribution` calls
`mHardeningEnforcer.blockVolumeMethod` with method `100`
and that package and uid
([AudioService.java:5389-5395](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/AudioService.java#L5389-L5395)):

```java
if (mHardeningEnforcer.blockVolumeMethod(
        HardeningEnforcer.METHOD_AUDIO_MANAGER_SET_STREAM_VOLUME,
        callingPackage,
        Binder.getCallingUid())) {
    return;
}
```

`METHOD_AUDIO_MANAGER_SET_STREAM_VOLUME` is `100`,
and `HardeningExemptionReason` is declared in this order:
`NONE, SYSTEM_USAGE, PRIVILEGED_APP, FLAG_DISABLED, ALARM, OVERRIDE, TARGET_SDK`
([IAudioManagerNative.aidl:34-42](https://android.googlesource.com/platform/frameworks/av/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/media/aidl/android/media/IAudioManagerNative.aidl#L34-L42)).

In `HardeningEnforcer.blockVolumeMethod`
([HardeningEnforcer.java:275-390](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/HardeningEnforcer.java#L275-L390)):

- `OP_CONTROL_AUDIO_PARTIAL` is noted first;
  denied gives `blockState = DENIED_IF_PARTIAL`
  ([lines 299-303](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/HardeningEnforcer.java#L299-L303)),
  and the message then says `level: partial`.
  The Android 17 page describes `partial` as no foreground service running.
  `DENIED_IF_FULL` says `level: full` (a foreground service without while-in-use ability).
- `isPrivileged(uid)` is true when the uid holds `MODIFY_AUDIO_SETTINGS_PRIVILEGED`,
  `MODIFY_AUDIO_ROUTING` or `MODIFY_PHONE_STATE`,
  or is below `AID_APP_START`
  ([lines 552-559](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/HardeningEnforcer.java#L552-L559)).
  Shell's uid 2000 is below `AID_APP_START`,
  so `exemption: 2` is `PRIVILEGED_APP`,
  and with the default hardening override the enforced level becomes `ALLOWED`.
- The volume path has no audio usage,
  so `usage` stays the constant `AUDIO_USAGE_UNKNOWN`,
  which is 0.
- `would be` is inserted only while `blocked` is false
  ([lines 372-378](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/HardeningEnforcer.java#L372-L378)):

```java
String msg = "AudioHardening volume control for api "
        + volumeMethod
        + (!blocked ? " would be " : " ")
        + "ignored for "
        + packageName + " (" + uid + "), "
        + "level: " + (isStrict ? "full" : "partial")
        + " usage: " + usage + " exemption: " + exemption;
```

  So the line seen on the phone records that this check on its own did not block
  the call;
  it returned `false` at [line 390](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/HardeningEnforcer.java#L390)
  and AudioService went on.

The message is written to the `Hardening enforcement` EventLogger that `dumpsys audio` prints,
and as a warning,
for every volume hardening decision,
including allowed ones
([lines 379-390](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/HardeningEnforcer.java#L379-L390)).
It throws `IllegalStateException` only when the override is `HARDENING_THROW`.
The hardening has been documented as Android 17 behavior;
the first commit that added it was not traced here.

### Where nothing is reported back

`HardeningEnforcer` returns a boolean only to `AudioService`;
neither it nor AudioService returns an error to the caller,
and `VolumeCtrl` prints only option validation errors.
Every later guard in `AudioService.setStreamVolume` is a bare `return`:
the app-op check at
[AudioService.java:5977-5980](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/AudioService.java#L5977-L5980),
the Do Not Disturb ringer check at
[lines 5982-5986](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/AudioService.java#L5982-L5986),
and `volumeAdjustmentAllowedByDnd` at
[lines 6080-6093](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/AudioService.java#L6080-L6093).
That is why the shell printed no error.

`setStreamVolume` is where that app-op check runs;
for uid 2000,
`AppOpsManager.resolvePackageName` replaces the given package name with
`com.android.shell`
([AppOpsManager.java:9211-9215](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/core/java/android/app/AppOpsManager.java#L9211-L9215)),
and `OP_AUDIO_MEDIA_VOLUME` has default mode `ALLOWED`
([AppOpsManager.java:3196-3198](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/core/java/android/app/AppOpsManager.java#L3196-L3198)).
The `VOL_SET_STREAM_VOL` event with `oldIndex:15` is enqueued just before that name check
([AudioService.java:5451-5456](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/AudioService.java#L5451-L5456)).

### What the source does not explain

The source explains the printed line completely:
`would be ignored`,
`partial`,
`usage: 0`,
`exemption: 2` and the missing error all follow from
the code above,
and the visible `AudioHardening` check did not stop the call.
It does **not** show why this particular `--set` changed nothing:
with the default override and shell's privileged uid,
none of the Java guards read here predicts a silent no-op on a normal device.
Which later condition returned early was not measured on the phone,
and the state the device was in at 04:06 (the ringer mode,
a user restriction,
the exact value of the app-op mode for the shell package) is unknown.
That earlier `--set` worked and the later one did not is therefore still unexplained.
**Written by Claude.**

## Verification

Device under test:
a Pixel 6 on Android 17 (SDK 37),
on 2026-12-27,
from the lines the coordinating session recorded in `dumpsys audio`.
The commands were not re-run on that phone by this session.

A runnable harness for an emulator,
where `$ADB` is `adb -P <port> --one-device <emulator serial>` and the emulator was launched with
`-no-audio` and its own `HOME`:

```sh
# phone-volume-low.sh in this run's scratch folder; it reads back both readings
phone_is_silent() { [ "$(phone_volume)" = 0 ] && [ "$(phone_volume_told)" = 0 ]; }
phone_make_silent() {
  for press in $(seq 1 40); do phone_is_silent && return 0; $A shell input keyevent 25 > /dev/null; done
  phone_is_silent
}
# the reading functions, copied from the guard
phone_volume() { $A shell dumpsys audio | tr -d '\r' | sed -n '/^- STREAM_MUSIC:/,/^- STREAM_ALARM:/s/^ *streamVolume: *\([0-9][0-9]*\).*/\1/p' | head -n 1; }
phone_volume_told() { $A shell cmd media_session volume --stream 3 --get | tr -d '\r' | sed -n 's/.*volume is \([0-9]*\) in.*/\1/p' | head -n 1; }
# what this run tried around the guard, from volume 15
$ADB shell cmd media_session volume --stream 3 --set 0
$ADB shell cmd media_session volume --stream 3 --get
$ADB shell dumpsys audio | sed -n '/^- STREAM_MUSIC:/,/^- STREAM_ALARM:/p'
$ADB shell cmd audio set-volume 3 0
$ADB shell cmd audio adj-mute 3
$ADB shell input keyevent 25
```

Catalogs:

- Working according to the device record:
  a volume key press (`KEYCODE_VOLUME_DOWN`,
  keyevent 25) moved media volume from 15 to 14.
- Failing according to the device record:
  `cmd media_session volume --stream 3 --set 0` and the same with `15`
  changed nothing and printed no error.
- Not run here:
  the emulator cases (screen on and off,
  locked and unlocked,
  app in front and none),
  `cmd audio set-volume`,
  `cmd audio adj-mute`,
  and the guard from volume 15 in each state.

## Verified workarounds

- Read the volume back after every change:
  `cmd media_session volume --stream 3 --get` and `streamVolume` under `STREAM_MUSIC` in
  `dumpsys audio`.
  Tradeoff:
  the guard sets nothing silently;
  it only reports that a change landed.
- Use a volume key event (`input keyevent 25`) repeated until both readings say 0,
  as the copied guard does.
  Tradeoff:
  a key event changes the stream Android routes volume keys to,
  so a device with another stream in front can move that stream instead;
  the guard refuses when 40 presses end with either reading not 0.
  **Written by Claude** on the guard's reading,
  not measured on the emulator here.
- `cmd audio set-volume 3 0` and `cmd audio adj-mute 3` exist in the source
  (`AudioManagerShellCommand` cases `set-volume` and `adj-mute`,
  [lines 387-394](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/AudioManagerShellCommand.java#L387-L394)
  and [lines 453-462](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/AudioManagerShellCommand.java#L453-L462)).
  Tradeoff:
  they call `AudioManager.setStreamVolume` and `adjustStreamVolume` as well,
  so they are the same hardening path until measured;
  this run did not get to measure them.
- `cmd audio set-hardening throw` makes the hardening throw instead of returning silently,
  as the Android 17 page and the `set-hardening` help say.
  Tradeoff:
  an override is runtime state and resets on reboot;
  the device was left with its default override in the earlier record.

## What does not work

- Trusting the exit status or silence of `cmd media_session volume --set`.
  It exits 0 and prints nothing when the change does not land.
- Reading only one of the two readings.
  Both `streamVolume` and `--get` are needed before calling the stream silent.
- Calling `--set 0` from the shell and assuming the `AudioHardening` warning explains it:
  the `would be ignored` line is written for allowed calls too,
  and this one had `blocked == false`.

## What was not run

The emulator half was started and not finished;
**Written by Claude**.
Two rented Google Cloud machines were made and both were destroyed.
The first (`--needs-vm graphics-card`,
no `kvm`) installed Android SDK 37.2 and an AVD,
then refused to start the emulator with `x86_64 emulation currently requires hardware acceleration`
and no `/dev/kvm`.
The second was created with `--needs-vm kvm` and `--needs-vm graphics-card`,
and the run's wall clock ended before the setup completed;
no emulator booted.
The guard file
`phone-volume-low.sh`
was copied unchanged into this run's scratch folder and was not run on an emulator.
No serial number,
account or app of the person was used except the player.
The source links in this document were fetched from `android.googlesource.com` with `curl`;
they were not opened in `agent-browser`.

## Upstream filing decision

Not filed.
Constraint 1 is open:
the printed line and the missing error are Android's documented behavior,
while why this command stopped changing the volume is not established;
no draft is kept.
