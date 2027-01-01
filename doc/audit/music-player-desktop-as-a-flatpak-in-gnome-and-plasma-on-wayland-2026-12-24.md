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
  nothing happens**.
  The player offers no MPRIS service,
  so this is the same without Flatpak.

## Plasma 6.7.6 on Wayland

The same guest,
user and Flatpak,
after removing the player's own data in the guest.

- Start from the application launcher,
  first time:
  the folder Music is listed and levels are measured.
  No wallet question was shown.
- A folder chosen in the Plasma file dialog:
  listed,
  and opened again after a close and a new start.
- Play and seek:
  work.
  The task manager shows the speaker mark.
- Notification of a folder that takes no writes:
  shown with "Learn more",
  and the button opens Plasma's application chooser with the address of the help page.
- "Copy filename",
  pasted into KWrite:
  the file name arrives.
- Move to trash and Undo in the Music folder:
  the file leaves the folder and comes back (seen on disk).
  The trash portal answered 0 and the player took its own way to the trash,
  as on Fedora before.
- Scale 150 % on the 1280x800 screen,
  and the dark color scheme:
  the window follows both.
- Close and start again:
  track,
  place (0:48) and folder come back,
  paused.
- **Media keys and the media controls:
  nothing happens**,
  for the same reason as in GNOME.

## Seen beside the list, in both or in one

None of these comes from the sandbox as far as the code shows;
no native build was run beside the Flatpak to show it.

- The sound applet of Plasma names the stream "music-player · music-player" with no icon.
  The stream carries no application name and no application id.
- The sound stream stays uncorked while the player is paused,
  so Plasma keeps the speaker mark on its task.

Added 2026-12-24,
after the trial:
the stream now carries the player's name,
id and icon,
which a test on a private PipeWire shows (the mixer of Plasma was not looked at again).
The stream still stays uncorked while paused.
Setting it inactive was built (commit `bb9853afe87`) and taken out again:
on a null sink of PipeWire 1.6 the first sound after Play came later,
by the median 47 ms instead of 23 ms after a pause of a second (40 turns each),
and 46 ms instead of 32 ms after a pause of a minute (5 turns each).
On 2027-01-01 the stream was made to rest while paused again;
the desktop README describes what holds now.

- At 150 % on a 1280x800 screen (853x533 logical) a newly started window is taller than the free area,
  and the panel covers the play button.

## Denials

SELinux enforced throughout.
In the GNOME session five of six denials were read:
they are of `systemd-getty-generator` and of GDM's login worker.
The denials of the Plasma session were not checked:
the search matched the guest's host name,
its output was cut after three older lines,
and the guest was removed before this was seen.
Everything listed for Plasma worked.

## What came after the built commit

`main` moved while the Flatpak was tried
(a walk that reads several folders at once,
a click that names its song).
Those changes were not in the Flatpak;
the desktop suite ran on the branch with them merged:
2,321 tests passed,
19 skipped,
and Clippy was clean.

## What a release entry for this Flatpak needs

- Command:
  `pants --no-pantsd export-codegen //package/music-player/desktop-app:build.flatpak`.
- Inputs:
  the checked-out commit;
  `flatpak`,
  `flatpak-builder` and on Ubuntu without recommended packages `librsvg2-common`;
  `cargo-about` of the version `chromapm.lock.json` records,
  on `PATH`;
  network for the runtime from Flathub and the crates.
- Output:
  `package/music-player/desktop-app/dist/flatpak/dev.monochromatic.musicplayer.flatpak`
  (12.2 MB,
  the runtime comes from Flathub at installation).
- Time:
  ten minutes and twenty seconds on 8 virtual processors.

## Not tried

A physical keyboard,
a graphics card and real speakers;
the KDE job view's Pause button (the sweep of these small files ends within a second);
a distribution other than Fedora 43.

## Media keys and drives, tried on 2026-12-25

**Written by Claude**,
unapproved and non-final.
The owner has said nothing about this trial.

### What was built and where it ran

The Flatpak of the task's script `bin/build-flatpak-from-the-commit.ts`,
built on rented machines from commit `72deb9de206` for the first runs
and from commit `76be7c54f3d` for the eject with the mend.
Both hold the `main` of that hour.
One local `mvm` guest with a video card,
4 virtual processors and 6 GiB of memory,
Fedora 43 with SELinux enforcing,
`flatpak` 1.16.6,
`xdg-desktop-portal` 1.20.4,
UDisks 2.11.2,
GNOME Shell 49.10 and then Plasma 6.7.6.
Keys and clicks came from virtual input devices inside the guest.
The drive was a loop device with an `ext4` file system,
attached through UDisks and mounted below `/run/media`.

