# The desktop player's media controls in a Windows guest

## What was tried

The player of `main` at commit `46f1f136a05`,
on 2026-12-25,
in a guest made by `mvm` from the image `windows-desktop`:
Windows Server 2025 Standard Evaluation with Desktop Experience,
version 10.0.26100.1742.
Microsoft says of this Windows that
[its desktop shell has the style of Windows 11](https://learn.microsoft.com/en-us/windows-server/get-started/whats-new-windows-server-2025#desktop-shell).
No Microsoft page was found that says how its media panel differs from Windows 11's,
so what the pictures show holds for this Windows only.

Written by Claude.
The owner has said nothing about it.

- The guest has no sound card,
  so [VB-CABLE](https://vb-audio.com/Cable/) was installed in it,
  and nowhere else.
- The player was cross-built on rented Linux for `x86_64-pc-windows-gnullvm` with llvm-mingw,
  not with the toolchain of the releases
  ([why](../troubleshooting/windows-exe-cross-built-with-ubuntu-mingw-crashes-at-start.md)).
- Every file the player was given is invented.
- Keys were injected inside the guest with `SendInput`,
  not typed on a virtual hardware keyboard.
  While the screen was locked,
  a `SYSTEM` process in the person's session injected them.

## The panel

Quick settings shows one card with the app's name or "Unknown app",
the title,
the folder,
and previous,
play or pause,
and next.
Neither Quick settings nor the lock screen shows a length,
a position or a bar to drag.
No volume flyout with media controls appeared in a screenshot taken after a key press.

- Playing:
  the pause button.
- Paused:
  the play button.
- End of the queue:
  the player returns to the first song,
  paused at 0,
  and the card shows that song.
- Restored session:
  the song is listed,
  paused.
- Two copies:
  one card with an arrow to switch.
  After one quits,
  one entry is left.
- After both quit:
  no card.

![The panel without a shortcut](https://monochromatic-lfs.aquaticat.workers.dev/2297a275bb1d858d755ee7ef35f44bb799a2c01b92bd6f1608f6b37cb23807bd/doc/audit/music-player-desktop-media-controls-in-a-windows-guest-2026-12-25/panel-without-a-shortcut.png)

![The panel with two copies](https://monochromatic-lfs.aquaticat.workers.dev/01927884607c60b5ea53d16a1df29700da33b53b56662352e0b9f19a811a0599/doc/audit/music-player-desktop-media-controls-in-a-windows-guest-2026-12-25/panel-with-two-copies.png)

The lock screen shows the title,
the folder and the three buttons,
and no name or icon.
It was looked at without the shortcut only.

![The lock screen](https://monochromatic-lfs.aquaticat.workers.dev/31ffae8b011a9a7bd5baac79720534977d58174f81595d251b5590a4b546ad41/doc/audit/music-player-desktop-media-controls-in-a-windows-guest-2026-12-25/lock-screen.png)

## The name

- As `main` is:
  the entry's source id is the program's file name,
  and the card says "Unknown app".
- With `SetCurrentProcessExplicitAppUserModelID` at start,
  and the registry key `HKCU\Software\Classes\AppUserModelId\Monochromatic.MusicPlayer`
  (display name and icon,
  written by the player's notifications):
  the source id is `Monochromatic.MusicPlayer`,
  and the card still says "Unknown app",
  also after `ShellHost`,
  `ShellExperienceHost`,
  `StartMenuExperienceHost` and Explorer were started again.
  A sign-out or restart in this state was not tried.
  So the call was not built in.
- With a shortcut in the Start menu:
  "Music Player" with its icon.

The shortcut was `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Music Player.lnk`
and held:

- its target,
  the full path of the program;
- its icon,
  a copy of the player's `.ico` file (the cross-built program carries no icon of its own);
- the property `System.AppUserModel.ID`,
  `Monochromatic.MusicPlayer`.

The player needed no code for it:
`main`'s program,
started by its path,
was then listed under that id.
The shortcut is also an entry "Music Player" in the Start menu.
Writing it stores something on the person's computer,
which D160 does not allow without the owner's yes.

![The panel with a shortcut](https://monochromatic-lfs.aquaticat.workers.dev/e8fca974b39c2e18557f0464aef4bb3c481aeb09ef1cef194f5d965f44b1572c/doc/audit/music-player-desktop-media-controls-in-a-windows-guest-2026-12-25/panel-with-a-shortcut.png)

## Keys

Play/pause,
next,
previous and stop each did their work with the window in front,
minimized,
and with the screen locked.
Next and previous changed the song.
Stop pauses.
With nothing chosen there is no entry and play/pause does nothing.

A seek to 75 seconds,
sent through the Windows media session as a dragged bar would send it,
moved the player there.
No bar of Windows was dragged,
because this Windows shows none.

## Notifications

All were listed as "Music Player" with its icon.

- A file that cannot be played:
  a banner,
  and an entry in the notification center.
- A music folder that cannot be written:
  an entry in the notification center,
  no banner.
- Measuring levels:
  an entry with a progress bar in the notification center,
  no banner.

![The notification center while measuring](https://monochromatic-lfs.aquaticat.workers.dev/8abe60f967cd19c7b3d6e1278106d14aa04c73aefc3b13dabd8c0bcbff30a9de/doc/audit/music-player-desktop-media-controls-in-a-windows-guest-2026-12-25/notification-center-while-measuring.png)

On a first run with two files to measure,
the entry was there for 0.13 to 0.73 seconds.
A person does not see it flash:
it is posted without a banner,
and no banner was in any frame of a screen recording of such a start.
The same recording caught the banner for a file that cannot be played,
so it can see one.
The entry is posted at all because the indicator opens at the first report with work left,
however short that work turns out.
Nothing was changed for it.

The failed measuring notification was not triggered.

## Still to be seen on a real computer

Windows 11,
a keyboard's and a headset's own keys,
and a program from a release.
