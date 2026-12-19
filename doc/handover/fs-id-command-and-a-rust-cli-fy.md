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
  is built on `feat/fy-cli-rust` (`ac587331fbf`,
  worktree `.claude/worktrees/pi-rust-cli-fy`),
  with `cargo_metadata` merged in;
  46 tests pass.
  A gate review on Claude Sonnet reads it;
  its findings go back to the same Pi session
  (`pi-rust-cli-fy-piece-1`'s session file in its `summary.json`),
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
- A cause in `cargo-shadow` itself,
  reproduced on disposable Cargo homes
  (`package/cargo-shadow/cli/doc/the-private-cargo-namespace-writes-its-global-cache-journal-into-the-shared-cargo-home-2026-12-19.md`,
  `6af2f668edb`):
  the private namespace binds `.global-cache` but not its folder,
  so SQLite writes `.global-cache-journal` into the shared Cargo home,
  and an outside Cargo rolls it into the shared database.
  Whether it caused the damage of 2026-12-19 is not proven.
  Pi writer `pi-cargo-shadow-private-journal`,
  run folder `~/temp/agent/pi-runs/cargo-shadow-private-journal-1`,
  worktree `.claude/worktrees/pi-cargo-shadow-private-journal` on `fix/cargo-shadow-private-global-cache-journal`,
  fixes the namespace.
  Both `cargo-shadow` changes reach this machine only through a release,
  its own task after both merge.
