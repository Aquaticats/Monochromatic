# Orca support in the nested Wayland session: open work

Decision:
[`nested-wayland-session-orca-support.md`](../decision/nested-wayland-session-orca-support.md).
Design and measurements:
[the plan](../planning/nested-wayland-session-orca-support.md).

## State at 2026-12-22T05:22:00-05:00

`--screen-reader orca` and the `speech` control command are merged on `main`.

Running as Pi writers,
each in its own user unit,
worktree and run folder under `~/temp/agent/pi-runs/`:

- `pi-orca-keyboard-commands`:
  `KeyboardMonitor` and Orca commands
  (branch `feat/nested-wayland-session-cli-orca-keyboard-commands`).
- `pi-orca-lint-clean`:
  zero lint errors in the package
  (branch `refactor/nested-wayland-session-cli-orca-lint-clean`).

Each needs its diff reviewed,
a merge,
a check with the real binary and its worktree removed.

Also running since 2026-12-22T05:22:30-05:00:

- `pi-orca-test-container`: `verify.container` with the real-Orca tests running
  (branch `test/nested-wayland-session-cli-orca-test-container`).
- `pi-orca-slint-qt`: Slint and Qt
  (branch `test/nested-wayland-session-cli-orca-slint-qt`).
- `pi-orca-browsers-electron`: Chromium, Firefox and Electron
  (branch `test/nested-wayland-session-cli-orca-browsers-electron`).

## Not started

- The AT Driver endpoint, after keyboard monitoring and commands merge.
- Audible voice as an opt-in, after the file split of `speech_recording_module.rs` merges.
