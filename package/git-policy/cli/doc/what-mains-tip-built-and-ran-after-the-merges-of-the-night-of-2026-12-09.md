# What `main`'s tip built and ran after the merges of the night of 2026-12-09

Unapproved and non-final:
this page states what one round ran,
and what is open.
Only the project's owner declares the work finished.

## The commits these runs hold

The branch was made from `main`,
and every run of its first arm stands on `78bee20aa5f85eb5ce6d0c65e747a533d1e38f3c`,
which `git log --format=%cI` dates 2026-12-09T01:44:30-05:00,
and which `git rev-parse HEAD` and `git rev-parse origin/main` both answered before the first run.
That commit holds the re-export removal `df5839013d`,
and the move of `ChildOutcome` `4102bb42d0`:
`git merge-base --is-ancestor` answered 0 for each.

`main` moved several times an hour while this round ran,
so the round merged it once more,
to `2ec045c32c6f322953e5b47c5f694b6ab7684f60`,
and made every run again on the merge it wrote,
`e141490b0ebd4eb8df31d654eca9453b08106b35`.
That merge brought 52 files,
among them Rust of the test-folders package,
test files of the crate,
and files under `bin/`,
so both arms of both test targets and of the tools' unit task are kept.

`main` moved once more while those runs were made,
to `31b54585c8105f78796851546dcd4251584fc4a4`,
which is the daily update of the dependency and toolchain locks,
and the round merged that too,
into `97b302663e91987faba27467d23b0865030d55c6`.
That merge is no dependency bump of the crate's own:
it moves the Rust toolchain this repository pins,
from `nightly-2026-12-08` to `nightly-2026-12-09`,
so every run of the third arm compiles with a compiler no earlier arm used,
and the machine's own preparation installed that channel before the first of them.

Every log names its own commit in its first line,
and its exit status in its last,
so a reader ties each run to the tree it measured.
The check,
the clippy and the format check were made on each arm's own commit,
and the last of them on the merge `97b302663e` itself,
which stands on `main` at `31b54585c8`.

## What was run, once each, and what each run said

Each log is one file of this round's scratch folder,
under `keep/logs/`,
and its first line is the commit.

### Check for every target

First arm,
log `the-tips-check-for-every-target-2026-12-09.log`,
last line `EXIT=0`.
Second arm,
log `the-tips-check-after-the-last-merge-of-2026-12-09.log`,
last line `EXIT=0`.
Third arm,
log `the-third-arms-check-for-every-target-2026-12-09.log`,
last line `EXIT=0`.

The action ran `cargo check --locked --offline --all-targets` in the crate,
and then the fuzz sidecar's own fetch and its own `cargo check --all-targets --locked --offline`.
First arm:
the crate's own closing line is ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 53s``,
and the sidecar's is ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 49.82s``.
Second arm:
the crate's is ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 19.76s``,
and the sidecar's is ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 0.13s``.
Third arm,
on `nightly-2026-12-09`:
the crate's is ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 53s``,
and the sidecar's is ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 51.00s``.
No `error[E...]` line and no `warning:` line of the crate's own is in any of the three logs:
the warnings the first log holds are Git's and OpenSSH's own C compiler warnings from the machine's preparation.
The second arm's log names the sources the merge changed,
which is what makes its compile the merge's own:
`RENTED-MACHINE: sources changed since the last unpack:` and then the paths of the test-folders package and the crate.
**The tip builds for every target and for the fuzz sidecar.**

### Clippy for every target, warnings denied

First arm,
log `the-tips-clippy-for-every-target-2026-12-09.log`,
last line `EXIT=0`.
Second arm,
log `the-tips-clippy-after-the-last-merge-of-2026-12-09.log`,
last line `EXIT=0`.
Third arm,
log `the-third-arms-clippy-for-every-target-2026-12-09.log`,
last line `EXIT=0`.

The action ran `cargo clippy --locked --offline --all-targets -- -D warnings`.
First arm:
the closing line is ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 34s``,
with no `warning:` line and no `error` line at all.
Second arm:
the closing line is ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 29.03s``,
with no `warning:` line and no `error` line at all.
Third arm,
on `nightly-2026-12-09`:
the closing line is ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 36s``,
with no `warning:` line and no `error` line at all.
So the deny flag found nothing to deny on any arm,
and the newest nightly's lints are clean on this crate.

### The format check

First arm,
log `the-format-check-on-the-tip-at-the-first-read-2026-12-09.log`.
Second arm,
log `the-format-check-after-the-last-merge-2026-12-09.log`.
Third arm,
log `the-third-arms-format-check-2026-12-09.log`.
All three last line `EXIT=0`.

`mise run //package/git-policy/cli:format:rust -- --check` printed the task's own line and nothing else,
so no file was named for rewriting on any arm,
and the formatter the newest lock pins lays the crate out as it stands.

