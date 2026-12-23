# Windows desktop videos

`windows-desktop-video` records a Windows tool scenario in a throwaway `mvm`
guest of the `windows-desktop` image without network.
It sends QEMU monitor keys,
captures the screen repeatedly and joins the pictures into an H.264 `.mp4` video with ffmpeg,
plus an optional PNG still.

## What a run needs

Needs `mvm` with the `windows-desktop` image,
`ffmpeg`,
libvirt and KVM.
The guest gets 4 vCPUs and 6 GiB,
has no network,
is named `readme-win-rec-1`,
and is destroyed at the end or on SIGINT.
Its time zone becomes UTC and its clock host UTC time before the first picture.

If a killed run left `readme-win-rec-1` behind,
the next run refuses to start.
Destroy it and record again:
`mvm --backend libvirt destroy readme-win-rec-1`.

## Scenarios

A scenario is a committed module under `package/<category>/<package>/asset/readme/videos/<name>.scenario.ts`.
Its default export is a `Scenario` with `name`,
`sentences`,
`sourceFolder`,
optional `pushFiles` with `hostPath` and `guestPath`,
optional `commands`,
and `steps` (`type`,
`key`,
`wait` or `click`).
A `click` names a point of the guest's 1024 by 768 screen;
the pointer goes there at a pace a viewer can follow,
rests and clicks through the guest's own mouse,
which programs that refuse made-up clicks accept too.
An empty `sentences` list is refused.
Files are pushed with `mvm push` and commands run with `mvm exec` before the first picture;
a command that fails ends the recording with its output.
Before recording,
Windows Terminal opens maximized,
with large text in every tab and without the start banner of PowerShell.
`sourceFolder` is the tool folder that prints the sentences;
tests,
fixtures and build output are left out of the check.
Recording runs the recorder sentence check before creating a guest.
`terminal-recorder replay` also checks video scenarios and reports `match` or `outdated` with the missing sentences.

## Use

```sh
# Repository root
pants --no-pantsd run //:node -- \
  package/terminal-recording/windows-desktop-video/bin/windows-desktop-video.ts \
  record package/example/cli/asset/readme/videos/demo.scenario.ts \
  --out package/example/cli/asset/readme/videos/demo.mp4 --still 12
```

`--still` names a second in the recording.
The command prints the written video path and picture count to standard error.
SIGINT stops the run and cleans up the guest.
