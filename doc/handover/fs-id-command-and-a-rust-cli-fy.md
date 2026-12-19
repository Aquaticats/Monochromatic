# fs-id command and a Rust cli-fy

What the owner chose is recorded in
[`doc/decision/fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy.md`](../decision/fs-id-gets-a-command-of-its-own-and-rust-gets-a-cli-fy.md).
The reason rewording it also chose is done (`ef8b2632011`),
and the `fs-id` command is merged (`9b6a5283074`).

## The Rust cli-fy

The owner answered the design's thirteen questions and chose to build it now,
in pieces (the decision record,
"Building it").

- Piece one,
  the plain-word call:
  Pi writer `pi-rust-cli-fy-piece-1`,
  run folder `~/temp/agent/pi-runs/rust-cli-fy-piece-1`,
  brief `~/temp/agent/fs-id-cli-and-rust-cli-fy-briefs-2026-12-19/rust-cli-fy-piece-1.md`,
  worktree `.claude/worktrees/pi-rust-cli-fy` on `feat/fy-cli-rust`.
  When it ends:
  read its report and commits,
  have Claude Sonnet review it as a gate,
  send findings back to the same session,
  then merge into `main`.
- Piece two,
  `--expr` and async functions (answers 2 and 5),
  and piece three,
  `--list` and vetting `rustdoc-types` (answers 6 and 13),
  start on the same branch once piece one is merged.

## Removing Cargo's damaged cache database

The owner,
asked what to do with the damaged `~/.cargo/.global-cache`:
"Delete it,
and setup a cron (or something) to auto delete it every time this happens."
It was deleted at 2026-12-19T04:46Z,
and Cargo made a healthy one.
A copy of the damaged file is in `~/temp/agent/cargo-global-cache-repair-2026-12-19/keep/`
(it lists what this machine downloaded,
so it stays out of the repository).

- Pi writer `pi-cargo-global-cache-repair`,
  run folder `~/temp/agent/pi-runs/cargo-global-cache-repair-1`,
  brief `~/temp/agent/fs-id-cli-and-rust-cli-fy-briefs-2026-12-19/cargo-global-cache-repair.md`,
  worktree `.claude/worktrees/pi-cargo-global-cache-repair` on `feat/cargo-home-global-cache-repair`,
  builds a package whose unit deletes the database when SQLite reports it damaged.
- When it ends:
  review it,
  merge it,
  then install and start its unit on this machine
  (the run may not),
  and check it on a disposable Cargo home with a damaged database before trusting it on the real one.
