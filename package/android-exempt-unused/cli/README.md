# @monochromatic-dev/android-exempt-unused-cli

> **Quiet** since 2026-12-26.
> It works and stays in the workspace,
> but nobody starts work on it unasked.
> What a shared change breaks in it is repaired.
> [What quiet means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#quiet).

Interactive CLI to exempt (and un-exempt) third-party Android apps from permission auto-revoke,
over adb.

Android revokes permissions from apps you have not used for a while.
This tool sets each app's `AUTO_REVOKE_PERMISSIONS_IF_UNUSED` appops mode so chosen apps keep their permissions.

## What it does

The recordings type `android-exempt-unused`,
the command the package's `bin` entry provides once the package is built and linked.
From this repository the same program runs with `pants --no-pantsd export-codegen //package/android-exempt-unused/cli:run`.

The recordings use a labelled stand-in `adb`,
which the scenario's `.bashrc` puts first on `PATH` before the first prompt,
and it returns invented devices and apps;
its answers are sample data.
They set `ACCESSIBLE=1` so progress lines print as static text instead of animating.

Exempt and revert apps in one selection:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/android-exempt-unused/cli/asset/readme/exempt-and-revert.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/exempt-and-revert-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/exempt-and-revert-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/exempt-and-revert-still-light.svg">
<img src="asset/readme/exempt-and-revert-animated-light.svg" width="1024" height="684" alt="Terminal recording: android-exempt-unused lists four invented apps on one device, checks com.invented.maps, unchecks the pre-checked com.invented.notes, shows pending changes that exempt maps and revert notes, applies them, and adb shows maps exempted afterwards.">
</picture>
</a>

When more than one device is connected,
pick the device:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/android-exempt-unused/cli/asset/readme/choose-device.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/choose-device-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/choose-device-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/choose-device-still-light.svg">
<img src="asset/readme/choose-device-animated-light.svg" width="1024" height="530" alt="Terminal recording: android-exempt-unused shows two invented devices, asks which device to use, highlights and confirms emulator-5556, loads its two apps with one pre-checked as currently exempted, and reports no changes when the selection stays the same.">
</picture>
</a>

Each picture opens the recording in a player where you can pause,
seek and copy the text.

**Known issue**:
tagged `[info]` log lines go to standard output,
and in an interactive run they print after the prompt frame;
in the device picker recording the line and the logger file sink notice of issue 7174 both land after the picker frame,
and the next redraw leaves a second copy of the picker options and footer
([issue 7234](https://github.com/Aquaticats/Monochromatic/issues/7234)).

**Known issue**:
a run in a folder with no `node_modules` in it or above it prints a `logger file sink:` notice,
the same internal notice other commands built on the shared logger show,
and nothing is wrong when you see it;
in an interactive run it can land inside a prompt while that prompt redraws,
and the recordings run in the invented home folder and show the notice
([issue 7174](https://github.com/Aquaticats/Monochromatic/issues/7174)).

## What it replaces

The one-shot bash original exempts every third-party app at once:

```bash
adb shell 'for p in $(pm list packages -3 | sed "s/package://"); do cmd appops set $p AUTO_REVOKE_PERMISSIONS_IF_UNUSED ignore; done'
```

This CLI turns that into a reviewable,
two-way operation.

## How it works

The multiselect is a live mirror of device state,
not a blank checklist:

- Every third-party app is listed.
- Apps already exempted are pre-checked and hinted `currently exempted`.
- You edit the checkboxes,
   then confirm.
- The tool diffs your selection against the device and applies both directions:
  newly checked apps are exempted (`ignore`);
   unchecked apps that were exempted are reverted to default (auto-revoke re-enabled).

There is no separate exempt-vs-revert mode:
the checkbox state is the intent.

## Prerequisites

- `adb` on `PATH` (Android platform-tools).
- A device (or emulator) with USB debugging enabled and authorized;
   confirm with `adb devices`.

When more than one device is connected,
the CLI prompts you to pick one.

## Usage

```bash
# from the repo (quoted: the bare task path's "-unused:run" tail otherwise
# matches the repo deny-list's curl basic-auth credential rule)
pants --no-pantsd export-codegen //package/android-exempt-unused/cli:run

# or, once built and linked, via its bin
android-exempt-unused
```

## Notes

- Reading current state uses `cmd appops query-op` and accepts the two forms Android's `AppOpsService` prints:
   bare package names,
   or `No operations.`.
   A failed command or any other output falls back to per-app `cmd appops get`,
   whose printed forms are parsed strictly and refused when unreadable,
   instead of showing an empty or wrong exempt set.
- Applying changes mutates device state.
   Exercise it against a throwaway emulator or test device before a primary phone.
