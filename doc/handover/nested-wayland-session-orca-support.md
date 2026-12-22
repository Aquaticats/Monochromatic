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

## Not started

- Slint,
  Qt,
  Chromium,
  Firefox and Electron,
  with a test runtime container.
  The package's `verify.container` task has not been run with the Orca packages now in the `Containerfile`.
- The AT Driver endpoint.
- Audible voice as an opt-in.
