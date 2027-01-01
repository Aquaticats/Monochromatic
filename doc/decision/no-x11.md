# No X11

## Status

Accepted.
The repository owner on 2026-12-31 at 18:46:
"No x11 support for anything controlled by us,
ever."

## Decision

On Linux,
every window of ours speaks Wayland and nothing else.
No program,
library,
package,
test or instruction in this repository supports X11,
and XWayland is no way around it.

Windows,
macOS and Android are unaffected.

## What it means for the code

**Written by Claude**,
from the owner's sentence:

- A dependency that can leave X11 out is built without it:
  the feature that names Wayland alone in place of the one that brings both.
- Where a dependency always brings X11 with it,
  one that does not is chosen,
  or the job is done over the window's own Wayland connection.
- No Flatpak of ours asks for `--socket=x11`,
  `--socket=fallback-x11` or the `--share=ipc` that only X11 needs.
- A program started where there is no Wayland says so in plain words and ends.
  It does not look for an X11 server.
- A new part that differs by system has a file for Windows,
  one for macOS and one for Wayland.

## Copying text from a Flatpak needs no X11

The desktop music player's Flatpak asked for `--socket=x11` so that "Copy file name" works on a Wayland desktop.
The owner,
the same evening:
"are we sure we really need x11?
I believe not.
If it's determined we really need it,
remove the feature instead on flatpak."

It is not needed,
and the feature stays.
Since 2026-12-31T22:54:12-05:00 the player copies over its window's own connection.
In a Flatpak built without `--socket=x11` and `--share=ipc`,
run under KWin 5.27,
"Copy file name" put the name on the clipboard from the keyboard and from the pointer,
read outside the sandbox with `wl-paste`.
Before,
the player copied through `arboard`,
which opens a connection of its own and asks for the protocol of clipboard managers.
KWin keeps that one,
`ext_data_control_manager_v1`,
from sandboxed programs
([`restrictedInterfaces` in `src/wayland_server.cpp`][kwin-restricted]);
the clipboard every window has,
`wl_data_device`,
is not on that list.
Slint 1.19.1 already copies the second way for its text fields
(`create_clipboard` in `clipboard.rs` of `i-slint-backend-winit`),
and says why there:
"the core wl_data_device protocol works on every compositor and in sandboxes,
unlike the data-control protocol that a separate connection needs."
So "Copy file name" goes through the window's own clipboard,
and the permission is gone.

## What stood against it on that day

- The desktop music player,
  the system monitor,
  the IDE and the browser selector are built with `backend-winit`,
  the feature of Slint that brings Wayland and X11;
  `backend-winit-wayland` brings Wayland alone.
  Changed the same night:
  all four are built with it.
- The desktop music player raises its window with X11 calls where there is no Wayland,
  and its Flatpak asks for `--socket=x11` and `--share=ipc`.
  Changed the same night:
  both are gone.
- The game `package/game/gold-inside-out` turns on Bevy's `x11` feature beside `wayland`,
  and asks an X11 display which graphics card can draw to it.
  Changed the same evening:
  it opens its window on Wayland alone.
- `package/nested-wayland-session/cli` took an X11 server for a session it can open its window in.
  Changed the same evening:
  it opens its window in a Wayland session or runs without one.
  `x11-dl` and `x11rb` stay in its list of crates,
  because Smithay 0.7.0 asks for winit with the feature `x11` written in.
- `package-paused/terminal/app` has the same feature of Slint.
  It is paused,
  so it changes when it is active again.

## What to take out of a Slint program

Found with the system monitor on 2026-12-31,
the first that was changed:

- Slint 1.19.1 switches X11 on with `backend-winit`,
  with `backend-default`
  and also with `unstable-winit-030`,
  even beside `backend-winit-wayland`.
  All three go.
- `slint::set_xdg_app_id`,
  called once the backend is chosen,
  gives the window its name in place of the hook of `unstable-winit-030`.
- Wayland tells no program where its window stands,
  so a window comes back in its size and not in its place.
- `x11rb` stays in the list of crates:
  Slint's Wayland feature asks for `arboard`,
  which has no feature to leave it out
  (`i-slint-backend-winit-1.19.1/Cargo.toml`,
  `arboard-3.7.0/Cargo.toml`).
  It is compiled and never called there,
  because the window copies over its own connection.

## What the rule leaves alone

Records of past runs,
audits and vet reports keep the X11 facts they measured.
Programs of others that run on the owner's computer are not controlled by us.

[kwin-restricted]: https://github.com/KDE/kwin/blob/master/src/wayland_server.cpp