### What was wrong

- **With the permission of D168 alone the Flatpak still did not notice an eject**.
  A folder chosen in the file dialog reaches the sandbox below the document portal's folder,
  and the watch asked UDisks about `/run/flatpak/doc`
  (`UDisks has no filesystem mounted at /run/flatpak/doc` in the player's log).
  GNOME's file manager said "Volume is busy" and the drive stayed.
  Now the watch asks the portal for the folder's path on the system
  and takes the deepest mount point UDisks lists above it
  ([drive-unmount-notice](../../package/drive-unmount-notice/core-rust/README.md)).
- The panel named the letter of the page for a song directly in the opened folder.
  It now names the opened folder,
  and the deck still shows the letter.

### Drives

- GNOME,
  the eject button of Files while a track on the drive plays:
  the player let go in under a millisecond with nothing left open,
  UDisks answered "target is busy" once,
  and GNOME's retry unmounted the drive.
  The "Volume is busy" dialog stayed on the screen after the drive was gone.
  The track played on from memory with "Folder not there" under it,
  and the folder came back when the drive did.
- Plasma,
  the eject button of Dolphin:
  the first press ends in "One or more files on this device are open within an application",
  because KDE does not try again.
  A second press two seconds later unmounted the drive.
  A second press made minutes later is a first press again:
  five seconds after a failed try the player takes the drive back.
- Without the permission
  (`flatpak override --user --system-no-talk-name=org.freedesktop.UDisks2`),
  in GNOME:
  the dialog says busy and the drive stays mounted.

### Media controls

No permission was added for them.
The bus name was `org.mpris.MediaPlayer2.dev.monochromatic.musicplayer.instance<process>_<start>`,
as the plan says,
and Flatpak lets the app own it without one.

- GNOME:
  the calendar panel shows "Music Player" with the player's icon,
  the title and the folder;
  its play,
  pause,
  next and previous work.
  The lock screen shows the same with the same buttons.
  The keys play/pause,
  next,
  previous,
  play,
  pause,
  stop,
  fast forward and rewind reach the player,
  also next and play/pause on the lock screen.
  GNOME's panel has no seek bar;
  `Seek` over D-Bus worked.
- Plasma:
  the media applet shows the title and the folder,
  its seek bar,
  play,
  pause,
  next and previous work,
  and the lock screen shows title,
  folder and the three buttons.
  Play/pause,
  next and previous keys work,
  also on the lock screen.
  The separate play and pause keys of the virtual keyboard did not behave reliably:
  they worked in one run,
  and in two others pause left the track playing or play paused it.
  Watched on the bus,
  one `Play` call was all Plasma sent for pause,
  play,
  fast forward and rewind pressed one after another.
  Why was not looked into;
  the player did what arrived.
  With two copies the applet's tabs carry a note sign rather than the player's icon,
  and "Music Player" as their tooltip;
  the player reports its desktop entry and the entry names the icon.
  The applet offers shuffle and repeat,
  which the player ignores.
- Two copies are listed separately in both desktops.
  After a quit of each,
  no name on the bus and no process of the player is left,
  and the entry leaves the panel.
  Once,
  Plasma's applet still drew a player that was no longer on the bus,
  until its shell was restarted.
- Outside Flatpak,
  in Plasma,
  a release build run as a bare program with no desktop file:
  `org.mpris.MediaPlayer2.monochromatic.music-player.instance…`,
  identity "Music Player",
  title and folder right,
  the play/pause key works.

### The sound applet of Plasma

With `main`'s naming of the sound stream,
the tab "Applications" shows "Music Player" with the player's icon,
where the trial of 2026-12-24 showed "music-player · music-player" without one.

### Denials

SELinux enforced throughout.
From the Plasma login on there was one denial,
of `systemd-getty-generator` (`dac_override`).
The other denials of the guest's day were of the same program.
None is the player's.

### Not tried

A physical keyboard,
headphone buttons,
a real USB drive,
an eject from Plasma's "Disks & Devices" tray item,
a folder on a drive that the Flatpak reaches through a permission rather than the file dialog
(covered by a test with a played UDisks only),
and a portal older than version 5,
where the watch cannot tell.
