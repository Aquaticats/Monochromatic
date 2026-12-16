# Round 12: the binary folder's test-support waits carry the crate's bounds

Status:
unapproved and non-final.
Only the owner declares completion.
This page is one round's report of debt-ledger item 7,
and every choice it records is open to the owner's veto.

The round is `test/git-policy-cli-no-wait-in-the-binary-folders-test-support-files-is-given-no-bound`,
in the worktree of that name,
made from `main` at `f657094719` and merged to `origin/main` at `81782cdcf0`.
Its tip when the last run below was made was `efb00995d7`.
Its scratch folder is
`~/temp/agent/git-policy-cli-no-wait-in-the-binary-folders-test-support-files-is-given-no-bound-scratch/`,
whose `keep/` holds every log named below.

## The state at the base, and where the base differed from the brief

- The guard `package/git-policy/cli/src/source_guard/every_test_wait_is_bounded_tests.rs`
  reads the ledger with `const LEDGER: &str = include_str!("test_waits_not_yet_bounded.txt");`
  (line 115 at this base).
  Its `BOUNDED_BY_THE_HARNESS` list stands at line 168 and holds four entries.
- The ledger was one file at this base,
  `package/git-policy/cli/src/native/source_guard/test_waits_not_yet_bounded.txt`
  (it stands at `src/source_guard/test_waits_not_yet_bounded.txt` after the merge read below),
  and `grep -cvE '^[[:space:]]*(#|$)'` read **771** entries,
  the count the brief measured.
  The brief's 20 files held **23** of them.
- `mise run //package/git-policy/cli:split:left` at this base read,
  for round 12,
  `not done (read 4779 files; 771 waits are given no bound in .../test_waits_not_yet_bounded.txt)`.
  The brief measured 4758 files read,
  which is the only difference the round found there.
- The coordinating session's note of 2026-12-08 held:
  the ledger's cut was not on `main`,
  so this round deleted its own lines from the one file,
  and `main` took another commit while the round worked that renamed every source folder
  (the merge of `9741d0e94d`,
  read below).
- The brief's paths began `binary/...`;
  at the base they stood under `src/native/binary/`,
  and the ledger's rows already spelled them relative to `src/native`,
  which they still do at the tip.

The mover's own placement reader,
`package/git-policy/cli/bin/native-source-folder-placement.ts`,
driven by a probe of the round
(`keep/placement-probe.log`),
placed **all 20 files in the program crate `cli`**,
target folder `the_fixtures_and_controls_a_test_of_the_built_program_uses`,
by the decided rows in `layout-placement/decided/native__binary.json`.
No file of this round was placed in a lifted library,
and none was refused.

## The 23 sites

Each site names the helper it took,
the constant that bounds it,
and where the constant's value comes from.
Twenty-two are paid and one is not,
and the unpaid one is the reason this round deleted 22 lines rather
than 23.

`binary/binary_zfs_step_21_guest_fixture.rs`

- `run`,
  `.output(`:
  `output_of_within_bound` under `COMMAND_CEILING`,
  which is `supervisor_limits::SHARED.backstop`:
  600 s,
  the value `TIME_BOUND_SECONDS` states
  (`binary/binary_support_program_names_and_time_bound.rs:69`,
  `binary/binary_supervisor_limits.rs:63`).
- `add`,
  `.output(` (the mount that makes the attach):
  the same helper and the same constant.
- `add`,
  `.wait_with_output(`:
  `support_observation_bound::output_of_the_wait(child, ADD_WAIT)`,
  which is `wait_under_bound` with the child the arm already owns and the pipes it reports.
  `ADD_WAIT` is 180 s,
  the arm's own bound for one add (`binary_zfs_step_21_guest_layout.rs:78`).

`binary/binary_zfs_removal_force_guest_pool.rs`

- `registration_index_git_names`,
  `.output(`:
  `output_of_within_bound` under `COMMAND_CEILING`
  (`SHARED.backstop`).
- `stop_the_sweeper`,
  `.wait(`:
  `wait_within(sweeper, COMMAND_CEILING)`.
  The kill stays before it,
  so a sweeper that does not go after `SIGKILL` fails here by name.

`binary/binary_fault_run.rs`

- `wait_and_end`,
  `.wait(`:
  `wait_within(child, WRAPPER_BACKSTOP)`,
  `WRAPPER_BACKSTOP` being `SHARED.backstop`.
  This is the wall clock beside the judge the control already runs:
  the judge ends a tree that shows nothing,
  and this ends one that moves for ever.

`binary/binary_fault_support.rs`

- `run_to_end`,
  `.output(`:
  `output_of_within_bound(command, line_bound_of(command).kept)`,
  the bound the traced command's own line already states
  (`/usr/bin/timeout --signal=KILL 120`,
  the value `COMMIT_BOUND_SECONDS` gives,
  `binary_commit_tests.rs:45`).

`binary/binary_held_lock_support.rs`

- `run_acting_on_line`,
  `.wait(`:
  `wait_within(child, PATIENCE)`,
  the file's own 60 s constant
  (`binary_held_lock_support.rs:36`).

`binary/binary_hold_at_prepare_support.rs`

- `release`,
  `.wait(`:
  `wait_bounded(held.child, HELD_BOUND, "the held commit")`,
  where `HELD_BOUND` is `HELD_BOUND_SECONDS`'s 600 s in the type a wait takes,
  read from the one value so the command's line and this wait cannot disagree
  (`binary_hold_at_prepare_support.rs:69`).
  `wait_bounded` itself now waits through `wait_within`.

`binary/binary_support.rs`

- `dead_copy_owner`,
  `.wait(`:
  `wait_within(child, REAPING)`,
  the 5 s window a command this harness killed is given to be reaped
  (`binary_support_observation_bound.rs:75`).

