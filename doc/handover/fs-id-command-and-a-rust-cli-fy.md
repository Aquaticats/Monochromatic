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
- `--expr` (`feat/fy-cli-rust-expr`) answered its gate review (`7cb488a9c65`) and is merging `main`;
  a second,
  narrower gate review reads what the answers added,
  then it merges.
- `--list` (`feat/fy-cli-rust-list`) is answering its gate review,
  told to merge `main` before it reports.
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

- The repair in `cargo-shadow` is on `fix/cargo-shadow-damaged-global-cache`
  (worktree `.claude/worktrees/pi-cargo-shadow-damaged-global-cache`).
  Its gate review found that its read-write retry deletes a healthy database beside a foreign journal,
  that it takes Cargo's locks on every command,
  and that it can stop cargo;
  the same session answered it (`3ebbe46cdf8`),
  and a second gate review reads the answers.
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
  A second design,
  a private tmpfs Cargo home holding binds of the shared entries (`cde1f13d1ec`),
  passed on this machine's layout,
  and its second gate review found a saved bind left reachable,
  top-level links and special files that stop every namespaced build,
  and tests that cannot fail;
  the same session answers that as `pi-cargo-shadow-private-journal-review-fixes-2`.
  Both `cargo-shadow` changes reach this machine only through a release,
  its own task after both merge.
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
