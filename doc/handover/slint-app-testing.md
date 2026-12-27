# Testing Slint apps

How to drive,
inspect and photograph this repository's Slint windows without touching the desktop you work on,
and where their lasting tests are.
It covers the music player (`package/music-player/desktop-app`),
the terminal (`package/terminal/app`),
the browser selector (`package/browser-selector/desktop-app`) and the IDE (`package/ide/app`).
The Windows firewall pop-up runs on Windows only and is not covered.

## What to use when

- **See or drive a built app:**
  the repository's nested Wayland session,
  the first and normal way.
- **Keep a check of what a window does:**
  a test on Slint's testing backend,
  run by the package's `test` task,
  for callbacks,
  models and layout.
- **Keep a check of the built app as a user meets it:**
  a test that starts a nested session itself.
- **Check or draw markup:**
  `slint-viewer`,
  with a component's default values.
- **Reach an element itself:**
  Slint's MCP server,
  inside the nested session,
  for an element's id or value and for actions on it.

## Drive an app in the nested session

The session is a private screen with its own keyboard and pointer.
It hosts one app,
takes commands on a Unix socket,
and with `--headless` opens no window on any desktop.
[Its README](../../package/nested-wayland-session/cli/README.md) lists every option and command.

It needs `socat`,
to talk to the socket,
and `monochromatic-nested-wayland-session`,
a locked tool on this repository's `PATH`
(`pants --no-pantsd run //:chromapm.list` names its version,
`pants --no-pantsd run //:chromapm.install` installs a missing one).
The steps drive the music player.

### Build the app and make a folder for the run

```sh
# shell, from the repository root
pants --no-pantsd export-codegen //package/music-player/desktop-app:build.debug
run="$(mktemp --directory "${XDG_RUNTIME_DIR:?}/slint.XXXXXX")"
mkdir "$run/home"
cp --recursive package/music-player/desktop-app/fixture "$run/music"
echo "$run"
```

The folder holds the app's home,
its music,
the sockets,
the pictures and the log of one run.
Its path is short on purpose:
the session puts D-Bus sockets under `XDG_RUNTIME_DIR`,
and a long path there ends the start with
[`Socket name too long`](../troubleshooting/nested-wayland-gui-test-footguns.md).
The music player writes a hidden folder into the music folder it opens,
so it gets a copy of the fixtures.

### Start the session with the app in it

```sh
# shell, same terminal; the command returns when the session ends
env --ignore-environment PATH="$PATH" HOME="$run/home" XDG_RUNTIME_DIR="$run" NO_COLOR=1 \
  RUST_LOG='info,music_player=debug' \
  monochromatic-nested-wayland-session --headless --size 1280x800 --socket "$run/control.sock" \
  --color-scheme dark --notifications freedesktop --accessibility \
  -- "$PWD/package/music-player/desktop-app/target/debug/music-player" "$run/music" \
  > "$run/session.log" 2>&1
```

- `env --ignore-environment` starts from nothing:
  no `DISPLAY`,
  no `WAYLAND_DISPLAY`
  and no `DBUS_SESSION_BUS_ADDRESS` of your desktop.
- The private `XDG_RUNTIME_DIR` keeps the app away from your sound server and your session bus.
  The music player shows `No sound output` and is silent.
  With your own runtime folder there,
  a Play in the session would sound on your speakers.
- `--color-scheme`,
  `--notifications` and `--accessibility` give the app a private session bus with a fixed color scheme,
  a recorder for its notifications and an accessibility tree.
- The system bus is still the computer's:
  the music player asks RealtimeKit there for a higher priority of its decoding thread.
- An agent runs this command in a `systemd` scope of its own (`AGENTS.md`),
  with `--property=RuntimeMaxSec=` so a forgotten session ends by itself.

### Send commands

```sh
# shell, in a second terminal
run=/run/user/1000/slint.Ab3dEf    # the path the first terminal printed
ask() { printf '%s\n' "$*" | socat -t 30 - "UNIX-CONNECT:$run/control.sock"; }
ask windows
```

Every command answers one line:
`ok`,
`ok <data>` or `err <reason>`.
`-t 30` is the longest `socat` waits for that line;
it returns as soon as the line is there.

Wait until `ask windows` lists the app before the first key or click.
Until then nothing can receive input,
and `key`,
`type` and `click` can still answer `ok`.

### Press keys and click

```sh
# shell, same terminal
ask a11y | tr ';' '\n'        # every element, with bounds=x,y,width,height
ask click 1192 28             # the middle of "Search music", bounds=1168,4,48,48
ask type seek
ask key escape
ask wheel 960 400 0 1         # one notch down at that point
ask drag 300 400 300 200      # press, move, release
```

