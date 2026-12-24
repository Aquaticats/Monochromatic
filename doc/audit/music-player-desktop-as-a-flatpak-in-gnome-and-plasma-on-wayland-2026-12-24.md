# The desktop player's Flatpak in a GNOME and a Plasma session on Wayland

## What was built

Commit `9425d0566a4` of `main` (committed 2026-12-24),
built by `pants --no-pantsd export-codegen //package/music-player/desktop-app:build.flatpak`
on a rented Google Cloud machine (Ubuntu 24.04,
8 virtual processors).
The single file is 12,152,320 bytes and the task took ten minutes and twenty seconds.

The task ends before building where `cargo-about` is not on `PATH`,
because it writes the license notices first.
The package's `README.md` now says so.

## Where it was tried

One local `mvm` guest with a video card,
6 GiB of memory,
Fedora 43 with SELinux enforcing,
`flatpak` 1.16.6,
`xdg-desktop-portal` 1.20.4.
The person logged in at the display manager by typing the password.
Keys,
clicks and media keys came from virtual input devices inside the guest,
so the compositor treated them as a keyboard and a tablet.
The window was native Wayland.
The sound server had one null sink.
The songs were invented FLAC files.

## GNOME 49 on Wayland

Each line was seen in a picture,
or on disk where it says so.

- Start from the application overview,
  first time:
  the folder Music is listed and levels are measured.
- A folder chosen in the file dialog,
  one without write permission:
  listed.
- Play and seek:
  work;
  the stream is not corked while playing.
- Notification "The app can't add files to this folder.":
  shown,
  with "Learn more".
  The button reaches the desktop,
  which opens its application chooser (the guest has no browser).
- "Copy filename",
  pasted into Text Editor:
  the file name arrives.
- Move to trash and Undo in the Music folder:
  the file leaves the folder and comes back (seen on disk).
- Move to trash in the folder without write permission:
  refused,
  saying that the folder may not be changed.
- Scale 150 % on a 1920x1200 mode:
  the window is scaled and sharp.
- Light and dark:
  the window and its title bar follow the desktop.
- Close and start again:
  track,
  place (0:48) and folder come back,
  paused.
- **Media keys and the desktop's media controls:
  nothing happens.**
  The player offers no MPRIS service,
  so this is the same without Flatpak.
