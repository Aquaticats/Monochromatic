---
name: android-emulator
description: >-
  Android emulator or AVD work. Use before launching, scripting or briefing an agent
  to use the Android emulator (device passes, screenshots, gfxinfo, adb on an emulator).
  Loading it is a required step before the first launch. Headless launches are banned.
---

# Android emulator

## Launch

EMW:
Android emulators run headful on the host GPU as their own systemd user unit;
never `-no-window`,
`xvfb-run`,
or a container (headless launches crashed and hung).
Launch fails:
stop and report.

EMN:
Each run has its own AVD copy,
named after its job,
its own unit,
`HOME`,
adb port and console port.
Take ports nobody listens on (`ss --listening --tcp --numeric`).

EMK:
Use a console port above 5585 and start the emulator with `ANDROID_ADB_SERVER_PORT=<your adb port>`:
every adb server on the machine connects to 5554 through 5585,
each raising its own dialog there.

EM1:
Start an emulator run's adb server first,
as `adb -P <port> --one-device <emulator serial> start-server`:
a server without it claims every USB phone on the machine.

The launch form is the section "Working agent launch:
headful,
host GPU,
no container" of
[the document on emulator crashes](../../../doc/troubleshooting/android-emulator-37-software-renderer-sigsegv.md).
Copy the command from there:
it holds the unit's limits,
the display environment,
`-gpu host`,
and the `HOME`,
`ANDROID_USER_HOME` and `ANDROID_AVD_HOME` a copy needs.

## Prove it is yours

EMY:
After every launch,
before any other `adb` command,
`adb emu avd path` must answer a path in your own scratch folder.
Anything else:
end the script,
touch nothing.

Several runs have an emulator open at once,
and a serial says only which port answers.
On taken ports a second emulator starts without an error about them,
its unit stays active for minutes,
and the serial you typed answers from the other run's emulator.
On 2026-12-25 a script went on like that
and wiped the other run's app data again and again.
`emu avd name` proves nothing:
a copy keeps the name of its source.

EMJ:
After boot,
look at your emulator's screen:
another adb server's dialog can wait there while your own adb says `device`.

## Use

EMP:
Drive a private copy of the owned AVD,
never the owned AVD itself,
with captures of invented libraries only (no private names or status bars).

EMA:
Always allow USB debugging on an emulator:
accept the authorization dialog with always allow from this computer ticked,
and never ask the user to approve it.

EAS:
Start an app on an emulator with `am start -n <package>/<activity>`;
`am start -N` turns native debugging on and ART compiles with debug info,
keeping one core busy.

`-N` fills the main thread with `libart.so` optimizing-compiler samples and minor faults;
see [the record](../../../doc/troubleshooting/android-emulator-am-start-native-debugging-keeps-art-compiling.md).

EMS:
Never run `wm density` or `wm size` on an emulator;
change display size through Settings,
record settings before the pass,
and restore them after.

EMD:
Shut an emulator down gracefully:
`sync`,
wait 8 seconds,
`sync`,
then `adb emu kill`;
never kill the unit while the guest writes.

## What the owned emulator cannot show

Tried,
and not worth trying again on this image:

- Headphones pulled out:
  the guest has no headphone switch,
  and the shell may not send `AUDIO_BECOMING_NOISY`
  ([audit](../../../doc/audit/music-player-android-calls-headphones-and-cards-2026-12-24.md),
  "Not shown by this run").
- Anything that needs root,
  such as remounting a card read-only
  ([audit](../../../doc/audit/music-player-android-folders-that-refuse-or-hang-and-the-mended-faults-2026-12-24.md)).

Cover these with a unit test,
and say in the report that the emulator did not show them.

## Briefs

EMB:
A brief for an agent that uses an emulator names this skill,
the headful rule and the check of `adb emu avd path`;
it never permits `-no-window`.
