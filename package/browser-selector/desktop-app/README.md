# Browser Selector

A Slint picker for links and local web pages on Linux.
It opens one window per request.
The window waits for the desktop portal's color-scheme answer before it opens,
so a slow portal delays the picker instead of showing a white default frame.
Click a browser or profile to open the target.
Use the arrow keys and Enter to choose with the keyboard,
or Escape to close.

## Fonts of the first window

Slint by itself loads every system font before it shows its first window.
The picker hands it the desktop's interface font alone instead,
found through fontconfig the way Slint's font library finds it,
and loads every system font on a thread that nothing waits for.

- A text the interface font draws whole is drawn from it,
  as it was drawn with every font loaded.
- A link,
  a row or a message with a character the interface font lacks
  (Chinese,
  Arabic,
  Devanagari,
  an emoji and so on)
  waits for every system font before it is shown,
  as before.
- A window made once the loading has ended has every system font.
- Where fontconfig names no interface font,
  or `SLINT_DEFAULT_FONT` or `SLINT_FONT_PATH` is set,
  nothing changes:
  Slint loads the fonts itself.

The program says on standard error how many font families Slint held for its first window.
The measurements and the tradeoffs are in
[the record](../../../doc/troubleshooting/slint-cold-start-waits-for-system-font-discovery.md).

## Picker server

`monochromatic-browser-selector-server` is the same picker as a program that stays running,
so that a later link does not pay for starting Slint and loading fonts.
Its client is not written yet,
and the install task does not install it.
The design and the owner's decisions are under "Startup budget for issue 6449"
in [the browser selector plan](../../../doc/planning/browser-selector.md).

The server opens one window for each request on its socket and answers with what the user chose.
It never starts a browser itself:
it tells the client what to start,
so a browser never belongs to the server.
For a named profile that is the browser with its profile arguments,
which the client leaves running.
For a plain browser row it is the server program with `--open-with-registered-application`,
which opens one address through the desktop's own start and ends,
and which the client waits for.

The socket is an abstract Unix socket named from `XDG_RUNTIME_DIR`,
so each login has its own server and nothing is left behind when a server dies.
Both ends refuse a peer of another user.
A second server in the same runtime folder ends at once with success.
The server ends on its own:

