# The priority of the sound thread in a Windows guest, 2026-12-26

This is **written by Claude**.
Unapproved and non-final.
Tried with the cross-built Windows binaries described below.
The player and the guest scripts are in the scratch folder,
not in this repository.

## The machine and the guest

This is **written by Claude**.
A Windows desktop guest named `mp-sound-priority-win-1` from the plain `windows-desktop` libvirt template,
4 vCPUs and 4 GiB,
with `audiodev none` so nothing was heard outside the guest.
Two QEMU USB audio cards were attached through QMP:
`usbaudio0` on USB port 2.1 and `usbaudio1` on USB port 2.2,
both on `audiodev audio1`.
The music was one invented 440 Hz WAV in `C:\Music`.
The player was started into the logged-on desktop session through `WTSQueryUserToken` and `CreateProcessAsUserW`,
because `mvm exec` runs as `SYSTEM` in session 0.
Every run used `--start-playing C:\Music` with `RUST_LOG=info`.

Windows' registry gives the MMCSS `Pro Audio` task scheduling category `High` and priority `1`,
and the `Audio` task category `Medium` and priority `6`.
The probe opened each thread with `OpenThread`,
read its name with `GetThreadDescription`,
read its relative priority with `GetThreadPriority`,
and read `BasePriority`,
`CurrentPriority` and `PriorityLevel` from `Get-Process ... Threads`.
The thread named `cpal_wasapi_out` is the cpal WASAPI output callback thread.

## The binaries

This is **written by Claude**.
The Windows executables were built on rented Google Cloud machines
(`n2-standard-16`,
16 vCPUs and 64 GiB,
spot) with `x86_64-pc-windows-gnullvm` and llvm-mingw 20261215 ucrt,
following the working cross-build from
[why Windows refuses to eject a stick being measured](../../doc/audit/music-player-desktop-app-why-windows-refuses-to-eject-a-stick-being-measured-2026-12-26.md).

- Before:
  commit `33df5585537`,
  sha256 `3c3d1f422106a0f198f6dd40af2f3a345ab09dce599ff2a99bfd8f1300882ec3`.
- After the first change:
  commit `b60aae3989b`,
  sha256 `15ce19b082928063748f05e77c90f158613b380c4855b259e4ad615eed37d6a5`.
- Final,
  after the simplification:
  commit `ed06a9f96b6`,
  sha256 `0716d2b2aa3dfc52f79dd521ea63d0dd847d4b14295e4115547d15fce2967ed5`.

The simplification changed only the exported helper and the cfg lines,
not the MMCSS call or the callback thread.

## Before and after on a playing song

This is **written by Claude**.
One captured thread snapshot per binary while the 30 second tone played:

- Before,
  `cpal_wasapi_out` thread tid 1904:
  `BasePriority` 8,
  `CurrentPriority` 9,
  relative priority 0,
  `PriorityLevel` 0.
  Every other named thread had base 8 and current 8 to 10;
  the measuring,
  read-ahead and notification threads were unchanged.
- After (`b60aae3989b`),
  `cpal_wasapi_out` thread tid 8348:
  `BasePriority` 24,
  `CurrentPriority` 24,
  relative priority 15,
  `PriorityLevel` 15.
  Every other named thread still had base 8 and current 8 to 10,
  the same values as before.
- Final (`ed06a9f96b6`),
  `cpal_wasapi_out` thread tid 3472:
  `BasePriority` 24,
  `CurrentPriority` 24,
  relative priority 15,
  `PriorityLevel` 15.

The 24 base and current priority is the MMCSS `Pro Audio` High category priority range
(23 to 26),
not the ordinary base 8.
Neither the after log nor the final log had a refusal line
(`refused the sound thread`) or a priority-task warning.

## A new default and a pulled output

This is **written by Claude**.
With `b60aae3989b` playing on endpoint `{0.0.0.00000000}.{88E7581B-132A-4280-AE60-DE54D7ACA611}` (`usbaudio1`):

- Changing the default render endpoint to `{0.0.0.00000000}.{29914E68-35C3-458C-B20C-24AFC997EFEA}` (`usbaudio0`)
  logged `what became of the sound output note=1 pulled=false` at 18:51:59.729540
  and `the sound output opens on this device` on the new endpoint at 18:52:00.793319.
  The new `cpal_wasapi_out` thread tid 4444 had base 24,
  current 24,
  relative priority 15 and level 15.
- Detaching the playing `usbaudio0` with QMP `device_del usbaudio0`
  logged `what became of the sound output note=1 pulled=true` at 18:52:19.005510
  and reopened on `usbaudio1` at 18:52:20.068227.
  The new `cpal_wasapi_out` thread tid 7728 had base 24,
  current 24,
  relative priority 15 and level 15.

The final binary repeated both paths:

- Setting the default from the re-added `usbaudio0` endpoint
  `{0.0.0.00000000}.{C25FBDC1-C0EA-441E-9E40-A97A8A91722E}` to `usbaudio1`
  logged `note=1 pulled=false` at 19:01:35.491897
  and reopened on `usbaudio1` at 19:01:36.556442.
  The new thread tid 816 had base 24 and current 24.
- Detaching `usbaudio1` with QMP `device_del usbaudio1` logged `note=1 pulled=true` at 19:01:47.898461
  and reopened on the remaining `usbaudio0` endpoint at 19:01:48.991636.
  The new thread tid 1564 had base 24 and current 24.
- Neither final log had a refusal line or a priority-task warning.

## The refusal rule and checks

This is **written by Claude**.
The refusal text is built by `refusal_line` in `package/music-player/desktop-app/src/sound_output_thread_priority.rs`,
and `ask_once_on_this_thread` matches the Windows answer,
keeping the task handle on `Ok` and logging that one line on `Err`.
The unit test `a_refusal_leaves_one_line_that_names_the_code_and_normal_priority`
in `sound_output_thread_priority_tests.rs` checks one line for HRESULT `0x80070005`,
the code in the line,
and the words `normal priority`.

Checks run on the final commit `ed06a9f96b6` on a rented Ubuntu 24.04 machine:

- `pants --no-pantsd export-codegen //package/music-player/desktop-app:lint.clippy` passed,
  with only the existing `cargo-shadow` warning about a missing delegated cgroup.
- The full Linux unit-test target was not run in this job:
  `export-codegen` does not execute the `run_shell_command` target `//package/music-player/desktop-app:test`,
  and Pants reported no codegen files matched for it.
  The Windows test workflow was left to the landing session.

Machines and guest made and destroyed in this work:

- Google Cloud `mvm-mp-sound-priority-build-e44a2a9eb` (destroyed),
- Google Cloud `mvm-mp-sound-priority-final-e54f95e2d` (destroyed),
- local libvirt guest `mp-sound-priority-win-1` (destroyed,
  `virsh --connect qemu:///session list --all` empty).
