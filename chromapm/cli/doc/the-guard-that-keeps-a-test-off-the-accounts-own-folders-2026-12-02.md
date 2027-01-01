# The guard that keeps a test off the account's own folders, in this crate and its three siblings

Status:
**unapproved and non-final**;
the owner declares completion.
Written on 2026-12-02 by the round on issue 6873,
from the tree of `main` at `ab82abd5a6`.
What is measured,
what is read from the source,
and what is still open are named at the end.

## Why the guard exists

Issue 6873 was filed because a whole run of `cargo-shadow`'s suite had written the person's own records
(issue 6854),
and the three sibling crates were left unverified.
Every folder this family keeps something in is computed from the process environment,
and in a test process those variables name the person's own folders:

- `mpm-shadow` reads the whole environment through one reader,
  `EnvMap::from_process` in `toolchain/scope.rs`,
  and keeps `<data home>/monochromatic-dev/mpm-shadow` (the locks a run read,
  which the next run reads again),
  `<data home>/monochromatic-dev/toolchain` and `toolchain-global` (the tool payloads),
  `<config home>/monochromatic-dev/toolchain` (the machine-wide plan and lock),
  `$CARGO_HOME/bin` and its install record,
  and `$PNPM_HOME`.
- a start's folder,
  in every one of the four crates,
  is made under the first of `$XDG_RUNTIME_DIR`,
  `$TMPDIR`,
  `$HOME/.cache` and `/tmp` this account may write in.
- `pnpm-shadow` leaves the notice handshake's marker in `$XDG_RUNTIME_DIR`.
- `search-shadow` reads `$HOME` into the record its `grep` and `find` policies judge a walk's start against.

## What a test does instead, and what it meets if it does not

`mpm-shadow`:

- `crate::test_scratch::stated_process_environment::the_environment_is_this_tests_subject()` states that this
  test reads the process environment on purpose;
  `EnvMap::from_pairs` hands the scope folders of the test's own.
- `EnvMap::from_process` refuses a test that stated nothing,
  with one sentence naming both calls
  (`src/toolchain/scope.rs`).
- the launcher's own read of `$HOME` refuses the same way (`src/toolchain/launcher/starting_it.rs`).

Every crate,
a start's folder:

- `use_root_for_test(Some(RootChoice::Use(folder)))` names the folder the start's name is made in,
  and `Some(RootChoice::Unavailable)` asks for a machine that gives none.
- `refuse_unless_stated()` panics before `$XDG_RUNTIME_DIR`,
  `$TMPDIR` or `$HOME` is read
  (`src/shadow_identity/start_name_directory.rs`).

## What the round measured

- The red run of each suite,
  with every one of the person's folder variables naming an empty folder:
  `mpm-shadow` 1430 run,
  1417 passed,
  13 failed,
  6 skipped,
  5 of the 13 the guard and 8 the Git commit service
  whose socket the empty runtime folder moved;
  `pnpm-shadow` 183 run,
  179 passed,
  4 failed,
  all four the guard;
  `search-shadow` 328 run,
  324 passed,
  4 failed,
  three the guard and one the control of the four identical copies.
- The green run of each suite on the tree after the receipts were stated:
  `mpm-shadow` 1430 passed and 6 skipped,
  `pnpm-shadow` 183 passed,
  `search-shadow` 328 passed.
- Each suite once in the normal environment,
  with the account's folders listed before and after by type,
  size,
  inode and modification time:
  the two listings are the same,
  row for row and digest for digest.
- The guard's sentence counted 0 in each release binary,
  against a positive control of 1,
  and no line a release compiles changed:
  the guard,
  its sentence and its call are all `#[cfg(test)]`.
- The four copies of `src/shadow_identity/start_name_directory.rs` and of `src/shadow_identity_tests.rs` are one
  blob each across the four crates.

## What is open

- One flake in `pnpm-shadow`'s suite:
  `shadow_identity_tests::a_start_with_no_folder_of_its_own_runs_the_checked_file_under_the_descriptors_number`
  failed once in two whole runs,
  reading the test thread's name where the descriptor's number belongs,
  because its loop stops on a non-empty `/proc/<pid>/cmdline` already filled in,
  which a forked child that has not executed yet carries.
  It did not reproduce in five later runs and the cause is read from that loop,
  not measured.
- A start that a test's child makes falls back on `/tmp` when no runtime folder and no temporary folder reach it,
  which is not a folder of the person's own,
  but is a folder this repository keeps scratch out of.
  The fixtures of the three crates clear the environment for their children,
  and the ones that set neither `XDG_RUNTIME_DIR` nor `TMPDIR` leave that fallback.
- `markdown/semantic-line-breaks` reads a comma or a colon inside a code span as a place a line must break,
  and `markdown/semantic-line-breaks-at-no-boundary` joins a break it would not make,
  so no doc line can hold a typed parameter in backticks and satisfy both.
  The round reworded its own lines to avoid the spot and left the tree's copies alone.
