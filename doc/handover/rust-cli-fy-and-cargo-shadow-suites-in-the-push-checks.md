# The `rust-cli-fy` and `cargo-shadow` suites in the push checks

The owner chose to run both suites in the push checks
(`doc/decision/fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy.md`,
"Continuous integration runs the suites").
Neither runs there yet.

## What runs

- The `rust-cli-fy` suite is in the push checks,
  merged into `main` as `2b90647199c` after a gate review and a fix round:
  a dispatched run on the runner passed it (`224 tests run: 224 passed, 0 skipped`).
  The first push run on `main`,
  `50524736021`,
  is watched by the unit `ci-rust-cli-fy-first-push-wait` to show the check runs and records there.
- `pi-ci-cargo-shadow-tests-review-fixes` answers the gate review of the `cargo-shadow` check
  (branch `ci/monorepo-task-core-exec-run-cargo-shadow-tests`,
  worktree `.claude/worktrees/pi-ci-cargo-shadow-tests`):
  with a lingering user manager on the runner,
  dispatched run `50536203255` ran 1,731 of 1,732 tests and skipped only the 30 that skip on this machine too.
  The one failure is a control that moves a process into a scope cgroup,
  which the runner refuses;
  `pi-ci-cargo-shadow-tests-last-failure` makes it skip with its reason there,
  and the check merges after a green dispatched run.

Both change `package/monorepo-task/core-exec/src/ci-push-checks-catalogue.data.ts`,
so the second to merge takes a catalogue merge.
Each shows its suite passing in a dispatched run of `push-checks` on its branch,
gets a gate review on Claude Sonnet,
and then merges.
Their briefs are in `~/temp/agent/fs-id-cli-and-rust-cli-fy-briefs-2026-12-19/`.
