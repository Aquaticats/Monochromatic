# The install step checks a crate whose folder is the catalog root

Unapproved and non-final;
only the project owner declares completion.
Written by a session (an agent) on 2026-12-11 as Round 874,
from the owner's answer of 2026-12-11 in
`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`
("`cargo-shadow` catalog-root crate support",
the shim install step extension).

## What the step did until this round

`relative_crate_dir` answered `None` for a crate root that IS the catalog root,
because that folder's relative path is the empty text.
`run_install_step` turned that into a skip,
and since `0fb5d70dc6` it said so in one line before the command ran:
it checked no dependency of that crate.
Nothing a command resolved in that layout was held to the catalog policy,
and a scratch run had locked and downloaded a new dependency unchecked there
(`second-pass-read-of-0.1.5-alpha.42-of-2026-12-08.md`,
finding N-1).

## What the step does now

- `relative_crate_dir` now lives in `src/workspace.rs`,
  beside the workspace walk that produces the crate root it is given,
  and answers `.` (`CATALOG_ROOT_CRATE_DIR`) for that one folder.
  Every route that names a crate root by its folder uses it:
  the install step in `src/install_step.rs`
  and the update route's `prepare` in `src/shadow_step.rs`.
- `run_install_step` reads the manifest and the `Cargo.lock` of that crate root
  and runs the install over it,
  so what cargo resolves there is held to the release-age and trust policy
  exactly as a crate below the catalog root is.
- `find_cargo_root` reads the `[workspace] exclude` list of each ancestor workspace.
  Cargo reads each entry as a path below the workspace root,
  and a package in one of those folders is its own workspace with its own lockfile.
  Without that rule the walk answered the excluding root,
  and the step held the root's lockfile to the policy in place of the crate's.
- The skip line,
  the `SkippedWithALine` outcome and the arm `preflight_of` printed it from are gone.
  A skip now says nothing to a person,
  which is what the README says of a workspace without a `Cargo.lock`.
- `write_stamp` takes the crate root the step read instead of rebuilding it from the crate dir.
  A stamp that recorded `./Cargo.lock` where the next call asks about `Cargo.lock`
  never answered,
  and a crate at the catalog root would have been re-checked on every call.
  A control found this before the change:
  `a_crate_at_the_catalog_root_has_its_stale_lockfile_updated_and_then_costs_no_cargo`,
  which was red on the first form of the change.

## The four layouts, each with its control

Every control is in `src/install_step_tests.rs` unless this page names another file.

- A single crate at the catalog root,
  holding `Cargo.toml` and `Cargo.lock`:
  `a_crate_at_the_catalog_root_has_its_stale_lockfile_updated_and_then_costs_no_cargo`
  brings its stale lockfile in line and then reads back the pass it recorded under `.`,
  and `a_crate_at_the_catalog_root_is_held_to_the_catalog_policy`
  refuses a release the policy refuses,
  restores the lockfile and finds no skip line.
- A member of a workspace whose root is the catalog root and holds a root crate:
  `a_member_is_checked_through_the_workspace_lockfile_at_the_catalog_root`,
  run from the member and from the root,
  finds the workspace's one lockfile brought in line and the member holding none.
- A workspace at the catalog root with no crate of its own:
  `a_virtual_workspace_at_the_catalog_root_is_checked_through_its_lockfile`,
  run from the member and from the root.
- A crate the root workspace excludes:
  `a_crate_the_workspace_at_the_catalog_root_excludes_is_checked_through_its_own_lockfile`
  finds that crate's own lockfile brought in line and the root's left as it was.
- A crate at the catalog root with no lockfile yet:
  the leg this page names under `every_skip_of_the_step_is_quiet`,
  which is a quiet skip.
- The workspace walk's own rule:
  `a_package_the_ancestor_workspace_excludes_is_its_own_root` in `src/workspace_tests.rs`
  for the spellings `a`,
  `./a` and `a/`,
  and `an_exclude_that_names_another_folder_keeps_the_member_in_the_workspace`
  for an `exclude` that is about some other folder.

Each of these was red on the code before the change,
and their panic messages quote the old skip line:
`keep/red-controls-on-the-code-2026-12-11.log` in
`~/temp/agent/cargo-shadow-cli-catalog-root-crate-in-shim-install-step-scratch/`
holds that run,
seven controls failed and the two neighbouring controls passed.

## How cargo decides these layouts, measured

`cargo metadata --offline --no-deps --format-version 1` run in each fixture
answered these workspace roots
(cargo 1.102.0-nightly,
`17f7fa48a`,
2026-12-05,
on 2026-12-11):

- A root manifest with `[package]` and `[workspace] members = [] exclude = ["a"]`:
  the crate in `a` is its own workspace root.
- A virtual workspace `[workspace] members = []`,
  with the crate in `a` neither listed nor excluded:
  status 101,
  "current package believes it's in a workspace when it's not".
  So an unlisted and unexcluded package below a workspace root is no layout cargo runs at all.
