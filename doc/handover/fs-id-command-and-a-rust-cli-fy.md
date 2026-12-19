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
  the plain-word call,
  is merged into `main` (`d88f1281ac5`) after a gate review on Claude Sonnet and a round that answered it.
- The repository-wide name search is merged into `main` (`a5528eb3fcc`) after its gate review and a fix round.
- `--list` is merged into `main` (`f96a8ac9cc1`) after its gate review and a fix round.
- `--expr` is merged into `main` (`81cc7a4f1bd`) after two gate reviews and three fix rounds.
- Async calls (owner's answer 5) are built on `feat/fy-cli-rust-async-calls`
  (worktree `.claude/worktrees/pi-rust-cli-fy-async`,
  `d11edff5b1e`):
  a direct normal Tokio dependency selects a current-thread Tokio runtime pinned to the crate's locked Tokio,
  a standard-library executor otherwise,
  and plain values run outside any runtime.
  Its gate review led to a fix round (`f5ddc65ece2`):
  Tokio is now found anywhere in the crate's resolved graph for this platform,
  my reading of the owner's "among its dependencies",
  because a crate that gets Tokio through a library otherwise panics
  and already pays Tokio's build cost.
  That round made a call of a crate without Tokio 1.30 times as slow as on `main`;
  `pi-rust-cli-fy-async-cost` removes that cost before the merge.
  Gate review reports for every round are in `~/temp/agent/fs-id-cli-and-rust-cli-fy-briefs-2026-12-19/`.
- Async calls (answer 5) start once `--expr` is merged,
  since both change the generated program's template.
- `cargo_metadata` and `rustdoc-types` are vetted
  (`doc/audit/tech-cargo-metadata-vet-2026-12-19.md` on `chore/rust-catalog-add-cargo-metadata`,
  `doc/audit/tech-rustdoc-types-0-61-0-vet-2026-12-19.md` and its catalog entry on `chore/rust-catalog-add-rustdoc-types`).
  `rust-catalog.toml` sets `catalogPrune = true`,
  so a catalog entry lands only with the crate that uses it:
  piece one merges the first branch and adds `cargo_metadata` (told through its inbox),
  piece three merges the second.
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

- The repair in `cargo-shadow` is merged into `main` (`b9f869c7062`) after three gate reviews:
  a read-only SQLite check,
  deletion only under Cargo's `.package-cache` lock and only of the file it assessed,
  and a per-home record so a database that has not changed costs three system calls.
  1,720 `cargo-shadow` tests,
  `clippy` and `rustfmt` pass.
- A cause in `cargo-shadow` itself,
  reproduced on disposable Cargo homes
  (`package/cargo-shadow/cli/doc/the-private-cargo-namespace-writes-its-global-cache-journal-into-the-shared-cargo-home-2026-12-19.md`,
  `6af2f668edb`):
  the private namespace binds `.global-cache` but not its folder,
  so SQLite writes `.global-cache-journal` into the shared Cargo home,
  and an outside Cargo rolls it into the shared database.
  Whether it caused the damage of 2026-12-19 is not proven.
  The fix is merged into `main` (`43549d4ae5d`) after three gate reviews:
  each namespaced build gets a private tmpfs Cargo home holding binds of the shared entries,
  so the database and its journal stay private.
- Both reached this machine in `cargo-shadow` `0.1.5-alpha.57`,
  published 2026-12-19T08:21Z to this repository's GitHub release (an alpha never goes to crates.io)
  and installed here with `mise run chromapm:update -- cargo:monochromatic-cargo-shadow`.
  On a scratch Cargo home holding the kept damaged copy,
  the installed shim removed it with one line,
  Cargo made a fresh database that passes `quick_check`,
  and the next run printed nothing.
  That one line carried every `quick_check` row (4,796 characters);
  `main` now names the first damage row and counts the rest (`760b39ddc44`),
  which ships in the next release.
  That merge also raised `package/monorepo-task/pants-build` to `0.0.117` though it changed nothing there:
  issue 7055 for the Git wrapper's `mono/changed-package-version-bump`.
- What `cargo-shadow` adds to each cargo command here:
  the cost was one `git check-ignore` through the Git wrapper on every command,
  not the lock check.
  `perf/cargo-shadow-cli-per-build-cost` (`6e616d7f898`) skips it while the crate's stamp is fresh:
  a no-op build went from a median of 144 to 185 ms to 23 ms (the real cargo takes about 10 ms).
  Its gate review found that a stamped crate is never asked again whether Git ignores it;
  the same writer now asks Git whenever the call does policy or lock-writing work
  (`pi-cargo-shadow-per-build-cost-review-fixes`).
  Two crate paths that share one stamp file (`package/a/b` and `package/a__b`) get their own in
  `pi-cargo-shadow-stamp-key` (branch `fix/cargo-shadow-cli-stamp-key-per-crate`).
  After both merge,
  `cargo-shadow` gets its next release.
- `~/.cargo/config.toml` sets a `build-dir` under the real Cargo home,
  so any cargo command in a folder under `/home/user` writes there unless `CARGO_BUILD_BUILD_DIR` is set:
  every brief and review that runs cargo names both `CARGO_HOME` and `CARGO_BUILD_BUILD_DIR`.

## The daily update dropped a catalog entry during a merge

At 2026-12-19T06:25:59Z the running daily update tightened and synced `rust-catalog.toml` in the main checkout while the merge of piece one landed,
and removed the `cargo_metadata` entry the merge added;
`file-enforcer check` failed until the line was put back by hand at about 06:27Z.
It is recorded in `doc/troubleshooting/git-wrapper-merge-during-daily-update-drops-catalog-entry.md` (`688db075aa6`)
and filed as issue 7054 for the Git wrapper,
where rule `NHW` places the fix and whose session takes open issues naming it.
That daily-update run then ended as `failed` (`systemctl --user show toolchain-daily-update.service`);
its `sync:files` step had failed on the dropped entry.