Points are logical pixels:
a point in a picture divided by the session's scale.
The bounds of `a11y` are picture pixels,
so divide them the same way,
and read them before any `ask scale`:
[after a change of scale some keep their old values](../troubleshooting/slint-accessibility-bounds-keep-the-old-scale-factor.md).
`key` takes key names,
and chords such as `ctrl+shift+f10`.

### Take a picture

```sh
# shell, same terminal
ask screenshot "$run/wide-dark.png"
ask resize 480 800
ask color-scheme light
sleep 2                       # the app draws after the command has answered
ask screenshot "$run/narrow-light.png"
ask scale 2
sleep 2
ask screenshot "$run/narrow-light-at-scale-2.png"
```

A picture holds the last frame the app drew,
and a command's `ok` comes before the app has drawn the change:
without a wait the picture shows the old window.
When a check depends on it,
take pictures a moment apart until two are the same,
then open it and look.
`ok` says the file was written,
not that it shows what you expect.

### Read what the app shows

```sh
# shell, same terminal
ask title
ask a11y | tr ';' '\n'
ask notifications
ask cursor                    # the pointer shape the app asked for
rg --fixed-strings ui_state "$run/session.log" | tail --lines=1
```

- `a11y` gives each element's role,
  name,
  states and bounds,
  from the tree a screen reader reads.
  Names are percent-encoded.
  It gives no values and acts on nothing.
- `notifications` lists what the app sent to the desktop.
- The music player logs a `ui_state` line of JSON as its window changes:
  the page,
  the folder,
  the search text,
  whether it plays.

### End it

```sh
# shell, same terminal
ask quit
```

The command in the first terminal then returns with the app's exit status.
Copy the pictures you keep,
then delete the run folder,
typing its path:
`rm --recursive -- /run/user/1000/slint.Ab3dEf`.

## Other apps

Build the app,
then put its binary after `--` in the command that starts the session.

- **Browser selector:**
  binary `package/browser-selector/desktop-app/target/debug/monochromatic-browser-selector`,
  followed by a link such as `https://example.test/page`.
  Choosing a browser in it starts the real browser,
  which goes to the network,
  so only look.
- **Terminal:**
  binary `package/terminal/app/target/debug/monochromatic-terminal`,
  with `SHELL=/bin/sh` added to the `env` command so that your own shell is not started.
  Its second task puts `libghostty-vt` where the binary looks for it.
- **IDE:**
  its checks host it in the session themselves (`package/ide/app/bin/nested-compositor.ts`);
  see [its README](../../package/ide/app/README.md).

```sh
# shell, from the repository root
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:build.debug
pants --no-pantsd export-codegen //package/terminal/app:build.debug
pants --no-pantsd export-codegen //package/terminal/app:stage.runtime-libs.debug
```

## Slint's MCP server

Slint can run an MCP server inside an app,
answering on `127.0.0.1`.
It adds what the session cannot do:
element ids and type names,
an element's accessible value (a slider's position),
and calls that act on an element or set its value.
Use it for that,
and start the app inside the nested session,
so the app stays private.
The server asks for no password,
so any program on this computer can drive the app while it runs,
and two sessions need two ports.

It is compiled in with the `slint/mcp` feature and starts when `SLINT_MCP_PORT` is set.
`slint-viewer` has it,
so a window's markup can be read with no build,
with its default values.
Make a run folder as for the music player
(the `run=`,
`mkdir` and `echo` lines),
then:

```sh
# shell, from the repository root; the command returns when the session ends
env --ignore-environment PATH="$PATH" HOME="$run/home" XDG_RUNTIME_DIR="$run" NO_COLOR=1 \
  SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types SLINT_EMIT_DEBUG_INFO=1 SLINT_MCP_PORT=9315 \
  monochromatic-nested-wayland-session --headless --size 1280x800 --socket "$run/control.sock" \
  -- slint-viewer --component AppWindow package/music-player/desktop-app/ui/app.slint \
  > "$run/session.log" 2>&1
```

```sh
# shell, in a second terminal, once "ask windows" lists the window
call() {
  curl --silent --write-out '\n' http://127.0.0.1:9315/mcp \
    --header 'Content-Type: application/json' --header 'Accept: application/json, text/event-stream' \
    --data "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"$1\",\"arguments\":$2}}"
}
call list_windows '{}'
call get_window_properties '{"windowHandle":{"index":"1","generation":"1"}}'
call query_element_descendants '{"elementHandle":{"index":"1","generation":"1"},
  "queryStack":[{"matchDescendants":true},{"matchElementAccessibleRole":"Slider"}]}'
call get_element_properties '{"elementHandle":{"index":"2","generation":"1"}}'
```

