# monochromatic-hidden-kwin-session-starting-a-program-in-a-test

Runs a built program in a KWin with no screen (`kwin_wayland --virtual`) for a test,
and reads what a test can then ask:
how long threads worked and waited,
what a program's first window went through,
and which files and programs it opened.

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

This crate is test support.
The test of a link's time of `package/browser-selector/desktop-app` takes it as a dev-dependency.
The nested compositor of `package/nested-wayland-session` is for tests of what a window shows and does;
this crate is for what only KWin shows:
its title bars,
its focus rules and the time KWin takes.

## What a session is

Each session has:

- a home,
  settings,
  cache,
  data and state folders and an `XDG_RUNTIME_DIR` of its own,
  so nothing of the user's is read or rebuilt
  (a shared cache folder makes KDE rebuild its application database during a run:
  [the record](../../../doc/troubleshooting/kservice-rebuilds-its-database-again-and-again-when-programs-read-different-mimeapps-lists.md));
- a D-Bus session bus of its own that starts no service on demand,
  in a folder beside the runtime folder,
  so no program takes the session for one with a service manager;
- a font cache filled before anything is timed,
  and KDE's database of applications where `kbuildsycoca6` is installed;
- `kwin_wayland --virtual` with one screen of 1280 by 800 at 60 frames a second,
  at the display scale the test asks for through `HiddenKwin::start_at_output_scale`
  (KWin 6 reads it from `kwinoutputconfig.json`,
  KWin 5 from `--scale` with the logical size divided by it),
  no lock screen and no global shortcuts,
  and the `kwinrc` the test writes.

`HiddenKwin::command` describes a program in the session with those folders,
`PATH`,
`LANG=C.UTF-8`,
`NO_COLOR=1`,
the display and the bus,
and no other variable:
no `DISPLAY`,
`WAYLAND_DISPLAY` or `DBUS_SESSION_BUS_ADDRESS` of the desktop.
`HiddenKwin::activation_token` asks KWin for a permission to take the focus,
as the program that opens a link does.

## What a test reads

- `scheduler_times`:
  how long each thread ran and how long it waited for a processor,
  from `/proc/<process>/task/<thread>/schedstat`.
  A kernel without scheduler statistics stops the test.
- `messages_of_wayland_debug` and `window_seen_in_messages`:
  the lines of `WAYLAND_DEBUG=1` in both of libwayland's layouts,
  and one new window followed through them:
  when KWin answered the frame callback of its first picture,
  the size of each picture,
  who draws the title bar,
  the permission it used and whether it got the keyboard.
- `files_and_programs_opened`:
  the files opened and programs run,
  from a record of `strace --daemonize`.

KWin answers a frame callback after it drew the frame into its output,
before the screen's next refresh
(`Compositor::composite` calls `scene->frame` after `output->present` in KWin 6.8.4).
A change made after KWin drew nothing for more than 100 refreshes is drawn at once;
sooner,
it waits until shortly before the next refresh.
`kwin_for_a_test::KWIN_DRAWS_AT_ONCE_AFTER` is that pause,
so that a test which times a program can keep the refresh out of its times.

## What the host needs

`kwin_wayland` (`kwin-wayland` on Ubuntu,
`kwin` on Arch),
`dbus-daemon`,
`fc-cache`,
`strace` for the records of files,
and `/proc/<process>/task/<thread>/schedstat`.
A session stops the test naming what is missing;
it never skips.

KWin 6 draws with OpenGL only.
On a machine without a graphics device it needs `/dev/udmabuf` to draw in software;
without that or a `/dev/dri` render node it manages windows and never draws one,
so no frame callback is answered
(seen with KWin 6.8.4 in a CachyOS container on a Linux 6.18 machine that has neither).
gVisor has no `schedstat` files at all.
KWin 5 gives every new window the keyboard,
whatever permission it was given,
and refuses permissions while another window has the keyboard.

## Testing

```sh
# The reading of captured lines and of this process's own counts.
pants --no-pantsd export-codegen //package/hidden-kwin-session/starting-a-program-in-a-test-rust:test
# A hidden KWin starts, serves its programs and grants permissions.
pants --no-pantsd export-codegen //package/hidden-kwin-session/starting-a-program-in-a-test-rust:test.kwin
```

The rest of the crate is covered by the test of a link's time of `package/browser-selector/desktop-app`
and the new-window size test of `package/music-player/desktop-app`.

## Licence

LGPL-3.0-or-later.
The two texts a dependent of this crate needs are in `LICENSES/`.
