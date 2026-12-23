# Android: `svc power stayon false` after a test turns off the "Stay awake" that the phone's owner had chosen

## Symptom

A phone with the developer option **Stay awake** switched on goes to sleep while it is connected to the computer.
The option is off again,
and nobody switched it off in Settings.
Seen on the owner's Pixel 6 (Android 17) on 2026-12-23,
who took it for a limitation or a bug of the option.

## Root cause

Tests on the phone kept its screen on with `svc power stayon true` and "reverted" with `svc power stayon false`.
That command knows no earlier value.
[`false` stands for 0](https://github.com/aosp-mirror/platform_frameworks_base/blob/1cdfff555f4a21f71ccc978290e2e212e2f8b168/cmds/svc/src/com/android/commands/svc/PowerCommand.java#L72-L73):

```java
// cmds/svc/src/com/android/commands/svc/PowerCommand.java
else if ("false".equals(args[2])) {
    val = 0;
```

The system service then [writes it into the setting](https://github.com/aosp-mirror/platform_frameworks_base/blob/1cdfff555f4a21f71ccc978290e2e212e2f8b168/services/core/java/com/android/server/power/PowerManagerService.java#L4098-L4101) that the developer option uses:

```java
// services/core/java/com/android/server/power/PowerManagerService.java
void setStayOnSettingInternal(int val) {
    Settings.Global.putInt(mContext.getContentResolver(),
            Settings.Global.STAY_ON_WHILE_PLUGGED_IN, val);
}
```

`doc/handover/kopia-pcloud-android.md` records such a revert on the phone.
`doc/audit/music-player-release-build-measurements-2026-10-15.md` records the same slip on a copy of an emulator:
the recorded value was written back,
and `svc power stayon false` ran after it.

Who wrote the setting last stands in `dumpsys settings`.
`svc` leaves `pkg:android`,
because the system service writes for it,
and `settings put` from adb leaves `pkg:com.android.shell`.
On the phone the entry read `pkg:android value:0`.

The setting is a sum of kinds of power:
1 for a wall charger,
2 for USB,
4 for wireless,
8 for a dock.
The phone calls this computer's port a wall charger (`AC powered: true`,
`mPlugType=1`),
so `svc power stayon usb` would not keep it awake here.

## Verification

On the phone,
Android 17 (API 37),
build 2026113001.
The source is AOSP's mirror at `1cdfff555f4a` of 2025-03-27,
which is older than the phone's system.

Works:

- `settings put global stay_on_while_plugged_in 15`:
  `dumpsys power` answers `mStayOn=true`,
  also with the battery full and no longer charging.
- The screen timeout was set to 15 seconds for one minute and the phone left alone:
  `mWakefulness=Awake` after 20,
  40 and 60 seconds.

Fails:

- With the setting at 0,
  `dumpsys power` answered `mStayOn=false`,
  and the phone had last gone to sleep with `mLastSleepReason=timeout`.

```sh
# run from anywhere; <serial> is the phone
adb -s <serial> shell 'dumpsys settings | grep name:stay_on_while_plugged_in; dumpsys power | grep -E "mStayOn=|mPlugType="'
```

## Verified workarounds

- The owner wants the phone to stay awake while adb is connected (2026-12-23).
  Leave the setting at 15 on the owner's phone.
  Tradeoff:
  Android knows kinds of power and not adb,
  so the phone also stays awake on a wall charger.
- A test that needs another value reads it first and writes that same value back,
  also when the test fails:

  ```sh
  # run in the phone's shell
  old=$(settings get global stay_on_while_plugged_in)
  trap 'settings put global stay_on_while_plugged_in "$old"' EXIT
  ```

## What does not work

- `svc power stayon false` as a revert:
  it switches the option off.
- `svc power stayon usb` for "only at the computer":
  this computer's port counts as a wall charger.
- Any value,
  while [an administrator app enforces a longest screen timeout](https://github.com/aosp-mirror/platform_frameworks_base/blob/1cdfff555f4a21f71ccc978290e2e212e2f8b168/services/core/java/com/android/server/power/PowerManagerService.java#L2740-L2745):
  the system service then ignores the setting.
  The phone has none.
- The setting does not stop the power button,
  which still puts the phone to sleep.

## Upstream filing decision

Nothing to file.
The command does what its help says ("Set the 'keep awake while plugged in' setting");
the mistake was to take it for a revert.