The handles in these calls come from the answers:
`list_windows` gives `windowHandles`,
`get_window_properties` gives `rootElementHandle`,
and a query gives `elementHandles`.
The server also has `take_screenshot`,
which draws the window once more on its own;
the session's `screenshot` is the picture the app really sent to the screen.

To read an app's live data this way,
build its binary with `--features slint/mcp` and `SLINT_EMIT_DEBUG_INFO=1`,
and start that binary in the session with `SLINT_MCP_PORT`.
The music player and the terminal then let Slint choose the window backend
and set no Wayland app id of their own.
On 2026-12-24 neither could be built with the feature without a download,
so that step was not run:
the server needs `async-net`,
which is in neither package's `Cargo.lock` nor this computer's cargo cache.
A build with the feature therefore changes the `Cargo.lock`;
do not commit that.
The `mcp` tasks of those two packages build with the feature but also start the app,
outside the nested session and on your session bus and sound server,
so they are not the way.
The IDE has no build with this server.

No `.mcp.json` configures these servers:
such a file only points a client at a server that somebody has already started,
while the nested session starts the app itself,
in private and from any shell.

## Lasting tests

### On Slint's testing backend

These open no window and need no session.
`package/music-player/desktop-app/src/ui_*_tests.rs`
and `package/ide/app/src/native/accessible_*_tests.rs` use `i-slint-backend-testing`.
Elements are found with `ElementHandle::find_by_element_id`,
`find_by_element_type_name` or `find_by_accessible_label`;
ids need `SLINT_EMIT_DEBUG_INFO=1` at build,
which the music player's `test` task sets.

```sh
# shell, from the repository root; the word after -- filters by test name
pants --no-pantsd run //package/music-player/desktop-app:test -- ui_settings::
```

A filter that matches no test name fails with `no tests to run`.

### In a nested session

Such a test starts the session with `--headless`,
waits until `windows` lists the app,
sends commands to the socket and reads pictures and logs.

- Rust:
  `package/browser-selector/desktop-app/tests/wayland_boundary.rs`.
- Rust,
  with the start written once:
  [the starter crate](../../package/nested-wayland-session/starting-a-program-in-a-test-rust/README.md)
  gives the app its own home and runtime folder,
  starts it headless with software rendering,
  and waits with a limit.
  [The terminal's window test](../../package-paused/terminal/app/tests/the_built_terminal_starts_the_shell_in_its_window_and_ends_when_it_closes.rs)
  uses it,
  and so does the file manager (GTK,
  not Slint):
  [its timer](../../package-paused/file-manager/app/tests/the_built_file_manager_opens_on_the_start_folder_and_quits.rs)
  and [its closed window](../../package-paused/file-manager/app/tests/the_built_file_manager_ends_when_its_window_is_closed.rs).
- TypeScript:
  [the music player's keyboard run](../../package/music-player/desktop-e2e/README.md),
  which plays into a sound sink of its own,
  so it is where sound is checked.

```sh
# shell, from the repository root
pants --no-pantsd export-codegen //package/browser-selector/desktop-app:test.wayland
pants --no-pantsd export-codegen //package/terminal/app:test.wayland
pants --no-pantsd export-codegen //package/file-manager/app:test.wayland
```

## Markup without the app

```sh
# shell, from the repository root
pants --no-pantsd export-codegen //package/music-player/desktop-app:lint.slint
pants --no-pantsd export-codegen //package/terminal/app:lint.slint
# writes package/terminal/app/target/app.slint.png
pants --no-pantsd export-codegen //package/terminal/app:screenshot
# the music player's main window, with default values
SLINT_ENABLE_EXPERIMENTAL_FEATURES=internal-types slint-viewer --component AppWindow --size 1280x800 \
  --screenshot package/music-player/desktop-app/target/app-window.png package/music-player/desktop-app/ui/app.slint
```

These pictures hold no library and no engine state;
for real data use the session.
The music player's `screenshot` task draws its window too,
into `package/music-player/desktop-app/target/app.slint.png`,
480 by 600 unless `SLINT_SCREENSHOT_WIDTH` and `SLINT_SCREENSHOT_HEIGHT` say otherwise.

---

**Written by Claude** on 2026-12-24 and not yet accepted by the owner.
The commands were run on that day on the owner's Linux workstation.
Not run:
`//:chromapm.install`,
and any build of an app with `slint/mcp`.
