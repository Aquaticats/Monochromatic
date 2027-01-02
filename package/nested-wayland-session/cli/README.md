# nested-wayland-session

EXTREMELY UNSTABLE AND UNFINISHED DO NOT USE

A minimal single-app nested Wayland compositor for GUI testing.
It hosts exactly one Wayland client fullscreen on the real GPU (dmabuf) path,
photographs the framebuffer as a PNG,
injects synthetic pointer and keyboard input,
and takes all of this over a small Unix-socket control API.

It is built on [Smithay][] and installs through `cargo`,
so an automated test can give a GUI app a private,
deterministic screen on any machine,
with no distro package manager
and no system-wide changes.

By default the tool opens a nested window inside the Wayland session you are running in,
minimized on launch and restorable,
so you can look at what the hosted app is doing.
With `--headless` it renders without any display instead,
so it also runs on a bare CI machine or over SSH.
Headless is opt-in only (see [Headless mode](#headless-mode)).

The full rationale,
the on-hardware measurements,
and the source review of every alternative considered are recorded in
[`doc/decision/nested-wayland-session.md`](../../../doc/decision/nested-wayland-session.md) (issue #272).
A plain-language overview is in
[`doc/planning/nested-wayland-session.md`](../../../doc/planning/nested-wayland-session.md).

## What it does

The recordings were made with `--headless --gpu software`,
which runs on a machine with no graphics card.
Each scenario's shell start-up compiles a small Wayland client,
`tiny-window`,
from a source file beside the scenario with `wayland-scanner` and `gcc`.
The client fills its window with a colour built from three channel bits and toggles one bit on `r`,
`g` or `b`.
`RUST_LOG=warn` keeps only warnings and errors in the log.
The session runs in the background and writes its log to `nws.log`;
the same shell sends control commands through `nc -N -U nws.sock`.
Each picture opens the recording in a player where you can pause,
seek and copy the text.

Host a client with no display,
take a screenshot,
type `r` into it and take a second screenshot:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/nested-wayland-session/cli/asset/readme/headless-screenshot-and-input-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/headless-screenshot-and-input-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/headless-screenshot-and-input-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/headless-screenshot-and-input-in-zsh-still-light.svg">
<img src="asset/readme/headless-screenshot-and-input-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: a headless nested Wayland session starts a small client, cat shows the session log, screenshot before.png writes a PNG, type r recolours the client, screenshot after.png writes a second PNG, and file reports both as 320 x 200 PNGs.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/nested-wayland-session/cli/asset/readme/headless-screenshot-and-input-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/headless-screenshot-and-input-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/headless-screenshot-and-input-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/headless-screenshot-and-input-in-bash-still-light.svg">
<img src="asset/readme/headless-screenshot-and-input-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: a headless nested Wayland session starts a small client, cat shows the session log, screenshot before.png writes a PNG, type r recolours the client, screenshot after.png writes a second PNG, and file reports both as 320 x 200 PNGs.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/nested-wayland-session/cli/asset/readme/headless-screenshot-and-input-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/headless-screenshot-and-input-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/headless-screenshot-and-input-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/headless-screenshot-and-input-in-fish-still-light.svg">
<img src="asset/readme/headless-screenshot-and-input-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: a headless nested Wayland session starts a small client, cat shows the session log, screenshot before.png writes a PNG, type r recolours the client, screenshot after.png writes a second PNG, and file reports both as 320 x 200 PNGs.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/nested-wayland-session/cli/asset/readme/headless-screenshot-and-input-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/headless-screenshot-and-input-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/headless-screenshot-and-input-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/headless-screenshot-and-input-in-pwsh-still-light.svg">
<img src="asset/readme/headless-screenshot-and-input-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: a headless nested Wayland session starts a small client, cat shows the session log, screenshot before.png writes a PNG, type r recolours the client, screenshot after.png writes a second PNG, and file reports both as 320 x 200 PNGs.">
</picture>
</a>

</details>

The session wrote `before.png` and `after.png` itself:
before typing `r` the window is yellow with a blue square,
and after typing `r` it is green with a magenta square.

<img src="https://monochromatic-lfs.aquaticat.workers.dev/0c3e69e693add91df140727df765deb9a849513ea2c00701f15533130ffbdab4/package/nested-wayland-session/cli/asset/readme/headless-screenshot-and-input-before.png" width="320" height="200" alt="320 x 200 screenshot before typing r: a yellow window with a blue square in the middle."> <img src="https://monochromatic-lfs.aquaticat.workers.dev/6fedffa8283ba56e7e0a83d00464f4490613e3f025e47f2433a6328e8152225b/package/nested-wayland-session/cli/asset/readme/headless-screenshot-and-input-after.png" width="320" height="200" alt="320 x 200 screenshot after typing r: a green window with a magenta square in the middle.">

Resize the screen and change the output scale while a client runs:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/nested-wayland-session/cli/asset/readme/resize-and-scale-in-zsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/resize-and-scale-in-zsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/resize-and-scale-in-zsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/resize-and-scale-in-zsh-still-light.svg">
<img src="asset/readme/resize-and-scale-in-zsh-animated-light.svg" width="1024" alt="Terminal recording: a headless nested Wayland session takes a 320 x 200 screenshot, resize 480 240 makes the client repaint larger, scale 2 doubles the physical size, and file reports the three PNG sizes as 320 x 200, 480 x 240 and 960 x 480.">
</picture>
</a>

<details>
<summary>The same in bash, fish and PowerShell</summary>

In bash:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/nested-wayland-session/cli/asset/readme/resize-and-scale-in-bash.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/resize-and-scale-in-bash-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/resize-and-scale-in-bash-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/resize-and-scale-in-bash-still-light.svg">
<img src="asset/readme/resize-and-scale-in-bash-animated-light.svg" width="1024" alt="Terminal recording in bash: a headless nested Wayland session takes a 320 x 200 screenshot, resize 480 240 makes the client repaint larger, scale 2 doubles the physical size, and file reports the three PNG sizes as 320 x 200, 480 x 240 and 960 x 480.">
</picture>
</a>

In fish:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/nested-wayland-session/cli/asset/readme/resize-and-scale-in-fish.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/resize-and-scale-in-fish-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/resize-and-scale-in-fish-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/resize-and-scale-in-fish-still-light.svg">
<img src="asset/readme/resize-and-scale-in-fish-animated-light.svg" width="1024" alt="Terminal recording in fish: a headless nested Wayland session takes a 320 x 200 screenshot, resize 480 240 makes the client repaint larger, scale 2 doubles the physical size, and file reports the three PNG sizes as 320 x 200, 480 x 240 and 960 x 480.">
</picture>
</a>

In PowerShell:

<a href="https://aquaticats.github.io/Monochromatic/?recording=package/nested-wayland-session/cli/asset/readme/resize-and-scale-in-pwsh.cast">
<picture>
<source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: dark)" srcset="asset/readme/resize-and-scale-in-pwsh-still-dark.svg">
<source media="(prefers-color-scheme: dark)" srcset="asset/readme/resize-and-scale-in-pwsh-animated-dark.svg">
<source media="(prefers-reduced-motion: reduce)" srcset="asset/readme/resize-and-scale-in-pwsh-still-light.svg">
<img src="asset/readme/resize-and-scale-in-pwsh-animated-light.svg" width="1024" alt="Terminal recording in PowerShell: a headless nested Wayland session takes a 320 x 200 screenshot, resize 480 240 makes the client repaint larger, scale 2 doubles the physical size, and file reports the three PNG sizes as 320 x 200, 480 x 240 and 960 x 480.">
</picture>
</a>

</details>

With the software renderer there is no render node,
so `nws.log` also warns that dmabuf falls back to version 3,
as [Choosing the GPU](#choosing-the-gpu) describes.

Known issue:
the two `Erroneous EGL call didn't set EGLError` warnings come from Smithay's EGL wrappers
and do not name the call that produced them;
[issue 1055](https://github.com/Aquaticats/Monochromatic/issues/1055) tracks identifying them.

### All features

- Gives exactly one app a private nested screen and keeps it fullscreen.
- Runs the real GPU render path:
   it imports the client's `zwp_linux_dmabuf_v1` buffers
  (v4 modifier feedback,
   v3 fallback) into a GLES renderer,
   the same path a real user gets,
   so the app is checked the way it actually draws.
- Shuts down cleanly when the hosted app exits,
   propagating the app's exit code.
  A hosted app that a signal killed is reported as `128` plus the signal number,
   never as success.
- Closing the nested window asks the hosted app to close,
   the same as `quit`,
   then stops with the app's exit code.
- Saves a screenshot of the current frame as a PNG when asked.
- Records a frame sequence at a steady 60fps that holds even when the hosted app is laggy
  or resource-hungry (with optional systemd CPU isolation of the app).
- Clicks at a point (single,
   double,
   or with modifier keys held),
   drags with intermediate motion,
   scrolls with notches,
   fractional notches,
   or touchpad pixels,
   presses any key a person can press (chords,
   raw codes,
   holds with the client's own key repeat),
   and types any Unicode text into the app.
- Hosts several windows,
   returns keyboard focus to the window underneath when a dialog closes,
   and can ask a window to close.
- Reports the cursor shape the app shows,
   and the accessibility tree it publishes.
- Starts a real Orca screen reader in an isolated session when `--screen-reader orca` is given,
   and records what it speaks for tests to assert on.
- Moves the pointer without pressing anything,
   so the app sees real hover (enter,
   motion,
   and leave) events.
- Presses a mouse button and holds it across a pause or a movement,
   then releases it,
   so long-press and pressed-state behaviour can be tested.
- Reports the window title and app ID the app set,
   and follows each change the app makes at runtime.
- Records the taskbar progress the app publishes on the private bus
   (`com.canonical.Unity.LauncherEntry.Update`),
   so a test can check the progress bar the app would show on its taskbar icon.
- Provides an isolated clipboard through wlr-data-control and ext-data-control,
  sharing the nested seat's regular clipboard with `wl_data_device` clients.
- Changes the nested screen size.
- Sets an integer or fractional output scale at startup and switches it while the app runs,
  so the app is seen re-rendering for another display scale.
- Serves a private dark or light appearance preference and switches it while the app runs,
  without touching the host desktop theme.
- Serves a private accent color the same way,
   and changes it while the app runs.
- Records the desktop notifications and Plasma job views the app sends,
   on the private bus only,
  and sends back the close,
   action,
   pause,
   resume,
   and cancel signals a desktop would,
  so an app's notification and job progress code can be tested without a notification daemon.
  The compositor draws nothing for them.
- Keeps the hosted app drawing when its own window is hidden or the host session is locked,
  so screenshots show the app's current frame.
- Renders with no display at all when `--headless` is given,
  through EGL on a GPU render node you choose with `--gpu` or on Mesa's software rasterizer,
  with the same control commands,
  screenshots,
  recordings,
  and input.
  The nested window stays the default;
  see [Headless mode](#headless-mode) and [Choosing the GPU](#choosing-the-gpu).
- Answers every control command with a plain machine-readable `ok`/`err` line.
- Drives the session's Orca with real key presses and Orca D-Bus commands,
  reads what Orca says without sound,
  and can pass each utterance to the user's own speech service with `--screen-reader-audible-voice`;
  see [Screen reader (Orca)](#screen-reader-orca).
- Starts fcitx in a private session bus and HOME with `--input-method`,
  serves `text-input-v3` and `input-method-v2`,
  draws the candidate window below the caret's line in screenshots,
  and answers the unfinished text,
  committed text,
  caret and candidate place as numbers with `ime`;
  see [Input method (fcitx)](#input-method-fcitx).

## Requirements

At build time (supplied by the CachyOS build container,
see [Building](#building-and-testing)):
`wayland`,
`libxkbcommon`,
`libdrm`
(on Fedora,
`wayland-devel`,
`libxkbcommon-devel`,
and `libdrm-devel`),
plus a Rust toolchain.

At run time (present on virtually every Linux desktop):
`libwayland-client`,
`libwayland-egl`,
`libxkbcommon`,
`libEGL`,
`libGLESv2`,
`libdrm`,
`dbus-daemon` when `--color-scheme`,
`--accent-color`,
`--notifications`,
`--launcher-log`,
`--input-method`,
`--accessibility`,
or `--screen-reader` is used,
`fcitx5` with `fcitx5-chinese-addons` when `--input-method` names Pinyin or Shuangpin is used,
`at-spi2-registryd` (from `at-spi2-core`) and `speech-dispatcher` when `--accessibility` or `--screen-reader` is used,
and `orca`,
`bubblewrap`,
`procps` (`pgrep`),
and the Orca GSettings schema when `--screen-reader orca` is used,
and either a running Wayland session
(the default is a nested winit client of an existing Wayland compositor) or,
with `--headless`,
a DRM render node that Mesa's EGL can open
(a readable `/dev/dri/renderD*`) or Mesa's software rasterizer,
which is `llvmpipe` (the `EGL_MESA_device_software` device) and part of the standard Mesa packages.
With `--headless --gpu software`,
and with `--gpu auto` on a machine where no GPU can be opened,
the software rasterizer is the only requirement;
`--list-gpus` shows whether this host has it.

## Install

A source build compiles the crate:

```sh
cargo install --locked monochromatic-nested-wayland-session
```

To fetch a prebuilt binary instead of building from source,
use [`cargo-binstall`][]:

```sh
cargo binstall monochromatic-nested-wayland-session
```

## Usage

`--help` or `-h` prints generated help and exits successfully without opening Wayland.
`--version` reports the binary version without starting the compositor.
Clap handles parent options only until the child command begins:
`app --help` and `-- app --help` both forward `--help` to the child.
Unknown options before the child remain usage errors.
Clap uses exit 2 for usage errors instead of the former generic exit 1;
help/version use exit 0.
Joined values such as `--size=800x600` are also accepted.

```txt
monochromatic-nested-wayland-session [--socket PATH] [--size WIDTHxHEIGHT]
    [--scale SCALE] [--color-scheme dark|light] [--accent-color RRGGBB]
    [--notifications none|freedesktop|kde] [--launcher-log] [--accessibility]
    [--screen-reader orca] [--screen-reader-settings PATH] [--at-driver PORT]
    [--screen-reader-audible-voice]
    [--repeat-rate PER_SECOND] [--repeat-delay MS] [--isolate]
    [--app-cpu-quota PCT] [--app-cpu-weight N] [--app-memory-max SIZE] [--app-tasks-max N] [--headless [--gpu auto|software|NODE]] [--] COMMAND [ARG...]
monochromatic-nested-wayland-session --list-gpus
```

- `--socket PATH` enables the control API on a Unix socket at `PATH`.
   Omitted,
   the tool just hosts the app with no control channel.
- `--size WIDTHxHEIGHT` sets the initial nested-screen size in logical pixels (default `1280x720`).
  At the default scale 1 a logical pixel is a physical pixel.
- `--scale SCALE` sets the initial output scale (default `1`),
  from `0.5` to `3` in steps of 1/120,
   such as `1.25`,
   `1.5`,
   or `2`.
  The `scale` control command switches it while the client runs;
  see [Change the output scale](#change-the-output-scale).
- `--color-scheme dark|light` gives the hosted client a private XDG Settings portal with deterministic appearance.
  It does not change the host desktop theme.
  The `color-scheme` control command switches it while the client runs.
- `--accent-color RRGGBB` gives the hosted client a private XDG Settings portal that serves this accent color
  as six hexadecimal digits,
   such as `3584E4`.
  It starts the same portal as `--color-scheme`,
   and the two options can be combined.
  The `accent-color` control command changes it while the client runs;
  see [Set the accent color](#set-the-accent-color).
- `--notifications none|freedesktop|kde` chooses which recording notification services the private bus serves.
  `none` is the default:
   the bus offers no notification service,
   as before,
  and a client's call to one gets `org.freedesktop.DBus.Error.ServiceUnknown`.
  `freedesktop` serves `org.freedesktop.Notifications`.
  `kde` serves that and Plasma's job view server `org.kde.kuiserver`.
  The `notification*` and `job*` control commands read and drive them;
  see [Observe notifications and Plasma jobs](#observe-notifications-and-plasma-jobs).
- `--launcher-log` gives the hosted client the private session bus without a color scheme,
  and records the taskbar progress the client publishes on it.
  The `launcher`,
   `launcher-log`,
   and `launcher-clear` control commands read that record;
  see [Observe taskbar progress](#observe-taskbar-progress).
  The record is kept whenever the private bus runs,
   so `--color-scheme` alone also records it.
- `--accessibility` serves a real private AT-SPI accessibility bus.
  It starts a second private `dbus-daemon` with a socket under `XDG_RUNTIME_DIR` and no service directories,
  starts the host's `at-spi2-registryd` explicitly on that bus,
  and keeps answering `org.a11y.Bus` (with the new bus address) and `org.a11y.Status` on the private session bus.
  The `a11y` control command reads the tree from that bus through the real registry;
  see [Read the accessibility tree](#read-the-accessibility-tree).
- `--screen-reader orca` starts the private session bus,
  the private accessibility bus and its registry,
  the private speech capture,
  and the host's Orca isolated with `bubblewrap`,
  then starts the hosted command only after Orca has registered its event listeners.
  Orca gets an empty temporary home,
  default settings with sound and braille off,
  and Orca's debug log is kept for diagnosis.
  The session serves `org.freedesktop.a11y.KeyboardMonitor` on the private session bus
  so Orca shortcuts pressed through `key` reach Orca and grabbed keys do not reach the hosted app,
  and the `orca` control command runs Orca commands through Orca's D-Bus interface.
  The `speech` control command reads what Orca spoke;
  see [Screen reader (Orca)](#screen-reader-orca).
- `--screen-reader-settings PATH` loads an Orca GSettings keyfile into the per-session settings file,
  on top of the defaults (`--screen-reader orca` only).
  `PATH` uses the GLib keyfile group and key syntax,
  such as `[org/gnome/orca/default/speech]` and `verbosity-level=0`;
  see [Screen reader (Orca)](#screen-reader-orca).
- `--at-driver PORT` serves the W3C AT Driver draft over WebSocket from the screen reader session on `127.0.0.1:PORT`,
  with a random per-session secret in the URL path;
  off unless given,
  and requires `--screen-reader orca`.
  See [AT Driver endpoint](#at-driver-endpoint).
- `--screen-reader-audible-voice` makes a screen reader session pass each recorded utterance to the user's
  speech service after recording it
  (off by default,
  `--screen-reader orca` only).
  The service is the session's `SPEECHD_ADDRESS` when set,
  otherwise `unix_socket:$XDG_RUNTIME_DIR/speech-dispatcher/speechd.sock`.
  Recording and `speech` answers are the same with or without the flag,
  Orca's sandbox still sees only the private speech address,
  and an unreachable service is an error naming it;
  see [Screen reader (Orca)](#screen-reader-orca).
- `--repeat-rate PER_SECOND` (default `25`) and `--repeat-delay MS` (default `200`) are the key repeat pair
  announced to clients with `wl_keyboard.repeat_info`.
  A rate of `0` tells clients not to repeat;
  the protocol then leaves repeating to the compositor,
  and this one sends no repeats.
  The `repeat-info` control command changes the pair while the app runs;
  see [Keyboard input](#keyboard-input).
- `--isolate` launches the hosted app inside a resource-controlled systemd scope so a
  greedy app cannot starve the capture pipeline (see [60fps recording](#60fps-recording)).
  It degrades to a direct launch,
   with a warning,
   when `systemd-run` is missing or the user manager does not answer a scope probe.
- `--app-cpu-quota PCT` overrides the app's CPU cap under `--isolate`,
   in percent of one core (`800` means eight cores' worth).
   The accepted range is `1` to `21474836`,
   the largest whole percent systemd 262's `CPUQuota` parser takes
   (values over 100 are valid for more than one core).
   Default:
   leave roughly a quarter of the machine free for the compositor.
- `--app-cpu-weight N` overrides the app's systemd `CPUWeight` (1 to 10000) under `--isolate`.
   Default:
   a low weight,
   so the app yields to the compositor under contention.
- `--app-memory-max SIZE` overrides the app's systemd `MemoryMax` under `--isolate`
   (for example `4G`,
   `512M` or `infinity`).
   Default:
   `4G`,
   about thirty times the resident peak of the music player over a full end-to-end run.
- `--app-tasks-max N` overrides the app's systemd `TasksMax` under `--isolate`.
   Threads count as well as processes.
   Default:
   `512`,
   about eight times the thread count of the music player in the same run.
- Under `--isolate` the app scope also carries a fixed `IOWeight` of 10 (a tenth of systemd's default disk share),
   which no option raises.
- `--headless` renders with surfaceless EGL on the GPU render node instead of a nested window.
  No parent display is used or needed,
  and no window appears anywhere.
  It is never chosen automatically;
  see [Headless mode](#headless-mode).
- `--gpu GPU` chooses the device a headless session renders on,
  and is valid only together with `--headless`.
  `auto` (the default) is today's behavior with a safety net:
  Mesa's default render node,
  then the other render nodes,
  then software rendering.
  `software` is Mesa's CPU rasterizer.
  A path such as `/dev/dri/renderD128` names one render node.
  An explicit choice never falls back to another device.
  The nested window renders on the GPU of its parent compositor,
  which this tool cannot choose,
  so `--gpu` without `--headless` is an error that says so;
  see [Choosing the GPU](#choosing-the-gpu).
- `--list-gpus` prints the devices `--gpu` accepts and exits,
  with no client command and no display needed.
- `COMMAND [ARG...]` is the single client to host.
   Everything after `--` (or the first non-flag token) is the command,
   run with `WAYLAND_DISPLAY` pointed at the nested socket.

Host an app and drive it from a script:

```sh
# Terminal 1: start the compositor with a control socket.
monochromatic-nested-wayland-session --socket /tmp/nws.sock --size 800x600 -- my-app

# Terminal 2: drive it (any tool that speaks a Unix socket works; nc shown here).
printf 'screenshot /tmp/before.png\n' | nc -N -U /tmp/nws.sock   # => ok
printf 'type hello\nkey enter\n'      | nc -N -U /tmp/nws.sock   # => ok\nok
printf 'resize 500 400\n'             | nc -N -U /tmp/nws.sock   # => ok
printf 'screenshot /tmp/after.png\n'  | nc -N -U /tmp/nws.sock   # => ok
printf 'quit\n'                       | nc -N -U /tmp/nws.sock   # => ok
```

`-N` makes OpenBSD `nc` close its socket after sending the input,
so each command returns once the reply arrives.

The socket is owner-only:
its mode is `0600`,
whatever the umask of the process that starts the session,
so only the user who started it can connect.
The `/tmp` path above is a convenience for a single-user machine;
the mode,
not the directory,
is what keeps other local users out.
See [Who can connect](#who-can-connect).

### Headless mode

`--headless` hosts the app with no parent display.
The compositor opens `EGL_MESA_platform_surfaceless` on the DRM render node,
renders into offscreen buffers,
and imports the client's `zwp_linux_dmabuf_v1` buffers on the GPU exactly as the nested window does.
It opens no window,
so nothing ever appears on the desktop of the machine it runs on,
and it runs from a bare TTY,
an SSH session,
or a CI job that has no Wayland desktop.
The control socket,
`screenshot`,
`record`,
seat input,
the private session bus,
and the accessibility tree behave as in the nested window.
Only the display and render backend differ.

```sh
# No Wayland display: the app is drawn on the GPU and photographed.
env --unset=WAYLAND_DISPLAY --unset=WAYLAND_SOCKET monochromatic-nested-wayland-session --headless --socket /tmp/nws.sock --size 800x600 -- my-app
```

Headless is opt-in,
and the nested window stays the default in every case,
including when the tool is started from a script.
The nested window is minimized on launch but can be restored,
which is the way to see what a hosted app is doing while a test or a repro runs.
A headless session has no window to restore,
so the only view of it is a `screenshot` or a `record`.
For that reason the tool never switches to headless by itself:
with no Wayland desktop and no `--headless`,
the start fails and the message says it needs a Wayland desktop and names `--headless` as an option.
An explicit flag rather than detection is also the only choice that behaves the same for a script run from a desktop
and the same script run in CI:
a flag is visible in the command line,
whereas a choice made from whichever display variables happen to be set would change what a command does
depending on where it runs.
A command line without `--headless` behaves exactly as before.

When `--headless` is given and a parent Wayland display variable is set anyway,
the parent is left unused and the log says so.
The hosted app never sees the parent display either way:
the compositor strips `WAYLAND_SOCKET`,
`DISPLAY`,
and `XAUTHORITY` from the app's environment and points `WAYLAND_DISPLAY` at its own socket.

Which device renders is chosen with `--gpu`;
without it Mesa's default render node is used as before,
and the log line `headless: surfaceless EGL display opened on this device` carries the node it opened.
See [Choosing the GPU](#choosing-the-gpu) for the other choices,
the software rasterizer,
and what happens on a machine with no usable GPU.

Use `pants --no-pantsd export-codegen //package/nested-wayland-session/cli:inspect.headless` to verify the built release binary.
The task removes every parent display variable from the compositor's environment,
hosts a Slint client with the `winit-femtovg` renderer,
and checks the screenshots,
a click that changes the second screenshot,
`resize` and `scale`,
the frame callback rate,
that a decoy parent socket receives no connection,
and that a start with no Wayland desktop and no flag fails saying it needs a Wayland desktop and naming `--headless`.
It needs `slint-viewer`.

### Choosing the GPU

A headless session has no parent compositor whose GPU it could inherit,
so `--gpu` names the device:

```sh
# List what this host offers, then pick one.
monochromatic-nested-wayland-session --list-gpus
monochromatic-nested-wayland-session --headless --gpu /dev/dri/renderD128 --socket /tmp/nws.sock -- my-app
monochromatic-nested-wayland-session --headless --gpu software --socket /tmp/nws.sock -- my-app
```

`--list-gpus` prints one line per device.
Each line starts with the value to pass to `--gpu`,
then the PCI id and kernel driver from sysfs and the Mesa renderer string,
for example `/dev/dri/renderD128 pci=1002:7480 driver=amdgpu renderer=AMD Radeon RX 7600 (radeonsi, ...)`,
and `software renderer=llvmpipe (LLVM 22.1.8, 256 bits)`.
A device Mesa lists but cannot open shows `unusable:` and the reason.
The last line names the device `auto` uses on this host.

The three choices are:

- `auto` is the default and,
  on a machine with a usable GPU,
  behaves as headless did before the option existed.
  Mesa's default render node is tried first.
  If it cannot be opened or initialized,
  or if Mesa answers with its CPU rasterizer because it found no node it can use,
  the other render nodes are tried in path order,
  and software rendering is the last resort.
  Only `auto` falls back.
  When it does,
  the log says so at info level with every attempt and why it failed:
  `headless: auto fell back because earlier devices could not be used`,
  followed by `headless: rendering on this device`.
- `software` renders with Mesa's `llvmpipe` on the CPU and opens no GPU.
  It starts only if Mesa lists a software device;
  otherwise the start fails and says so.
- A render node path such as `/dev/dri/renderD128` renders on that GPU.
  The path is matched to EGL's devices by device number,
  so a `/dev/dri/by-path/...-render` symlink works.
  A primary node such as `/dev/dri/card0` is refused with the render node to use instead.
  If the node cannot be used,
  the start fails with a message that names the node,
  the reason,
  and the devices this host offers.
  An explicit choice never falls back to another device,
  so a script that asks for one GPU never silently renders on another or on the CPU.

When every attempt of `auto` fails,
the start fails and lists each attempt in order with its reason.
The `gpu` control command answers which device is in use:
`ok device=/dev/dri/renderD129 choice=auto fallback=no renderer=...`,
where `device` is a render node path or `software`,
`fallback` is `yes` when `auto` used a later attempt than the first,
and the renderer string comes last because it contains spaces.
The nested window answers `device=parent choice=parent`.

The hosted client renders on the same device as the compositor.
A client that uses EGL on Wayland follows the `zwp_linux_dmabuf_v1` default feedback,
which names the compositor's render node,
so it allocates its buffers on that GPU.
Two environment variables of the caller would pull it elsewhere,
and the compositor sets the child's environment from the final choice:

- `software` sets `LIBGL_ALWAYS_SOFTWARE=1` for the child.
  A software device has no render node to name,
  so the compositor advertises `zwp_linux_dmabuf_v1` version 3 without feedback,
  and the client's Mesa draws on the CPU into `wl_shm` buffers,
  which the compositor composites like any other client buffer.
  The software device lacks `EGL_WL_bind_wayland_display`,
  so the legacy `wl_drm` global is not offered either,
  and no client is pointed at a DRM node.
- An explicit choice,
  or a fallback,
  removes `DRI_PRIME` from the child's environment.
  With `DRI_PRIME` set in the compositor's environment,
  the client on the test host held DRM nodes of both GPUs open,
  while without it the client held only the compositor's node.
  `auto` without a fallback leaves the child's environment exactly as it was.

On a host with an integrated AMD GPU,
a discrete AMD GPU,
and Mesa 26.2
([the decision](../../../doc/decision/nested-wayland-session.md#headless-surfaceless-mode-in-the-first-version)
records the nodes and the measurements),
each node rendered offscreen and imported a Slint client's dmabufs,
the client held open only the chosen node,
and the software device rendered the same client into `wl_shm` buffers with no DRM node open.
`inspect:headless-gpu` repeats this for every device the host lists.

Limits:

- A client that picks its own Vulkan adapter (a `wgpu` or Vulkan renderer) is not steered by these variables,
  and this was not measured.
  A client that uses EGL or OpenGL on Wayland follows the compositor.
- `LIBGL_ALWAYS_SOFTWARE=1` in the compositor's own environment makes Mesa list only the software device,
  so a GPU choice then fails and the message says why.
- The listing and the choice cover the devices Mesa's EGL lists.
  A GPU without a Mesa driver does not appear.

### Isolated clipboard

Hosted clients receive the nested `WAYLAND_DISPLAY` without inherited `WAYLAND_SOCKET`,
`DISPLAY`,
or `XAUTHORITY`.
This prevents clipboard libraries from falling back to the host X11 clipboard.
No host clipboard synchronization is provided.
Clients connected to the nested socket can exchange text and other MIME payloads.
Primary selection is not advertised,
and clipboard data is not persisted after its owner exits.

Use `pants --no-pantsd export-codegen //package/nested-wayland-session/cli:inspect.clipboard` to verify the built release binary.
The task requires `wl-copy` and `wl-paste`,
launches a separate nested session,
checks text and binary round-trips,
clears each selection,
and checks clean producer shutdown.
It asserts child display isolation before touching any clipboard.

### Isolate dark and light appearance

Use explicit color schemes for GUI snapshots:

```sh
monochromatic-nested-wayland-session --color-scheme dark -- my-app
monochromatic-nested-wayland-session --color-scheme light -- my-app
```

The fixture starts a private session bus and minimal `org.freedesktop.portal.Settings` service,
then sets `DBUS_SESSION_BUS_ADDRESS` only for the hosted client.
The parent compositor and desktop environment remain untouched.
The private bus intentionally does not expose unrelated host session services,
such as file-chooser portals.
Notification services exist on it only when `--notifications` asks for them,
and then they are the recording fakes described in
[Observe notifications and Plasma jobs](#observe-notifications-and-plasma-jobs),
never the host's.
It also cannot start any:
its configuration has no service directories and no includes,
so a client's request to start a service fails at once with `org.freedesktop.DBus.Error.ServiceUnknown`,
and no program named in a host `.service` file runs.
Slint asks for the accessibility bus `org.a11y.Bus` this way and continues without it,
unless `--accessibility` serves one.
Use this option for deterministic appearance tests whose client does not need those services.
Without `--color-scheme`,
`--accent-color`,
`--notifications`,
`--launcher-log`,
or `--accessibility`,
the hosted client inherits its usual session bus.
With `--launcher-log` alone the client gets the same private bus but no Settings portal,
so a toolkit that asks for appearance receives `ServiceUnknown` there.

The Settings service answers the way `xdg-desktop-portal` does,
because toolkits are written for that:
`ReadOne` carries the setting inside one variant,
and the deprecated `Read` inside two,
which is the pair libadwaita 1.10 unwraps before it applies a color scheme or an accent color.
A GTK 4 dialog such as `zenity` reads that pair and draws its window in the nested session.

Normal shutdown removes the private socket directory.
A forced `SIGKILL` bypasses directory cleanup and can leave its PID-named temporary directory behind,
though the process group the session started ends with it.

#### Switch appearance while the client runs

Start with a control socket and either explicit value,
then send `color-scheme` on the socket:

```sh
monochromatic-nested-wayland-session --socket /tmp/nws.sock --color-scheme dark -- my-app

printf 'color-scheme light\n' | nc -N -U /tmp/nws.sock   # => ok changed
printf 'color-scheme light\n' | nc -N -U /tmp/nws.sock   # => ok unchanged
```

A change replaces the value the private portal serves through `ReadOne`,
`Read`,
and `ReadAll`,
then emits `org.freedesktop.portal.Settings.SettingChanged` on the private bus
with the arguments `org.freedesktop.appearance`,
`color-scheme`,
and the new value as a variant holding an unsigned integer
(`1` for dark,
`2` for light).
Requesting the value already served answers `ok unchanged` and emits nothing,
because the portal defines that signal as emitted when a setting changes.

The command only ever uses the private portal started by `--color-scheme`.
A session started without that option serves no color scheme,
even when `--launcher-log` started the private bus or `--accent-color` started the portal,
so the command answers `err` and names the option to add;
it never falls back to the session bus the compositor itself inherited.

Use `pants --no-pantsd export-codegen //package/nested-wayland-session/cli:inspect.color-scheme` to verify the built release binary.
The task requires `gdbus`,
`dbus-daemon`,
`dbus-monitor`,
`dbus-send`,
and `slint-viewer`.
It hosts a Slint scene that reports every `Palette.color-scheme` value the toolkit applies,
watches the private bus,
switches in both directions,
and checks screenshots and recorded frames.
The compositor's own session-bus environment points at a disposable decoy bus for the run,
and the task requires that the decoy saw no connection and no portal signal.
It prints the directory holding its evidence.

Never change the host desktop theme to produce fixture screenshots.
Use this option for isolated dark and light scenes.
See [`doc/troubleshooting/slint-nested-color-scheme-portal.md`](
../../../doc/troubleshooting/slint-nested-color-scheme-portal.md) for Slint's D-Bus lookup and the isolation design.

### Set the accent color

`--accent-color RRGGBB` makes the private appearance portal answer `org.freedesktop.appearance` `accent-color`.
The value is exactly six hexadecimal digits in either case,
with no `#` and no alpha:

```sh
monochromatic-nested-wayland-session --socket /tmp/nws.sock --accent-color 3584E4 -- my-app

printf 'accent-color FF7800\n' | nc -N -U /tmp/nws.sock   # => ok changed
printf 'accent-color FF7800\n' | nc -N -U /tmp/nws.sock   # => ok unchanged
```

The portal serves the setting as the XDG `(ddd)` structure of three doubles between 0 and 1,
each channel divided by 255,
so `FF7800` is `(1.0, 0.47058823529411764, 0.0)`.
This is the shape Slint's winit backend reads (`xdg_desktop_settings.rs`,
`downcast_ref::<(f64, f64, f64)>()`),
through `ReadOne` at startup and `SettingChanged` afterwards.
A change emits `SettingChanged` with the arguments `org.freedesktop.appearance`,
`accent-color`,
and the structure as a variant (wire signature `ssv`).
Asking for the color already served answers `ok unchanged` and emits nothing.

Each setting is served only when its own option was given.
A session started with `--accent-color` alone answers the color scheme with `NotSupported`
and refuses `color-scheme`,
which names `--color-scheme`.
A session started with `--color-scheme` alone does the same for the accent color,
as it always did,
and `accent-color` answers `err` naming `--accent-color RRGGBB`.
Neither verb falls back to the session bus the compositor itself inherited.

Use `pants --no-pantsd export-codegen //package/nested-wayland-session/cli:inspect.accent-color` to verify the built release binary.
It requires `gdbus`,
`dbus-daemon`,
`dbus-monitor`,
`dbus-send`,
and `slint-viewer`.
It hosts a Slint scene that reports the hue of `Palette.accent-background`,
switches the color,
and checks the setting,
the bus signal,
and the toolkit's hue,
with the same decoy session bus as the color-scheme task.

### Change the output scale

Start at a scale,
or switch it while the client runs:

```sh
monochromatic-nested-wayland-session --socket /tmp/nws.sock --size 1100x660 --scale 1.25 -- my-app

printf 'scale 2\n' | nc -N -U /tmp/nws.sock   # => ok changed
printf 'scale 2\n' | nc -N -U /tmp/nws.sock   # => ok unchanged
```

Sizes map the way they do on a desktop with a scaled output:

- `--size` and `resize` set the logical size,
  which the hosted window is configured with.
- The physical framebuffer,
  which `screenshot` and `record` capture,
  is the logical size times the scale,
  rounded half away from zero as `wp_fractional_scale_v1` prescribes for toplevel surfaces.
  `--size 1100x660` captures 1100x660 at scale 1,
  2200x1320 at scale 2,
  and 1375x825 at scale 1.25.
- `click`,
  `wheel`,
  and `drop-file` take logical coordinates at every scale,
  so one command hits the same element whatever the scale.
  Screenshot pixel (x,
   y) is the logical point (x / scale,
   y / scale).
- `scale` keeps the logical size,
  so the client sees a scale change without a resize,
  the way a window keeps its size when it moves to an output with another scale.
  `resize` keeps the scale.

A `resize` or `scale` that changes the screen while a recording runs also answers the frame requests of the hosted
client at once.
It sends the frame callbacks,
and flushes,
right after the new configure and the new scale,
so the client can draw and commit the new size before the next capture instead of one capture later.
Without it the recorder tick was the only sender of frame callbacks while recording,
and a toolkit on winit (Slint,
for one) holds its redraw until the callback of its previous frame arrives,
so a size that reached the client between two ticks was drawn after the next capture.
That capture then showed the previous buffer on a canvas of the new size.
A command that changes nothing,
such as `scale` to the scale already set,
sends no callbacks.
Each callback is answered once,
so the following tick finds none until the client asks again.
Outside a recording nothing changes:
the live path already sends them after every presentation.
Measured with the Slint IDE hosted and a 16 ms `resize` drag (1100 to 600 to 1100 pixels,
two sweeps) recorded at 60 fps,
with no dropped frame and a load below 20 at the start,
the share of captures whose held buffer was not the width of the output mode fell
from 88.1 to 92.7 percent (8 runs) to 45.2 to 56.0 percent (7 of 8 runs;
the eighth stayed at 91.5 percent,
with a median commit delay of 34 ms and 141 frames recorded instead of 143,
cause not determined).
In the other runs,
the median delay from the command to the commit of that width fell from 11 to 13 ms to 6 to 7 ms.
What remains was not analyzed further;
the application's own work against a 16.7 ms tick is a part of it.
The runs and the method are in [`doc/troubleshooting/nested-wayland-recording-previous-resize-step.md`](
../../../doc/troubleshooting/nested-wayland-recording-previous-resize-step.md).

Scales run from 0.5 to 3 in steps of 1/120,
which covers the 50 % to 300 % in 5 % steps that KDE's display settings offer.
A value between two steps is refused with the two nearest steps named,
because `wp_fractional_scale_v1` sends a scale as a whole number of 120ths.

Hosted clients learn the scale three ways:

- `wp_fractional_scale_v1.preferred_scale` on every surface,
  in 120ths,
  as soon as the client asks for a surface's fractional-scale object and again on every change.
- `wp_viewporter`,
  through which a fractional-scale client states its logical size.
  winit binds it only when the fractional-scale manager exists,
  and from then on ignores integer scales,
  so both are advertised.
- `wl_output.scale`,
  the scale rounded up to a whole number,
  and the `xdg_output` logical size,
  for clients without fractional scaling.

Slint's winit backend applies the fractional value as a scale-factor change,
unless `SLINT_SCALE_FACTOR` in the client's environment overrides it.

`scale` answers as soon as the surfaces have been told;
the client redraws afterwards.
Until its next commit,
a capture shows the client's previous buffer drawn at the new scale,
uniformly soft after a switch to a larger scale,
exactly as a desktop compositor shows a window that has just moved to another output.
Take evidence after the client has settled,
for example once two consecutive screenshots are identical.

The nested window on the host is the framebuffer.
The window is minimized as soon as it exists,
on every launch,
so the fixture never covers the desktop.
Winit sends `xdg_toplevel.set_minimized` on Wayland and cannot undo it there;
the parent compositor may ignore the request.
A minimized window is not presented,
so captures rely on the pacing described in the Frame pacing section.
A new size or scale asks the parent compositor for a window that covers the physical size,
counted in the parent's own logical pixels and rounded up,
then applies the size the window has.
winit resizes a normal window by itself,
without waiting for the parent
(winit 0.30.13 `src/platform_impl/linux/wayland/window/state.rs`,
`request_inner_size`),
so this takes effect before the command answers.
By that source it does not need the parent to send anything,
which a locked host session does not;
that case was not exercised,
because the host was unlocked for every measurement.
A parent at a scale above 1 can only make windows whose sides are multiples of its scale.
Captures do not depend on that:
the output mode is the requested logical size times the scale,
rounded as `wp_fractional_scale_v1` prescribes,
whatever size the parent gave the window,
and screenshots and recordings are rendered off screen at the mode size.
`resize 599 400` therefore captures exactly 599x400 and tells the client 599x400,
where earlier versions captured the parent's window size (600 wide on a parent at scale 2).
Only the minimized window on the host shows a different size,
and the parent keeping it at a size of its own,
for example maximized or tiled there,
is logged as a warning and is no longer an error.
The host output's own scale never becomes the nested scale,
so captures do not depend on which host output shows the window.

Use `pants --no-pantsd export-codegen //package/nested-wayland-session/cli:inspect.scale` to verify the built release binary.
The task needs `slint-viewer`.
It hosts a Slint scene that reports the scale Slint applies,
its logical size,
and each click position.
It switches through 1,
2,
1.25,
1.5,
1,
and 2,
then resizes,
and starts a second session with `--scale 1.5`.
At each step it checks the client's report,
the `preferred_scale` and `wl_output.scale` events in the client's own protocol log,
the screenshot size,
where the client's drawing ends in a recorded frame,
and that a click at a logical point reaches that point.
It also requires that no scale switch resized the client,
and that a frame recorded after a switch made during a recording has the new size and the client's drawing.
It prints the directory holding its evidence.

Use `pants --no-pantsd export-codegen //package/nested-wayland-session/cli:inspect.resize-callbacks` to verify the early callbacks
on the built release binary.
The task needs `slint-viewer`.
It hosts an animating Slint scene,
records at 2 fps,
and makes four resizes,
each 150 ms after a recorder tick.
From the client's own `WAYLAND_DEBUG` protocol log it requires that the first frame callback follows
the configure within 100 ms (a callback left for the next tick comes about 350 ms later),
that the callbacks come together in one burst,
and that no request is answered twice.
The log's line timestamps are read in libwayland 1.26's `[HH:MM:SS.microseconds]` form
and in the older `[seconds.milliseconds]` form,
whose seconds field is padded to seven digits
and so can follow the opening bracket with spaces;
ANSI color escapes around a line are ignored.
It also requires that the first frame recorded after each command has the new size
and the client's drawing at the right edge.
It prints the directory holding its evidence and the client's protocol log.

### Observe taskbar progress

Start the session with `--launcher-log`,
or with `--color-scheme`,
to start the private session bus:

```sh
monochromatic-nested-wayland-session --socket /tmp/nws.sock --launcher-log -- my-app
```

The hosted app inherits `DBUS_SESSION_BUS_ADDRESS` pointing at that private bus.
A taskbar progress sender emits `com.canonical.Unity.LauncherEntry.Update` there,
with the URI of its launcher entry and the properties it changed.
The compositor merges each update into the properties it last knew for that URI,
and appends the merged state to a history of the newest 4096 updates.

Senders may send only the properties that changed.
A property left out keeps the value that URI last sent,
and a property of the wrong D-Bus type is ignored with the previous value kept.
A URI's first update starts from progress `0`,
hidden,
count `0`,
hidden,
and not urgent.

The worked example below emits the update from the hosted app's own environment,
which is where the private bus address is valid:

```sh
# Inside the hosted app: its environment already points at the private bus.
gdbus emit --session --object-path /com/canonical/unity/launcherentry/1 --signal com.canonical.Unity.LauncherEntry.Update 'application://my-app.desktop' "{'progress': <0.25>, 'progress-visible': <true>}"

# From the test, on the control socket:
printf 'launcher\n' | nc -N -U /tmp/nws.sock        # => ok uri=application://my-app.desktop progress=0.2500 visible=true count=0 count-visible=false urgent=false age-ms=8
printf 'launcher-log 5\n' | nc -N -U /tmp/nws.sock  # => ok 1 t=1523 progress=0.2500 visible=true
printf 'launcher-clear\n' | nc -N -U /tmp/nws.sock  # => ok
```

The `launcher` answer is `ok none` before any update has arrived.
Its `uri` field is percent-encoded,
so a space or `;` in the URI cannot split the line.
The `age-ms` field is the time since that update,
on the same clock as `t`.
`t` in a `launcher-log` record is the milliseconds since the compositor started.

The `launcher-log [N]` answer,
default `N` of 64,
starts with the number of records on that line,
then lists them oldest first separated by `; `,
so `ok 2 t=10 progress=0.1000 visible=true; t=20 progress=0.2000 visible=true` lists two updates.
`ok 0` means the history is empty.
`launcher-clear` empties the history and answers `ok`.

All three answer `err no private session bus (start with --launcher-log or --color-scheme)`
when the session has no private bus.

The crate's tests check these answers on every push:
`src/launcher_listen_tests.rs` emits updates over a real private bus and checks the merge,
`src/launcher_history_tests.rs` and `src/launcher_format_tests.rs` check the history and every answer field,
and `src/control_launcher_tests.rs` and `src/protocol_tests.rs` check the refusals and parsing.

### Observe notifications and Plasma jobs

An app that reports progress or alerts through the desktop talks to `org.freedesktop.Notifications`,
and on Plasma to the job view server `org.kde.kuiserver`.
`--notifications` serves recording fakes of them on the private bus,
so a test can see exactly what the app sent
and answer with the signals a desktop would send back:

```sh
monochromatic-nested-wayland-session --socket /tmp/nws.sock --notifications kde -- my-app
```

The mode is a three-way switch:

- `none` (the default) serves nothing.
  A client's call to either service gets `org.freedesktop.DBus.Error.ServiceUnknown`,
   exactly as before this option existed.
  A session without any option that starts the private bus gives the client its usual session bus instead.
- `freedesktop` serves `org.freedesktop.Notifications` at `/org/freedesktop/Notifications`.
- `kde` serves that,
   and also `org.kde.kuiserver` and `org.kde.JobViewServer` at `/JobViewServer`.
  One connection owns every name,
   as Plasma's single process does.

The compositor draws nothing for notifications or jobs.
It is a recorder:
nothing appears on the nested screen,
no timer expires a notification,
and no user can press a button.
A test plays the user with the control commands below.
The host session bus is never touched,
and no service directory exists on the private bus,
so a real notification daemon is never started.

#### Notifications

`org.freedesktop.Notifications` records every `Notify`,
`CloseNotification`,
and signal it sends,
and answers the way Plasma 6.7.5's `server_p.cpp` does where the specification leaves room:

- `Notify` allocates ids from `1` upward and never returns `0`.
  A `replaces_id` above `0` is returned unchanged,
   whether or not that id is visible.
  A visible notification with that id is replaced in place and counts the replacement;
  an unknown id becomes a new visible notification with that id.
  The `expire_timeout`,
   the hints,
   and the actions are recorded.
  Nothing ever expires on its own,
   so `NotificationClosed` with reason `1` comes only from `notification-close`.
- `CloseNotification` removes the notification when it is visible and always answers with `NotificationClosed(id, 3)`,
   even for an id that is not visible,
   with no error,
   as Plasma does.
- `GetCapabilities` reports `body`,
   `body-hyperlinks`,
   `body-markup`,
   `body-images`,
   `icon-static`,
   `actions`,
  `persistence`,
   `x-kde-urls`,
   `x-kde-origin-name`,
   and `x-kde-display-appname`.
  That is the list the live host's Plasma 6.7.5 reports,
   minus `inline-reply`,
   `sound`,
   and `inhibitions`,
  because the recorder plays no sound,
   has no reply field,
   and has no `Inhibit` method.
- `GetServerInformation` reports the name `monochromatic-nested-wayland-session`,
   the vendor `Monochromatic`,
  this package's version,
   and the specification version `1.2` that Plasma reports.

Control commands,
with the same escape rules as `launcher-log`:

- `notifications` lists the visible notifications,
   oldest first.
- `notification-log [N]` lists the newest `N` records (default 64),
   oldest first.
  It records every `Notify` call,
   every `CloseNotification` call,
   and every signal the fake sent.
- `notification-clear` forgets the visible notifications and the log,
   emits nothing,
   and keeps the id counter,
  so an id handed out earlier is never reused.
- `notification-close ID [REASON]` removes a visible notification and emits `NotificationClosed(ID, REASON)`.
  `REASON` is `1` to `4` or `expired`,
   `dismissed`,
   `closed`,
   `undefined`,
   and defaults to `dismissed` (`2`).
  An id that is not visible answers `err no visible notification with id N`.
- `notification-action ID KEY` emits `ActionInvoked(ID, KEY)` for a visible notification that offered `KEY`.
  `KEY` is the rest of the line,
   so a key with spaces works.
  An unoffered key answers `err notification N offers no action KEY (offered: ...)`.
  The notification stays visible,
   because closing it is a separate decision a desktop makes by its own rules.

Answers list records the way `launcher-log` does:
`ok <count>` followed by the records separated by `; `,
and `ok 0` for none.
A record is space-separated `key=value` fields,
and every value an app chose is percent-encoded
(everything but ASCII letters,
digits,
`-`,
`.`,
`_`,
`~` becomes `%XX`),
so a summary with a space,
`;`,
`=`,
or a line break cannot split a record or end the answer.
An empty value is written `key=`.

A visible notification has the fields `id`,
`app`,
`icon`,
`summary`,
`body`,
`actions`,
`hints`,
`expire`,
`replaced`,
and `age-ms`.
`actions` is `key=label` items separated by `,`.
`hints` is `key:signature:value` items separated by `,`,
sorted by key,
so a test sees the D-Bus type the app sent (`value:i:50` is an `int32`) and not only the number.
A container hint shows only `array-N`,
`dict-N`,
or `struct`,
never its contents,
so image pixels stay out of the answer.
`replaced` counts how many later calls replaced the notification,
and `age-ms` is the time since it was last set.

A log record starts with `t=<milliseconds since the compositor started>` and a kind:

- `notify id=N replaces=R app=... icon=... summary=... body=... actions=... hints=... expire=...`
- `close-call id=N known=true|false`
- `closed id=N reason=R` for a `NotificationClosed` the fake emitted
- `action-invoked id=N key=...` for an `ActionInvoked` the fake emitted

The worked example below emits from the hosted app's own environment,
which is where the private bus address is valid:

```sh
# Inside the hosted app: its environment already points at the private bus.
busctl --address="$DBUS_SESSION_BUS_ADDRESS" call org.freedesktop.Notifications /org/freedesktop/Notifications org.freedesktop.Notifications Notify susssasa{sv}i 'My App' 0 dialog-information 'Analysis started' 'Body text' 2 default Open 2 urgency y 2 value i 50 5000                                  # => u 1

# From the test, on the control socket:
printf 'notifications\n' | nc -N -U /tmp/nws.sock
# => ok 1 id=1 app=My%20App icon=dialog-information summary=Analysis%20started body=Body%20text actions=default=Open hints=urgency:y:2,value:i:50 expire=5000 replaced=0 age-ms=4
printf 'notification-action 1 default\n' | nc -N -U /tmp/nws.sock    # => ok (the app receives ActionInvoked)
printf 'notification-close 1 expired\n' | nc -N -U /tmp/nws.sock     # => ok (the app receives NotificationClosed 1 1)
printf 'notification-log\n' | nc -N -U /tmp/nws.sock
# => ok 3 t=119 notify id=1 replaces=0 app=My%20App ... expire=5000; t=124 action-invoked id=1 key=default; t=126 closed id=1 reason=1
```

The crate's tests check every answer above on every push:
`tests/fake_services/notifications/what_the_list_shows.rs` covers the list,
ids,
replacement,
clear,
capabilities and server information,
`tests/fake_services/notifications/client_requests_and_signals.rs` covers close reasons,
the client's own close,
actions and the ordered log,
`tests/fake_services/notifications/the_freedesktop_mode.rs` and `tests/fake_services/none.rs` cover the mode refusals,
`src/notification_store_tests.rs` and `src/notification_format_tests.rs` cover the store and record text,
and `src/private_bus.rs` with `src/appearance_portal_tests.rs` keeps the private bus away from the host's service files
and session bus.

#### Record notifications without a compositor

Another package's test can run a real `notify-send`,
or any client of `org.freedesktop.Notifications`,
and read back what it sent,
with no compositor,
no window and no Wayland display:

```sh
monochromatic-nested-wayland-session-notification-recorder --log PATH [--notifications freedesktop|kde] -- COMMAND [ARG...]
```

- It starts the same private session bus as the nested session (a `dbus-daemon` with no service directories) and the
  same recording service,
  runs `COMMAND` with `DBUS_SESSION_BUS_ADDRESS` set to that bus and `XDG_RUNTIME_DIR` removed,
  so the command cannot reach the host's session bus by its default path.
- When `COMMAND` ends,
  the notification log is written to `PATH` in the format of the `notification-log` control verb,
  and the recorder exits with the command's own status.
- `--log` and the command are required;
  `--notifications` defaults to `freedesktop`,
  and `none` is refused because it serves nothing to record.
- `tests/notification_recorder.rs` runs it with `dbus-send` as the client.
  `package/file-enforcer/cli`'s watch test runs the watcher inside it and reads the watcher's `Notify` call from the log.

#### Plasma jobs

In `kde` mode the fake owns `org.kde.kuiserver` and `org.kde.JobViewServer`,
as Plasma 6.7.5 does,
and serves three interfaces at `/JobViewServer`:

- `org.kde.JobViewServerV2.requestView(sia{sv}) -> o`:
   the desktop entry,
   a capabilities bit field
  (`1` cancel,
   `2` suspend and resume),
   and hints.
  The capabilities argument is a signed 32-bit integer.
  A caller that sends an unsigned one calls `requestView(sua{sv})`,
   which does not exist,
   and the call fails.
- `org.kde.JobViewServer.requestView(ssi) -> o`:
   the first interface version,
   with an app name and an icon name.
- `org.kde.kuiserver`:
   `registerService` refuses with `NotSupported`
  (`kuiserver proxying capabilities are deprecated and defunct.`,
   the text in Plasma's `jobsmodel_p.cpp`),
  `registeredJobContacts` answers an empty list,
   `requiresJobTracker` answers `false`,
  and `emitJobUrlsChanged` emits `jobUrlsChanged` with an empty list,
   because the fake does not record `destUrl`.
  Both `kuiserver` signals,
   `jobUrlsChanged` and `requiresJobTrackerChanged`,
   are declared.

Each granted view is an `org.kde.JobViewV3` object at `/org/kde/notificationmanager/jobs/JobView_N`,
the path Plasma uses,
with `N` counting from `1`:

- `update(a{sv})` and `terminate(usa{sv})` never reply in Plasma,
   because they are `NoReply` methods.
  A Qt caller sets the no-reply flag,
   and the fake records that flag on every call (`no-reply=true|false`),
  so a caller that blocks waiting for a reply is visible in the log.
  The fake replies to a caller that expects one,
   which is how the flag can be told apart.
- `update` applies `title`,
   `infoMessage`,
   `percent`,
   and `suspended`,
   and keeps what a partial update leaves out.
  `percent` is read from any integer width,
   as Plasma's `QVariant` conversion does.
  Every property,
   known or not,
   is recorded with its D-Bus signature.
  `descriptionField` is ignored,
   as in Plasma's `job_p.cpp`.
- The `suspended` state changes only when the app sends `update({suspended: b})`.
  A `job-suspend` command is the user pressing Pause,
   and the job still shows `suspended=false`
  until the app answers it,
   which is what Plasma's Pause button does.
- `terminate` records the error code and message,
   and removes the object from the bus,
   as Plasma's `finish()` does.
  Later calls to the path fail.
   The job stays in `jobs` as terminated.
- The signals `suspendRequested`,
   `resumeRequested`,
   `cancelRequested`,
   and `updateRequested` are declared,
  and the commands below emit them as broadcasts from the job's path on the connection that owns `org.kde.kuiserver`,
  which is how Qt's adaptor emits them.
  A subscription on that path reaches the owner of the job,
   and any other subscriber of the path.

Control commands:

- `jobs` lists the jobs,
   oldest first,
   as `ok <count>` and records of the fields `id`,
   `path`,
   `entry`,
   `title`,
  `info`,
   `percent`,
   `suspended`,
   `capabilities`,
   and `terminated`.
  A terminated job continues with `terminated=true code=N message=...`.
- `job-log [N]` lists the newest `N` records (default 64):
   `request-view id=N api=1|2 entry=... capabilities=C hints=...`,
  `update id=N no-reply=true|false properties=...`,
   `terminate id=N no-reply=... code=C message=... hints=...`,
  `signal id=N name=...`,
   and `kuiserver method=... detail=...`.
- `job-clear` forgets the log and the terminated jobs,
   and keeps running jobs.
- `job-suspend ID`,
   `job-resume ID`,
   `job-cancel ID`,
   and `job-refresh ID` emit `suspendRequested`,
   `resumeRequested`,
   `cancelRequested`,
   and `updateRequested` for the job.
  The capabilities are not checked,
   so a test can send a signal the real Plasma interface could not.
  An unknown job answers `err no job with id N`,
   and an ended one `err job N has ended; its object is gone from the bus`.

All job commands answer `err no Plasma job service (start with --notifications kde)` in the other modes,
and all notification commands answer
`err no notification service (start with --notifications freedesktop or --notifications kde)` in `none` mode.

A worked job from a hosted app's own environment:

```sh
busctl --address="$DBUS_SESSION_BUS_ADDRESS" call org.kde.kuiserver /JobViewServer org.kde.JobViewServerV2 requestView sia{sv} org.example.inspect 3 1 transient b true      # => o "/org/kde/notificationmanager/jobs/JobView_1"
busctl --address="$DBUS_SESSION_BUS_ADDRESS" --expect-reply=no call org.kde.kuiserver /org/kde/notificationmanager/jobs/JobView_1 org.kde.JobViewV3 update a{sv} 2 title s Analysing percent u 10

printf 'jobs\n' | nc -N -U /tmp/nws.sock
# => ok 1 id=1 path=/org/kde/notificationmanager/jobs/JobView_1 entry=org.example.inspect title=Analysing info= percent=10 suspended=false capabilities=3 terminated=false
printf 'job-suspend 1\n' | nc -N -U /tmp/nws.sock    # => ok (the app receives suspendRequested; the job still shows suspended=false)
printf 'job-log\n' | nc -N -U /tmp/nws.sock
# => ok 3 t=137 request-view id=1 api=2 entry=org.example.inspect capabilities=3 hints=transient:b:true; t=219 update id=1 no-reply=true properties=percent:u:10,title:s:Analysing; t=521 signal id=1 name=suspendRequested
```

The crate's tests check these answers on every push:
`tests/fake_services/jobs.rs` covers the job lifecycle and termination,
`tests/fake_services/jobs/signals.rs` covers the four user signals,
`tests/fake_services/jobs/older_interfaces.rs` covers the log,
older interface and kuiserver answers,
`tests/fake_services/contract.rs` compares the interfaces with Plasma's XML,
and `src/job_store_tests.rs`,
`src/job_format_tests.rs` and `src/job_view_tests.rs` cover the store and record text.

#### Contract with Plasma

The fake's interfaces are compared with Plasma's own interface XML files in `tests/fake_services/contract.rs`.
The test copies of the files are under `tests/fixtures/plasma-workspace-6.7.5/`,
each starting with a comment that names its source file and the tag `v6.7.5` of `KDE/plasma-workspace`
(commit `cc1ab7963f94a9b76836412855caed6b94066188`),
the version installed on the host.
The test introspects the running fake and requires that the method names and signatures of `org.kde.JobViewServer`,
`org.kde.JobViewServerV2`,
`org.kde.kuiserver`,
and `org.kde.JobViewV3` equal the XML exactly,
signals included.
For `org.freedesktop.Notifications` the fake serves every method and signal of the XML except `Inhibit`,
`UnInhibit`,
the `Inhibited` property,
`NotificationReplied`,
and `ActivationToken`,
which belong to capabilities the recorder does not report.
The XML's `NoReply` annotation on `update` and `terminate` is not part of zbus's introspection output,
so the test checks that the fixtures carry it and the job tests check the no-reply flag at run time.

The same comparison against a live Plasma session is read-only:
`pants --no-pantsd export-codegen //package/nested-wayland-session/cli:inspect.plasma-host-contract` introspects the host's
`org.kde.kuiserver` at `/JobViewServer` and `org.freedesktop.Notifications` with `busctl --user introspect`,
introspects the fake the same way,
and requires every member of the fake to exist on the host with the same signature.
It never calls `requestView`,
`Notify`,
or any other method that creates a job or a notification on the host,
and it skips with a message when the host session bus has no `org.kde.kuiserver` owner.
The host's `busctl --user introspect org.kde.kuiserver /JobViewServer` on 2026-10-11,
Plasma 6.7.5:

```txt
org.kde.JobViewServer               interface -         -            -
.requestView                        method    ssi       o            -
org.kde.JobViewServerV2             interface -         -            -
.requestView                        method    sia{sv}   o            -
org.kde.kuiserver                   interface -         -            -
.emitJobUrlsChanged                 method    -         -            -
.registerService                    method    ss        -            -
.registeredJobContacts              method    -         as           -
.requiresJobTracker                 method    -         b            -
.jobUrlsChanged                     signal    as        -            -
.requiresJobTrackerChanged          signal    b         -            -
```

and its `org.freedesktop.Notifications` interface,
with `GetCapabilities` answering
`body body-hyperlinks body-markup body-images icon-static actions persistence inline-reply sound x-kde-urls
x-kde-origin-name x-kde-display-appname inhibitions` and `GetServerInformation` answering `Plasma KDE 6.7.5 1.2`:

```txt
org.freedesktop.Notifications       interface -             -            -
.CloseNotification                  method    u             -            -
.GetCapabilities                    method    -             as           -
.GetServerInformation               method    -             ssss         -
.Inhibit                            method    ssa{sv}       u            -
.Notify                             method    susssasa{sv}i u            -
.UnInhibit                          method    u             -            -
.Inhibited                          property  b             false        emits-change
.ActionInvoked                      signal    us            -            -
.ActivationToken                    signal    us            -            -
.NotificationClosed                 signal    uu            -            -
.NotificationReplied                signal    us            -            -
```

The host also serves `org.kde.NotificationManager` on `/org/freedesktop/Notifications`,
which the fake does not.
All three names (`org.freedesktop.Notifications`,
`org.kde.JobViewServer`,
`org.kde.kuiserver`) have one owner on the host,
`plasmashell`.

#### Limits

- No real Plasma session was available for an end-to-end check.
  The fake follows the Plasma 6.7.5 sources (`libnotificationmanager`) and the live host's introspection,
  and the job behavior has not been compared with a live job.
- Plasma rejects an identical `Notify` repeated within a second with `ExcessNotificationGeneration`.
  The fake records every call.
- A job's `destUrl`,
   speed,
   byte counts,
   and description fields are recorded in the log but not in `jobs`.
  `org.kde.JobViewV2` objects,
   the `org.kde.NotificationManager` interface,
   notification inhibition,
  inline replies,
   and the desktop portal for notifications are not served.
- A notification has no image or sound handling,
   and `NotificationClosed` for an expired notification is never sent
  unless `notification-close` asks for it.

### Keyboard input

`key SPEC [press|release|tap|hold MS]` presses what a person can press on a keyboard.
`SPEC` is one of:

- A key name.
  Every Linux `KEY_*` name from `linux/input-event-codes.h` works,
  lowercase and without the prefix (`f1` to `f24`,
  `insert`,
  `delete`,
  `home`,
  `end`,
  `pageup`,
  `pagedown`,
  `sysrq`,
  `pause`,
  `scrolllock`,
  `numlock`,
  `capslock`,
  `kp0` to `kp9`,
  `kpenter`,
  `kpplus`,
  `volumeup`,
  `playpause`,
  and the rest of the 523 names).
  Case,
  `_`,
  and `-` do not matter,
  so `Page_Up`,
  `PAGEUP`,
  `page-up`,
  and `KEY_PAGEUP` are one key.
- A spoken alias:
  `ctrl`,
  `win`,
  `menu`,
  `altgr`,
  `pgup`,
  `pgdn`,
  `print`,
  `plus`,
  `period`,
  `bracketleft`,
  `bracketright`,
  `audioplay`,
  `audionext`,
  and X11 spellings such as `KP_Enter`,
  `Scroll_Lock`,
  `Page_Down`,
  `Control_L`,
  `Shift_R`,
  `Super_R`.
- Every modifier on both sides:
  `ctrl`,
  `shift`,
  `alt`,
  `meta` (also `super`,
  `win`,
  `logo`) press the left key,
  and `rctrl`,
  `rshift`,
  `ralt` (also `altgr`),
  `rmeta` press the right one.
- A single character (`a`,
  `1`,
  `;`),
  which presses the key that types it on the US layout without adding Shift.
- A raw code `code:<n>`,
  an evdev number from 1 to 767 in decimal or `0x` hexadecimal:
  `code:68` is F10.
  The number is the kernel's,
  not the X11 keycode (which is 8 more).

`menu` is the context-menu key a keyboard sends (`KEY_COMPOSE`,
evdev 127,
keysym `Menu`,
winit `ContextMenu`),
and `menukb` is the kernel's `KEY_MENU` (keysym `XF86MenuKB`).
`print` is `KEY_SYSRQ`,
the key a keyboard sends for Print Screen.
`plus` is the `=` key;
hold shift yourself for a typed plus.

What a key types depends on the keymap the client has,
as with a real keyboard.

A chord joins keys with `+`:
`ctrl+shift+f10` presses Ctrl,
Shift,
and F10 in that order,
and `tap` releases them in the reverse order.
The plus key itself is written `++` (`ctrl++`) or `plus`.
Every name is resolved before the first key is sent,
so `ctrl+nokey+f10` answers `err unknown key: nokey` and presses nothing.
With `press`,
all keys go down and stay down;
`release` lets them up in reverse.

`hold MS` presses the chord,
waits `MS` milliseconds (1 to 600000),
and releases it,
and answers `ok` after the release.
The compositor keeps serving the client during the wait.

By default key repeat is the client's work on Wayland,
not the compositor's
(the `wl_keyboard.key` documentation says a `repeat_info` rate of 0 is what hands repetition to the compositor).
The compositor announces `wl_keyboard.repeat_info`
(`--repeat-rate`,
`--repeat-delay`,
or the `repeat-info` command),
and a client such as winit starts its own timer after the delay while a repeating key is down and
reports each repeat as a key press with `repeat` set
(Slint's `KeyEvent.repeat`).
So `hold` is exactly a person holding the key,
and a client that repeats gets the same events it gets from a desktop compositor.
At 20 repeats per second and 100 ms delay,
a 1000 ms hold of Right produced 18 repeats in each of three measured runs.
`repeat-info` answers `ok rate=R delay=D` and
`repeat-info RATE DELAY_MS` changes the pair (`ok changed` or `ok unchanged`).

Modifier keys never repeat:
the client's keymap marks them as non-repeating,
and winit skips them (winit 0.30.13 `src/platform_impl/linux/wayland/seat/keyboard/mod.rs`,
`key_repeats`).
Holding Shift therefore gives one press and one release,
also on a real desktop.
A "double Shift with repeats" sequence cannot occur there,
so it is not a gap of this tool,
and an app's double-Shift detector is covered by a unit test of the detector.

In a `--screen-reader orca` session,
keys pass through the session's `org.freedesktop.a11y.KeyboardMonitor` before reaching the hosted app.
Keys grabbed by the session's Orca reach Orca and are not forwarded to the app,
and every other key still reaches the app.
So `key insert+v` presses an Orca shortcut,
while `key Tab` still moves focus in the hosted app.
Sessions without `--screen-reader` keep the old behavior and serve no keyboard monitor.

### Typing text

`type TEXT` types the rest of the line.
US-layout characters use their keys,
with Shift where needed.
Any other character (accents,
CJK,
Hangul,
emoji) is typed on a spare key of a temporary keymap that carries its Unicode keysym,
and the original keymap is sent back after the text.
The client reads the key's text from the keymap,
so winit reports `KeyEvent.text` as that character
and Slint's `TextInput` receives it as typed text,
exactly as it would from a keyboard layout that has the character.

A text with more than 64 distinct off-layout characters is typed in chunks,
one keymap per chunk.
Tab and line feed are the Tab and Enter keys;
any other control character fails the whole command before a key is sent:
`err type cannot send the control character U+0001 at position 1`.

This delivers key events with text.
With `--input-method`,
the same `type` and `key` events reach fcitx first through its keyboard grab,
and text reaches the client through `text-input-v3` after composition;
without that option the session still sends only key events with text.
See [Input method (fcitx)](#input-method-fcitx).

### Input method (fcitx)

`--input-method [NAME]` starts fcitx beside the hosted program in a private `dbus-daemon`,
with its own `HOME`,
`XDG_CONFIG_HOME`,
`XDG_DATA_HOME`,
`XDG_CACHE_HOME` and `XDG_RUNTIME_DIR`,
and serves `zwp_text_input_manager_v3`,
`zwp_input_method_manager_v2` and `zwp_virtual_keyboard_manager_v1` on the nested display.
Smithay provides the server side of all three;
the compositor adds the globals only for this option,
tracks the candidate surface and routes the popup into rendering and screenshots.
The protocol gives the text cursor rectangle in surface-local coordinates and tells the popup where the text is through `text_input_rectangle`;
the compositor places the candidate window below that rectangle at the same x,
flips it above when there is no room below,
moves it left when its right edge would leave the screen,
and clamps it inside the screen when neither side fits a field as tall as the window.
It places the window again when the caret moves,
when the window resizes,
and when the candidate list changes size.
A session without the option exposes none of these globals and behaves as before.
The hosted program also has `GTK_IM_MODULE`,
`QT_IM_MODULE`,
`QT_IM_MODULES`
and `SDL_IM_MODULE` removed,
so toolkits speak `text-input-v3`.

`NAME` chooses one launch method and optionally a profile for the private `fcitx5/profile`:

- `fcitx`,
  `fcitx5` or `org.fcitx.Fcitx5.desktop` starts fcitx directly from the `Fcitx 5` desktop entry.
  `--input-method` with no name means this.
- `launcher` or `fcitx5-wayland-launcher.desktop` starts
  `/usr/lib/fcitx5-wayland-launcher --reopen`,
  gives it a private Wayland connection in `WAYLAND_SOCKET`,
  and lets it ask the session bus to start `org.fcitx.Fcitx5` when none is running,
  wait a second,
  hand that connection to fcitx,
  and end when fcitx ends.
- `pinyin` or `fcitx-pinyin` writes a private profile with `keyboard-us` and `pinyin`,
  makes Pinyin the default input method,
  and writes a private `fcitx5/config` with `ActiveByDefault=True` so the input method
  composes keys as soon as the program is focused;
  `shuangpin` or `fcitx-shuangpin` does the same for Shuangpin.
- `launcher-pinyin` and `launcher-shuangpin` combine the launcher with that profile.

When fcitx or the requested Chinese input method file is not installed,
startup fails before any backend with one sentence naming what is missing.
The desktop entry's `org_kde_plasma_window_management` interface is not advertised:
one fullscreen program has no window list to manage.

Keys from `key` and `type` reach fcitx's keyboard grab first
while a text field is enabled,
as in a real session;
before any text field is enabled they reach the focused window,
so shortcuts work before a field takes the keyboard.
Fcitx commits text through `input-method-v2` to the client's `text-input-v3`
and forwards unconsumed keys through the virtual keyboard.
The `ime` control command reports what the compositor observed:

```text
ok ready=yes enabled=yes preedit=ni%20hao committed= last-committed= caret=100,104,2,24 candidate=100,128,339,33
```

Every field is `name=value`:
`ready` is `yes` once fcitx created its input method object,
`enabled` is the focused program's text-input state,
`preedit` is the unfinished text,
`committed` is all committed text in order,
`last-committed` is the newest committed text,
text is percent-encoded,
and `caret` and `candidate` are logical `x,y,w,h` rectangles on the nested screen or `none`.
The candidate window is drawn into the screenshot below the caret rectangle at the same x,
flipped above when the below side has no room,
shifted left at the screen's right edge,
and clamped inside the screen when neither side has room.
Without `--input-method`,
`ime` answers `err no input method (start with --input-method; ...)`.
The session works with `--headless --gpu software` at scale 1,
1.5 and 2.

### Pointer input

- `click X Y [left|right|middle] [mods=CHORD] [count=N] [interval=MS]`:
  `count=2` is a double click (presses `interval` ms apart,
  default 80,
  at one point),
  `mods=ctrl+shift` holds those keys from before the first press until after the last release.
- `drag X1 Y1 X2 Y2 [left|right|middle] [mods=CHORD] [steps=N] [step-ms=MS]` presses at the first point,
  moves in `N` equal steps (default 10) `MS` apart (default 16) ending exactly on the second point,
  and releases there.
  Sliders,
  text selection,
  and reordering see the motion in between.
- `wheel X Y HORIZONTAL VERTICAL [mods=CHORD]` takes notches,
  and fractions are allowed:
  `0.25` is a quarter notch.
  The amount is sent as Wayland `axis_value120` in 1/120 notches,
  the way a high-resolution wheel does.
  Amounts that round to nothing are refused.
  A point that no hosted window covers is refused too:
  the answer is `err no nested client surface at wheel position X,Y: ...` and nothing is sent to the client.
  That happens at every point until the app has committed its first buffer
  (a client creates its toplevel,
  then spends tens to hundreds of milliseconds on its renderer),
  so a driver must read the answer and send the wheel again,
  or wait until `windows` lists a window.
  A driver that ignores the answer loses the wheel without a trace in the app's log.
- `scroll X Y DX DY [mods=CHORD] [steps=N] [step-ms=MS]` is a touchpad two-finger scroll of `DX`,
  `DY` logical pixels in total,
  split into `N` events (default 1) and followed by the finger-lift stop.
  Clients receive pixel deltas from a finger source,
  not wheel notches.

`click`,
`move`,
`button`,
and `drag` are refused with the same answer while no window covers the point and none is mapped,
which is the case until the app has drawn its first frame.
Nothing is sent then,
held modifier keys included.
While a window is mapped,
they answer `ok` also for a point beside every window:
no client receives a click there,
as for a real pointer over an empty desktop,
and a client can see the pointer leave it.
`button up` of a button that is down is never refused,
so a held button can be released after its window has gone.
`drag` is judged by its first point,
and `button` by where the pointer is.
The judgement is made when the command arrives,
not again for its later steps.

Modifier keys are real key events on the nested keyboard,
so the client sees Ctrl or Shift down before the pointer event,
which is where toolkits read them from.

### Several windows and focus

The hosted app may open further windows,
such as the folder chooser of `zenity` or `kdialog`.
Each is a toplevel of the same nested session,
mapped fullscreen above the others.
A new toplevel takes keyboard focus right after its initial configure has been sent,
so a toolkit sees a configured surface before its first focus-in event.
With `--screen-reader`,
it takes focus after its first buffer commit only once its named toplevel appears on the private accessibility bus,
or after the one-second `WINDOW_READINESS_BOUND` fallback when the app never registers,
continuing to watch up to ten seconds after that fallback and clearing and re-giving focus
once a late named toplevel appears,
once per window,
so the toolkit has exposed its accessibility object
before the active-state event reaches the screen reader.
A background worker polls the accessibility bus and the compositor timer only reads its ready flag,
so the event loop keeps running while the window is mapped.
Sessions without `--screen-reader` keep taking focus right after the initial configure.
See [`doc/troubleshooting/gtk4-dialog-title-is-not-announced-by-orca-when-focus-arrives-with-the-first-buffer.md`](
../../../doc/troubleshooting/gtk4-dialog-title-is-not-announced-by-orca-when-focus-arrives-with-the-first-buffer.md).
The previously focused window loses its activated state,
and when the focused toplevel is destroyed,
or its client disconnects,
keyboard focus returns to the most recently focused remaining toplevel,
which becomes activated again.
Killing the dialog's process with `SIGKILL` takes the same path.

An `xdg_popup` that requests a grab takes the keyboard while it is the topmost grabbing popup;
nested grabbing popups stack,
the keyboard returns to the parent popup when the topmost closes,
and to the toplevel when the last closes.
A press on a surface of another client or on no surface dismisses the grabbing popups with `popup_done`,
and a press on no surface reaches nothing;
a popup that requests no grab leaves the keyboard on the toplevel.

- `windows` answers the count and one record per mapped toplevel,
  first mapped first.
  A toplevel is mapped once its client has committed a buffer;
  until then it has no extent and no pointer event reaches it,
  so it is not listed,
  and the first answer that lists a window is the moment `wheel`,
  `scroll`,
  and `click` can reach it:
  `index=N app-id=... title=... focused=true|false`,
  text percent-encoded.
  Index 0 is the window `title` and `app-id` describe.
- `focus` answers the record of the toplevel that has keyboard focus,
  or `none`.
- `close [INDEX]` sends `xdg_toplevel.close` to that window or to the focused one,
  as the close button does.
  What the app does with it is the app's choice.
- `display` answers the Wayland socket name (`wayland-N`).
  A test starts a second client with `WAYLAND_DISPLAY` set to it.

Native dialogs that go through a desktop portal need the host's portal service,
which the private bus does not provide;
a dialog tool that opens its own window needs none.

### Dropping files

`drop-file PATH... [at X Y]` drags the files from the compositor onto the window and drops them.
A path with whitespace is written in double quotes,
and `\"` and `\\` are escapes inside the quotes;
an unquoted path is taken as it is.
`drop-file "/music/My Album/a b.mp3" /music/c.mp3 at 300 200` drops two files at one point.
The earlier `drop-file PATH X Y` form still works for one unquoted path followed by two numbers;
a path that is a bare number,
or the word `at`,
must be quoted.

The payload is a `text/uri-list` of RFC 8089 `file:` URIs,
one per line ended by CRLF,
with every byte outside ASCII letters,
digits,
`-`,
`.`,
`_`,
`~`,
and `/` percent-encoded,
so spaces,
`%`,
`#`,
`?`,
quotes,
and non-ASCII names survive a client that decodes the URI.
Each path is resolved to an absolute path first,
and one that does not exist fails the whole command.

### Cursor shape

`cursor` answers the cursor the app asked for under the pointer:
a cursor-shape name such as `default`,
`pointer`,
or `text`,
`hidden`,
or `surface` for a bitmap the client drew itself.
The compositor serves `wp_cursor_shape_manager_v1`,
which winit uses to send the shape of a Slint `mouse-cursor`.
Move onto the control first with `move`.

### Read the accessibility tree

`--accessibility` gives the hosted app a real private AT-SPI accessibility bus,
separate from the private session bus.
A second `dbus-daemon` listens on its own socket under `XDG_RUNTIME_DIR` (never in `/tmp`)
and reads a configuration with no service directories.
The host's `at-spi2-registryd` is started explicitly on that bus and owns `org.a11y.atspi.Registry` there;
the session no longer serves its own registry stub.
On the private session bus,
`org.a11y.Bus.GetAddress` answers with that bus's address,
and `org.a11y.Status` reports `IsEnabled` and `ScreenReaderEnabled` as true.
The hosted client also receives the address as `AT_SPI_BUS_ADDRESS`,
`GNOME_ACCESSIBILITY=1` and `ACCESSIBILITY_ENABLED=1`,
and any inherited `NO_AT_BRIDGE` is removed.
AccessKit,
which Slint's winit backend uses,
connects to that bus,
registers its application root with `org.a11y.atspi.Socket.Embed` on the real registry,
and serves its tree from its own bus name.
The compositor implements no screen reader and routes no events.
A missing or exiting helper is an error that names it:
startup fails when `at-spi2-registryd` is missing or exits before registering,
and a helper that exits while the session runs ends the session with an error naming it
and makes `a11y` answer `err`.
No helper process outlives the session,
also when the compositor is killed:
the session leads a process group of its own,
and a guard process of the session binary kills that whole group when the session's pipe closes.
The private `dbus-daemon` processes,
`at-spi2-registryd`,
fcitx and its launcher,
and the hosted program all end with the session;
the guard also covers helpers whose AppArmor profile clears the parent-death signal at exec
(see `doc/troubleshooting/at-spi2-registryd-apparmor-profile-clears-the-parent-death-signal.md`).

`a11y` asks the registry for the registered applications and walks each tree depth first,
answering the count and one record per object:
`depth=N role=... name=... states=a,b bounds=x,y,w,h`.
Role names are the AT-SPI role names (`push button`,
`check box`,
`label`,
`frame`),
states are a named subset (`checked`,
`enabled`,
`focusable`,
`focused`,
`showing`,
`visible`,
...),
and bounds are screen coordinates in the nested screen when the object has a component interface.
Text is percent-encoded.
The read has a five-second budget so a stalled app cannot freeze the compositor.
Without `--accessibility` it answers `err no accessibility service (start with --accessibility)`.

The tree is the toolkit's own,
so the labels a screen reader would speak are what `a11y` shows.
It reads each object's `Name` with `org.freedesktop.DBus.Properties.Get` rather than `GetAll`,
because Qt 6 does not answer `GetAll` for `org.a11y.atspi.Accessible` and returns an error for it,
while Slint and GTK 4 answer both.
Against the desktop music player on its first page,
`a11y` returned 65 objects:
the window frame,
labelled push buttons,
radio buttons for the folder list,
and a toggle button per track with its title and length.
What is not covered:
actions on objects (there is no command that invokes the default action),
text-range and selection queries,
and change events.

### Speech capture library

The library module `speech_capture` starts a private `speech-dispatcher` for tests
without Orca and without making any sound.
`--screen-reader orca` and the `speech` control command use it;
see [Screen reader (Orca)](#screen-reader-orca).
`SpeechCapture::start` runs the host's `speech-dispatcher` on a private socket under `XDG_RUNTIME_DIR`,
with its own configuration,
its own log directory,
an empty module directory,
and only the hidden recording module from this same binary.
`SpeechCapture::address` returns the `SPEECHD_ADDRESS` value for a client such as `spd-say`.
The recording module holds each message for a speech-like time based on its length,
so a second message or a cancel interrupts it instead of racing a natural end;
it refuses `speech-dispatcher`'s server-audio mode so no audio device is opened.
`SpeechCapture::read_since(after_sequence, quiet, timeout)` waits at least `quiet`,
returns the records after `after_sequence` once no message is active and no event arrived for `quiet`,
and errors at `timeout`.
Each record carries the sequence number,
the spoken text with `speech-dispatcher`'s wrapper and index marks removed,
and an outcome of spoken,
interrupted,
or cancelled.
A missing or exiting `speech-dispatcher` or recording module is an error that names it,
and no helper outlives the session,
also when the session process is killed with `SIGKILL`.
When audible voice is enabled on a screen reader session,
`SpeechCapture` resolves the user's speech service address from the session environment,
and the recording module forwards each cleaned utterance to it over the speech-dispatcher SSIP protocol
after recording it;
the same recording and error behavior otherwise holds,
and an unreachable service is an error naming its address.
The `test` task covers this with nextest tests that drive a private server through the real `spd-say` client
and stand in for the user's speech service with another private speech-dispatcher or a fake SSIP server,
never the desktop's.

## Control protocol

### Who can connect

The control protocol has no authentication.
Whoever connects can type text,
press keys,
click,
record,
and capture screenshots of the hosted application,
and can ask the session to quit.
The only access control is the permission of the socket file,
because connecting to a Unix socket needs write permission on its file.

The session binds the socket inside a private directory (mode `0700`) beside `PATH`,
sets its mode to `0600`,
and then renames it to `PATH`.
The socket is therefore never reachable with a looser mode,
and a looser umask in the environment cannot widen it.
A stale socket at `PATH` (one no process is listening on) is replaced.
An existing file of another kind,
or a socket another session is still listening on,
is refused with a message naming `PATH`,
and nothing there is removed.
The directory that holds `PATH` must exist and be writable by the user.
The staging directory,
named `.nws-control-<pid>-<n>`,
exists only for the instant of the bind;
a session killed at that instant can leave it behind empty.

Two cases are outside this guarantee.
A process of the same user can always connect,
so the control socket does not separate the session from other programs that user runs.
Root can connect to any socket.

### Requests

Requests are newline-delimited text,
one command per line.
Each request yields exactly one response line:
`ok`,
`ok <data>`,
or `err <message>`.

The server runs at most eight conversations at once (`MAX_CONVERSATIONS`).
A client above that cap,
or one that connects while the session is ending,
receives an `err` line and its connection is closed.
A client that stops mid-line receives an `err` line and is closed after five seconds (`CLIENT_IO_BOUND`).
A client that only says nothing keeps its connection,
so requests can be typed by hand;
with every place taken,
the one that is silent longest makes room for a new client,
and its `err` line says so.
A request waits at most ten seconds (`EVENT_LOOP_WAIT_BOUND`) for the event loop to finish or schedule it;
past that bound the answer is an `err` line naming the command and the event loop wait.
Timed input sequences and speech reads answer later from the event loop's timers and are not cut off by that wait.
The request and response shape is unchanged and sends no unsolicited greeting,
so clients and sessions of different versions keep reading each other's lines.

- `ping` answers `ok` (liveness check).
- `screenshot PATH` composites the hosted app's latest committed frame and writes it to `PATH` as a PNG.
  The app needs time to draw after input;
  see [Frame pacing](#frame-pacing) for what keeps that frame current.
- `click X Y [left|right|middle] [mods=CHORD] [count=N] [interval=MS]` moves the pointer to the logical point and clicks
  (button defaults to `left`).
  It presses and releases at once and is unchanged by the `move` and `button` commands.
  `count`,
  `interval`,
  and `mods` make a double click or a click with keys held;
  see [Pointer input](#pointer-input).
- `drag X1 Y1 X2 Y2 [left|right|middle] [mods=CHORD] [steps=N] [step-ms=MS]` presses,
  moves in steps,
  and releases.
- `scroll X Y DX DY [mods=CHORD] [steps=N] [step-ms=MS]` is a touchpad pixel scroll.
- `move X Y` moves the pointer to the logical point without pressing a button.
  The hosted client receives pointer enter,
   motion,
   and leave events,
  so hover states can be observed.
  Answers `ok`,
   and `err` for coordinates that are not finite numbers.
- `button down|up [left|right|middle]` presses or releases a button at the current pointer position
  (button defaults to `left`).
  Move first with `move`,
   then send `button down`,
   pause or move,
   and send `button up`:
  a movement while the button is down reaches the client as motion with the button held.
  Answers `ok`,
   or `err` when the button is already down for `down`
  or already up for `up`.
  A `click` or `drop-file` release also clears a button that `button down` held,
  so the answers stay true to what the client received.
  A `button down` with no client surface under the pointer is still recorded as held,
  but no client receives the press.
- `title` answers `ok <title>` with the title the hosted client set on its toplevel,
  or `ok ` with an empty payload when it set none.
  The value follows each change the client makes at runtime.
  A backslash,
   line feed,
   and carriage return are written as `\\`,
   `\n`,
   and `\r`,
  so the answer stays on one line.
- `app-id` answers `ok <app_id>` in the same form as `title`,
   for the app ID the client set.

Use `pants --no-pantsd export-codegen //package/nested-wayland-session/cli:inspect.pointer-title` to verify the built release binary.
It hosts a Slint client,
sends `move`,
`button down`,
a 600 ms pause,
and `button up`,
and checks each event in the client's Wayland protocol log.
It also checks that `title` and `app-id` follow the client's own title change.
- `launcher` answers the newest taskbar progress update,
   or `ok none`;
   see [Observe taskbar progress](#observe-taskbar-progress).
- `launcher-log [N]` answers `ok <count>` followed by the newest `N` updates,
   oldest first.
- `launcher-clear` empties the taskbar progress history and answers `ok`.
- `accent-color RRGGBB` switches the private accent color started by `--accent-color`.
  It answers `ok changed`,
   `ok unchanged`,
   or `err <message>` when the session has no private accent color.
  See [Set the accent color](#set-the-accent-color).
- `notifications`,
   `notification-log [N]`,
   `notification-clear`,
   `notification-close ID [REASON]`,
  and `notification-action ID KEY` read and drive the recording notification service started by `--notifications`.
- `jobs`,
   `job-log [N]`,
   `job-clear`,
   `job-suspend ID`,
   `job-resume ID`,
   `job-cancel ID`,
   and `job-refresh ID` read and drive the recording Plasma job view server started by `--notifications kde`.
  See [Observe notifications and Plasma jobs](#observe-notifications-and-plasma-jobs).
- `wheel X Y HORIZONTAL VERTICAL [mods=CHORD]` moves the pointer to the logical point
  and delivers real wheel notches there.
  Positive counts scroll right and down,
  and fractions are high-resolution steps of 1/120 notch.
- `key SPEC [press|release|tap|hold MS]` presses a key,
  a chord such as `ctrl+shift+f10`,
  or a raw `code:<n>`;
  see [Keyboard input](#keyboard-input).
  Action defaults to `tap`.
  For a shortcut,
  use a chord,
  or press its modifier,
  tap the target key,
  then release the modifier through this same isolated seat.
  Release held keys in the caller's cleanup path.
- `repeat-info [RATE DELAY_MS]` reads or changes the key repeat pair announced to clients.
- `type TEXT` types the rest of the line as key taps,
  using spare Unicode keys for characters the US layout lacks;
  see [Typing text](#typing-text).
- `resize WIDTH HEIGHT` sets the logical nested-screen size,
  keeping the output scale,
  and applies it before answering `ok`.
  Odd and even sizes are exact in the client and in captures.
  While a recording runs,
  the client's pending frame callbacks are answered right after the new configure;
  see [Change the output scale](#change-the-output-scale).
- `scale SCALE` sets the output scale,
  keeping the logical size.
  It answers `ok changed` once the window and the output have the new scale
  and every surface has been told it;
  the client redraws on its own schedule afterwards.
  It answers `ok unchanged` when that scale was already set,
  and `err <message>` for a value outside 0.5 to 3 or between steps of 1/120.
  See [Change the output scale](#change-the-output-scale).
- `drop-file PATH... [at X Y]` originates a compositor-side drag carrying the files as a
  `text/uri-list` and drops them onto the hosted app (defaulting to the window centre),
  exercising the app's own inbound file-drop path;
  see [Dropping files](#dropping-files).
  The compositor is the drag source,
  so no second app (file manager) is needed.
  The drop completes asynchronously:
  the command returns `ok` once the drag is under way,
  the button releases after a short dwell (so the app can `accept` and choose an action,
  the round-trips a real drag needs),
  and the app then reads the payload.
  Use a `screenshot` afterwards to observe the result.
- `record DIR [FPS] [FORMAT]` starts recording a frame sequence into `DIR` at `FPS` frames
  per second (default `60`) in `FORMAT` (`png` default,
   or `bmp`).
   `DIR` must be absent or empty;
   the command refuses a directory that already holds any entry,
   so a second recording never replaces an earlier recording's frames.
   See [60fps recording](#60fps-recording).
- `record stop` stops recording and answers with the measured statistics,
   for example `ok captured=180 dropped=0 failures=0 seconds=3.004 fps=59.9`.
- `color-scheme dark|light` switches the private appearance preference started by `--color-scheme`.
  It answers `ok changed` after notifying subscribed clients,
  `ok unchanged` when that value was already served,
  and `err <message>` when the session has no private appearance portal.
  See [Switch appearance while the client runs](#switch-appearance-while-the-client-runs).
- `windows`,
  `focus`,
  `close [INDEX]`,
  and `display` list the toplevels,
  name the focused one,
  ask one to close,
  and give the Wayland socket name;
  see [Several windows and focus](#several-windows-and-focus).
- `cursor` answers the cursor shape the app asked for;
  see [Cursor shape](#cursor-shape).
- `a11y` reads the accessibility tree started by `--accessibility` or `--screen-reader orca`;
  see [Read the accessibility tree](#read-the-accessibility-tree).
- `ime` reports the input method's preedit,
  committed text,
  caret rectangle and candidate window place;
  see [Input method (fcitx)](#input-method-fcitx).
- `speech --since N --quiet-ms M [--timeout-ms T] [--unregistered-app=status]`
  returns the recorded utterances after sequence number `N`,
  once no utterance is active and no new speech has arrived for `M` milliseconds,
  or errors at the timeout (default 15000 ms).
  The answer is `ok <count>` followed by records separated by `; `,
  each `sequence=N outcome=spoken|interrupted|cancelled text=...` with text percent-encoded.
  A speech helper that exited,
  or Orca itself having exited,
  is an error that names the broken part.
  When no application has registered on the accessibility bus and no speech was recorded,
  the command answers `err no application registered on the accessibility bus ...`;
  with `--unregistered-app=status` it answers `ok status=unregistered` instead.
  Without `--screen-reader orca` it answers `err no screen reader (start with --screen-reader orca)`.
  See [Screen reader (Orca)](#screen-reader-orca).
- `gpu` answers the device the compositor renders on;
  see [Choosing the GPU](#choosing-the-gpu).
- `quit` asks the hosted app to close,
  waits for it to exit,
  forces it after a short grace period if it ignores the close request,
  and stops the compositor with the app's exit code.
  Closing the nested window does the same.

Payloads are passed through verbatim:
`type` text and the `screenshot` path keep their spaces and are never interpreted by a shell,
so no quoting rules apply beyond the single newline that terminates each command.
Only `drop-file` has a quoting rule,
for paths with whitespace.

## How it works

By default the tool is itself a winit client of the parent Wayland session,
so it inherits the parent's GPU device and renders with a GLES2/EGL renderer,
following Smithay's `anvil` winit path.
With `--headless` there is no parent to inherit from:
the same GLES renderer runs on a surfaceless EGL display of the DRM render node,
and the dmabuf global advertises the format and modifier pairs of that display.
Both modes build the same output (including its transform) and the same dmabuf global,
and screenshots render the output into an offscreen texture in both,
so a capture is the same code path in either mode.
Because the fixture owns the compositor,
three testing needs become built-in,
in-process features rather than external tools:

- Screenshots are a readback (`ExportMem::copy_framebuffer` plus `map_texture`)
  of an offscreen texture the size of the output mode,
  encoded with the [`image`][] crate.
  Rendering off screen gives every capture the screen's current size at once;
  the window's own back buffer takes a new size only after its next swap.
- Input is synthesised directly through the compositor's own seat,
   so events reach only the hosted client,
   never the host session,
   and there is no `/dev/uinput` involvement.
- The control API is a Unix socket whose blocking-IO thread forwards parsed commands to
  the render thread over a channel and returns each result.
  A transient accept error is logged and retried after a short pause,
  so one failed accept does not stop the control API.
- The Wayland display socket has an accepting thread of its own,
  started once at session start.
  It hands each new client to the event loop within ten seconds
  (`EVENT_LOOP_WAIT_BOUND`),
  and when the loop is stuck,
  the session is ending,
  or no file descriptor is left,
  the client hears a `wl_display.error` event in the Wayland protocol.
  A client that says nothing is handed to the display and never cut for its silence.
- Every D-Bus step on the private bus has a time bound.
  zbus 6 has no blocking API,
  so each synchronous thread drives zbus's async API with `zbus::block_on`,
  which runs zbus's own `zruntime` on that thread,
  and a helper thread of zbus keeps a live service connection answering between calls.
  The compositor's Smithay loop stays synchronous,
  and no second runtime runs beside it.
  A connect,
  a signal send
  and a method call each end with an error after five seconds
  (`BUS_STEP_BOUND` in `src/bus_step_bound.rs`),
  and a whole accessibility tree read ends after five seconds.
  The launcher listener alone waits without a bound,
  because it waits for senders and ends when the bus closes.

## Frame pacing

A Wayland client draws its next frame after the compositor tells it the previous one was shown.
The live path sends that notice after presenting to the parent compositor,
and the parent in turn paces this tool the same way.
A parent that stops presenting the nested window,
for example because the host session is locked or the window is hidden,
would therefore leave the hosted app waiting to draw,
and `screenshot` showing an old frame.

To keep capture independent of host visibility,
a timer at the nested output's 60 Hz refresh sends those notices itself
whenever the parent has presented nothing for 50 ms and no recording is running.
The log records when this fallback starts and when the parent presents again.
While a recording runs,
the recorder's own timer sets the pace instead.
The fallback timer is scheduled on an absolute 60 Hz grid:
a tick the host runs late does not move the next tick,
so its lateness does not stretch the frame after it.
A tick whose deadline is already past when it runs skips the missed deadlines instead of firing a burst,
and a client commit that lands after a tick found no pending callback is answered at that commit,
so a late tick costs the client no frame after it.

### Headless pacing

A headless session has no parent compositor whose presentations could pace the client,
so a timer is the only source of frame notices.
It fires at the output's 60 Hz refresh (one tick every 16.666 ms) from the first tick on,
with no stall threshold and no wait for a parent,
and sends a frame callback on every tick to every surface that asked for one.
The tick grid is absolute and drift-free like the fallback timer,
and a client commit that arrives after a tick found no pending callback is answered at once,
so a tick delayed by a busy host does not halve or stretch the client's frame rate.
While a recording runs,
the recorder's timer sends them at the capture rate instead,
as in the nested window.
`screenshot` and `record` render the latest committed client buffer on demand,
so a screenshot taken after a client commit shows that commit,
and nothing is drawn or presented between captures.
`inspect:headless` measures 60 callback ticks per second on the client's side.
A Slint client counts two `wl_callback.done` events per tick,
because winit asks for one frame callback of its own beside the one Slint asks for;
both arrive with the same timestamp.

### Checking the stall fallback

Use `pants --no-pantsd export-codegen //package/nested-wayland-session/cli:inspect.stalled-parent` to verify the built release binary.
The task hosts one session inside another and starts a very slow recording in the outer one,
which withholds frame notices from the inner one exactly as a hidden window would.
It then requires that inner screenshots follow three appearance switches.
It needs `slint-viewer`.
The withheld notices come from the outer session's recording,
not from the host's lock or window state.

## 60fps recording

The `record` command captures a frame sequence at a steady rate (60fps by default) that
holds even when the hosted app is laggy or greedy.
Three design choices make that possible:

- The capture is decoupled from the app.
   A drift-free timer (scheduled on absolute deadlines) composites whatever the app LAST committed and reads it back,
   whether or not the app produced a new frame.
   A slow app simply yields repeated frames;
   the cadence never stalls.
   Frame callbacks still go out at the capture rate,
   so an animating app keeps drawing.
   A `resize` or `scale` that changes the screen sends them once more right away,
   so the client can draw the new size before the next capture
  (see [Change the output scale](#change-the-output-scale)).
   The recorder never calls `submit`,
   so the parent compositor's vsync cannot
  throttle the capture (the visible window is intentionally frozen while recording).
- The render thread's per-tick work is tiny:
   render,
   read back,
   and copy into a pooled buffer.
   PNG encoding,
   the expensive part,
   runs on a pool of worker threads sized to the machine,
   so it keeps up in parallel.
   If the encoders ever fall behind,
   frames are dropped
  (and counted) rather than blocking the timer,
   so the cadence is preserved and the shortfall is reported.
- A greedy app is contained with systemd.
   Under `--isolate` the app runs in a transient systemd scope with a `CPUQuota` (hard cap),
  a low `CPUWeight`,
   a `MemoryMax`,
  a `TasksMax` and an `IOWeight` of 10,
   reserving CPU for the capture pipeline and keeping a runaway app from exhausting memory,
  tasks or disk time.
   When `systemd-run` is missing or the user manager does not answer a scope probe,
   this degrades to a direct launch with a warning;
   isolation is a robustness enhancement,
   never a hard requirement.

Formats:
`png` (compressed,
the default) and `bmp` (uncompressed,
near-zero encode cost) are supported.
BMP is the reliable path for sustained high frame rates when PNG's deflate cannot keep up,
at the cost of large files.
AVIF is deliberately not offered:
its AV1 intra encode is far too CPU-heavy for real-time capture,
the opposite of what this mode needs.

Measured on a 16-core / AMD Radeon RX 7600 host at 1280x720:
PNG and BMP both sustain 59.9 captured fps with zero dropped or failed frames over a three-second capture,
and the rate holds while hosting a client that saturates every core.

## Building and testing

The host usually lacks the development headers Smithay links against,
so cargo work runs in a CachyOS build container (see `Containerfile`);
the resulting binary runs on the host.
Tasks fall back to the host automatically when the development libraries are present.
The container runs with 2 GiB,
2 CPUs,
512 processes and the lowest disk weight
(`--blkio-weight=10` and `--cgroup-conf=io.weight=10`,
so both the BFQ and the other I/O schedulers see it).
It mounts the repository-root `clippy.toml` read-only at `/clippy-conf` and `rustfmt.toml` read-only at `/rustfmt.toml`,
so clippy and `cargo fmt` in it read the same repository configuration as the host.

- `pants --no-pantsd export-codegen //package/nested-wayland-session/cli:build` builds the release binary.
- `pants --no-pantsd export-codegen //package/nested-wayland-session/cli:test` runs the unit tests.
- `pants --no-pantsd export-codegen //package/nested-wayland-session/cli:test.all` runs them without stopping at the first failure.
- `pants --no-pantsd export-codegen //package/nested-wayland-session/cli:lint.clippy` runs clippy with warnings denied.
- `pants --no-pantsd run //:lint.monochromatic-lint -- package/nested-wayland-session/cli` runs the repo's Rust linter
  (`rust/max-lines` plus `rust/require-rustdoc`) from the repository root.
- `pants --no-pantsd export-codegen //package/nested-wayland-session/cli:inspect.input` drives a real session through the control socket:
  key names,
  chords,
  holds with the client's key repeat,
  Unicode typing,
  exact odd and even sizes,
  double and modified clicks,
  fractional wheel,
  touchpad scroll,
  drags,
  cursor shape,
  focus return with a second window,
  quoted multi-file drops decoded by a GTK 4 client,
  and the accessibility tree.
  It runs every check,
  reports each,
  and exits 1 on any failure.
  It needs `slint-viewer` and `python3` with GTK 4,
  takes the binary from `NWS_BINARY` (default `./target/release/monochromatic-nested-wayland-session`),
  and runs only the checks whose names match the regular expression in `NWS_CHECKS` when it is set.
- `pants --no-pantsd export-codegen //package/nested-wayland-session/cli:inspect.headless` runs a Slint client with `--headless` and no parent
  display variable in the compositor's environment:
  two identical screenshots,
  a click that changes the third,
  upright and non-blank images,
  `resize` and `scale`,
  the frame callback rate,
  a decoy parent socket that must receive no connection,
  and the failure message of a start with no display and no flag.
  It needs `slint-viewer` and takes the binary from `NWS_BINARY` like `inspect:input`.
- `pants --no-pantsd export-codegen //package/nested-wayland-session/cli:inspect.headless-gpu` runs a hosted Slint session once per device
  that `--list-gpus` reports (each render node and `software` on this host).
  For each it checks that the client's frames reach the screenshot,
  that a click changes the screenshot,
  that the `gpu` answer names the device,
  and that the hosted client opened only that device's DRM node (none for software).
  It then hides `/dev/dri` from the compositor with `bwrap` in a private mount view,
  which changes nothing on the host,
  and checks that `auto` falls back to software and logs why,
  that `--gpu software` works there,
  that an explicit render node fails instead of falling back,
  that a start with no usable device lists every attempt,
  and that bad `--gpu` values fail with messages that name the way forward.
  It needs `slint-viewer` and `bwrap`.
- `pants --no-pantsd export-codegen //package/nested-wayland-session/cli:verify.container` is the reference build
  that builds,
   clippys,
   and tests inside the container.

## Scope

Two render backends share one control API.
The default is the nested-winit path,
which needs a running Wayland session at run time.
The opt-in `--headless` path (issue #273) uses surfaceless EGL on the DRM render node for a bare machine
with no display at all,
such as a CI server or an SSH session;
see [Headless mode](#headless-mode).
Headless is never selected for you.

## Not supported

What a person can do that this tool cannot,
and why.

- Choosing the GPU of the nested window:
  it renders on the GPU of its parent compositor,
  which this tool cannot choose,
  so `--gpu` is accepted only with `--headless`.
- Steering a client that picks its own Vulkan adapter:
  the compositor sets only the variables Mesa's EGL and OpenGL read in the client.
- Watching a headless session:
  it has no window to restore.
  Use `screenshot` or `record`,
  or run without `--headless` to get the nested window.
- Keyboard layouts other than the compositor's default:
  `type` places US-layout characters on US-layout keys,
  so a different layout would type different characters for plain ASCII.
- Touch screens,
  pen tablets,
  pointer gestures (pinch,
  swipe),
  pointer lock,
  and more than one output:
  the seat has a keyboard and a pointer only.
- The host's desktop portals (the file chooser portal among them):
  the private bus serves none by design,
  so a client's portal call fails with `ServiceUnknown`.
  A dialog tool that opens its own window,
  such as `zenity` or `kdialog`,
  works,
  and it needs one of the private-bus options to do so:
  with no bus option the client inherits the host's session bus,
  where gvfs falls back to that bus and the dialog can wait before it maps
  (measured with `zenity` 4.2.2 and GTK 4.24.2;
  `doc/troubleshooting/gtk4-dialog-does-not-map-in-nested-wayland-session.md`).
- AT-SPI actions,
  text ranges,
  and change events:
  `a11y` reads the tree only.
- Screen reader features not built yet:
  `--screen-reader orca` captures Orca's speech,
  serves `org.freedesktop.a11y.KeyboardMonitor`,
  exposes the `orca` command verb,
  keeps Orca's debug log,
  serves the W3C AT Driver draft on `127.0.0.1` when `--at-driver PORT` is given,
  and can pass each utterance to the user's speech service with `--screen-reader-audible-voice` (off by default),
  covers other toolkits in later tasks,
  and leaves braille and pointer tracking out.
  Only `--screen-reader orca` is supported,
  with the per-session GSettings keyfile and `--screen-reader-settings PATH`.

## Screen reader (Orca)

`--screen-reader orca` makes the session host the real Orca screen reader beside the hosted app.
It starts the private session bus,
starts the private accessibility bus and `at-spi2-registryd` exactly as `--accessibility` does,
starts the private `speech-dispatcher` and its recording module,
and starts the host's `orca` inside `bubblewrap`.
Orca runs in its own process namespace (`--unshare-pid`) and mount namespace,
with a private `/proc` when the kernel permits mounting one inside the sandbox
(a rootless container falls back to the process namespace without `/proc`,
where Orca's `pgrep` check finds no other process),
with an empty temporary `HOME` and `XDG_*` directories,
so its one-instance check does not see a desktop Orca or another session,
and its settings,
extensions,
and logs cannot reach the real Orca home.
The sandbox has a minimal `/dev` with no audio devices,
and Orca's speech output points at the session's private `speech-dispatcher` socket,
never the host's speech socket.
Several screen reader sessions can run at once,
also beside a desktop Orca:
each sandboxed Orca sees only its own processes,
and the session never looks for or stops an Orca outside it.

Orca's settings are a per-session GLib keyfile (`GSETTINGS_BACKEND=keyfile`) with
`org/gnome/orca/default/sound` `enabled=false`
and `org/gnome/orca/default/braille` `enabled=false`.
The recording module answers `LIST VOICES` at any time,
also while it holds a spoken message,
so Orca's automatic language switching cannot stall speech
(see [`doc/troubleshooting/orca-voice-list-request-during-speech-hold.md`](
../../../doc/troubleshooting/orca-voice-list-request-during-speech-hold.md)).
With language switching on,
Orca can split an accessible name and its role at the voice change between them
(see [`doc/troubleshooting/orca-automatic-language-switching-splits-a-name-and-role.md`](
../../../doc/troubleshooting/orca-automatic-language-switching-splits-a-name-and-role.md)).
`--screen-reader-settings PATH` copies the keys of another GLib keyfile into that session file,
with the user's values overriding the defaults;
GLib's keyfile group syntax is used as written,
for example `[org/gnome/orca/default/speech]` with `verbosity-level=0`.

Audible voice is off by default:
without `--screen-reader-audible-voice` the recording module only records,
and the `speech` command and its assertions behave exactly the same either way.
With the flag,
the session resolves the user's speech service address once at startup from the session's `SPEECHD_ADDRESS`
(`unix_socket:PATH`,
`inet_socket:HOST:PORT`,
or the speech-dispatcher default),
otherwise `unix_socket:$XDG_RUNTIME_DIR/speech-dispatcher/speechd.sock`,
and the hidden recording module connects to it and forwards each utterance over SSIP
after appending its record.
The module sends the cleaned spoken text,
escapes body lines starting with a dot,
and forwards `STOP` to the user's service when Orca's speech is stopped or replaced.
Only the recording module,
outside Orca's sandbox,
connects to that service:
Orca still receives only the private `SPEECHD_ADDRESS`,
and the host runtime directory is not visible inside the sandbox.
A service that cannot be reached at startup,
or stops answering later,
is an error naming the service address,
never silence;
an error written by the recording module ends startup,
the session poll,
and `speech` reads with that message.

Orca is ready when its event listeners are registered on the accessibility bus,
not only when its D-Bus names exist:
Orca calls `org.a11y.atspi.Registry.RegisterEvent` for each event type,
then calls `GetRegisteredEvents` from the same connection.
The hosted command is spawned only after that call is observed,
with a 20-second bound.
Orca's debug log is written to `nws-orca-log-<session pid>-<n>/orca-debug.log` under `XDG_RUNTIME_DIR`
and is kept after the session ends;
its path is logged at startup and named in startup errors.
Any missing or exiting helper,
including Orca or `bubblewrap`,
fails startup or the running session with an error naming the broken part,
and every helper is stopped when the session ends,
including a `SIGKILL` of the session process.

The session serves `org.freedesktop.a11y.KeyboardMonitor` on its private session bus
under the name `org.freedesktop.a11y.Manager` at `/org/freedesktop/a11y/Manager`,
with methods `WatchKeyboard`,
`UnwatchKeyboard`,
`GrabKeyboard`,
`UngrabKeyboard`,
and `SetKeyGrabs`,
and the `KeyEvent` signal with signature `buuuq`
(`released`,
`state`,
`keysym`,
`unichar`,
`keycode`).
Only the Orca this session started may call it:
the caller must own `org.gnome.Orca.KeyboardMonitor` on that bus
and be a process of the session's Orca sandbox;
every other caller receives `org.freedesktop.DBus.Error.AccessDenied`.
A grabbed key,
a key pressed while a grabbed modifier such as Insert is down,
a matching `SetKeyGrabs` keystroke,
and every key under `GrabKeyboard` are delivered to Orca as `KeyEvent` and are not forwarded to the hosted app.
Watched keys are delivered and still forwarded;
every key not grabbed reaches the hosted app.
`SetKeyGrabs` replaces the previous grabs for that caller.
A session without `--screen-reader orca` serves none of this
and keeps its old input behavior.

The `orca` control command calls the installed Orca 51 D-Bus interface:

- `orca speak MESSAGE` calls `org.gnome.Orca1.Service.SpeakMessage`.
- `orca present MESSAGE` calls `org.gnome.Orca1.Service.PresentMessage`.
- `orca version` and `orca atspi-version` call `GetVersion` and `GetAtspiVersion`.
- `orca quit` calls `Quit`,
  which stops Orca.
- `orca command MODULE COMMAND [notify-user=true|false]` calls the method `COMMAND`
  on `org.gnome.Orca1.MODULE` at `/org/gnome/Orca1/Service/MODULE`,
  with Orca's `notify_user` boolean argument (default `true`).
  For example,
  `orca command SpeechPresenter ToggleVerbosity` toggles Orca's speech verbosity and announces it.

A command that cannot reach Orca is never a silent success.
Without `--screen-reader orca` the verb answers `err no screen reader (start with --screen-reader orca)`;
before Orca is ready or after Orca exited it answers `err` naming Orca and its debug log;
a failed D-Bus call answers `err` naming the call and its D-Bus error;
and a method that answers `false` answers `err` naming the Orca command.

Use the `speech` control command to read what Orca spoke:

```sh
monochromatic-nested-wayland-session --headless --socket /tmp/nws.sock --screen-reader orca -- zenity --question --title 'Question dialogue' --text 'Hello?'

# In another terminal, after the dialog opens and Orca speaks:
printf 'speech --since 0 --quiet-ms 500\n' | nc -N -U /tmp/nws.sock
# => ok 4 sequence=2 outcome=spoken text=Screen%20reader%20on.; ...
```

`speech` waits at least `--quiet-ms M` from the call,
requires no active utterance and no new event for `M` milliseconds,
returns the records after sequence `N`,
and errors at `--timeout-ms T` (default 15000) when quiet is not reached.
Each record names its outcome:
`spoken`,
`interrupted` (stopped and replaced within 500 ms),
or `cancelled`.
Silence is never taken as a pass for a broken part:
an exited speech helper,
registry helper,
daemon,
or Orca makes the command answer `err` naming it.
An application that never registered on the accessibility bus makes an empty read answer `err`;
with `--unregistered-app=status` it answers `ok status=unregistered` instead,
so a test can query whether the hosted app registered without mistaking silence for success.

### Browsers and Electron apps

A hosted browser or Electron app speaks through the same private accessibility bus and recording module.
The session gives the hosted client `GNOME_ACCESSIBILITY=1` and `ACCESSIBILITY_ENABLED=1`,
so Chromium 159 and Electron 44 build their accessibility tree without an extra switch;
Firefox 162 enables accessibility from the true `org.a11y.Status` properties alone.
The hosted client inherits `TMPDIR`;
leave it unset when hosting a GTK browser on a host with the glycin AppArmor profile,
because that profile only allows its temporary image files under `/tmp`
(see [`doc/troubleshooting/glycin-apparmor-tmpdir-blocks-gtk-browser-icon-loading.md`](
../../../doc/troubleshooting/glycin-apparmor-tmpdir-blocks-gtk-browser-icon-loading.md)).

Pass each browser a local page (a `data:` URL works without any network) and a throwaway profile:

- Chromium:
  `chromium --ozone-platform=wayland --user-data-dir=<empty dir> --no-sandbox --window-name=<page title> <data URL>`.
  `--no-sandbox` is needed when Chromium runs as root or cannot start its own sandbox.
  Chromium maps its window before the page title reaches the accessibility tree;
  Orca speaks the window title once on activation,
  so `--window-name=<page title>` opens it with the page title
  (see [`doc/troubleshooting/chromium-opens-window-before-page-title-reaches-orca.md`](
../../../doc/troubleshooting/chromium-opens-window-before-page-title-reaches-orca.md)).
  No accessibility switch is needed with this session's environment;
  an older Chromium that ignores it takes `--force-renderer-accessibility`.
  Add `--disable-background-networking --no-first-run --proxy-server=http://127.0.0.1:9` to keep it off the network.
- Firefox:
  `firefox --profile <empty dir> --new-instance --data <data URL>`.
  No accessibility switch is needed.
  With the host's AppArmor profile active,
  the profile directory must be under `~/.mozilla`,
  `~/.config/mozilla`,
  or `/tmp/firefox`
  (see [`doc/troubleshooting/firefox-apparmor-denies-profiles-outside-mozilla-directories.md`](
../../../doc/troubleshooting/firefox-apparmor-denies-profiles-outside-mozilla-directories.md)).
  A `user.js` proxy setting of `127.0.0.1:9` keeps it off the network.
  `termsofuse.bypassNotification=true` keeps the Terms of Use modal official Firefox builds show on a fresh profile
  from taking focus (see [`doc/troubleshooting/ubuntu-26-04-firefox-package-installs-the-snap.md`](
  ../../../doc/troubleshooting/ubuntu-26-04-firefox-package-installs-the-snap.md)).
- Electron:
  `electron44 --ozone-platform=wayland --no-sandbox <app main script>`,
  with `app.setPath('userData', <empty dir>)` and a local `data:` URL.
  No accessibility switch is needed with this session's environment;
  an app that replaces the environment can call `app.commandLine.appendSwitch('force-renderer-accessibility')`.

At run time the task needs `orca` 51 (with its GSettings schema),
`bubblewrap`,
`procps` (`pgrep`),
`dbus-daemon`,
`at-spi2-core`,
`speech-dispatcher`,
and `python3` with PyGObject and GTK 4 typelibs for the dialog fixture.
With `--screen-reader-audible-voice` it also needs the user's speech service reachable at that address.
The `test` task runs a real Orca with a GTK 4 dialog and asserts that its title and focused button are spoken,
and the audible-voice tests stand in for the user's speech service with a private speech-dispatcher
or a fake SSIP server so they make no sound and never touch the desktop's speech server,
that a pressed Orca shortcut and an Orca D-Bus command each change what Orca says,
that an ordinary key still reaches the dialog,
and that the dialog has a focused widget.

### AT Driver endpoint

`--at-driver PORT` serves the current W3C AT Driver Editor's Draft over WebSocket from the screen reader session:

- It is off unless `--at-driver PORT` is given and requires `--screen-reader orca`.
- It listens on `127.0.0.1:PORT` only.
- Each session generates a random secret and logs the full URL `ws://127.0.0.1:PORT/<secret>/session` at startup.
  Requests whose path is not exactly this one,
  including requests without the secret,
  are refused before the WebSocket upgrade with `404 Not Found`.
- Requests carrying an `Origin` header are refused before the WebSocket upgrade with `403 Forbidden`,
  so a browser page cannot connect even with the secret.
- The WebSocket transport is `tungstenite` `0.30.0`.
  The handshake callback refuses any present `Origin` header with `403` and any other path with `404`.
  Frames and reassembled messages are bounded to `1048576` bytes,
  protocol or capacity failures send close code `1002` or `1009` before the connection drops,
  and invalid UTF-8 sends close code `1007`.
- `session.new` returns the Orca capabilities (`atName` `orca`,
  the installed Orca version as `atVersion`,
  and `platformName` `linux`),
  and refuses a session when Orca or a helper is not ready
  or when requested capabilities do not match.
- The `settings` commands expose one setting,
  `speech.verbosityLevel` (`brief` or `verbose`),
  read and written through Orca's D-Bus interface;
  an unknown setting or invalid value answers `invalid argument`.
- `interaction.userIntent` with `pressKeys` sends WebDriver raw keys in press order and releases them
  in reverse order through the session's keyboard monitor,
  so Orca shortcuts and ordinary keys reach the same places as the `key` command;
  keys are refused when no hosted application has keyboard focus.
- `interaction.capturedOutput` events carry each utterance recorded by the private speech capture,
  with speech-dispatcher markup and Orca index marks already removed.
- Errors and silence from a broken part are never success:
  commands answer an error naming the broken part,
  and a broken helper during a session closes the WebSocket with close code 1011 naming it.

The real-Orca test also connects to the AT Driver endpoint,
checks the refused connections,
creates a session,
and asserts that a pressed Orca shortcut produces an `interaction.capturedOutput` event.

The real-Orca tests cover GTK 4,
Slint,
and Qt 6 apps:

- `python3` runs `tests/fixtures/gtk4_question_dialog.py`,
  which draws the same Question dialogue title,
  `Hello?` message and No/Yes buttons as `zenity --question`,
  but focuses Yes from `notify::is-active` so GTK emits the active event before the focused event.
  Startup-focused GTK and Qt buttons can make Orca 51.2 dequeue the focused event before the
  active event and skip the title;
  see [`doc/troubleshooting/orca-51-2-dequeues-focused-before-active-skips-window-title.md`](
  ../../../doc/troubleshooting/orca-51-2-dequeues-focused-before-active-skips-window-title.md).
  `zenity --question` still supplies the AT Driver test dialog.
- `slint-viewer` runs `tests/fixtures/slint_browser_picker.slint`,
  a small picker fixture built from the browser selector's `package/browser-selector/desktop-app/ui/picker.slint`.
  Its controls are Slint `FocusScope`s under accessible buttons,
  so `Tab` moves Slint's focus and the focused button is exposed to Orca.
- `qml6` runs `tests/fixtures/qt_browser_picker.qml`,
  a Qt Quick Controls window with two buttons,
  built from the minimal QML shape of `package-deprecated/file-manager/variant-qt/qml/main.qml`.
  It needs `qml6` from `qt6-declarative` and the Wayland platform plugin from `qt6-wayland`.
  Its buttons take no startup focus,
  so the first `Tab` focuses the first button;
  the Slint fixture opens with its first button focused.
  Startup focus lets Qt deliver the focused event before window activation,
  which can make Orca 51.2 skip the title;
  see [`doc/troubleshooting/qt-quick-startup-focus-skips-orca-window-title.md`](
  ../../../doc/troubleshooting/qt-quick-startup-focus-skips-orca-window-title.md).

The `Containerfile` installs `qt6-declarative`,
`qt6-wayland`,
and the pinned `slint-viewer` binary for these tests.
Each toolkit test asserts that Orca speaks the window title and the focused control,
that the accessibility tree has a focused widget,
and that `Tab` keys pressed through the session's `key` command make Orca speak the next control
and then the first control again.

The browser tests additionally need `chromium`,
`firefox`,
and `electron44`.
They host a local Chromium page,
a local Firefox page and a small Electron window,
and assert that the title and focused control are spoken;
a missing browser program fails its test.
The Chromium test is ignored by a plain test run,
which reports it as skipped,
and runs in `verify.container`,
whose image installs Chromium.

## Changes in 0.6.2

- `windows`,
  `focus`,
  and `close` list a toplevel only once its client has committed a buffer.
  Before,
  a toplevel was listed from the moment its client created it,
  tens to hundreds of milliseconds before any point of the screen belonged to it,
  so a driver that waited for `windows` and then sent `wheel` was refused.
  Measured with a Slint IDE window in 36 headless sessions with the app's Wayland protocol log:
  the wheel was refused in 17 of 17 sent before the toplevel's first `wl_surface.attach` of a buffer
  (no `wl_pointer.enter` and no `axis` event was sent to the client) and delivered in 19 of 19 sent after.
  With the IDE as the client and the wheel sent at once when `windows` first listed a window (60 sessions),
  0.6.1 refused 60 of 60 and this version refused 0 of 60.
- The answer to a refused `wheel` or `scroll` says why and what to do,
  and the README says that `click` and `move` over no window answer `ok` and reach nobody.

## Changes in 0.6.1

- The control socket is owner-only.
  It is bound inside a private directory beside `--socket PATH`,
  set to mode `0600`,
  and renamed to `PATH`,
  so a group or other user can no longer connect under a permissive umask,
  and no window exists in which a looser mode is reachable.
  See [Who can connect](#who-can-connect).
- A failure to create the Wayland listening socket (for example `XDG_RUNTIME_DIR` unset),
  to compile the default keymap,
  to register a client,
  or to bind,
  render,
  or present a frame now ends the session with an error message and exit status 1.
  These steps panicked with exit status 101 before.
- Nothing else changes.

## Changes in 0.6.0

- New `--gpu auto|software|NODE` option picks the device of a headless session;
  it is valid only together with `--headless`.
  Without it the behavior is `auto`,
  which starts on Mesa's default render node as before.
- `auto` now falls back instead of failing or silently rendering in software:
  Mesa's default render node,
  then the other render nodes,
  then Mesa's software rasterizer,
  with a log line that lists what failed.
  An explicit `--gpu` choice never falls back.
- New `--list-gpus` option prints the render nodes and the software renderer this host offers,
  and the one `auto` uses.
- New `gpu` control command answers the device in use.
- A headless session sets the hosted child's environment from the final choice:
  `LIBGL_ALWAYS_SOFTWARE=1` for software,
  and no `DRI_PRIME` for an explicit choice or a fallback.
- The nested window is unchanged,
  and `--gpu` without `--headless` is an error.
- New `inspect:headless-gpu` task.

## Changes in 0.5.0

- New `--headless` flag renders with surfaceless EGL on the DRM render node,
  with no parent display and no window.
  The control API,
  screenshots,
  recordings,
  input,
  the private bus,
  and accessibility are unchanged;
  see [Headless mode](#headless-mode).
- Headless is opt-in.
  Without the flag the nested window is used exactly as before,
  and a start with no parent display fails with a message that names `--headless`.
- A headless session sends frame callbacks from a 60 Hz timer from the first tick,
  see [Headless pacing](#headless-pacing).
- New `inspect:headless` task.
- A `resize` or `scale` that changes the screen while a recording runs answers the client's pending frame callbacks
  right after the new configure and scale,
  so the client draws and commits the new size before the next capture.
  See [Change the output scale](#change-the-output-scale).

## Changes in 0.4.0

- `key` takes every Linux key name,
  chords,
  `code:<n>`,
  and `hold MS`,
  with `repeat-info`,
  `--repeat-rate`,
  and `--repeat-delay`.
  Holding a key makes the client repeat it;
  modifier keys do not repeat.
- `type` takes any Unicode text.
- `resize` is exact at odd sizes,
  in captures as well as in the client.
- `drop-file` quotes paths with spaces,
  percent-encodes the URI,
  and takes several files.
- Keyboard focus returns to the most recently focused remaining toplevel when the focused one goes away.
  New commands:
  `windows`,
  `focus`,
  `close`,
  `display`.
- `click` takes `count`,
  `interval`,
  and `mods`;
  new `drag` and `scroll`;
  `wheel` takes fractional notches and `mods`.
- New `cursor` and `a11y` commands with `--accessibility`.

## License

LGPL-3.0-or-later.
See [`LICENSES/`](./LICENSES).

[Smithay]: https://github.com/Smithay/smithay
[`cargo-binstall`]: https://github.com/cargo-bins/cargo-binstall
[`image`]: https://github.com/image-rs/image
