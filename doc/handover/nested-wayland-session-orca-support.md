# Orca support in the nested Wayland session: open work

Decision:
[`nested-wayland-session-orca-support.md`](../decision/nested-wayland-session-orca-support.md).
Design and measurements:
[the plan](../planning/nested-wayland-session-orca-support.md).

## State at 2026-12-22T05:47:00-05:00

`--screen-reader orca`, the `speech` control command and the lint cleanup are merged on `main`,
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
- `pi-orca-slint-qt`:
  real-Orca Slint and Qt 6 tests,
  fixtures,
  Containerfile packages and `slint-viewer`,
  and the Qt `Name` property fix
  (branch `test/nested-wayland-session-cli-orca-slint-qt`).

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
- `pi-orca-slint-qt`: Slint and Qt
  (branch `test/nested-wayland-session-cli-orca-slint-qt`).
- `pi-orca-browsers-electron`: Chromium, Firefox and Electron
  (branch `test/nested-wayland-session-cli-orca-browsers-electron`).

Also running:

- `pi-orca-at-driver`: the AT Driver endpoint (branch `feat/nested-wayland-session-cli-orca-at-driver`).
- `pi-orca-audible-voice`: audible voice as an opt-in (branch `feat/nested-wayland-session-cli-orca-audible-voice`).
