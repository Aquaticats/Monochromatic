# Windows desktop videos

`windows-desktop-video` records a Windows tool scenario in a throwaway `mvm`
guest of the `windows-desktop` image without network.
It sends QEMU monitor keys,
captures the screen repeatedly and joins the pictures into an H.264 `.mp4` video with ffmpeg.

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
`posterAtMs`,
optional `pushFiles` with `hostPath` and `guestPath`,
optional `commands`,
and `steps` (`type`,
`key`,
`wait` or `click`).
A `click` names a point of the guest's 1024 by 768 screen;
the pointer goes there at a pace a viewer can follow,
rests and clicks through the guest's own mouse,
which programs that refuse made-up clicks accept too.
Before the scenario's commands run,
the recorder turns the notices of Windows off for the person signed in
(`src/quiet-windows-notices.ts`):
toast notifications are turned off and the Windows Backup task that raised a toast across the terminal is disabled.
A player shows the first picture of a video until someone presses play,
so the video opens for one frame with the picture shown at `posterAtMs`.
An empty `sentences` list is refused.
Files are pushed with `mvm push` and commands run with `mvm exec` before the first picture;
a command that fails ends the recording with its output.
Before recording,
Windows Terminal opens maximized with PowerShell 7,
with large text in every tab and without a start banner.
PowerShell 7 comes with the dev tools of the `windows-desktop` image;
a guest without it is refused with what to do.
Before the first picture the shell waits for one key.
When none arrives,
the recorder clicks into the terminal and tries again,
and a guest in which no key arrives gives no video.
`sourceFolder` is the tool folder that prints the sentences;
tests,
fixtures and build output are left out of the check.
Recording runs the recorder sentence check before creating a guest.
`terminal-recorder replay` also checks video scenarios and reports `match` or `outdated` with the missing sentences.

## Use

```sh
# Repository root
pants --no-pantsd run //:node -- package/terminal-recording/windows-desktop-video/bin/windows-desktop-video.ts record package/example/cli/asset/readme/videos/demo.scenario.ts --out package/example/cli/asset/readme/videos/demo.mp4
```

The command prints the written video path and picture count to standard error.
Where it ends with "Permission denied",
an AppArmor profile keeps `ffmpeg` out of the repository;
[one local rule](../../../doc/troubleshooting/apparmor-ffmpeg-profiles-cannot-use-files-of-the-repository.md) allows it.
SIGINT stops the run and cleans up the guest.

## Put a video into a README

GitHub plays a video in a README only when the file was uploaded to GitHub itself.
[Issue #7260](https://github.com/Aquaticats/Monochromatic/issues/7260) holds the uploaded copies.

1.  Build the tool the video shows,
    and record it as "Use" says.
2.  Look at the video from start to end.
    It becomes public with the upload.
3.  Upload it as a comment:

    ```sh
    # any folder gh may read; copy the video there first
    gh issue comment 7260 --repo Aquaticats/Monochromatic --body "demo.mp4 of package/example/cli" --attach ./demo.mp4
    ```

4.  Put the address of the comment's video in angle brackets on a line of its own in the README,
    in place of the old one.
5.  Commit the video together with the README.

When the weekly check calls a video outdated,
correct its `sentences` and do the same again.
