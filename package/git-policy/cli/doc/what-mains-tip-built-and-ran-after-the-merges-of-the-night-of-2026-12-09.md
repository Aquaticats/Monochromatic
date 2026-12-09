# What `main`'s tip built and ran after the merges of the night of 2026-12-09

Unapproved and non-final:
this page states what one round ran,
and what is open.
Only the project's owner declares the work finished.

## The commit of `main` these runs hold

The branch was made from `main`,
and the runs on the rented machine stand on `78bee20aa5f85eb5ce6d0c65e747a533d1e38f3c`,
which `git log --format=%cI` dates 2026-12-09T01:44:30-05:00,
and which `git rev-parse HEAD` and `git rev-parse origin/main` both answered before the first run.
That commit holds the re-export removal `df5839013d`,
and the move of `ChildOutcome` `4102bb42d0`:
`git merge-base --is-ancestor` answered 0 for each.

`main` moved several times an hour while this round ran.
Every log below names its own commit in its first line,
and its exit status in its last,
so a reader ties each run to the tree it measured.
The two whole test targets stand on `78bee20aa5`.
The check,
the clippy and the format check were made again after this round's last merge of `main`,
and the report names the commit those three hold.

## What was run, once each, and what each run said

Each log is one file of this round's scratch folder,
under `keep/logs/`,
and its first line is the commit.

### Check for every target

Log `the-tips-check-for-every-target-2026-12-09.log`,
last line `EXIT=0`.

The action ran `cargo check --locked --offline --all-targets` in the crate,
and then the fuzz sidecar's own fetch and its own `cargo check --all-targets --locked --offline`.
Its two closing lines are the machine's own:
the crate's is ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 53s``,
and the sidecar's is ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 49.82s``.
No `error[E...]` line and no `warning:` line of the crate's own is in the log:
the warnings it holds are Git's and OpenSSH's own C compiler warnings from the machine's preparation.
**The tip builds for every target and for the fuzz sidecar.**

### Clippy for every target, warnings denied

Log `the-tips-clippy-for-every-target-2026-12-09.log`,
last line `EXIT=0`.

The action ran `cargo clippy --locked --offline --all-targets -- -D warnings`,
and closed with ``Finished `dev` profile [unoptimized + partial debuginfo] target(s) in 1m 34s``.
The log holds no `warning:` line and no `error` line,
so the deny flag found nothing to deny.

### The format check

Logs `the-format-check-on-the-tip-at-the-first-read-2026-12-09.log`,
and the last one this round made,
which its report names,
both last line `EXIT=0`.

`mise run //package/git-policy/cli:format:rust -- --check` printed the task's own line and nothing else:
no file was named for rewriting.

### The whole library target

Log `the-tips-whole-library-target-2026-12-09.log`,
last line `EXIT=0`.

The task's words are `cargo nextest run --locked --offline --lib --features test-only-switches --no-fail-fast`,
so the run did not stop at a first failure.
Its own lines are `Starting 12561 tests across 1 binary (57 tests skipped)`,
and **`Summary [ 269.436s] 12561 tests run: 12561 passed (1 slow), 57 skipped`**.

The log holds 12,561 `PASS` lines and no `FAIL` line at all.

### The whole `source_guard` module

Log `the-tips-source-guard-module-2026-12-09.log`,
last line `EXIT=0`.

The call was the test task with `source_guard::` as its filter,
a module path and never a file's stem.
Its own lines are `Starting 315 tests across 1 binary (12303 tests skipped)`,
and **`Summary [  24.915s] 315 tests run: 315 passed, 12303 skipped`**.

### The executable's whole test target

Log `the-tips-whole-executable-target-2026-12-09.log`,
last line `EXIT=0`.

Its own lines are `Starting 1570 tests across 1 binary (4 tests skipped)`,
and **`Summary [ 328.955s] 1570 tests run: 1570 passed (5 slow), 4 skipped`**.

The log holds no `FAIL` line,
so there is no failing control to name.

### The test targets of the test-folders package

Logs `the-test-folders-packages-whole-test-target-2026-12-09.log`,
which is the first call,
and `the-test-folders-packages-whole-test-target-with-the-correct-status-line-2026-12-09.log`,
which is the run itself,
last line `EXIT=0`.

The first call ran `cargo nextest run --locked --offline --no-fail-fast` in `package/disposable-test-folders/core-rust`,
and ended in cargo's own refusal,
whose first line reads `error: failed to download` beside the crate's name `unicode-ident v1.0.27`,
and whose cause reads `attempting to make an HTTP request, but --offline was specified`.
That is no defect of the code:
this crate is a workspace of its own,
so its lock names crates the subject's build never fetched,
and the machine reaches the registry.
The second call ran the same task without `--offline`,
through `run-the-test-folders-tests-on-the-machine-with-the-registry.sh`,
pushed to the machine and started by its path.
Its own lines are `Starting 37 tests across 1 binary (6 tests skipped)`,
and **`Summary [   5.672s] 37 tests run: 37 passed, 6 skipped`**.

The six skipped tests are the inner halves of controls that start a child test in a process of its own,
and each carries an `#[ignore]` sentence saying which outer half starts it.

### The whole unit task of the package's TypeScript tools

Log `the-typescript-tools-whole-unit-task-2026-12-09.log`,
last line `EXIT=0`.

`mise run //package/git-policy/cli:test:unit` ran once on this workstation,
in its own capped scope.
The log holds 381 `[PASS]` lines,
no `[FAIL]` line,
and `EXIT=0`.
The package holds 160 `*.unit.test.ts` files.
**Every file passed.**
There is no first failing case to name.
The one file known to need the repository linter on the `PATH`,
`bin/the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`,
ran under the task:
its suite `the planted controls of the split's thirteen round predicates` is on a `[PASS]` line.

## No control failed, and what that says of `main`'s own reds

Every log above holds no `FAIL` line,
so this page names no failing control,
and lays no red at a merge of `main`.
The reds the merge owners' bounds file lists stand green in these runs,
each on its own `PASS` line:

- `worktree::worktree_removal_leavings_a_command_queues_again::tests::eight_commands_at_once_with_one_attempt_left_queue_the_delete_once`,
  the red whose cause `37198d64e9` mended,
  green at 0.024s in the library log;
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
so check and clippy found no error to lay at a merge of `main`.
Its own tree holds one new page,
this one.
Rust lines added and removed outside test files:
0 and 0.

## What is open

- The two whole test targets,
  the `source_guard` module and the TypeScript tools stand on `78bee20aa5`.
- The check,
  clippy and format check stand on the tip this page's own commit stands on,
  and the report names that commit.
- A red that appears only under a later `main` is no state this page has seen.
- This page is unapproved and non-final.
