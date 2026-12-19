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
  it gives the job a lingering user manager so the 172 tests that need one can run,
  makes skip reasons reach the log,
  and removes a wrapper path Pants never reaches.

Both change `package/monorepo-task/core-exec/src/ci-push-checks-catalogue.data.ts`,
so the second to merge takes a catalogue merge.
Each shows its suite passing in a dispatched run of `push-checks` on its branch,
gets a gate review on Claude Sonnet,
and then merges.
Their briefs are in `~/temp/agent/fs-id-cli-and-rust-cli-fy-briefs-2026-12-19/`.
