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
Firefox and Electron tests are merged on `main`,
and `verify.container` passed with every real-Orca test.

## Open

- Orca 51.2 can still miss the title of a GTK4 dialog,
  `zenity` included,
  when GTK reports focus before activation:
  [the record](../troubleshooting/orca-51-2-dequeues-focused-before-active-skips-window-title.md).
  Nothing is filed upstream.

- The owner chose `tungstenite` for the AT Driver WebSocket code on 2026-12-22.
  Pi unit `pi-orca-tungstenite`,
  branch `refactor/nested-wayland-session-cli-orca-tungstenite`.
  Evidence:
  [the vetting record](../audit/tech-websocket-server-library-for-the-at-driver-vet-2026-12-22.md).