### The whole library target

First arm,
log `the-tips-whole-library-target-2026-12-09.log`,
last line `EXIT=0`.
Second arm,
log `the-tips-whole-library-target-after-the-last-merge-of-2026-12-09.log`,
last line `EXIT=0`.
Third arm,
log `the-third-arms-whole-library-target-2026-12-09.log`,
last line `EXIT=0`.

The task's words are `cargo nextest run --locked --offline --lib --features test-only-switches --no-fail-fast`,
so no run stopped at a first failure.
First arm:
`Starting 12561 tests across 1 binary (57 tests skipped)`,
and **`Summary [ 269.436s] 12561 tests run: 12561 passed (1 slow), 57 skipped`**,
with 12,561 `PASS` lines and no `FAIL` line.
Second arm:
`Starting 12561 tests across 1 binary (57 tests skipped)`,
and **`Summary [ 271.598s] 12561 tests run: 12561 passed (1 slow), 57 skipped`**,
with no `FAIL` line either.
Third arm,
on `nightly-2026-12-09`:
`Starting 12561 tests across 1 binary (57 tests skipped)`,
and **`Summary [ 271.009s] 12561 tests run: 12561 passed (1 slow), 57 skipped`**,
with no `FAIL` line.

### The whole `source_guard` module

First arm,
log `the-tips-source-guard-module-2026-12-09.log`,
last line `EXIT=0`.
Second arm,
log `the-tips-source-guard-module-after-the-last-merge-of-2026-12-09.log`,
last line `EXIT=0`.
Third arm,
log `the-third-arms-source-guard-module-2026-12-09.log`,
last line `EXIT=0`.

Each call gave the test task `source_guard::` as its filter,
a module path and never a file's stem.
First arm:
`Starting 315 tests across 1 binary (12303 tests skipped)`,
and **`Summary [  24.915s] 315 tests run: 315 passed, 12303 skipped`**.
Second arm:
`Starting 315 tests across 1 binary (12303 tests skipped)`,
and **`Summary [  25.455s] 315 tests run: 315 passed, 12303 skipped`**.
Third arm,
on `nightly-2026-12-09`:
`Starting 315 tests across 1 binary (12303 tests skipped)`,
and **`Summary [  25.492s] 315 tests run: 315 passed, 12303 skipped`**.
Every log holds 315 `PASS` lines and no `FAIL` line,
and the third arm's run is the one that reads every source file of the tip this page's commit stands on.

### The executable's whole test target

First arm,
log `the-tips-whole-executable-target-2026-12-09.log`,
last line `EXIT=0`.
Second arm,
log `the-tips-whole-executable-target-after-the-last-merge-of-2026-12-09.log`,
last line `EXIT=0`.
Third arm,
log `the-third-arms-whole-executable-target-2026-12-09.log`,
last line `EXIT=0`.

First arm:
`Starting 1570 tests across 1 binary (4 tests skipped)`,
and **`Summary [ 328.955s] 1570 tests run: 1570 passed (5 slow), 4 skipped`**.
Second arm:
`Starting 1570 tests across 1 binary (4 tests skipped)`,
and **`Summary [ 328.313s] 1570 tests run: 1570 passed (5 slow), 4 skipped`**.
Third arm,
on `nightly-2026-12-09`:
`Starting 1570 tests across 1 binary (4 tests skipped)`,
and **`Summary [ 331.162s] 1570 tests run: 1570 passed (4 slow), 4 skipped`**.
No log holds a `FAIL` line,
so there is no failing control to name.

### The test targets of the test-folders package

Logs for the first arm,
in the order the round made them:
`the-test-folders-packages-whole-test-target-2026-12-09.log`,
which is cargo's refusal,
`the-test-folders-packages-whole-test-target-with-the-registry-2026-12-09.log`,
which is the first whole run,
and `the-test-folders-packages-whole-test-target-with-the-correct-status-line-2026-12-09.log`,
which is the same run made once more,
because the first one's trailing status line was written by a shell whose `$?` an intervening `echo` had reset.
That second run's last line is `EXIT=0`,
and it is the one whose status line is the call's own.
Second arm,
log `the-test-folders-packages-whole-test-target-after-the-last-merge-of-2026-12-09.log`,
last line `EXIT=0`.
Third arm,
logs `the-third-arms-test-folders-tests-2026-12-09.log`,
which is a call that found no pushed script on that machine and ended `EXIT=127`,
and `the-third-arms-test-folders-tests-second-call-2026-12-09.log`,
which is the run after the script was pushed,
last line `EXIT=0`.

