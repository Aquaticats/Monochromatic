# windows-firewall pop-up

`wfwc-popup.exe`,
the one-question window the wfwc service starts when a program is refused
access to the internet or a visitor is turned away.
It reads one question from standard input,
shows the window,
and writes one answer to standard output.
Windows only.

![The pop-up in light mode](https://monochromatic-lfs.aquaticat.workers.dev/9e775a43030b70b4783254bd5951ed062b53e1f925b9ecc6096d315516119e14/package/windows-firewall/pop-up-app/screenshot/pop-up-light.png)

![The pop-up in dark mode](https://monochromatic-lfs.aquaticat.workers.dev/bbaa7103d6f5ac2aaf434457901eb8040853dbf9398633a74efb88e96cd64b94/package/windows-firewall/pop-up-app/screenshot/pop-up-dark.png)

## Use

The service writes one JSON line on standard input:

```json
{"name":"LenovoVantageService.exe","path":"C:\\Program Files (x86)\\Lenovo\\VantageService\\5.1.2610.78\\LenovoVantageService.exe","signer":"Lenovo","connection":{"direction":"outgoing","port":443,"address":"static.rust-lang.org"},"waiting":2}
```

- `name` and `path` are shown,
  cleaned of control characters,
  line breaks and direction marks.
- `signer` is `null` or absent for an unsigned program.
- `connection` is `{"direction":"outgoing","port":U16,"address":"..."}` or `{"direction":"incoming","port":U16}`.
- `waiting` counts the programs that wait after this one.

The answer is one JSON line on standard output:

```json
{"decision":"block","duration":"until-restart","scope":{"kind":"program"},"answered_by":"countdown"}
```

- `decision` is `allow` or `block`.
- `duration` is `30-seconds`,
  `5-minutes`,
  `15-minutes`,
  `30-minutes`,
  `1-hour`,
  `12-hours`,
  `until-restart` or `forever`.
- `scope` is `{"kind":"program"}`,
  `{"kind":"program-port","port":U16}` or `{"kind":"program-address","address":"..."}`.
- `answered_by` is `person`,
  `countdown` or `needs_permission`.

Exit code `0` means an answer line was written.
Exit code `1` means the window could not start.
Exit code `2` means the standard input line was not a valid question;
the reason is on standard error and no answer is written.

## Behaviour

- The window sits in the bottom-right corner of the main screen,
  above the taskbar and in the topmost band,
  at 100,
  150 and 200 percent scaling.
- It never becomes the active window and never takes the keyboard,
  including while a choice list is open.
- Only clicks whose Windows input source is `HARDWARE` count.
  A click on `Allow` or `Block` from another source returns the same answer
  marked `needs_permission` instead of `person`.
  A non-hardware click on a choice button or a list row is ignored.
- The two choice buttons open lists in a separate never-active window,
  anchored to the button:
  the scope list for `this program`,
  `this program to this port` and `this program to this address`,
  and the time list for `30 seconds`,
  `5 minutes`,
  `15 minutes`,
  `30 minutes`,
  `1 hour`,
  `12 hours`,
  `until the PC restarts` and `forever`.
- `Block` counts down from 30 seconds.
  Opening either list stops the countdown for good.
  Closing the window answers Block as the countdown's end.
  At zero the window answers Block with the chosen time and scope.
- The window follows Windows' light or dark app setting.
  The setting is read from the signed-in person's hive under `HKEY_USERS`,
  found through the session that owns the window process,
  with the current user's hive as fallback and light for a missing value.
  The setting is read at start-up and checked every countdown tick.

## Build and test

On Linux,
the logic tests run without Windows:

```sh
# Monochromatic/
pants --no-pantsd export-codegen //package/windows-firewall/pop-up-app:test
pants --no-pantsd export-codegen //package/windows-firewall/pop-up-app:format.rust
```

On Windows,
or with the MinGW GNU target:

```powershell
# Monochromatic/package/windows-firewall/pop-up-app/
cargo build --release --target x86_64-pc-windows-gnu
cargo clippy --all-targets --target x86_64-pc-windows-gnu -- --deny warnings
```

`build.rs` compiles `ui/pop-up.slint` only for Windows targets.

## Measurements

On Windows Server 2025 Standard Evaluation in a four-vCPU virtual machine,
starting the release executable as an ordinary user and waiting for the main window to be visible:

- Start to visible:
  84.3 to 94.4 ms over five runs.
- Working set after showing:
  about 19.4 MB,
  private memory about 4.9 MB.

## Limits

- The service that starts the window,
  applies the answer and counts waiting programs is a separate piece.
- The choice list window is created when a list is first opened.
- On a short screen the time list is capped to the work area and scrolls with the mouse wheel or a drag.
