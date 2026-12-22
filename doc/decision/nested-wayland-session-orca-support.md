# Orca support in the nested Wayland session

Accepted by the owner on 2026-12-22 (`Confirm` in the design interview).
The design,
its measurements,
and its unproven parts are in [the plan](../planning/nested-wayland-session-orca-support.md).

## Decision

- `--screen-reader orca` starts a private accessibility bus,
  the system `at-spi2-registryd`,
  a speech server and Orca isolated with `bubblewrap`,
  with an empty Orca home,
  default settings (sound and braille off) and an override file.
- Tests drive Orca with real keys and Orca commands,
  and read speech by waiting until quiet.
  Silence caused by a broken part or an unregistered app is an error,
  with an opt-out for the latter.
- Speech is recorded for assertions,
  Orca's log is kept for diagnosis,
  audible voice is opt-in.
- The first release covers Slint,
  GTK4,
  Qt,
  Electron,
  Chromium and Firefox.
- AT Driver is served too:
  off unless a port is named,
  on `127.0.0.1`,
  with a secret in the URL,
  refusing browser origins.
- The AT Driver WebSocket endpoint uses `tungstenite` `0.30.0`,
  pinned exactly in `rust-catalog.toml` and locked at its published checksum,
  instead of hand-written handshake and frame code.
  The owner chose it on 2026-12-22,
  meeting the conditions of
  [the vetting record](../audit/tech-websocket-server-library-for-the-at-driver-vet-2026-12-22.md):
  the handshake callback refuses any `Origin` header with `403` and a wrong path with `404`,
  the frame and message bounds are both `1048576` bytes,
  protocol and capacity failures send close code `1002` or `1009` before the connection drops,
  and one thread owns the connection on a raw `TcpStream`.
- Build order:
  GTK4,
  then keys and commands,
  the other toolkits,
  AT Driver.
  Braille and pointer tracking are left out.
