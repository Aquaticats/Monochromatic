# The emulator's crash-consent dialog blocks every later launch of the same AVD copy

## Symptom

On 2026-12-03 an emulator launch of the private AVD copy `Pixel9ProFold_GalleryCaptures` never came up. The unit was
active, `qemu-system-x86_64` was running, the display environment was set and the guest's unit logged its requirements
check, and then:

```text
Dec 03 10:35:30 emulator[964964]: INFO         | Showing crashdialog to get consent.
Dec 03 10:35:30 emulator[964964]: Vulkan emulation initialized
```

After that line nothing: no console port, no adb port, and `adb devices` on the run's own server listed no device. The
run's server had been started correctly and its `devices` answer stayed empty for the whole bound.

The same copy had booted and captured 15 minutes earlier from the same command, so the launch form was not what changed.

## What the launch did

```bash
systemd-run --user --unit=readme-gallery-fold-emulator-964890 --collect --slice=agent-work.slice \
  --property=MemoryMax=12G --expand-environment=no \
  --setenv=DISPLAY=:0 --setenv=WAYLAND_DISPLAY=wayland-1 --setenv=XDG_RUNTIME_DIR=/run/user/1000 \
  --setenv=DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/1000/bus \
  --setenv=HOME=<scratch>/home-fold --setenv=ANDROID_USER_HOME=<scratch>/home-fold/.android \
  --setenv=ANDROID_AVD_HOME=<scratch>/avd --setenv=ANDROID_HOME=/home/user/Android/Sdk \
  --setenv=ANDROID_ADB_SERVER_PORT=<free port> \
  /home/user/Android/Sdk/emulator/emulator -avd Pixel9ProFold_GalleryCaptures -ports 35071,35072 \
  -no-snapshot -no-audio -no-boot-anim -gpu host -camera-back none -camera-front none \
  -memory 4096 -cores 4 -no-metrics
```

`-no-metrics` is passed and does not stop the dialog: the incident of 2026-10-18 recorded the same thing
(`doc/troubleshooting/android-emulator-37-software-renderer-sigsegv.md`, "Separate incident: crash consent dialog blocks
the next headful launch").

## What was found

- The emulator keeps its crash reports in `/tmp/android-user/emu-crash-<version>.db`, not under the run's private
  `HOME`: the copy's `HOME` held no `.db` file, and `/tmp/android-user/emu-crash-37.2.13.db` existed with a `completed`
  report from 05:00 the same day and empty `new` and `pending` folders.
- The dialog is a window on the owner's desktop. An agent cannot answer it, and the launch never reaches the point
  where its console port answers `adb emu kill`: the kill exits 1 with
  `error: could not connect to TCP port 35071: Connection refused`.
- Stopping the run's own unit is the only way out (`systemctl --user --no-ask-password stop <unit>`), and it leaves the
  unit's state as `inactive`.
- A second launch of the same copy, minutes later, printed the same line: this is not a one-off.

## What is not established

- Whether removing that database or answering the dialog once stops the prompt. The database is not the run's to
  delete: it holds the machine's crash evidence, and the 2026-10-18 record left the same two questions open.
- Which earlier event created the report the dialog asks about. The copy was shut down with `adb emu kill` twice that
  evening, and the emulator then recorded the shutdown as a crash; that is a guess, not a measurement.

## What a run does about it

A capture run cannot answer the dialog, so it reports the blocker and stops: the four launches of 2026-12-03 each
burned their whole boot bound and were ended by hand, three of them stopped by their own unit name after
`adb emu kill` could not reach the console. Clearing the dialog once on the owner's desktop is the prerequisite for the
next attempt, and this record says so rather than leaving the next round to rediscover it.
