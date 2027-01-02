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
- a D-Bus session bus of its own,
  in a folder beside the runtime folder,
  whose service folder holds only fcitx's installed `org.fcitx.Fcitx5.service` when the host has one,
  so no other program starts a service on demand
  and KWin's Wayland input method launcher can ask the bus to start fcitx
  (the bus starts with the session's `HOME`,
  XDG folders,
  desktop names and `WAYLAND_DISPLAY`);
- a font cache filled before anything is timed,
  and KDE's database of applications where `kbuildsycoca6` is installed;
- `kwin_wayland --virtual` with one screen of 1280 by 800 at 60 frames a second,
  at the display scale the test asks for through `HiddenKwin::start_at_output_scale`
  (KWin 6 reads it from `kwinoutputconfig.json`,
  KWin 5 from `--scale` with the logical size divided by it),
  no lock screen and no global shortcuts,
  and the `kwinrc` the test writes.

`HiddenKwin::start_with_fcitx` asks for fcitx as the input method
(`FcitxOptions::default()` is the recommended `org.fcitx.Fcitx5.desktop`,
`pinyin` and scale 1;
`FcitxStart::WaylandLauncher` is the newest `fcitx5-wayland-launcher.desktop`,
`input_method` may be `shuangpin`,
and `scale` is passed to KWin's `--scale` as 1,
1.5 or 2):
it writes the session's fcitx profile and `ActiveByDefault=True` before KWin starts.
The launcher needs the bus to activate fcitx:
without the service file the launcher exits with
`The name org.fcitx.Fcitx5 was not provided by any .service files`,
and KWin's `/VirtualKeyboard` still reports `available=true` while `active=false`.
With fcitx up,
`/VirtualKeyboard` on the session bus reports `active=true`,
`activeClientSupportsTextInput=true`,
`available=true`,
and `mode=1` by default.

`HiddenKwin::type_text` and `HiddenKwin::press_keysym` send keys through
`org_kde_kwin_fake_input` version 6 (`kwin_fake_input.rs`),
`HiddenKwin::press_keysym_chord` holds modifier keysyms while tapping one key,
and `HiddenKwin::click` moves the pointer to an absolute logical position and clicks `PointerButton::Left` or `Right`:
KWin 6.8.4's fake input backend accepts `authenticate` from any unsandboxed client on the session display
with no permission dialog,
and the keys pass KWin's input method keyboard grab.
An older KWin,
such as the 6.6.7 of Ubuntu 26.04,
offers the service only to permitted programs,
so the session starts KWin with `KWIN_WAYLAND_NO_PERMISSION_CHECKS=1`
([why](../../../doc/troubleshooting/kwin-before-6-8-hides-fake-input-from-a-test-program.md)).

`ime_probe::build` compiles a small Qt 6 program that speaks `text-input-v3`.
It writes its preedit and committed text and `QInputMethod::cursorRectangle()` to a file;
`ime_probe::write_window_report_script` writes a KWin script that reports every window's
`frameGeometry`,
`inputMethod` flag and `pid` over D-Bus.
The input method's candidate panel is the window with `inputMethod=true`,
and the caret in screen coordinates is the field window's `frameGeometry` origin plus the program's cursor rectangle.
The probe's `screenshot` command calls `org.kde.KWin.ScreenShot2.CaptureWorkspace` through a pipe and saves a PNG
(1280 by 800 at scale 1,
1920 by 1200 at 1.5,
2560 by 1600 at 2 with `native-resolution`).
The input method test is `tests/input_method.rs`,
run by `pants --no-pantsd export-codegen //package/hidden-kwin-session/starting-a-program-in-a-test-rust:test.kwin.input-method`.
It needs `kwin_wayland`,
`fcitx5`,
`fcitx5-chinese-addons`,
`gdbus`,
`g++`,
`pkg-config` and Qt 6 `Qt6Widgets`/`Qt6DBus`;
where any is missing it stops and names it.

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
- `type_text`,
  `press_keysym`,
  `press_keysym_chord` and `click`:
  keys and pointer clicks sent into the session through KWin's fake input protocol.
- `clipboard_text` and `kwin_clipboard::read_text`:
  the text on the session's clipboard,
  read as a Wayland client of `ext_data_control_manager_v1` over the session's socket.
  An empty clipboard answers nothing;
  a read that does not answer within `STEP_LIMIT` stops the test with a message naming the socket.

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
`fcitx5` with `fcitx5-chinese-addons` and Qt 6 for the input method test,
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
# A hidden KWin starts, serves its programs, grants permissions and reads its clipboard.
pants --no-pantsd export-codegen //package/hidden-kwin-session/starting-a-program-in-a-test-rust:test.kwin
```

The rest of the crate is covered by the test of a link's time of `package/browser-selector/desktop-app`
and the new-window size and song-menu keyboard tests of `package/music-player/desktop-app`.

## Licence

LGPL-3.0-or-later.
The two texts a dependent of this crate needs are in `LICENSES/`.
