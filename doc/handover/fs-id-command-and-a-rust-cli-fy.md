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
- `cargo_metadata` and `rustdoc-types` are vetted
  (`doc/audit/tech-cargo-metadata-vet-2026-12-19.md` on `chore/rust-catalog-add-cargo-metadata`,
  `doc/audit/tech-rustdoc-types-0-61-0-vet-2026-12-19.md` and its catalog entry on `chore/rust-catalog-add-rustdoc-types`).
  `rust-catalog.toml` sets `catalogPrune = true`,
  so a catalog entry lands only with the crate that uses it:
  piece one merges the first branch and adds `cargo_metadata` (told through its inbox),
  piece three merges the second.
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
A first attempt built a separate package (`1dd9902e072` on `feat/cargo-home-global-cache-repair`);
the owner:
"What?
NO!
It shouldn't be its own package!"
and "We have cargo shadow."
Delete that branch once the `cargo-shadow` change is merged.

- The repair in `cargo-shadow`:
  Pi writer `pi-cargo-shadow-damaged-global-cache`,
  run folder `~/temp/agent/pi-runs/cargo-shadow-damaged-global-cache-1`,
  worktree `.claude/worktrees/pi-cargo-shadow-damaged-global-cache` on `fix/cargo-shadow-damaged-global-cache`.
  When it ends:
  gate review on Claude Sonnet,
  merge,
  then a release of `cargo-shadow` as its own task,
  since the shadow this machine runs is installed from a release.
- A possible cause in `cargo-shadow` itself:
  its private Cargo namespace for Pi runs binds `.global-cache` but not `.global-cache-journal`,
  which SQLite writes in the same folder.
  Pi writer `pi-cargo-shadow-journal-repro`,
  run folder `~/temp/agent/pi-runs/cargo-shadow-journal-repro-1`,
  tests that on disposable Cargo homes and records it in `package/cargo-shadow/cli/doc/`.
  If it reproduces,
  the namespace's fix is a further task.
