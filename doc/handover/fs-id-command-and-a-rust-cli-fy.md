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
  the plain-word call by path,
  narrowed on 2026-12-19 to that one task (rule `A1T`):
  Pi writer `pi-rust-cli-fy-piece-1`,
  run folder `~/temp/agent/pi-runs/rust-cli-fy-piece-1`,
  worktree `.claude/worktrees/pi-rust-cli-fy` on `feat/fy-cli-rust`.
  It codes against `cargo_metadata` but leaves `rust-catalog.toml` alone;
  when the vetting of `cargo_metadata` is merged into `main`,
  tell it through `~/temp/agent/pi-runs/rust-cli-fy-piece-1/inbox/` to merge `main`,
  or what to use instead if the vetting refused it.
  When it ends:
  Claude Sonnet reviews it as a gate,
  findings go back to the same session,
  then it merges into `main`.
- Vetting `cargo_metadata`:
  Pi writer `pi-vet-cargo-metadata`,
  worktree `.claude/worktrees/pi-vet-cargo-metadata` on `chore/rust-catalog-add-cargo-metadata`.
- Vetting `rustdoc-types`:
  Pi writer `pi-vet-rustdoc-types`,
  worktree `.claude/worktrees/pi-vet-rustdoc-types` on `chore/rust-catalog-add-rustdoc-types`.
- Marking the proposal as answered:
  Pi writer `pi-rust-cli-fy-proposal-sync`,
  on `main`.
- Finding a crate by bare name across the repository (answer 7):
  a fresh agent once piece one is merged.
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
- Narrowed on 2026-12-19 to the package alone (rule `A1T`);
  the troubleshooting record for the Cargo symptom goes to a fresh agent once the package is merged.
- When it ends:
  review it,
  merge it,
  then install and start its unit on this machine
  (the run may not),
  and check it on a disposable Cargo home with a damaged database before trusting it on the real one.