- after `--idle-seconds` without a window,
  10800 by default (three hours,
  as Bazel's `--max_idle_secs`),
  and never with `0`;
- after a client of another build,
  once its open windows are closed.

### What a client has to know

[The messages](src/messages_between_client_and_server.rs) are lists of byte fields,
and [the requests and answers](src/requests_and_answers_of_client_and_server.rs) name each field and answer;
a client uses both through the package's library.

- The server compares the build identity and the desktop session,
  which on Linux is the full path of the Wayland socket.
- A connection that ends before the first answer means the server left;
  start a server and ask again.
- "done" can arrive after "start",
  when the user cancels while the client is still starting.
- Wait for the program of a "wait" answer to exit,
  not for its error output to close:
  the browser it starts inherits that output.
  Its status 0 means the desktop accepted the launch.
  Where AppArmor does not let GIO's launch helper run the browser's program,
  nothing starts and the status is still 0,
  as with the picker on its own
  ([the record](../../../doc/troubleshooting/glib-2-90-launch-succeeds-while-apparmor-refuses-the-application-program.md)).
- Start the server with an error output that does not break when the client exits,
  such as a file or `/dev/null`:
  the server's own lines are dropped when they cannot be written,
  and lines that Slint prints itself are not guarded that way.

## Install and set the defaults

Builds use the system GIO 2.66 or newer and SQLite development libraries,
Rust,
and `pkg-config`.
Installation uses `update-desktop-database` from `desktop-file-utils`.

```sh
# From the repository root.
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:install
```

The install task also makes **Browser Selector** the default handler for every type its desktop entry declares
(`x-scheme-handler/http`,
`x-scheme-handler/https`,
`text/html` and `application/xhtml+xml`),
through `gio mime`,
which writes the `[Default Applications]` group of `~/.config/mimeapps.list` that KDE also reads.
Without a default for `text/html`,
KDE opened a local `.html` file in Calibre,
which declares that type too.
Uninstalling leaves those defaults in place;
pick another handler in KDE System Settings (**Default Applications** and **File Associations**) afterwards.

The install task copies the executable to `~/.local/bin/monochromatic-browser-selector` and
registers `monochromatic.browser-selector.desktop` under the XDG applications directory.
The executable accepts one HTTP URL,
HTTPS URL,
native file URI,
or local path.

## Browser profiles

Plain browser entries use the launchers registered with the desktop.
Automatic profile discovery covers the native Firefox,
Firefox ESR,
Firefox Developer Edition,
and Helium desktop launchers.
Profile choices use standard native desktop commands with a single URL field.
Firefox profiles come from `profiles.ini` and read-only SQLite group databases,
including groups outside the legacy index.
When several Firefox channels are installed,
a profile's compatibility metadata or its group's last-used installation determines which browser can open it.
Helium profiles come from `Local State`.
For Helium wrappers,
the picker keeps the launcher's fixed arguments before the profile flags and target.

## Other systems

Only Linux is built.
What a macOS or Windows version has to provide stands in the files named for Linux or Unix,
each behind a module name that names no system:

- the connection (`connection_between_client_and_server_on_linux.rs`):
  an address for one login,
  listening,
  accepting,
  connecting and the check of the other end's user;
- the desktop session (`desktop_session_on_linux.rs`);
- finding browsers and profiles (`browser_discovery_on_linux.rs`);
  the readers of profile lists (`profiles.rs`) are shared;
- opening with a registered application (`registered_applications_through_gio_on_linux.rs`);
- which files the desktop's interface font is
  (`interface_font_through_fontconfig_on_linux.rs`,
  over `fontconfig_calls_on_linux.rs`);
  the rest of `fonts_of_picker_windows.rs` is shared;
- the color scheme (`color_scheme_from_the_desktop_portal_on_linux.rs`);
  following later changes is Slint's own on Linux;
- the permission to take the focus (`focus_permission_through_winit_on_linux.rs`);
- paths and arguments as bytes (`native_text_as_bytes_on_unix.rs`),
  which macOS can use as it is.

The message format and the request fields are the same everywhere:
a request names the desktop session it came from and the permission to take the focus,
and both may be empty on a system that has none.

## Build and test

```sh
# From the repository root.
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:test
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:test.wayland
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:lint
```

`test` runs the unit tests and the tests of what the programs do without a window.
The unit tests of the fonts compare the interface font with every system font of the machine,
and name each script that has no font there.
`test.wayland` builds the repository's nested compositor and runs both programs inside it,
headless,
each with a home and a runtime folder of its own.
It needs what that compositor needs,
`dbus-daemon`,
`/usr/bin/ln` as a fixture browser,
and `at-spi2-registryd` for reading a window's text.

## Uninstall

Choose replacement defaults in KDE System Settings,
then remove the installed files.

```sh
# From the repository root.
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:uninstall
```

## Moved from the old handover

From lines 41510 to 41515 of the old handover
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md` at `c84e2f1dbf`),
moved verbatim on 2026-11-23:

- **Dependency bumps in `package/browser-selector/desktop-app`** on the owner's "Look into the alert",
  "Bump windows too",
  "Bump rustix" and "Bump slint":
  `tar` 0.4.46 for Dependabot alert 85 (`d6809fccfa`),
  `windows-sys` back to 0.61.2 for five dependents and to 0.59.0 for `rustix` 0.38 (`7f3248ebcd`),
  `slint` and `slint-build` 1.19.0 with 45 packages (`7760586f8a`);
  `rustix` is already at its newest (1.1.6;
  0.38.44 is held by `winit` 0.30.13 under `slint` 1.19,
  and `winit` 0.31 is in beta).
  The package's `lint` task (clippy with `--deny warnings`,
  then `desktop-file-validate`) passes on `7760586f8a`.
