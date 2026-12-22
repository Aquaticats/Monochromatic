# Orca support in the nested Wayland session: open work

Decision:
[`nested-wayland-session-orca-support.md`](../decision/nested-wayland-session-orca-support.md).
Design and measurements:
[the plan](../planning/nested-wayland-session-orca-support.md).

## State at 2026-12-22T05:47:00-05:00

`--screen-reader orca`,
the `speech` control command and the lint cleanup are merged on `main`,
as are `KeyboardMonitor` and the `orca` control command.
`verify.container` ran the real-Orca test inside the container and passed.

Running as Pi writers,
each in its own user unit,
worktree and run folder under `~/temp/agent/pi-runs/`:

- `pi-orca-keyboard-commands`:
  `KeyboardMonitor` and Orca commands
  (branch `feat/nested-wayland-session-cli-orca-keyboard-commands`).
- `pi-orca-lint-clean`:
  zero lint errors in the package
  (branch `refactor/nested-wayland-session-cli-orca-lint-clean`).

The `a11y` tree reader now disables the zbus property cache so Qt's `Name` property is read through `Properties.Get`;
see
[`doc/troubleshooting/qt6-accessibility-properties-getall-hides-accessible-names.md`](../troubleshooting/qt6-accessibility-properties-getall-hides-accessible-names.md).

Each needs its diff reviewed,
a merge,
a check with the real binary and its worktree removed.

Also running since 2026-12-22T05:22:30-05:00:

- Chromium,
  Firefox and Electron,
  with a test runtime container.
  The package's `verify.container` task has not been run with the Orca packages now in the `Containerfile`.
- The AT Driver endpoint.
- Audible voice as an opt-in.
- `pi-orca-slint-qt`:
  Slint and Qt
  (branch `test/nested-wayland-session-cli-orca-slint-qt`).

Also running:

- `pi-orca-browsers-container`:
  the Chromium and Firefox screen reader tests fail in `verify.container`
  (branch `test/nested-wayland-session-cli-orca-browsers-electron`,
  not merged yet).

Audible voice is merged.
- `pi-vet-websocket-library`:
  whether a library replaces the hand-written WebSocket code of the merged AT Driver endpoint
  (branch `docs/decision-websocket-library-for-at-driver`).
- `pi-orca-title-race`:
  Orca can still miss a window title
  (branch `fix/nested-wayland-session-cli-orca-title-race`).

AT Driver is merged.
