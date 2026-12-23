# Windows desktop videos

Status:
unapproved and non-final.
Written by Pi writer run `build-the-windows-desktop-video-maker` on 2026-12-22,
with no independent review and no owner approval yet.
Open:
no GitHub workflow runs the sentence check yet,
and no Windows tool README embeds a video yet.

## What it does

`windows-desktop-video` records a committed TypeScript scenario of a Windows tool
in a throwaway `mvm` guest of the `windows-desktop` image without network,
drives the guest through QEMU monitor keys,
captures its screen repeatedly,
and joins the pictures into an H.264 `.mp4` video with ffmpeg at 30 frames per second.
It also saves an optional PNG still at a chosen second.

Its `check` command verifies on Linux,
without starting Windows or any guest,
that every fixed sentence a viewer reads in a video still stands in the tool source that prints it.

## What a run needs

Recording a video needs a normal shell of the user.
A guarded Pi run lives in its own user namespace,
where the kernel hides the libvirt socket owner from `mvm`,
so `mvm --backend libvirt create` refuses;
[mvm issue 7249](https://github.com/Aquaticats/Monochromatic/issues/7249) describes that refusal and stays open.
The sentence check needs no guest,
no libvirt and no ffmpeg.

Recording also needs the `windows-desktop` image in `mvm`,
`ffmpeg` with H.264 output,
and a Linux host with libvirt and KVM.
The guest gets 4 vCPUs and 6 GiB of memory,
has no network,
is named `readme-win-rec-1`,
and is destroyed when the run ends or receives SIGINT.

## Scenarios

A video scenario is a committed TypeScript module under
`package/<category>/<package>/asset/readme/videos/<name>.scenario.ts`.
Its default export is a `Scenario` object:

- `name`:
  short scenario name.
- `sentences`:
  non-empty list of fixed sentences a viewer reads in the video.
  A scenario that lists no sentence is refused.
- `sourceFolder`:
  repository-relative folder of the tool that prints those sentences.
  Tests,
  fixtures and build output are left out of the check.
- `steps`:
  what to type and wait for,
  with the kinds `type`,
  `key`,
  `wait`,
  `waitUntilCommand` and `waitUntilScreenStable`.
- `pushFiles`,
  `commands` and `typeIntervalMs`:
  optional preparation files and commands,
  and the typing pace in milliseconds.

The scenario lists sentences as they appear in source,
so rewording a printed sentence makes its video outdated until the sentence or the scenario is updated.
The `check` command prints one line per video,
`match: <video path>` or `outdated: <video path> (missing: "<sentence>")`,
and exits 1 when any video is outdated.
Recording runs the same check before creating a guest,
so a video never starts while a listed sentence is missing from source.

## Use

Check every committed video scenario of this package,
or name scenario files to check:

```sh
# Repository root
pants --no-pantsd run //:node -- \
  package/terminal-recording/windows-desktop-video/bin/windows-desktop-video.ts \
  check
pants --no-pantsd run //:node -- \
  package/terminal-recording/windows-desktop-video/bin/windows-desktop-video.ts \
  check package/example/cli/asset/readme/videos/demo.scenario.ts
```

Record one scenario into a video and an optional still PNG,
from a normal shell of the user:

```sh
# Repository root
pants --no-pantsd run //:node -- \
  package/terminal-recording/windows-desktop-video/bin/windows-desktop-video.ts \
  record package/example/cli/asset/readme/videos/demo.scenario.ts \
  --out package/example/cli/asset/readme/videos/demo.mp4 \
  --still 12
```

`--still` is optional and names a second in the recording.
The command prints the written video path and picture count to standard error.
SIGINT stops the run,
cleans up the guest and leaves no recording guest behind.

## Checks

```sh
# Repository root
pants --no-pantsd export-codegen //package/terminal-recording/windows-desktop-video:lint
pants --no-pantsd export-codegen //package/terminal-recording/windows-desktop-video:lint.types
pants --no-pantsd export-codegen //package/terminal-recording/windows-desktop-video:test.unit
```