`binary/binary_support_a_fillings_record_moves.rs`

- `a_move_within`,
  `.wait(`:
  the private `Watch::wait` became `Watch::wait_for_an_event`.
  This site is no child wait at all:
  it is `poll(2)` on an inotify descriptor,
  and it is given the caller's `timeout` as its bound,
  which it already was.
  The name now says what it does,
  and the scan's `.wait(` spelling,
  which is a child wait's,
  no longer reads it.

`binary/binary_support_a_full_standard_error.rs`

- `wait_bounded`,
  `.wait(`:
  the waiter thread waits with `wait_within(child, within + REAPING)`.
  `within` is the caller's own deadline,
  which still ends the control through `recv_timeout`;
  `REAPING` lets the helper's own ceiling sit past the caller's,
  so the sentence that names what it waited for is the one that prints.

`binary/binary_support_fixture_service.rs`

- `kill_with_everything_it_started`,
  `.wait(`:
  a `try_wait` loop under `REAPING`.
  This is a `Drop` path that may not fail,
  so the bound ends the wait and the reaping is left to the process.

`binary/binary_support_native_git_command.rs`

- `native_git_output`,
  `.wait(`:
  `wait_within(child, line_bound_of(command).kept + REAPING)`.
  The line's own `timeout` is always the timer that ends a Git that never answers,
  and the status the assertions read is kept.
  Before this both timers came due at the same instant,
  and four controls (`native_git_bound`,
  `service_landing_state`,
  `fault_trace_a_query_after_a_kill`) lost the sentence that names the command and the bound to the
  helper's own `TimedOut` (log 08 against log 10).

`binary/binary_support_observation_bound.rs`

- `reaped`,
  `.wait(`:
  `wait_within(child, REAPING)`,
  and its callers now hand the child by value,
  which is what keeps the number unreaped until the reap.

`binary/binary_support_zfs_controls.rs`

- `run_tool`,
  `.output(`:
  `output_of_within_bound` under `COMMAND_CEILING` (`SHARED.backstop`).

`binary/binary_word_merge_pass_gate.rs`

- `held_run`,
  `.wait_with_output(`:
  `supervised_wait(child, &[], cleanup)`.
  This is the shape the brief asks a `.wait_with_output()` site to argue for:
  the control needs both pipes and the child's ending,
  and `supervised_wait` waits under the shared backstop,
  claims the supervisor's kill before it panics,
  and runs the control's own cleanup (the `ended` word and the release handle) on either ending.

`binary/binary_zfs_removal_force_guest_wrapper.rs`

- `wrapper_git`,
  `.output(`:
  `output_of_within_bound` under `COMMAND_CEILING` (`SHARED.backstop`).

`binary/binary_zfs_slot_state_guest_fixture.rs`

- `git`,
  `.output(`:
  `output_of_within_bound` under `GIT_CEILING`,
  which is `SHARED.backstop`,
  the value `NATIVE_GIT_BOUND_SECONDS` states
  (`binary_support_program_names_and_time_bound.rs:93`).

`binary/binary_zfs_step_21_guest_layout.rs`

- `make_the_layout`,
  `.output(` (the `mount --make-private`):
  `output_of_within_bound` under `COMMAND_CEILING`.

`binary/binary_zfs_step_21_launcher_arm.rs`

- `launcher_in_a_control_folder`,
  `.status(`:
  the answer's `status` out of `output_of_within_bound(&mut command, COMMAND_CEILING)`,
  which is the `.status()` site the brief says becomes that answer's status.

`binary/binary_zfs_step_21_queued_service.rs`

- `stop`,
  `.wait(`:
  `wait_within(child, DRAIN_WAIT)`,
  the file's own 180 s bound for a service it stops (`binary_zfs_step_21_queued_service.rs:46`).

## The site this round did not pay, and why

`binary/binary_support_fixture_directories.rs`,
`copy_executable`,
`.status(`,
keeps its ledger line.

Its whole reason is to read the built executable from disk outside every bound the crate states,
so a slow read of the original cannot be read as a hang of the control:
the doc above it says the copy runs with `--reflink=never` for that reason.
The longest disk stall one `fsync` of a trivial command showed on this host measured 4.74 s
(`doc/troubleshooting/native-binary-tests-hit-the-shared-bound-under-host-load.md`),
and a copy of a 22 MB debug build read 16 MiB in four major faults inside that file's own 5 s guard.
So the only honest bound here is the harness's five minutes
(`package/git-policy/cli/.config/nextest.toml`),
and this round may not edit `BOUNDED_BY_THE_HARNESS`,
because every round of this item reads that file.
The round that closes item 7 adds the entry once;
the record that would excuse it is `doc/planning/cli-git-no-unbounded-waits.md` item 35,
beside the four entries that list already holds.

## The control, and the guard's red and green

The ledger's 23 lines were read before anything else,
and 22 were deleted in a commit that paid nothing else (`24609e6759`),
`copy_executable`'s line staying.
With nothing else changed,
the guard's module ran on the rented machine:

- red log `keep/rented-test-02-guard-red-after-ledger-deletion.log`,
  `native:rented:test` with the filter `source_guard::every_test_wait_is_bounded_tests`;
- its summary line:
  `Summary [ 4.943s] 17 tests run: 16 passed, 1 failed, 12629 skipped`;
- **22 findings**,
  one for each deleted line.
  The first one reads,
  whole:

