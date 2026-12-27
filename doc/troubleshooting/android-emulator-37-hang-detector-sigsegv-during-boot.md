# Android Emulator 37.3.10 headful launch ends in SIGSEGV from its own hang detector before the guest boots

## Symptom

On 2026-12-24 the working form of [the headful agent launch](android-emulator-37-software-renderer-sigsegv.md) never reached `sys.boot_completed=1`.
The launch was an own `systemd-run --user` service with `MemoryMax=12G`,
`-gpu host`,
`-memory 4096 -cores 4`,
`-no-audio`,
a private copy of the Pixel 9 Pro Fold AVD,
and a 64 MiB vfat image as `-sdcard`.
`adb` showed `device offline`,
then no device.

```text
# journalctl --user --unit=<emulator unit>
01:25:55 ERROR | detected a hanging thread 'QEMU2 main loop'. No response for 15001 ms
01:25:55 ERROR | detected a hanging thread 'QEMU2 CPU0 thread'. No response for 15001 ms
01:26:10 ERROR | detected a hanging thread 'QEMU2 main loop'. No response for 15000 ms
01:26:49 <unit>: Main process exited, code=dumped, status=11/SEGV
```

The unit ran under two minutes,
and its memory peak was about 1 GiB,
far below its limit.

## Another launch on 2026-12-26

An own systemd user unit launched Android Emulator 37.3.10 (build 16970787)
headful with `-gpu host`,
`-memory 4096 -cores 4` and a private Pixel 9 Pro Fold AVD copy;
`adb` never showed the device.
The journal said `ERROR | detected a hanging thread 'QEMU2 main loop'. No response for 15000 ms`
and `ERROR | detected a hanging thread 'QEMU2 CPU0 thread'. No response for 15000 ms`,
then `uniffi-closed-emulator.service: Main process exited, code=dumped, status=11/SEGV`.
The stack trace named `android::crashreport::CrashReporter::GenerateDumpAndDie` in `libandroid-webrtc.so`.

## Root cause

The emulator ended itself.
The crashing thread in `coredumpctl info` is the hang detector's worker:

```text
# coredumpctl info <pid>, Signal: 11 (SEGV)
android::crashreport::CrashReporter::GenerateDumpAndDie (libandroid-webrtc.so)
android::crashreport::HangDetector::LooperWatcher::process (libandroid-webrtc.so)
android::crashreport::HangDetector::workerThread (libandroid-webrtc.so)
```

Why the guest's threads stopped answering is not established.
The host was loaded at that moment:
a one-minute load average near 50,
two other agents' virtual machines of several GiB each,
and this run's own debug build of the app (`CPUQuota=500%`) beside the boot.
A stall of the emulator under that load is the candidate;
no control launch on the same host without it was made.
The emulator's source was not read.

## Verification

The emulator was `Pkg.Revision=37.3.10`,
`Pkg.BuildId=16970787`,
with system image `android-37.2` on an AMD Radeon RX 7600.
There was one launch and one failure,
not repeated:
the launch brief and the `android-emulator` skill both say to stop when a launch fails.

The crash leaves a report in `/tmp/android-user/emu-crash-37.3.10.db`,
so a later headful launch may wait on a consent dialog,
as recorded under "Separate incident:
crash consent dialog blocks the next headful launch" of the linked document.

## Verified workarounds

A second launch 7 minutes later,
the same evening,
booted in 103 s.
The first launch failed under load,
and the next one worked.
The unit had no CPU quota and default weights both times.
What differed:

- Nothing else of the run was started until `sys.boot_completed` was 1:
  no Gradle,
  no linter.
- About 8 GiB of memory were available at the launch.
  The one-minute load average was no lower,
  about 53 at the launch and 65 at boot.
- `ANDROID_EMU_CRASH_REPORTING_DATABASE` pointed at a folder of the run,
  as [the crash-consent record](android-emulator-crash-consent-dialog-blocks-a-launch.md) says,
  so the first crash raised no dialog.

With the same AVD,
flags,
image and card,
one failure and one success show no cause.
The tradeoff is time:
a build has to end before the launch.

## What does not work

Nothing else was tried.

## Upstream filing decision

Nothing to file.
One failure on a loaded host,
with no reproduction,
source trace or prototype,
meets none of the filing conditions,
and no upstream search was made.
