# Handover: moving the Git wrapper onto tokio

## Open work

The move onto tokio is on `main` in part.
What is left:

- Step T13's removals wait for the last caller in the landing loop's conversion:
  the hand wire format `service/systemd_dbus_wire_format.rs` and its fuzz target `dbus_reply`,
  the thread helpers,
  and the poll constants.
- The source guards live on branch `feat/git-policy-cli-tokio-t13-guards`,
  not merged into `main`.
  Its forty-six unconverted sites are listed in the guard's `ALLOWED`;
  the list shrinks as the call sites land,
  and a new site fails the suite.
- The mutation campaign and `native:perf` for the whole move are paused or unrunnable here.

The plan and the owner's answers stand in
[`doc/planning/git-policy-cli-full-tokio.md`](../../doc/planning/git-policy-cli-full-tokio.md).