```text
binary/binary_fault_run.rs:259: `.wait(` in `wait_and_end` is an unbounded wait the ledger does not name: the ledger names 0 of the 1 waits of that call that function holds; give the wait a bound of its own: a query of real Git goes through `real_git_within`, a command through `output_of_within_bound`, a child through `wait_within`, and a control of this test binary through `passed`; a `Duration` this line hands the wait needs nothing
```

Once the last site was paid,
and again after the last merge,
the same module read green at the tip:

- `keep/rented-test-31-source-guard-final-tip.log`,
  the whole `source_guard` module,
  filter `source_guard::`,
  `Summary [ 23.538s] 290 tests run: 290 passed, 12356 skipped`;
- `keep/rented-test-06-guard-green-after-sites.log` is the first green of the guard's own module,
  filter `source_guard::every_test_wait_is_bounded_tests`,
  `Summary [ 4.775s] 17 tests run: 17 passed, 12629 skipped`.

## Every run, its filter and its summary line

From `keep/rented-check-19-onward` each log's first line is `git rev-parse HEAD` at the run and its
last is the exit status;
the eighteen logs before them were kept as the shell wrote them,
so their commit and their status stand in the round's own record of the call rather than in the file.

- `keep/rented-check-01-at-ledger-commit.log`,
  `native:rented:check`,
  exit 0,
  cold build `Finished ... in 50.38s`.
- `keep/rented-test-02-guard-red-after-ledger-deletion.log`,
  the guard's red,
  quoted above.
- `keep/rented-check-03-after-sites.log`,
  check after the 22 sites,
  exit 0.
- `keep/rented-clippy-04-after-sites.log`,
  clippy,
  exit 101:
  four `variable does not need to be mutable` errors,
  which the next commit mends.
- `keep/rented-clippy-05-after-mut.log`,
  clippy,
  exit 0.
- `keep/rented-test-06-guard-green-after-sites.log`,
  the guard's first green,
  quoted above.
- `keep/rented-test-binary-07-whole-binary-folder.log`,
  `native:rented:test:binary` with the filter `binary::`,
  `0 tests run: 0 passed, 1561 skipped`.
  **That filter matched nothing.**
  The executable's test target is `native_binary`,
  and the module paths inside it never carry the source folder's name (`fault_run::`,
  `support::`,
  and so on),
  so a folder filter is no filter here and proves nothing.
  Every run of that target below therefore ran whole,
  with no filter.
- `keep/rented-test-binary-08-whole-target.log`,
  the whole target,
  exit 100,
  `1557 tests run: 1546 passed (4 slow), 11 failed, 4 skipped`;
  nine of the reds were the class the session's note names as `main`'s own,
  and four were the native Git reads the next commit mends.
- `keep/rented-clippy-09-after-native-git.log`,
  clippy,
  exit 0.
- `keep/rented-test-binary-10-four-modules-after-native-git.log`,
  with the filter `native_git_bound:: service_landing_state:: fault_trace_a_query_after_a_kill:: child_bound::`,
  `19 tests run: 19 passed, 1542 skipped`;
  the four mended controls pass by name there.
- `keep/rented-test-binary-11-whole-target-after-fix.log`,
  whole target,
  `1557 tests run: 1544 passed (4 slow), 13 failed, 4 skipped`,
  every red in the fault-trace,
  service-pruned and held-commit classes.
- `keep/rented-test-12-source-guard-after-merge.log`,
  filter `source_guard::`,
  `290 tests run: 290 passed, 12356 skipped`.
- `keep/rented-test-13-whole-library-after-merge.log`,
  the whole library,
  `12585 tests run: 12585 passed (1 slow), 61 skipped`.
- `keep/rented-test-binary-14-whole-target-after-merge.log`,
  whole target,
  `1557 tests run: 1547 passed (4 slow), 10 failed, 4 skipped`.
- `keep/rented-test-binary-15-cpu-counters-alone.log`,
  filter `process_cpu_counters_guard::`,
  `1 test run: 1 passed, 1560 skipped`:
  the one red of log 14 that the note does not name passes alone at the same tip.
- `keep/rented-test-binary-16-whole-target-second-arm-at-same-tip.log`,
  whole target at the same tip,
  `1557 tests run: 1547 passed (4 slow), 10 failed, 4 skipped`,
  and `process_cpu_counters_guard::` passes there.
  That control alternates under a suite this size,
  which is the class the package's guide describes.
- `keep/rented-check-17-final-tip.log` and `keep/rented-clippy-18-final-tip.log`,
  check and clippy,
  both exit 0.
- `keep/rented-check-20-after-native-level-merge.log` and `keep/rented-clippy-21-after-native-level-merge.log`,
  check and clippy after the level's merge,
  both exit 0.
- `keep/rented-test-22-source-guard-after-native-level-merge.log`,
  filter `source_guard::`,
  `290 tests run: 290 passed`.
- `keep/rented-test-23-whole-library-after-native-level-merge.log`,
  whole library,
  `12585 tests run: 12585 passed (1 slow), 61 skipped`.
- `keep/rented-test-binary-24-whole-target-after-native-level-merge.log`,
  whole target,
  `1557 tests run: 1547 passed (4 slow), 10 failed, 4 skipped`.
- `keep/format-check-25-at-tip.log`,
  `format:rust -- --check`,
  exit 0.
- `keep/split-left-26-at-tip-after-native-level-merge.log`,
  `split:left`,
  exit 1 by design.
- `keep/lint-repository-19-changed-files.log`,
  `keep/lint-repository-27-changed-files-after-merge.log` and `keep/lint-repository-28-after-comment-reflow.log`,
  the repository linter on the 19 changed files.