- A virtual workspace `[workspace] members = ["a"]`:
  the workspace root itself.
- A virtual workspace that excludes `tools/*`:
  the pattern excludes nothing,
  and the crate stays in the error above.
  This cargo reads `exclude` entries as paths,
  and `a`,
  `a/`,
  `./a` and `./tools/./a` all name the folder they spell.

`cargo generate-lockfile --offline` in the excluded crate's folder writes that crate's own `Cargo.lock`
and no lockfile at the workspace root.

The one file a command resolves is unchanged by this round:
the walk reads the same `[workspace]` table cargo does,
and follows `exclude` because cargo does.

## What the crate dir spelling changes in the cache folders

The stamps and the remembered policy passes are filed under the crate dir,
which is `.` for the catalog root,
so that crate's files are `.cache/cargo-shadow/stamps/..json` and
`.cache/cargo-shadow/verified/..<digest>.ok`.
Both names are derived from the crate dir and nothing reads them but this tool.
The `./Cargo.lock` a journal line prints for such a crate comes from the same spelling.

## The built binary, started as `cargo` in a fixture whose crate is the catalog root

The debug binary of this round (`target/debug/cargo-shadow`) was started through a link named `cargo`,
with the real cargo next on `PATH`,
in a fixture holding `rust-catalog.toml`,
a `[package]` and `[workspace]` manifest,
an empty `src/lib.rs` and a `Cargo.lock` cargo had written.
`cargo metadata --offline --format-version 1` ended 0,
and its whole standard error was:

```text
cargo-shadow: warning: <the fixture> pins no Rust toolchain and RUSTUP_TOOLCHAIN is unset; cargo runs under rustup's default
cargo-shadow: snapshotted 1 lockfiles
cargo-shadow: .: lockfile already satisfies its manifests
```

No line says the step checks nothing,
and the fixture gained `.cache/cargo-shadow/stamps/..json`,
`.cache/cargo-shadow/verified/..<digest>.ok`,
the journal folder and the lock file.
The run's two streams are `keep/end-to-end-root-run-stderr.log` and
`keep/end-to-end-root-run-stdout.json`.

## How the shim and repository commands agree

The repository-wide commands `install`,
`update` and `verify` discover the catalog root when it holds both `Cargo.toml` and `Cargo.lock`.
Discovery in `src/crates.rs` and the shim in `src/workspace.rs` use the same `CATALOG_ROOT_CRATE_DIR` from
`src/constants.rs`.
The Git reader takes that name or an empty relative path and reads the root's own `Cargo.lock`.

## What remains open

- `prepare`'s crate dir for the catalog root changed from the empty text to `.` with this round.
  No control asserts that value on its own:
  `relative_crate_dir`'s control holds the answer,
  and the update route was checked only by compiling and by the suite.
- A manifest's `package.workspace = "..."` key is still not read by the walk,
  as before this round.
- Only this host's Linux and one cargo version were run.
  No release is cut here,
  and the installed shim is still `0.1.5-alpha.42`,
  whose step prints the line this round removes.

## What was run, by whom, and what it shows

This session (an agent) ran the crate's own tasks and the linter over the touched paths on 2026-12-11.
The logs a reader needs are in
`~/temp/agent/cargo-shadow-cli-catalog-root-crate-in-shim-install-step-scratch/keep/`:

- `red-controls-on-the-code-2026-12-11.log`:
  seven of the round's controls failing on the code before it,
  with the old skip line in their panic messages.
- `green-install-step-and-workspace-tests-2026-12-11.log`:
  the same filter after the change,
  52 tests run and 52 passed.
- `gate-test-task-2026-12-11.log`:
  the crate's `test` task over the final tree,
  1535 tests run,
  1535 passed,
  30 skipped,
  status 0.
- `gate-checks-2026-12-11.log`:
  `lint`,
  `lint:clippy` and `format:rust -- --check` ending 0,
  the linter over the ten touched paths with no error finding,
  and `pandoc --from=gfm --to=html5` clean over the three Markdown files.
  The linter's one warning is that the rule `rust/avoidable-closure` checked nothing,
  because this host has no Dylint driver for the toolchain and the linter does not download one
  (issue 6643),
  so that rule says nothing about this round's code.
- `probes-for-the-workspace-rules-and-the-git-path-spellings-2026-12-11.md`:
  the cargo and Git answers quoted above.
- `end-to-end-root-run-stderr.log` and `end-to-end-root-run-stdout.json`:
  the run of the built binary quoted above.

Three doc-comment reflows in `src/workspace.rs`,
`src/workspace_tests.rs` and `src/install_step_tests.rs`
follow the linter's own `--fix` for its line-break rule,
and they came after the test task ran;
`cargo fmt --check` and `cargo check --tests` were run again after them and ended clean.

No process,
unit or container of this round is left running;
the fixture,
the binary link and the cargo home of the probe sit in that scratch folder,
which expires a day after its last change.
