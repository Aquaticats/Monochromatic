# The desktop music player as a Flatpak, built from main

## The answer

Today's main builds as a Flatpak and works,
with one exception on Fedora 43:
"Move to trash" refuses every track of the Music folder.
The cause is a fault of that system's desktop portal
([why](../troubleshooting/xdg-desktop-portal-1-20-4-refuses-to-trash-a-file-a-flatpak-holds-by-a-permission.md)),
the player has a second way to the trash and does not take it for this file,
and nothing in the manifest can change it.
The track stays where it was.

No manifest change was needed or made.

## What was built and where it was tried

Commit `3a7febb3c0b` of `main` (committed 2026-12-24T13:07:08-05:00),
built on 2026-12-24 by
`package/music-player/desktop-app/bin/build-flatpak-from-the-commit.ts`
with the notices of `//package/music-player/desktop-app:notices`.
The Pants target `build.flatpak` itself was not run.

- Ubuntu 24.04.5 with AppArmor,
  a rented Google Cloud machine:
  the build,
  an install from the repository folder,
  and the native release build of the same commit.
  `flatpak` 1.14.6,
  `flatpak-builder` 1.4.2,
  `xdg-desktop-portal` `1.18.4-1ubuntu2.24.04.3`.
- Fedora 43 with SELinux enforcing (`selinux-policy` 42.12),
  a local `mvm` guest with 4 GiB:
  an install from the single file built on Ubuntu,
  and the same native program.
  `flatpak` 1.16.6,
  `xdg-desktop-portal` 1.20.4,
  the newest the guest was offered.
  Nothing was built on Fedora.

Both ran a headless sway with PipeWire and a null sink,
and the GTK portal.
Clicks and keys went to the player on XWayland (`--nosocket=wayland`),
because the compositor had no input device;
the window on Wayland was only looked at,
natively.
The songs were 2,000 invented FLAC files in 100 folders.

## The build

The single file is 12,153,184 bytes.

The first build failed at `appstreamcli compose` with `file-read-error`,
"Unrecognized image file format" for the icon,
because the machine had been set up without recommended packages
and lacked the SVG loader `librsvg2-common`.
Installing it was enough.
The package's `README.md` now says so.
Compiling takes about ten minutes on 8 virtual processors.

## What was seen in the Flatpak

The same on both systems unless a line says otherwise,
each seen in a picture.

- Empty Music folder:
  "No audio found in Music" with "Open a folder".
- 2,000 songs:
  listed,
  levels measured,
  the cache files in `Music/.monochromatic-music-player`.
- Play,
  pause,
  seek,
  next:
  work,
  with a stream that is not corked while playing.
  The sound itself was not recorded.
- Quit and start again:
  the list,
  the track,
  the place and the levels come back.
- A folder outside Music chosen in the system's dialog:
  listed,
  and opened again after a quit and a new start.
- A chosen folder without write permission:
  listed and playable,
  with the notification "The app can't add files to this folder.",
  as natively.
- Move to trash and Undo,
  Music folder:
  Ubuntu works;
  **Fedora refuses**,
  "… could not be moved to the trash.",
  while the native program on the same guest trashes and undoes.
- Move to trash and Undo,
  chosen folder:
  works on Fedora;
  not tried on Ubuntu in this run.
- Settings:
  Track rows,
  Playing track,
  Text size,
  Memory for track levels,
  Permissions and Licenses open.
  Licenses holds the notices.
  Permissions is an empty page on Linux,
  in the native program too.

## Denials

- AppArmor,
  Ubuntu:
  no `DENIED` line in the kernel log of the run.
  `bwrap` ran under the `flatpak` profile,
  which is unconfined.
- SELinux,
  Fedora:
  the denials found were of the guest agent reading `cloud-init`
  and of `systemd-getty-generator`.
  None names the player,
  `bwrap`,
  Flatpak or a portal.
  The player ran as `unconfined_t`.

## What differs inside the sandbox

Read from the player's log;
neither was brought to a loss a person would see.

- "cannot tell when the drive goes":
  the sandbox has no system bus,
  so the player is not told of an ejected drive.
  The manifest leaves UDisks out on purpose.
- "the identity of the filesystem holding … Music may change after a reboot":
  `findmnt` prints no UUID inside the sandbox.
  The native program logged no such line.
  No reboot with renumbered drives was tried.

## Seen beside the Flatpak

- "The last track couldn't be reopened" was posted after changing folders,
  by the Flatpak and by the native program.
  Not looked into.
- A Flatpak whose Wayland socket is switched off while `WAYLAND_DISPLAY` stays set
  does not start ("Could not find wayland compositor").
  Met only because this run switched the socket off.
- `flatpak run` of a per-user install failed on the fresh Fedora guest
  until a system-wide remote existed.
  This is the guest's Flatpak,
  not the player's.

## Open

- The player's second way to the trash is taken only for files below the document portal
  (`package/trash-and-put-back/core-rust`).
  Taking it for any file the portal answers `0` for,
  under the same conditions,
  would give Fedora 43 its trash back.
  This is a change of the player and was not made.
  Bring it about:
  Fedora 43 with `xdg-desktop-portal` 1.20.4,
  the Flatpak,
  select a track in Music and press Delete.
- Keys and clicks on a real Wayland session,
  KDE,
  and "copy file name" were not tried.
