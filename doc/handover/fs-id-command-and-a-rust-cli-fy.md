# fs-id command and a Rust cli-fy

What the owner chose is recorded in
[`doc/decision/fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy.md`](../decision/fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy.md).
The reason rewording it also chose is done (`ef8b2632011`),
and the `fs-id` command is merged (`9b6a5283074`).

## The Rust cli-fy design

- Pi writer `pi-rust-cli-fy-design-fixes`,
  run folder `~/temp/agent/pi-runs/rust-cli-fy-design-fixes-1`,
  revises [`doc/planning/rust-cli-fy-calls-any-crate-function-design.md`](../planning/rust-cli-fy-calls-any-crate-function-design.md) on `main`
  after a review on Claude Sonnet,
  whose report is `~/temp/agent/fs-id-cli-and-rust-cli-fy-briefs-2026-12-19/rust-cli-fy-design-review.md`.
- When it ends:
  check each finding is answered,
  then put the proposal's questions to the owner in the question tool.
  Nothing is built before the owner answers.
