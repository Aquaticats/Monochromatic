# Electron counter

> **Paused** since 2026-12-26.
> It is out of the workspace and gets no work until the owner brings it back.
> [What paused means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#paused).

A minimal Electron app proving this repo can ship a no-Vite,
fully ESM and TypeScript desktop package.

## What it demonstrates

- Electron main process built as native ESM.
- Browser renderer built from TypeScript and loaded as `<script type="module">`.
- No preload script,
   no `nodeIntegration`,
   and renderer sandboxing stays enabled.
- Linux launch forces Chromium's Ozone Wayland backend and the automated test unsets `DISPLAY`,
  so an XWayland fallback cannot make the test pass.
- Distribution bundles are generated with shared
   `@monochromatic-dev/electron-infra-core` helpers around `@electron/packager`,
   not Vite or Forge.

## Tasks

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/electron-infra/app-counter:<task>`.

## Pure Wayland verification

The Wayland boundary test uses shared `@monochromatic-dev/electron-infra-core` helpers to run the app inside
`package/nested-wayland-session/cli` instead of an external compositor such as cage or niri.
The compositor is headless and the app gets none of the desktop's variables
(see `package/electron-infra/core`,
"Boundary tests").
The app must draw into the nested Wayland compositor,
accept synthetic keyboard input,
update the counter,
and write the observed state file through the shared `writeJsonFileAtomically`
of `@monochromatic-dev/electron-infra-core`,
which the main-process bundle inlines.

## Speed

The counter's window is ready when it has drawn and answered its first input,
the counter showing the next number.
`test.wayland` times its processor time against an empty Electron window in the same compositor,
in turns,
through `expectFirstUseWithinTimesOfAnEmptyWindow` of `@monochromatic-dev/electron-infra-core`.
Processor time is the scheduler count of every live thread of every process in the app's process group,
so the clock's waiting on a loaded runner does not stretch it.
Five runs on unchanged code on Google Cloud n4-highcpu-4 (4 vCPUs,
8 GiB) in asia-south2-a on 2026-12-25
took 1.14,
1.12,
1.10,
1.10 and 1.13 times the empty window,
with rounds from 1.03 to 1.19 times and fastest turns from 311.2 to 326.0 ms against 278.8 to 291.3 ms.
`test.wayland` fails when the app takes more than 1.71 times.

## Distribution target matrix

- Linux x64
- Linux arm64
- Windows x64
- Windows arm64
- macOS arm64

These are unpacked platform-native Electron bundles.
Signing and notarization are intentionally not done in this sample package.
