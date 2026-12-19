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
  is built on `feat/fy-cli-rust` (worktree `.claude/worktrees/pi-rust-cli-fy`).
  Its gate review held the merge
  (report `~/temp/agent/fs-id-cli-and-rust-cli-fy-briefs-2026-12-19/rust-cli-fy-piece-1-gate-review.md`):
  one call could run another call's program,
  a refused lock stayed trusted,
  guards had no failing test,
  negative numbers were refused,
  and the README's timings do not hold inside this repository.
  The same session answers it as `pi-rust-cli-fy-piece-1-review-fixes`;
  then merge.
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

- The repair in `cargo-shadow` is built on `fix/cargo-shadow-damaged-global-cache` (`1a0ed094a80`,
  worktree `.claude/worktrees/pi-cargo-shadow-damaged-global-cache`);
  a gate review on Claude Sonnet reads it.
- A cause in `cargo-shadow` itself,
  reproduced on disposable Cargo homes
  (`package/cargo-shadow/cli/doc/the-private-cargo-namespace-writes-its-global-cache-journal-into-the-shared-cargo-home-2026-12-19.md`,
  `6af2f668edb`):
  the private namespace binds `.global-cache` but not its folder,
  so SQLite writes `.global-cache-journal` into the shared Cargo home,
  and an outside Cargo rolls it into the shared database.
  Whether it caused the damage of 2026-12-19 is not proven.
  The first fix (`1bbabdd7e93` on `fix/cargo-shadow-private-global-cache-journal`) overlaid the whole Cargo home,
  and its gate review blocked it
  (report `~/temp/agent/fs-id-cli-and-rust-cli-fy-briefs-2026-12-19/cargo-shadow-private-journal-gate-review.md`):
  in a user namespace the kernel refuses to bind or overlay a folder with mounts below it,
  and this machine's `~/.cargo/registry` and `~/.cargo/build` are such mounts,
  so every namespaced build here would fail.
  The same session answers it as `pi-cargo-shadow-private-journal-review-fixes`.
  Both `cargo-shadow` changes reach this machine only through a release,
  its own task after both merge.
- `~/.cargo/config.toml` sets a `build-dir` under the real Cargo home,
  so any cargo command in a folder under `/home/user` writes there unless `CARGO_BUILD_BUILD_DIR` is set:
  every brief and review that runs cargo names both `CARGO_HOME` and `CARGO_BUILD_BUILD_DIR`.