- `keep/rented-check-29-final-tip.log`,
  `keep/rented-clippy-30-final-tip.log`,
  `keep/rented-test-31-source-guard-final-tip.log`,
  `keep/rented-test-binary-32-whole-target-final-tip.log`,
  `keep/rented-test-33-whole-library-final-tip.log`,
  `keep/format-check-34-final-tip.log` and `keep/split-left-35-final-tip.log`:
  every one of them at the tip `88129e68c5`,
  after the last commit and the last merge.
  The whole executable target there read `1557 tests run: 1548 passed (4 slow), 9 failed, 4 skipped`,
  and each of the nine is in a class the session's note names:
  four `fault_trace` members,
  one `fault_limits` descriptor-limit control,
  one `budget` timing control and the three `service_pruned` controls,
  every one with a `garbage` or a `size-garbage` count over Git's own temporary pack files,
  or with a status of `0` where its control expects `1`.
- `keep/rented-check-44-after-third-merge.log`,
  `keep/rented-clippy-45-after-third-merge.log`,
  `keep/rented-test-46-source-guard-after-third-merge.log` and
  `keep/rented-test-binary-47-whole-target-after-third-merge.log`:
  check,
  clippy,
  `source_guard::` (`290 tests run: 290 passed, 12356 skipped`) and the whole target
  (`1557 tests run: 1547 passed (4 slow), 10 failed, 4 skipped`) after the third merge of `origin/main`.
- `keep/merge-04-re-exports-removed.log` and the runs after it:
  `keep/rented-check-48-after-reexport-merge.log` (exit 0),
  `keep/rented-clippy-49-after-reexport-merge.log` (exit 0),
  `keep/rented-test-50-source-guard-after-reexport-merge.log`
  (`292 tests run: 292 passed`),
  `keep/rented-test-binary-51-whole-target-after-reexport-merge.log`
  (`1557 tests run: 1547 passed (5 slow), 10 failed, 4 skipped`),
  `keep/rented-test-52-whole-library-after-reexport-merge.log`
  (`12587 tests run: 12587 passed (1 slow), 61 skipped`),
  `keep/format-check-53-after-reexport-merge.log` (exit 0),
  `keep/split-left-54-after-reexport-merge.log` and `keep/lint-repository-55-files-and-page-at-tip.log`.
- The round's last two commits and the runs at the tip `378b13935b`:
  `keep/rented-check-56-after-kept-for.log` (exit 0),
  `keep/lint-repository-57-three-files.log`,
  `keep/rented-test-58-source-guard-at-tip.log` (`292 tests run: 292 passed`),
  `keep/rented-test-binary-59-whole-target-at-tip.log`
  (`1557 tests run: 1550 passed (5 slow), 7 failed, 4 skipped`),
  `keep/rented-test-60-whole-library-at-tip.log`
  (`12587 tests run: 12587 passed (1 slow), 61 skipped`),
  `keep/format-check-61-at-tip.log` (exit 0) and `keep/split-left-62-at-tip.log`.
  The seven reds there are `budget::a_commit_with_core_fsmonitor_true_costs_what_one_without_costs`,
  `fault_limits::a_descriptor_limit_close_to_exhaustion_on_the_service_leaves_a_recoverable_repository`,
  two `fault_trace::` members (`a_service_killed_at_each_write`,
  `storage_that_fails_during_a_commit`) and the three `service_pruned` controls:
  the same classes as above,
  every one of them with a `garbage` or a `size-garbage` count over Git's own temporary pack files,
  or a status of `0` where the control expects `1`.
- The round's last runs,
  at the tip `efb00995d7` after the fifth merge of `origin/main`,
  whose 45 commits changed no Rust file of this crate
  (`git diff 378b13935b efb00995d7 -- package/git-policy/cli/src` printed nothing):
  `keep/rented-check-67-at-final-tip.log` (exit 0),
  `keep/rented-clippy-68-at-final-tip.log` (exit 0),
  `keep/rented-test-69-source-guard-at-final-tip.log` (`292 tests run: 292 passed`),
  `keep/rented-test-binary-70-whole-target-at-final-tip.log`
  (`1557 tests run: 1550 passed (5 slow), 7 failed, 4 skipped`),
  `keep/rented-test-71-whole-library-at-final-tip.log`
  (`12587 tests run: 12587 passed (1 slow), 61 skipped`),
  `keep/format-check-72-at-final-tip.log` (exit 0) and `keep/split-left-73-at-final-tip.log`.
  The seven reds are `budget::a_commit_with_core_fsmonitor_true_costs_what_one_without_costs`,
  `fault_limits::a_memory_limit_close_to_exhaustion_on_the_wrapper_leaves_a_recoverable_repository`,
  two `fault_trace::` members (`a_service_killed_at_each_openat`,
  `storage_that_fails_during_a_commit`) and the three `service_pruned` controls,
  the classes above again.
- The modules of the files this round changed are all inside the executable's target,
  which the whole-target runs cover.
  The three test files beside changed files,
  by a search of the final log:
  `fault_run_guard::` 2 PASS,
  `word_merge::` 17 PASS,
  `support_a_fillings_record_moves::` 3 PASS,
  and no FAIL under any of them.

The three remaining warnings of the linter on a file of this round,
`binary_zfs_step_21_guest_fixture.rs` lines 13,
146 and 182,
stand on lines this round did not write:
they are the same three the linter reports at the round's base (`keep/lint-repository-19-changed-files.log`)
and none sits on a line the round added.

## The `uses/` links

None is owed.
Every new import of this round is either a module of the **library target** of this crate
(`git_policy_cli::process::...`,
reached by package name,
which is no source folder of the test target),
or a module of the **same folder**
(`crate::support_observation_bound::...` beside its caller,
`support::...` within the folder).
The folder rule reads the source folders of one crate,
and `src/binary` reaches no new folder.
The repository linter agrees:
none of its `rust/folder-uses-links` findings names `src/binary`
(zero of the findings in `keep/lint-repository-28-after-comment-reflow.log`).
The two allow-list findings that run does print,
`missing-link src/process -> src/commit` and `uses src/process -> src/commit`,
name folders this round does not touch and stand on `main` before it.

