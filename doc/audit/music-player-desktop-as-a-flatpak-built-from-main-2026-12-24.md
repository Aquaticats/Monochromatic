# The desktop music player as a Flatpak, built from main

Status:
unfinished draft,
written while the run is under way.

## What was built

Commit `3a7febb3c0b` of `main` (committed 2026-12-24T13:07:08-05:00),
by `package/music-player/desktop-app/bin/build-flatpak-from-the-commit.ts`
with the notices of `:notices`,
on a rented Google Cloud machine with Ubuntu 24.04.5 and AppArmor loaded,
with `flatpak` 1.14.6 and `flatpak-builder` 1.4.2.
It builds:
the single file is 12,153,184 bytes.

The first build failed at `appstreamcli compose`
because the machine had no SVG loader (`librsvg2-common`);
installing it was enough,
and the manifest was not changed.

## Flatpak on Ubuntu 24.04

Installed from the repository folder.
With invented songs:
an empty Music folder,
a Music folder of 2,000 songs,
play,
pause,
seek,
next,
quit and start again (track,
place and levels came back),
all seen in pictures and all working.
Clicks and keys went to the player on XWayland (`--nosocket=wayland`),
because the headless compositor has no input device.

## Still to be tried

A folder outside Music,
a folder that cannot be written,
trash and Undo,
Settings,
Fedora 43 with SELinux enforcing,
and the audit logs.
