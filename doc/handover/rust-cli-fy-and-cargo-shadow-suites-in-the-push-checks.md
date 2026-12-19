# The `rust-cli-fy` and `cargo-shadow` suites in the push checks

The owner chose to run both suites in the push checks
(`doc/decision/fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy.md`,
"Continuous integration runs the suites").
Neither runs there yet.

## What runs

- `pi-ci-rust-cli-fy-tests` adds the `rust-cli-fy` suite
  (branch `ci/monorepo-task-core-exec-run-rust-cli-fy-tests`,
  worktree `.claude/worktrees/pi-ci-rust-cli-fy-tests`).
- `pi-ci-cargo-shadow-tests` adds the `cargo-shadow` suite
  (branch `ci/monorepo-task-core-exec-run-cargo-shadow-tests`,
  worktree `.claude/worktrees/pi-ci-cargo-shadow-tests`).

Both change `package/monorepo-task/core-exec/src/ci-push-checks-catalogue.data.ts`,
so the second to merge takes a catalogue merge.
Each shows its suite passing in a dispatched run of `push-checks` on its branch,
gets a gate review on Claude Sonnet,
and then merges.
Their briefs are in `~/temp/agent/fs-id-cli-and-rust-cli-fy-briefs-2026-12-19/`.