## Lines outside test files

**0 added and 0 removed.**
All 19 Rust files this round changed are compiled for tests only:
`src/binary/binary_tests.rs` declares each of them behind a `#[path]` line of the `native_binary` test target,
and `cargo check --all-targets` covers them without one of them reaching the release executable.
Measured with `git diff --numstat origin/main...HEAD -- package/git-policy/cli/src/binary`:
304 lines added and 83 removed in those 19 test files.
The ledger is data rather than code:
0 lines added and 22 removed from `package/git-policy/cli/src/source_guard/test_waits_not_yet_bounded.txt`.

## What the merges brought into this round's places

- The first merge,
  a fast-forward to `origin/main` at `2b4dc27241`,
  brought two pages (`doc/handover/questions-for-the-owner.md` and
  `doc/planning/cli-git-source-layout-target-tree.md`) and nothing of this round's files.
- The merge `c3f0a79619` (`origin/main` `3de459ea46`) brought 31 commits:
  the split command's TypeScript,
  pages,
  three decided placement rows and one `mpm-shadow` file.
  Nothing of this round's files changed and the ledger still held 749 entries after it.
- The merge `8ba550ef72` (`origin/main` `9741d0e94d`,
  the session's note of 2026-12-08T06:10) **took the level `native/` out of the crate's sources**:
  every file of this round moved from `src/native/binary/...` to `src/binary/...`,
  and the ledger from `src/native/source_guard/test_waits_not_yet_bounded.txt` to
  `src/source_guard/test_waits_not_yet_bounded.txt`.
  Both moved as renames with no conflict and no text of theirs to mend:
  they name no `src/native/` path,
  no `#[path]` into that level and no `include_str!` through it.
  `git ls-files package/git-policy/cli/src/native` printed nothing after it.
  The ledger's rows are paths relative to that level (`binary/binary_fault_run.rs`),
  so the 22 deletions stand as written.
- The merge `88129e68c5` (`origin/main` `81782cdcf0`) brought 15 commits:
  the split command's TypeScript,
  pages and one `SPEC.md` line.
  Nothing of this round's files changed,
  and the ledger still held 749 entries.
- The merge `ed6f725793` (`origin/main` `7c71cbd5b0`) brought 42 commits,
  of which the split command's round 13,
  two `cargo-shadow` and `mpm-shadow` manifests and their pages.
  Nothing of this round's files changed,
  and the ledger still held 749 entries.
- The merge `2045e72f14` (`origin/main` `c1d16c93bf`,
  **the re-export removal**) met five files of this round at their `use` lines:
  `binary_fault_run.rs`,
  `binary_held_lock_support.rs`,
  `binary_support_native_git_command.rs`,
  `binary_support_observation_bound.rs` and `binary_word_merge_pass_gate.rs`.
  Each resolution keeps main's spelling of the paths it rewrote
  (`crate::supervisor_judge::Judge`,
  `crate::supervisor_registry::{Occupied, waiting_for}`,
  `crate::test_process_owner::spawn_owned`,
  `crate::support_program_names_and_time_bound::{REAL_GIT, TIME_BOUND_SECONDS}`,
  `crate::support_native_git_command::read_from_start`) beside this round's own added import and its
  non-`mut` child binding.
  `cargo check --all-targets` after the merge was the first build of it and named no path to mend.

## What the round chose that the brief left open

- **The bound of a command no crate constant names:
  the shared backstop.**
  Eleven sites start a program the crate states no bound for:
  the step-21 fixture's own run and the mount it makes,
  the removal arm's Git query and the sweeper it stops,
  the fault control's watched wrapper,
  the ZFS tool runner,
  the held merge pass,
  the wrapper an arm starts as a person does,
  the slot-state fixture's Git,
  the layout's `mount --make-private`,
  and the launcher arm's stand-in.
  Each took the supervisor's own wall-clock backstop
  (`binary_supervisor_limits.rs:63`:
  600 s),
  which is the value `TIME_BOUND_SECONDS` already states for one command of these controls,
  rather than a measurement of its own per program.
  The way not taken:
  measure each program's own command on the rented machine and give it a narrower constant.
  What that would cost:
  nine more constants and nine more measurements,
  to end a hang sooner by minutes on a class of commands that never hung,
  and the narrower figure would be a wall clock a loaded host can reach,
  which is the defect issue 6479 recorded for `NATIVE_GIT_BOUND_SECONDS`.
- **`output_of_the_wait`,
  a new face in `binary_support_observation_bound.rs`,
  and `LineBound::kept_for` beside `LineBound::UNSTATED`.**
  The ZFS step-21 add needs the child it started (to mount at the moment the intent appears) and both pipes.
  The round added `wait_under_bound`'s answer as an `Output` there,
  rather than write the twelve lines at the site,
  and the pair of one stated bound is written once beside the pair for an unstated one;
  the bound file stands at 293 code lines,
  where the round's first shape of the face had taken it to 302,
  past the folder rule's `rust/max-lines` limit of 300.
  The way not taken:
  move the whole `add` into a sibling file.
  What that would cost:
  a new file,
  a `mod` line in `binary_tests.rs` and a `pub(super)` surface to keep,
  for one method.
- **`Watch::wait` became `Watch::wait_for_an_event`.**
  The guard's `.wait(` spelling is a child wait's,
  and this method is `poll(2)` on an inotify queue that already takes the caller's `timeout`.
  The way not taken:
  a ledger line carrying that reason.
  What that would cost:
  an entry that excuses a site for ever,
  where the rename makes the code say what it does and leaves the guard reading the shape it was written for.
- **`native_git_output` waits `REAPING` past its line's bound.**
  The brief says a bound comes from a constant the crate carries,
  and here the crate carries the line's bound;
  the round added the harness's own reap window,
  which is what keeps the status four controls read.
  The way not taken:
  the bare line bound,
  which loses the sentence that names the command and the bound on four controls (measured:
  log 08 against log 10).
- **The report is a page of this package as well as the run's `keep/`.**
  The way not taken:
  `keep/` alone.
  What that costs:
  one page in the package's docs that the owner may veto;
  without it these facts would expire with `~/temp`.

## What was not run, and why

- Every mutation campaign,
  which is paused for everyone.
- The container gate and the release tasks:
  this round touched no release file.
- The ZFS guest arms' own recipes,
  which need a guest with a pool.
  The eight ZFS controls of the executable's target print their `ZFS CONTROL NOT RUN` line on a rented
  machine and pass there where the run states the absence,
  which the rented action does.
- The three controls the package's guide runs on this workstation rather than on a rented machine
  (the ZFS fixture-root control and the walk's two) are not on this round's path:
  no file this round changed reads a mount namespace or this host's ZFS.
- `native:test:host` and `native:test:binary:host` on this workstation:
  the crate's check,
  clippy and tests are the rented machine's by the project's decision,
  and nothing of this crate was compiled here.
- The `rust/avoidable-closure` rule of the repository linter:
  the linter reported `core/processing-failure` for it (`cargo dylint` exited 1) on `Cargo.toml`
  before and after this round,
  which the linter itself calls an untrusted run for that one rule.

## Nothing of the round stands

The round's machines,
each named with the `hd-` prefix its brief gives,
were destroyed with `native:rented:destroy`,
exit 0 in two calls,
the last of them `keep/rented-destroy-74-final.log`,
whose line before the status ends with `is destroyed and nothing of it is left`,
after the program's own name and the machine's label.
Two machines were made under that one name,
because a rented action makes the machine its name does not find;
both were destroyed,
and the listing below is the one taken after the last of them.
A listing of the provider for that prefix,
taken after the destroy,
printed one line,
`no VM begins this round's prefix`,
and it is kept as a private file outside `keep/` because it is the provider's own answer rather than the round's.
No container,
no `systemd-run` unit and no process of the round is left:
a scan of every process whose working folder is this worktree found only this session's own `pi` and the
harness's `ssh`,
and every build and test of the round ran as a `systemd-run --user --scope --slice=agent-work.slice`
scope that ended with its command.

## The commits

- `24609e6759`:
  the 22 ledger lines deleted and nothing else,
  so the guard's red is the control.
- `ae53c1b503`:
  the 22 sites paid.
- `4b6e80cbd8`:
  the four children the new waits own take no `mut`.
- `48a54e27d4`:
  the native Git read keeps its line's bound,
  which is what names the command.
- `19d0551405`:
  `output_of_the_wait`,
  and the step-21 add back inside the 300-code-line budget.
- `467cfc7764`:
  the new bound comments break where the package's prose rule breaks.
- `2045e72f14`:
  the merge that resolved the re-export removal's five `use` conflicts.
- `378b13935b`:
  `LineBound::kept_for`,
  and `output_of_the_wait` back inside the 300-code-line budget.
- the page's own commits,
  `920272ecb8`,
  `8dae6482f2`,
  `fc21fcceb6` and the one that carries this line:
  this page,
  the page brought up to the tip its last runs were made at,
  the machines it says were destroyed,
  and this line.
- `c3f0a79619`,
  `8ba550ef72`,
  `88129e68c5`,
  `ed6f725793` and `2045e72f14`:
  the merges of `origin/main` after the fast-forward the round started with.

## The resume of 2026-12-08: the ledger's cut merged, so the entries move and the runs are made again

Tip `4ad905ece4`,
after the fourth merge of `main` this resume made and after the ledger commit that carries the deletions.
That merge holds `7d359cdad2` (`git merge-base --is-ancestor` answers yes),
which mends the kill sweeps' reading of an unrecovered repository,
and `d192e70b04`,
which mends the held-commit control.
It met two files of this round,
`binary_fault_run.rs` and `binary_fault_support.rs`,
with no conflict:
both keep this round's bounds and take main's mended sweeps
(`verify_recovery_with_the_packs_before` is there and `verify_recovery` is gone).
It holds both commits the session's note names:
`git merge-base --is-ancestor b965895670 HEAD` and `git merge-base --is-ancestor c1d16c93bf HEAD` both answer yes,
and `origin/main` at the first merge was `021eaaaff7` and at the second `59ee32d372`
(`git rev-parse origin/main`).
The second merge brought no Rust file of this crate and no conflict;
the third brought other rounds' Rust
and no conflict.

The entries this round paid moved out of the old one file and into the cut's own file.
The merge commit `16e519dbb5` carried the index only,
so its first version of the cut's `binary.txt` still held all 23 lines while the working tree held 1;
`7b78df6167` is the commit that carries the 22 deletions,
and the guard and the library were run again at it:
the old `src/source_guard/test_waits_not_yet_bounded.txt` is deleted here (`git rm`),
and **22 lines were deleted from `src/source_guard/test_waits_not_yet_bounded/binary.txt`**,
which holds the entries of the 20 test-support files of `binary/`.
That is the count of the minus entry lines of
`git diff daa157ea52 fee15f36c1 -- src/source_guard/test_waits_not_yet_bounded.txt`,
one copy each.
`binary.txt` keeps one entry,
`binary_support_fixture_directories.rs | copy_executable | .status(`,
so the file is not emptied and is not deleted;
the round that closes item 7 adds that site's harness entry and deletes the file.

The merge met exactly one conflict,
`CONFLICT (modify/delete)` on the old one file,
resolved by `git rm` as the cut's reader wrote it;
no other path conflicted,
so nothing of `main`'s re-export removal and none of the five moved items touched a file of this round.

The six runs were made twice:
once on the merge's own commit `16e519dbb5`,
and again at the last tip `835b8b579f`,
because a run made before the last merge of `main` does not count.
Each log's first line is the commit it was made on and its last is the exit status.
The logs at the last tip are the ones named here;
the earlier six stand beside them
(`keep/resume-check-02-first-after-merge.log`,
`keep/resume-clippy-03.log`,
`keep/resume-format-04.log`,
`keep/resume-test-06-whole-library.log`,
`keep/resume-test-05-source-guard.log` and `keep/resume-test-07-executable-target.log`),
and their results agree with these,
except for which members of `main`'s own red classes the executable's target met that once.

- `keep/resume-check-15-at-last-merge.log`,
  `native:rented:check` (`cargo check --locked --offline --all-targets`),
  exit 0,
  `Finished ... in 19.33s` then `0.13s` for the sidecar.
  The first build of the merged tree,
  at the earlier merge (`keep/resume-check-02-first-after-merge.log`),
  was cold at `1m 57s` and `52.13s` and named no unresolved path either.
- `keep/resume-clippy-16-at-last-merge.log`,
  `native:rented:clippy` (warnings denied),
  exit 0,
  `Finished ... in 29.75s`.
- `keep/resume-format-17-at-last-merge.log`,
  `format:rust -- --check`,
  exit 0.
- the six runs at `4ad905ece4`,
  the last tip:
  `keep/resume-check-45-kill-sweep-tip.log` (exit 0,
  `Finished ... in 45.38s` then `14.64s`),
  `keep/resume-clippy-46-kill-sweep-tip.log` (exit 0,
  `Finished ... in 1m 01s`),
  `keep/resume-format-47-kill-sweep-tip.log` (exit 0),
  `keep/resume-test-48-source-guard-kill-sweep-tip.log`
  (`Summary [ 23.523s] 295 tests run: 295 passed, 12373 skipped`,
  and `PASS [ 4.786s] ( 82/295) source_guard::every_test_wait_is_bounded_tests::every_test_wait_is_bounded`),
  `keep/resume-test-49-library-kill-sweep-tip.log`
  (`Summary [ 277.301s] 12607 tests run: 12606 passed (1 slow), 1 failed, 61 skipped`) and
  `keep/resume-test-50-executable-kill-sweep-tip.log`
  (`Summary [ 347.669s] 1567 tests run: 1564 passed (5 slow), 3 failed, 4 skipped`).
  The executable's target now fails only the three `service_pruned::content_removed_` controls,
  which the session's note still calls `main`'s own on every commit,
  each with ``assertion `left == right` failed: left: Some(0), right: Some(1)``;
  no `fault_trace`,
  `fault_limits` or `budget` control fails there at all.
  The library's one red is `foundation::diagnostic_log::tests::git_words_in_a_verbose_debug_line_reach_standard_error_without_the_userinfo`,
  whose whole panic is
  ``thread 'foundation::diagnostic_log::tests::git_words_in_a_verbose_debug_line_reach_standard_error_without_the_userinfo' panicked at src/foundation/diagnostic_log_tests.rs:114:5:``
  with an empty message:
  the assertion prints `{quiet}`,
  and the quiet run printed nothing.
  That file is not one this round changed,
  and it reaches `child_test_process::passed`,
  which this round did not change.
  Run alone once at the same commit it passes
  (`keep/resume-test-51-one-test-alone.log`,
  `Summary [ 0.066s] 1 test run: 1 passed, 12667 skipped`),
  so it is a control that alternates under a whole run and not a red of this round's.
- the six runs at `79461dea2d`:
  `keep/resume-check-35-at-final-tip.log` (exit 0,
  `Finished ... in 21.94s` then `7.56s`),
  `keep/resume-clippy-36-at-final-tip.log` (exit 0,
  `Finished ... in 31.71s`),
  `keep/resume-format-37-at-final-tip.log` (exit 0),
  `keep/resume-test-38-source-guard-at-final-tip.log`
  (`Summary [ 23.838s] 293 tests run: 293 passed, 12366 skipped`,
  and `PASS [ 4.881s] ( 82/293) source_guard::every_test_wait_is_bounded_tests::every_test_wait_is_bounded`),
  `keep/resume-test-39-whole-library-at-final-tip.log`
  (`Summary [ 272.258s] 12598 tests run: 12598 passed (1 slow), 61 skipped`) and
  `keep/resume-test-40-executable-at-final-tip.log`
  (`Summary [ 343.766s] 1562 tests run: 1553 passed (4 slow), 9 failed, 4 skipped`),
  whose nine reds are `budget::a_commit_with_core_fsmonitor_true_costs_what_one_without_costs`
  (`garbage: 2`),
  `fault_limits::a_descriptor_limit_close_to_exhaustion_on_the_wrapper_leaves_a_recoverable_repository`
  (`1 of 13 limits`,
  `garbage: 3`),
  `fault_limits::a_descriptor_limit_close_to_exhaustion_on_the_service_leaves_a_recoverable_repository`
  (`garbage: 2`),
  `fault_trace::a_disk_that_fills_during_a_commit_leaves_a_recoverable_repository`
  (`2 of 46 faults`,
  `garbage: 3`),
  `fault_trace::a_service_killed_at_each_rename_leaves_a_recoverable_repository`
  (`1 of 12 kills`,
  `garbage: 2`),
  `fault_trace::storage_that_fails_during_a_commit_leaves_a_recoverable_repository`
  (`3 of 46 faults`,
  `garbage: 2`) and the three `service_pruned::content_removed_` controls
  (``assertion `left == right` failed: left: Some(0), right: Some(1)``),
  every one of them `main`'s own by the session's note.
- `keep/resume-test-28-source-guard-after-ledger-commit.log` and
  `keep/resume-test-29-whole-library-after-ledger-commit.log`,
  the `source_guard` module and the whole library at `7b78df6167`,
  where the deletions are committed:
  `Summary [ 23.782s] 293 tests run: 293 passed, 12359 skipped` with
  `PASS [ 4.849s] ( 82/293) source_guard::every_test_wait_is_bounded_tests::every_test_wait_is_bounded`,
  and `Summary [ 271.612s] 12591 tests run: 12591 passed (1 slow), 61 skipped`.
  The other four runs of the six are not made again at that commit:
  it changes no Rust file,
  `git diff 835b8b579f 7b78df6167 -- package/git-policy/cli/src` names only the ledger's `binary.txt`,
  and their logs at `835b8b579f` carry the same Rust tree.
- `keep/resume-test-19-whole-library-at-last-merge.log`,
  the whole library target,
  `Summary [ 268.924s] 12591 tests run: 12591 passed (1 slow), 61 skipped`,
  exit 0.
- `keep/resume-test-18-source-guard-at-last-merge.log`,
  the whole `source_guard` module:
  `Summary [ 23.967s] 293 tests run: 293 passed, 12359 skipped`,
  and `PASS [ 5.020s] ( 85/293) source_guard::every_test_wait_is_bounded_tests::every_test_wait_is_bounded` by name.
- `keep/resume-test-20-executable-at-last-merge.log`,
  the executable's test target:
  `Summary [ 342.254s] 1557 tests run: 1547 passed (4 slow), 10 failed, 4 skipped`,
  every red in a class the session's note names as `main`'s own,
  each with its verdict:
  `budget::a_commit_with_core_fsmonitor_true_costs_what_one_without_costs`
  (`garbage: 2`,
  `size-garbage: 1`) and `budget::a_warm_commit_stays_within_its_budget`
  (`garbage: 3`,
  `size-garbage: 1`),
  `fault_limits::a_descriptor_limit_close_to_exhaustion_on_the_wrapper_leaves_a_recoverable_repository`
  (`1 of 13 limits left the repository unrecovered`,
  `garbage: 2`,
  `size-garbage: 1`),
  `fault_trace::a_disk_that_fills_during_a_commit_leaves_a_recoverable_repository`
  (`1 of 46 faults left the repository unrecovered`,
  `garbage: 2`),
  `fault_trace::a_service_killed_at_each_rename_leaves_a_recoverable_repository`
  (`1 of 12 kills`,
  `garbage: 2`),
  `fault_trace::a_service_killed_at_each_renameat2_leaves_a_recoverable_repository`
  (`1 of 5 kills`,
  `garbage: 3`),
  `fault_trace::storage_that_fails_during_a_commit_leaves_a_recoverable_repository`
  (`2 of 46 faults left the repository unrecovered`,
  `garbage: 2`),
  and the three `service_pruned::content_removed_` controls,
  each with the verdict ``assertion `left == right` failed: left: Some(0), right: Some(1)``.
  The earlier run of that target
  (`keep/resume-test-07-executable-target.log`,
  `Summary [ 343.702s] 1557 tests run: 1545 passed (4 slow), 12 failed, 4 skipped`)
  met the same classes with other members:
  `fault_limits::a_memory_limit_close_to_exhaustion_on_the_service_leaves_a_recoverable_repository`,
  `fault_trace::a_filesystem_that_refuses_hard_links_does_not_stop_a_commit`,
  `a_service_killed_at_each_pwrite64_` and `a_service_killed_at_each_unlink_`.
  None of those five test files is one this round changed
  (`git diff --name-only origin/main...HEAD` names none of them).

`mise run //package/git-policy/cli:split:left` at the tip
(`keep/resume-split-left-52-at-final-tip.log`,
which reads `574` waits in the folder and `binary.txt 1`;
the earlier readings were `keep/resume-split-left-41-at-final-tip.log` at 638 and
`keep/resume-split-left-21-at-final-tip.log` at 749,
and the earlier merge's `keep/resume-split-left-08-at-tip.log`) reads round 12 whole as
`not done (read 4812 files; 574 waits are given no bound in package/git-policy/cli/src/source_guard/test_waits_not_yet_bounded: ...
binary.txt 1, ...)`,
where this round's own base run (`keep/split-left-at-base.log`) read
`not done (read 4779 files; 771 waits are given no bound in package/git-policy/cli/src/source_guard/test_waits_not_yet_bounded.txt)`
and the cut's reader measured `main` at **771** at the cut:
the 22 entries this round paid are gone,
and `binary.txt`'s one remaining line is the unpaid site.
I did not run `main`'s own line here:
the count above is the cut's own measurement of `main`,
and this round's readings are the base's 771 and the tips' 749,
749,
638 and 574,
each of the last four named by its own log.

Lines added and removed outside test files:
**0 added and 0 removed**.
This resume changed no Rust file,
so the nineteen test-only files of the round stand as the page above
records them (308 lines added and 84 removed in them,
as `git diff --numstat origin/main...HEAD` reads),
and what the resume changed is the deleted old one file and the 22 lines of the cut's `binary.txt`.
No bound outside a test file changed in this round at any point.
