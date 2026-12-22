# Orca support in the nested Wayland session: open work

Decision:
[`nested-wayland-session-orca-support.md`](../decision/nested-wayland-session-orca-support.md).
Design and measurements:
[the plan](../planning/nested-wayland-session-orca-support.md).

## State at 2026-12-22T09:04:00-05:00

`--screen-reader orca`,
`speech`,
`KeyboardMonitor` and `orca` commands,
audible voice,
AT Driver,
and the GTK4,
Slint,
Qt,
Chromium,
Firefox and Electron tests are merged on `main`.

## Open

- `verify.container` on `main` fails the GTK4 real-Orca test:
  Orca speaks nothing about the dialog.
  Pi unit `pi-orca-gtk4-container`,
  branch `fix/nested-wayland-session-cli-orca-gtk4-container`.
- Whether `tungstenite` replaces the hand-written WebSocket code of AT Driver is the owner's choice,
  asked once and not answered.
  Evidence:
  [the vetting record](../audit/tech-websocket-server-library-for-the-at-driver-vet-2026-12-22.md).
