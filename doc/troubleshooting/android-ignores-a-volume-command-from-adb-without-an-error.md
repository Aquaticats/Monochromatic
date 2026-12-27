# Android 17 ignores `cmd media_session volume --stream 3 --set` from adb without an error because the shell uid is paired with a package name that is not its own

Unapproved and non-final.
**Written by Claude** on 2026-12-27,
from the device lines the coordinating session recorded that day,
from the AOSP source of `android-17.0.0_r1`,
and from an emulator run on the same day.
No owner acceptance is cited.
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
On the emulator,
from volume 15,
the same command left both readings at 15 in every state tried.

## Root cause

The source trace covers `android17-release`
(head `94b4c163b7dfe5ce3607f7bb8456f9573f7de57d`,
tag `android-17.0.0_r1`) and `android17-qpr2-release`
(head `008444ab4b0b846a884dcbe6de97d8d5cd4e7451`,
tag `android-17.0.0_r2`).
The same message format is in both.

### The command reaches AudioService with the shell's uid

`cmd media_session volume` runs `MediaSessionService.onShellCommand`
([MediaSessionService.java:1641-1650](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/media/MediaSessionService.java#1641-1650)),
which makes a `MediaShellCommand` with the package name of the calling uid.
`MediaShellCommand.runVolume` calls `VolumeCtrl.run`
([MediaShellCommand.java:374-376](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/media/MediaShellCommand.java#374-376)),
and `VolumeCtrl` passes the Java package name of its own class as the
`callingPackage`
([VolumeCtrl.java:151-153](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/media/VolumeCtrl.java#151-153)):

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
([AudioService.java:5389-5395](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/AudioService.java#5389-5395)):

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
([IAudioManagerNative.aidl:34-42](https://android.googlesource.com/platform/frameworks/av/+/475269ec44acec82792be6b01fb8e16357d4d2c8/media/aidl/android/media/IAudioManagerNative.aidl#34-42)).

In `HardeningEnforcer.blockVolumeMethod`
([HardeningEnforcer.java:275-390](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/HardeningEnforcer.java#275-390)):

- `OP_CONTROL_AUDIO_PARTIAL` is noted first;
  denied gives `blockState = DENIED_IF_PARTIAL`
  ([lines 299-303](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/HardeningEnforcer.java#299-303)),
  and the message then says `level: partial`.
  The Android 17 page describes `partial` as no foreground service running.
  `DENIED_IF_FULL` says `level: full` (a foreground service without while-in-use ability).
- `isPrivileged(uid)` is true when the uid holds `MODIFY_AUDIO_SETTINGS_PRIVILEGED`,
  `MODIFY_AUDIO_ROUTING` or `MODIFY_PHONE_STATE`,
  or is below `AID_APP_START`
  ([lines 552-559](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/HardeningEnforcer.java#552-559)).
  Shell's uid 2000 is below `AID_APP_START`,
  so `exemption: 2` is `PRIVILEGED_APP`,
  and with the default hardening override the enforced level becomes `ALLOWED`.
- The volume path has no audio usage,
  so `usage` stays the constant `AUDIO_USAGE_UNKNOWN`,
  which is 0.
- `would be` is inserted only while `blocked` is false
  ([lines 372-378](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/HardeningEnforcer.java#372-378)):

```java
String msg = "AudioHardening volume control for api "
        + volumeMethod
        + (!blocked ? " would be " : " ")
        + "ignored for "
        + packageName + " (" + uid + "), "
        + "level: " + (isStrict ? "full" : "partial")
        + " usage: " + usage + " exemption: " + exemption;
```

  So the line records that this check on its own did not block the call;
  it returned `false` at [line 390](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/HardeningEnforcer.java#390)
  and AudioService went on.

The message is written to the `Hardening enforcement` EventLogger that `dumpsys audio` prints,
and as a warning,
for every volume hardening decision,
including allowed ones
([lines 379-390](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/HardeningEnforcer.java#379-390)).
It throws `IllegalStateException` only when the override is `HARDENING_THROW`.
The hardening is documented as Android 17 behavior;
the first commit that added it was not traced here.

### The app-op check that stopped the call

After the hardening check returns `false`,
`AudioService.setStreamVolume` asks the app-ops service for the stream's volume op
([AudioService.java:5977-5980](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/AudioService.java#5977-5980)):

```java
if (!checkNoteAppOp(
        STREAM_VOLUME_OPS[streamTypeAlias], uid, callingPackage, attributionTag)) {
    return;
}
```

`STREAM_VOLUME_OPS[3]` for `STREAM_MUSIC` is `AppOpsManager.OP_AUDIO_MEDIA_VOLUME`
([AudioService.java:827-839](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/AudioService.java#827-839)).
`checkNoteAppOp` returns `false` when `mAppOps.noteOp` is not `MODE_ALLOWED`
([AudioService.java:17491-17503](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/AudioService.java#17491-17503)):

```java
if (mAppOps.noteOp(op, uid, packageName, attributionTag, null)
        != AppOpsManager.MODE_ALLOWED) {
    return false;
}
```

The app-ops service rejects that uid and package pair in `validateOpRequest`
([AppOpsService.java:4771-4791](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/appop/AppOpsService.java#4771-4791)):

```java
if (!isIncomingPackageValid(packageName, UserHandle.getUserId(uid))) {
    Slog.w(TAG, methodName + ": error due to package: " + packageName
                    + " is invalid for " + uid);
    return null;
}
```

`isIncomingPackageValid` tests the package as given,
before any name resolution,
with `Binder.getCallingUid()` as the calling uid
([AppOpsService.java:4866-4886](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/appop/AppOpsService.java#4866-4886)).
The Binder thread still carries the `cmd` transaction's uid 2000,
so `isSpecialPackage(2000, "com.android.server.media")` is false:
`resolvePackageName(2000, ...)` returns `com.android.shell`
([AppOpsManager.java:9211-9215](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/core/java/android/app/AppOpsManager.java#9211-9215)),
`resolveNonAppUid("com.android.shell")` returns `INVALID_UID` because its cases are
`"shell"` and not `"com.android.shell"`
([AppOpsService.java:7632-7651](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/appop/AppOpsService.java#7632-7651)),
and calling uid 2000 is not `SYSTEM_UID`
([AppOpsService.java:4888-4892](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/appop/AppOpsService.java#4888-4892)).
No package named `com.android.server.media` exists,
so `isIncomingPackageValid` returns false and `noteOperation` returns
`MODE_IGNORED` or `MODE_ERRORED`,
not `MODE_ALLOWED`.
`AudioService.setStreamVolume` then returns without a word,
and `VolumeCtrl` has already returned;
`MediaShellCommand.onCommand` returns 0
([MediaShellCommand.java:85-106](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/media/MediaShellCommand.java#99-106)).

An earlier reading of this document said the app-op check passes because
`resolvePackageName` turns the name into `com.android.shell` and
`OP_AUDIO_MEDIA_VOLUME` defaults to `ALLOWED`.
That reading was wrong:
the validity check runs before resolution and rejects the name as given,
which the emulator log confirmed:
`W/AppOps ( 681): noteOperation: error due to package: com.android.server.media is invalid for 2000`
twice per command.

### What the source still does not explain

The phone's earlier `--set` that worked and its later `--set` that did not
are still unexplained.
The emulator image (build `CP41.260831.015`) ignored the command in every state,
so this is not an emulator-versus-phone difference.
What changed on the phone between the two dates,
or whether that earlier build checked the app op differently,
was not established.
**Written by Claude.**

## Verification

Device under test:
a Pixel 6 on Android 17 (SDK 37),
on 2026-12-27,
from the lines the coordinating session recorded in `dumpsys audio`.
The commands were not re-run on that phone by this session.
The phone's serial is not written here.

Emulator under test:
Android Emulator 37.3.10.0 (build `16970787`),
image `system-images;android-37.2;google_apis_playstore_ps16k;x86_64`,
guest `sdk_gphone16k_x86_64-user 17 CP41.260831.015 16516427 dev-keys`,
API 37,
one private AVD copy under this run's scratch folder,
headful on the host's Radeon RX 7600 through Xorg,
as its own systemd user unit,
with `-no-audio` and no window flag.
Its adb server ran on port `5123` with `--one-device <emulator serial>`,
every adb command named that port and serial,
and `adb emu avd path` answered the scratch AVD path before any other adb command.
Sound was read back after the emulator start and before the first test:
`pactl --format=json list sink-inputs` named three sink inputs
(programs `speech-dispatcher-dummy`,
`speech-dispatcher-espeak-ng`,
`Music Player`,
with process numbers `1236877`,
`1236523` and none);
none belonged to the emulator's process or its child.
The emulator never connected to a sound device.

### The command and the app op on the emulator

From volume 15 in every state below,
`cmd media_session volume --stream 3 --set 0` printed only:

```text
[V] will control stream=3 (STREAM_MUSIC)
[V] will set volume to index=0
[V] Connecting to AudioService
```

It exited 0 and left both readings at 15.
At that moment:

- `cmd appops query-op AUDIO_MEDIA_VOLUME ignore` printed nothing and exited 0.
- `cmd appops get com.android.shell AUDIO_MEDIA_VOLUME` printed
  `AUDIO_MEDIA_VOLUME: allow`.
- `cmd appops get com.android.server.media AUDIO_MEDIA_VOLUME` printed
  `Error: No UID for com.android.server.media in user 0`.
- logcat at tags `AppOps`,
  `AudioService` and `AudioSvc.Hardening` showed
  two `W/AppOps` lines
  `noteOperation: error due to package: com.android.server.media is invalid for 2000`,
  one `W/AudioSvc.Hardening` line
  `AudioHardening volume control for api 100 would be ignored for com.android.server.media (2000), level: partial usage: 0 exemption: 2`,
  and no `AudioService` line.
- `dumpsys audio` also showed
  `setStreamVolume(stream:STREAM_MUSIC index:0 flags:0x0 oldIndex:15) from com.android.server.media`.
- Both `cmd audio set-volume 3 0` and `cmd audio adj-mute 3` exist on the image
  and showed `from android` in `dumpsys audio`.

The first AppOps warning comes from the `OP_CONTROL_AUDIO_PARTIAL` probe in
`HardeningEnforcer`,
which is why the hardening line says `level: partial`.
The second AppOps warning comes from `checkNoteAppOp(OP_AUDIO_MEDIA_VOLUME)`
in `AudioService.setStreamVolume`,
which then returns silently.
**Written by Claude** on the attribution of the two warnings.

### The state matrix in words

Each state started at volume 15,
with both readings 15,
and each method started from 15 again.
The emulator's scratch folder holds the table and raw logs
(`keep/emulator-table.md` and `keep/logs/matrix.tsv`).

The states were:
screen on unlocked with the launcher in front and no playback;
screen on unlocked with the Settings screen in front and no playback;
screen on unlocked with the stock music preview activity playing a silent file;
screen on unlocked at the launcher with that playback continuing;
screen off with no playback;
screen off with that playback continuing;
screen on locked with a PIN keyguard and no playback;
screen on locked with that playback continuing.

For every one of those eight states:

- `cmd media_session volume --stream 3 --set 0` changed nothing:
  both readings stayed 15,
  and the `AppOps` and `AudioSvc.Hardening` logcat lines above appeared.
- `cmd audio set-volume 3 0` changed both readings from 15 to 0 and exited 0.
- `cmd audio adj-mute 3` changed both readings from 15 to 0,
  left `Muted: true`,
  and exited 0.

`input keyevent 25` repeated until both readings say 0 worked in seven states.
It took 17 presses (launcher,
no playback),
18 (Settings in front,
no playback),
15 (launcher,
playback),
18 (player in front,
playback),
15 (screen off,
playback),
16 (locked,
no playback),
and 15 (locked,
playback).
It failed only with the screen off and no playback:
after 40 presses both readings were still 15.
In that state `dumpsys audio` showed the SystemUI volume-key dispatch as
`adjustSuggestedStreamVolume(sugg:USE_DEFAULT_STREAM_TYPE dir:ADJUST_LOWER flags:0x1011)`,
but neither `STREAM_MUSIC` (15) nor `STREAM_RING` (5) changed.

The guard file
`phone-volume-low.sh`
was copied unchanged into the scratch folder,
with `A` set to this run's adb command.
`phone_make_silent` ended at 0 with both readings 0 in seven of the eight states:
launcher with no playback,
Settings in front with no playback,
music playing in front,
launcher with music playing,
screen off with music playing,
locked with no playback,
and locked with music playing.
It ended with `phone_make_silent` returning 1 and `phone_is_silent` returning 1
only with the screen off and no playback,
where both readings stayed 15.
In every state the guard's answer matched both readings:
it never reported 0 while either reading was not 0.

### Harness

The guard functions are the file's own:

```sh
# phone-volume-low.sh in this run's scratch folder; it reads back both readings
phone_is_silent() { [ "$(phone_volume)" = 0 ] && [ "$(phone_volume_told)" = 0 ]; }
phone_make_silent() {
  for press in $(seq 1 40); do phone_is_silent && return 0; $A shell input keyevent 25 > /dev/null; done
  phone_is_silent
}
phone_volume() { $A shell dumpsys audio | tr -d '\r' | sed -n '/^- STREAM_MUSIC:/,/^- STREAM_ALARM:/s/^ *streamVolume: *\([0-9][0-9]*\).*/\1/p' | head -n 1; }
phone_volume_told() { $A shell cmd media_session volume --stream 3 --get | tr -d '\r' | sed -n 's/.*volume is \([0-9]*\) in.*/\1/p' | head -n 1; }
```

With `$ADB` being `adb -P <port> -s <emulator serial>`
and `$A` the same command string,
one state is run as:

```sh
# from volume 15, with the state set and its screen/keyguard/focus read back
$ADB shell cmd media_session volume --stream 3 --set 0
$ADB logcat -d -v brief | grep -E 'AppOps|AudioService|AudioSvc|Hardening'
$ADB shell cmd appops query-op AUDIO_MEDIA_VOLUME ignore
$ADB shell cmd appops get com.android.shell AUDIO_MEDIA_VOLUME
$ADB shell cmd appops get com.android.server.media AUDIO_MEDIA_VOLUME
$ADB shell cmd audio set-volume 3 0
$ADB shell cmd audio adj-mute 3
$A shell cmd audio set-volume 3 15   # reset to 15, read back
$A shell input keyevent 25             # repeated until both readings are 0
# then, after resetting to 15:
bash -c 'source ./phone-volume-low.sh; phone_make_silent; echo make=$?; phone_is_silent; echo is=$?'
```

Catalogs:

- Works on the emulator in all eight states:
  `cmd audio set-volume 3 0` and `cmd audio adj-mute 3`.
- Works in seven states,
  refuses with the screen off and no playback:
  `input keyevent 25` repeated,
  and the guard built on it.
- Fails in all eight states:
  `cmd media_session volume --stream 3 --set 0`,
  silently,
  with exit 0.
- Fails on the phone according to the device record:
  `cmd media_session volume --stream 3 --set 0` and `--set 15`.
- The guard was not run on the phone.

## Verified workarounds

What the player's [release runbook](../runbook/release-the-music-player.md) does since then:
`cmd audio set-volume 3 0` first,
the volume key when that is not enough,
and both readings before anything plays;
no reading counts as not silent.

- Read the volume back after every change:
  `cmd media_session volume --stream 3 --get` and `streamVolume` under `STREAM_MUSIC` in
  `dumpsys audio`.
  Tradeoff:
  the guard sets nothing silently;
  it only reports that a change landed.
- `cmd audio set-volume 3 0` and `cmd audio adj-mute 3` on the emulator.
  Both landed in every state from 15 to 0 on both readings,
  and `adj-mute` left `Muted: true`.
  Their source is `AudioManagerShellCommand` cases `set-volume` and `adj-mute`
  ([lines 387-394](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/AudioManagerShellCommand.java#387-394)
  and [lines 453-462](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/AudioManagerShellCommand.java#453-462)).
  Tradeoff:
  they were tried on this emulator image only,
  not on the phone,
  and they need adb;
  read back both values as always.
- `input keyevent 25` repeated until both readings say 0,
  as the copied guard does.
  Tradeoff:
  it moved media volume in seven states on the emulator and refused in the eighth,
  with the screen off and nothing playing;
  the guard returns 1 there instead of reporting success.
- `cmd audio set-hardening throw` makes the hardening check throw instead of
  returning silently,
  as the Android 17 page and the `set-hardening` help say
  ([AudioManagerShellCommand.java:517-550](https://android.googlesource.com/platform/frameworks/base/+/94b4c163b7dfe5ce3607f7bb8456f9573f7de57d/services/core/java/com/android/server/audio/AudioManagerShellCommand.java#517-550)).
  Tradeoff:
  on this source the call is blocked earlier by the app-op check and never reaches
  the hardening throw,
  so this was not measured as an error channel;
  an override is runtime state and resets on reboot.

## What does not work

- `cmd media_session volume --stream 3 --set` on the phone and on the emulator image:
  it exits 0 and prints no error while changing nothing.
- Trusting the exit status or silence of that command.
- Reading only one of the two readings.
  Both `streamVolume` and `--get` are needed before calling the stream silent.
- Assuming the `AudioHardening` warning explains the no-op:
  the `would be ignored` line is written for allowed calls too,
  and this one had `blocked == false`.
- The earlier reading that `resolvePackageName` makes the app-op check pass:
  the validity check rejects `com.android.server.media` for uid 2000 first,
  as the two `W/AppOps` lines show.

## What was not shown

- The phone's earlier `--set` that worked is still unexplained;
  no phone was touched in this run.
- The emulator did not differ from the phone on the set command:
  both ignored it.
- The reason the volume key left `STREAM_MUSIC` at 15 with the screen off and
  no playback was not traced.
- `cmd audio set-hardening throw` and `disable` were not run on the emulator.
- "Music playing" was a stock music preview activity playing a 300-second silent
  file on the emulator,
  with playback checked in `dumpsys audio` player events under the lock screen and
  after Home.
  No sound was produced by the emulator (`-no-audio`).
- Every source link in this document was opened in `agent-browser` at the line range
  it names.

## Upstream filing decision

Not filed.
No draft is kept.
Constraint 1 holds:
the shell command passes a package name that belongs to no uid 2000 package,
and its own app-op check then drops the call with exit 0.
Constraint 2 likely holds:
the command could pass the shell's package name,
or the check could resolve it first.
Constraints 3 to 5 were not checked,
and constraint 6 has no prototype.
Any future filing is the poster's decision and carries the usual risk to the poster.