The refusal is no defect of the code,
and it says how the run is made:
in `package/disposable-test-folders/core-rust`,
`cargo nextest run --locked --offline --no-fail-fast` ended in cargo's own words,
whose first line reads `error: failed to download` beside the crate's name `unicode-ident v1.0.27`,
and whose cause reads `attempting to make an HTTP request, but --offline was specified`.
Three things are true of that call:
this crate is a workspace of its own,
so its lock names crates the subject's build never fetched;
the machine reaches the registry;
and the crate's own `mise.toml` task runs `cargo nextest run` with no `--offline` at all.
The run drops `--offline` and keeps `--locked`,
through `run-the-test-folders-tests-on-the-machine-with-the-registry.sh`,
pushed to the machine and started by its path.
First arm:
`Starting 37 tests across 1 binary (6 tests skipped)`,
and **`Summary [   5.672s] 37 tests run: 37 passed, 6 skipped`**.
Second arm:
`Starting 37 tests across 1 binary (6 tests skipped)`,
and **`Summary [   5.669s] 37 tests run: 37 passed, 6 skipped`**,
after a compile the call named as changed since its last unpack.
Third arm,
on `nightly-2026-12-09`:
`Starting 37 tests across 1 binary (6 tests skipped)`,
and **`Summary [   5.680s] 37 tests run: 37 passed, 6 skipped`**.

The six skipped tests are the inner halves of controls that start a child test in a process of its own,
and each carries an `#[ignore]` sentence saying which outer half starts it.

### The whole unit task of the package's TypeScript tools

First arm,
log `the-typescript-tools-whole-unit-task-2026-12-09.log`,
last line `EXIT=0`.
Second arm,
log `the-typescript-tools-whole-unit-task-after-the-last-merge-2026-12-09.log`,
last line `EXIT=0`.
Third arm,
log `the-third-arms-typescript-unit-task-2026-12-09.log`,
last line `EXIT=0`.

`mise run //package/git-policy/cli:test:unit` ran on this workstation in its own capped scope.
First arm:
381 `[PASS]` lines,
no `[FAIL]` line,
and 160 `*.unit.test.ts` files in the package.
Second arm:
383 `[PASS]` lines,
no `[FAIL]` line,
and 162 files,
which is the 160 and the two the merge brought.
`git ls-tree -r --name-only` over each arm's tree counts them,
and the two files the merge added are `bin/rust-source-file-of-module.unit.test.ts`,
and `bin/the-layout-blocks-of-the-repository-configuration.unit.test.ts`.
**No file failed on either arm,
so there is no first failing case to name.**
The one file known to need the repository linter on the `PATH`,
`bin/the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`,
ran under the task on the first arm:
its suite `the planted controls of the split's thirteen round predicates` is on a `[PASS]` line.

## No control failed, and what that says of `main`'s own reds

No log above holds a `FAIL` line,
so this page names no failing control,
and lays no red at a merge of `main`.
The reds the merge owners' bounds file lists stand green on their own `PASS` lines,
each of them in the first arm's logs,
each again in the second arm's,
and each again in the third arm's:

- `worktree::worktree_removal_leavings_a_command_queues_again::tests::eight_commands_at_once_with_one_attempt_left_queue_the_delete_once`,
  the red whose cause `37198d64e9` mended,
  green at 0.024s;
- `subvolume::subvolume_index_files::parallel_tests::the_lines_of_a_run_are_the_ones_recorded_before_the_step`,
  green;
- `service::service_server_start_spawns_a_detached_process::tests::the_started_process_leaves_the_commands_session_and_writes_to_its_file`,
  green;
- `repair::package_repair_prewarm_job`,
  green,
  and no red in that module at all;
- the four `service_pruned::content_removed_` controls,
  green;
- `a_start_that_takes_no_lock::one_reading_of_the_record_folder_lists_no_more_of_a_large_folder_than_of_a_small_one`,
  the control that has a round of its own,
  green at 1.776s in the executable log;
- `worktree_removal_held_commit::a_merge_that_lands_a_branch_keeps_the_held_commit_of_the_worktree_it_removes`,
  green;
- `service_program_link_of_a_leftover_unit::a_commit_lands_when_the_unit_an_earlier_release_left_names_a_program_link_that_leads_nowhere`,
  green.

## Nothing was mended

This round changed no code,
so check and clippy found no error to lay at a merge of `main`,
and no control's expectation was brought to a decided change.
Its own tree holds one new page,
this one.
Rust lines added and removed outside test files:
0 and 0.

## What is open

- Every run of the third arm stands on the merge `97b302663e`,
  which holds `main` at `31b54585c8`,
  and that arm's runs compile with the toolchain `nightly-2026-12-09` its merge pins.
- This page's own commit stands on that merge,
  and its tree differs from it by this page alone.
- A red that appears only under a later `main` is no state this page has seen.
- This page is unapproved and non-final.
