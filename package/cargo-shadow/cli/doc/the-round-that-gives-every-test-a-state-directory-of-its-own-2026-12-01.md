# The round that gives every test a state directory of its own

**Unapproved and non-final.**
This is a round's report,
not the owner's word:
the owner declares the work complete (rule `SGO`).

What it answers:
issue 6854,
whose "Done means" asks that every test of the crate which reads or writes this account's own state directory be found,
counted and named,
given a directory of its own,
that a run with an empty state directory pass,
and that a guard fail a new test which reaches this account's directory.
Every edit is test code or test support,
and no shipped line of the tool behaves differently:
the one release source file it touches carries a `#[cfg(test)]` arm,
and the guard's own message is in the test binary and in no release build.

The work rests on `ebdfd0a5ff362ee8357e150e27cc019c9051e3ce` of `main`
(`git log --format=%H -1` at the start of the round).
`origin/main` was merged twice before the round ended:
the first merge brought `e5242b1ff1` and the twenty commits before it into the branch,
the second brought fourteen more,
among them the mount-table round's `where_a_bind_mount_leads` and its thirteen tests,
and the third brought the printed-command round's work on the Git wrapper.
The suite ran again on the tree each merge ends on,
and every count below says which tree it is of;
the last run is `keep/test-10-the-whole-suite-after-the-third-merge-of-main.log`,
whose `1424 tests run: 1424 passed, 29 skipped` is the same count the second merge's tree gave.

## 1. The tests that read or write this account's state directory, and how they were found

### The method

The tool resolves its own state directory in one place,
`lean_progress::state_directory()`,
from `$XDG_STATE_HOME` or `$HOME/.local/state` (`src/lean_progress.rs`).
Under `#[cfg(test)]` that function now asks the test process what directory it stated,
and a test process that stated nothing is refused with one line:

> a test of this crate resolved this tool's own state directory from its environment,
> which is the account's

So the method is:
build a tree with the guard in place and with no test given a directory,
run the whole suite,
and read the names of the tests the guard refused.
Every refused test asked for this account's directory,
and that ask comes before a record is read there and before one is written,
so the list holds the reads and the writes alike.
It can be run again on any tree,
because the guard is a property of the tree rather than of a command:
`mise run //package/cargo-shadow/cli:test` is the whole of it.

The run is kept whole,
under the name this round calls test-2:
`keep/test-2-the-guard-names-every-test-that-reached-the-accounts-state-directory.log`.
Its summary line reads:
`Summary [  73.872s] 1412 tests run: 1321 passed, 91 failed, 29 skipped`.
Ninety-one of those failures carry the guard's line;
the rest is the count the tree's own controls give,
and `keep/failing-test-names-unique.txt` holds the 91 names,
one a line,
made from that log by matching the status lines.

A second measure answers the one thing the guard cannot show by itself,
that a test of the tree as found really wrote a person's file:
the account's own state directory moved during the unguarded baseline run and never moved during a guarded one
(section 5),
and `mise run //package/cargo-shadow/cli:test` with `XDG_STATE_HOME` and `HOME` naming an empty folder passes every test
(section 3).

### The count and the names

**91 tests of the library** asked for this account's directory,
in eight files.
Each line below is one test name from its file,
and the same names are in `keep/failing-test-names-unique.txt`:

- `src/lean_build_trees_tests.rs`,
  27:
  `a_copy_whose_only_prerequisite_was_its_origin_is_kept_at_ten_days_and_goes_by_the_unidentified_period`,
  `a_dependency_file_that_changes_while_it_is_read_keeps_the_tree`,
  `a_file_whose_every_prerequisite_is_excluded_sends_the_search_to_the_next_file`,
  `a_keyed_folder_whose_ledger_cannot_be_read_is_kept_and_the_answer_names_it`,
  `a_lead_that_exists_keeps_the_tree_whichever_file_the_file_system_lists_first`,
  `a_ledger_names_a_workspace_whose_name_ends_in_a_space`,
  `a_ledger_written_for_another_workspace_is_no_record_of_a_keyed_folder`,
  `a_live_file_whose_name_ends_in_a_backslash_is_the_last_tokens_reading`,
  `an_existing_lead_in_the_301st_file_of_a_deps_folder_keeps_the_tree`,
  `an_existing_lead_in_the_last_of_seven_hundred_files_keeps_the_tree`,
  `a_prerequisite_a_c_compiler_escaped_names_the_file_that_holds_it`,
  `a_prerequisite_longer_than_any_real_path_is_read_whole_and_named`,
  `a_prerequisite_of_a_later_rule_is_the_lead`,
  `a_prerequisite_that_exists_is_shown_whole_in_the_reason_it_is_kept_for`,
  `a_prerequisite_whose_last_character_is_a_backslash_names_the_file_that_holds_it`,
  `a_prerequisite_with_an_escaped_space_names_one_path_that_holds_the_space`,
  `a_prerequisite_with_a_tab_or_a_no_break_space_names_the_file_that_holds_it`,
  `a_profile_directory_below_the_depth_the_walk_enters_keeps_the_tree`,
  `a_registry_source_under_a_cargo_home_that_is_not_the_default_is_no_lead`,
  `a_rule_a_c_compiler_broke_across_lines_names_the_prerequisite_after_the_break`,
  `a_second_profile_directory_whose_files_alone_name_an_existing_source_keeps_the_tree`,
  `a_tree_whose_every_lead_is_gone_is_removed_so_the_controls_above_can_see_a_removal`,
  `a_tree_whose_folder_of_fresh_writes_cannot_be_listed_keeps_the_tree_and_the_line_names_it`,
  `four_identical_trees_with_seven_hundred_files_get_one_verdict`,
  `the_leading_fragment_of_an_escaped_space_path_names_no_lead`,
  `the_leading_fragment_of_a_path_inside_a_build_base_with_a_space_names_no_lead`,
  `the_line_about_a_gone_prerequisite_shows_both_paths_whole`
- `src/lean_idle_trees_tests.rs`,
  26:
  `a_dry_run_removes_nothing_and_reports_the_bytes`,
  `a_keyed_folder_whose_ledger_cannot_be_read_is_kept_before_the_retired_toolchain_arm`,
  `a_lead_from_dependency_information_is_judged_by_whether_its_source_exists`,
  `a_pass_whose_deadline_lands_between_two_trees_judges_the_first_and_keeps_no_other`,
  `a_prerequisite_longer_than_the_read_is_read_whole_and_names_the_gone_source_it_holds`,
  `a_profile_directory_without_a_lock_file_keeps_the_tree_and_its_writes_are_read`,
  `a_real_pass_keeps_a_tree_whose_deps_folder_cannot_be_listed`,
  `a_removal_on_a_retired_toolchain_says_whether_the_workspace_exists`,
  `a_removal_on_a_retired_toolchain_says_which_state_the_workspace_it_knows_is_in`,
  `a_retired_toolchains_tree_goes_even_when_its_workspace_exists_and_a_current_ones_stays`,
  `a_retired_tree_is_kept_while_its_record_guards_a_live_workspace_inside_another_tree`,
  `a_retired_tree_whose_workspace_is_outside_the_base_still_goes`,
  `a_tree_a_process_runs_a_program_from_is_kept_even_through_a_link`,
  `a_tree_a_process_uses_is_kept`,
  `a_tree_gone_before_it_was_judged_counts_as_judged_and_leaves_no_deadline_line`,
  `a_tree_that_holds_another_trees_workspace_is_kept_until_that_one_goes`,
  `a_tree_that_holds_directories_this_user_may_not_write_is_removed_and_the_line_says_their_mode_changed`,
  `a_tree_whose_build_lock_is_held_is_skipped`,
  `a_tree_whose_read_the_deadline_stopped_is_kept_and_the_file_is_named`,
  `a_tree_whose_workspace_cannot_be_shown_to_be_gone_is_kept`,
  `a_tree_whose_workspace_exists_is_kept_however_idle`,
  `a_tree_whose_workspace_is_gone_and_that_is_idle_is_removed`,
  `a_tree_within_its_idle_period_is_kept`,
  `a_workspace_behind_a_directory_this_user_may_not_search_is_not_a_gone_one`,
  `the_count_of_trees_judged_on_a_gone_lead_with_relative_prerequisites_holds_the_kept_ones_too`,
  `the_reading_line_counts_the_trees_whose_workspace_was_read`
- `src/lean_rustup_toolchains_tests.rs`,
  18:
  `a_channel_line_with_a_comment_or_single_quotes_pins_its_nightly`,
  `a_copy_whose_ledger_names_a_package_folder_pins_through_the_lock_and_the_record_above_it`,
  `a_folder_of_the_base_that_cannot_be_listed_keeps_every_dated_nightly_and_the_line_names_it`,
  `a_ledger_that_cannot_be_read_keeps_every_dated_nightly_and_the_line_names_it`,
  `a_legacy_line_that_names_an_absolute_path_pins_no_nightly`,
  `a_lock_between_the_old_bound_and_the_new_one_is_read_and_one_past_the_new_one_is_refused`,
  `a_members_own_lock_and_environment_record_pin_the_nightly_they_name`,
  `a_nightly_a_checkouts_lock_pins_is_kept`,
  `a_nightly_only_a_checkouts_environment_file_names_is_kept_and_so_are_rustups_default_and_overrides`,
  `a_nightly_rustups_fallback_settings_names_is_kept`,
  `an_override_whose_directory_name_holds_an_equals_sign_pins_its_nightly`,
  `a_pin_file_this_pass_cannot_read_keeps_every_dated_nightly_and_the_line_names_it`,
  `a_pin_in_a_member_directory_below_the_workspace_root_the_ledger_records_is_read`,
  `a_pin_rustup_reads_outside_a_checkouts_root_keeps_the_nightly_it_names`,
  `a_registered_checkouts_member_directory_is_read_without_a_keyed_folder`,
  `a_workspace_a_ledger_names_pins_through_its_lock_and_its_environment_record`,
  `every_form_rustup_reads_pins_its_nightly_including_the_toml_form_of_rust_toolchain`,
  `the_line_that_keeps_a_nightly_names_the_file_that_wrote_it`
- `src/lean_run_tests.rs`,
  10:
  `a_dry_run_counts_the_kept_trees_by_reason_and_answers_for_a_named_one`,
  `a_folder_under_the_base_that_cannot_be_listed_is_named_and_its_trees_are_not_counted`,
  `a_named_tree_a_dry_run_would_remove_is_answered_with_the_verb_of_a_dry_run`,
  `a_named_tree_is_answered_however_its_path_is_spelled_and_a_pass_that_stopped_says_so`,
  `a_pass_counts_every_cause_it_can_keep_a_tree_for`,
  `a_pass_the_deadline_stops_between_two_trees_records_the_tree_it_judged`,
  `a_resumed_trees_pass_keeps_a_tree_that_holds_a_workspace_recorded_before_its_position`,
  `a_trees_pass_continues_after_the_recorded_tree_and_starts_at_the_front_without_one`,
  `the_summary_counts_trees_judged_on_a_gone_lead_whose_files_also_list_relative_prerequisites`,
  `the_units_pass_continues_after_the_recorded_profile_directory`
- `src/lean_age_pass_tests.rs`,
  6:
  `a_bar_that_has_passed_leaves_the_pass_judging_every_unit_by_its_two_times`,
  `a_mount_that_records_no_read_prints_one_line_and_removes_nothing`,
  `no_shared_build_folder_means_no_unit_is_judged_by_age`,
  `the_age_rule_does_not_reach_a_checkouts_own_target_directory`,
  `the_line_about_recording_names_the_unit_rule_and_not_a_pass_count`,
  `the_pass_says_the_bar_has_not_passed_yet_and_names_the_time_left`
- `src/lean_run_records_tests.rs`,
  2:
  `a_record_a_process_uses_is_kept_when_the_directory_is_named_through_a_link`,
  `the_records_action_sweeps_only_the_directories_it_is_given`
- `src/lean_progress_tests.rs`,
  1:
  `the_state_directory_is_the_state_home_or_the_home_for_that`
- `src/lean_checkouts_tests.rs`,
  1:
  `the_main_checkout_and_the_live_worktrees_are_listed_from_either_place`

### Why this count is not the earlier round's 47

The count on `main`
(47 of 48 failures with a record of mount points read as unreadable,
`doc/the-round-that-tells-a-whole-record-from-one-cut-short-2026-12-01.md`,
section "The choice for a record with no mark")
counts tests whose **verdict** moved when this account's mount record changed.
The guard's 91 counts tests that **resolved** this account's directory at all,
and the two sets differ in both directions:

- A test that reads the mount record and judges a folder no record names answers the same whether the record is there
  or not,
  so its verdict does not move and the earlier count does not hold it.
  The guard does.
- A test that reaches `pass_now()` reads this account's clock record and writes it,
  and its verdict rests on the wall clock rather than on that record's contents,
  so the earlier count does not hold it either.
  The guard does,
  and this is the write the second-pass read of `0.1.5-alpha.30` left to the older tests (its L-8).

The integration tests of `tests/lean.rs` are in neither set:
every one of them runs the built binary with `HOME` and `XDG_STATE_HOME` naming its own fixture
(`tests/lean.rs`,
`fn run`),
and the guard is a `#[cfg(test)]` arm of the library,
which the binary does not carry.

## 2. How each got a state directory of its own

The injection is the one the crate's newer tests use,
generalised into one place:
a test states what its process's state directory is,
and the one resolver answers that statement instead of the two variables.
It lives in `src/test_scratch/stated_state_directory.rs`,
beside the scratch root this crate's tests already share:

- `own()` makes a folder inside a scratch directory of the test's own
  (`test_scratch::scratch()`,
  which is beside the build output),
  makes `<that folder>/state`,
  states it,
  and answers a value whose drop removes the folder.
  The value lends the directory (`Own::directory()`),
  so a test that writes a record of its own before it runs a pass names the same directory the pass reads.
- `none()` states that this process has no state directory at all.
- `the_environment_is_this_tests_subject()` states that the two variables are the subject,
  for the one test whose subject is the resolution itself.
- A test that states nothing is refused (section 4).

What the 91 tests took:

- 84 tests whose subject is a tree,
  a nightly,
  a tree's workspace or a record action take
  `let _own_state = crate::test_scratch::stated_state_directory::own();` as their first statement.
  Nothing else in them changed:
  no assertion was added,
  removed or weakened,
  and a test that asserted an absence still asserts it.
- 6 tests of `src/lean_age_pass_tests.rs` make their age record in a directory of their own and hand that directory to
  the pass (`state.directory()`),
  where they used to make `root.path().join("state")` and hand that.
  Their subject is unchanged:
  the same record,
  the same ages,
  the same assertions.
  `a_mount_that_records_no_read_prints_one_line_and_removes_nothing` and
  `no_shared_build_folder_means_no_unit_is_judged_by_age` still hand the pass `None` as its state directory,
  because "no state directory" is their subject;
  they hold a directory of their own only so that the clock the pass reads is not this account's.
- `src/lean_progress_tests.rs::the_state_directory_is_the_state_home_or_the_home_for_that`
  states that the environment is its subject and asserts the answer the two variables name,
  in both arms of the fallback,
  where it used to assert only that whatever it read ends in `cargo-shadow`.
  That is a stronger sentence about the same subject,
  and it opens no file.

The one release source file this touches is `src/lean_progress.rs`.
Its first change is one `#[cfg(test)]` arm inside `state_directory()`,
which no release build contains:
the guard's message counts 2 in the test binary and 0 in `target/release/cargo-shadow`
(`grep --text --count`,
section "What was run").
Its second change is the fallback to `$HOME`,
which is one statement (`PathBuf::from(std::env::var_os("HOME").filter(is_named)?)`) instead of three:
the answer is read and returned the same way,
the file has to stay inside its 300 code lines (`rust/max-lines`),
and the control of the resolution runs that fallback in both arms and passes.

## 3. The whole suite with an empty folder for both variables

### The run

`keep/test-7-the-whole-suite-with-an-empty-state-directory-on-the-final-tree.log`
is the suite with `XDG_STATE_HOME` and `HOME` both naming one empty folder under this round's scratch folder,
on the tree before the second merge of `main`:

`Summary [  76.698s] 1411 tests run: 1411 passed, 29 skipped`

`keep/test-9-the-whole-suite-with-an-empty-state-directory-after-the-second-merge.log`
is the same arm on the tree this branch ends on,
after the second merge:

`Summary [  76.330s] 1424 tests run: 1424 passed, 29 skipped`

`keep/test-4-the-whole-suite-with-an-empty-state-directory-for-both-variables.log`
is the same arm on the tree before the fallback's one-line change,
with the same answer:

`Summary [  75.257s] 1411 tests run: 1411 passed, 29 skipped`

The count and its arithmetic:
`main` at `ebdfd0a5ff` ran `1407 tests run: 1407 passed, 29 skipped`
(`keep/test-1-baseline-as-found-with-the-accounts-own-state-directory.log`);
this branch adds the four controls of the guard,
so it runs 1411 with the account's directory in place,
which is the run this round calls test-6,
`keep/test-6-the-whole-suite-after-the-code-line-budget-fix.log`.
It runs the same 1411 with both variables naming an empty folder.
The second merge brings thirteen tests of another round,
so the tree this branch ends on runs 1424 with the account's directory in place,
which is `keep/test-8-the-whole-suite-after-the-second-merge-of-main.log`,
and 1424 with both variables naming an empty folder.
Every test of the suite passes with no state directory of the account's in sight.

What the empty arm needed beyond the two variables:
`mise` cannot start with an empty `HOME`,
because its configuration decrypts this repository's `.env.local.json` with an age identity under the account's home,
so the arm ran `mise run //package/cargo-shadow/cli:test` with `MISE_CONFIG_DIR` naming that identity's folder.
No test sees that variable,
and the test processes are the ones whose `HOME` and `XDG_STATE_HOME` name the empty folder.

### This account's real state directory, as counts and times

`keep/snapshot-account-state-directory.py` walks that directory and prints,
per entry,
a size,
an inode and a modification time,
never a path or a name of this account's.

- before the empty-folder run of the final tree,
  `keep/account-state-directory-before-the-empty-folder-run-of-the-final-tree.txt`:
  3 entries,
  newest modification `2026-12-02T01:35:52.318573+00:00`
- after it:
  3 entries,
  newest modification `2026-12-02T01:35:52.318573+00:00`

The count of entries,
every inode and the newest modification time (to the microsecond) are the same before and after,
so no file appeared there and no file of it was rewritten during the run.
The pair around the empty-folder run on the tree this branch ends on agrees the same way,
at 3 entries and newest modification `2026-12-02T01:35:52.318573+00:00`:
`keep/account-state-directory-before-the-empty-folder-run-after-the-second-merge.txt`,
and `keep/account-state-directory-after-the-empty-folder-run-after-the-second-merge.txt`.

The earlier empty-folder run has such a pair too,
and it agrees the same way:
`keep/account-state-directory-before-the-empty-folder-run.txt`,
and `keep/account-state-directory-after-the-empty-folder-run.txt`.

## 4. The guard, red first and then green

### How it tells

`state_directory()` asks `test_scratch::stated_state_directory::resolved()`,
which answers what the test stated,
and `of_this_process()` panics when the process stated nothing.
The message names what happened and every way to state a directory.
A test that reaches this account's directory is a test that called the resolver,
so the refusal is that reach,
and it needs no knowledge of which record the test would have opened.

### Red

`keep/test-2-the-guard-names-every-test-that-reached-the-accounts-state-directory.log`:
the suite with the guard in place and no test given a directory,
`1412 tests run: 1321 passed, 91 failed, 29 skipped`,
91 failures carrying the guard's line.
That tree is committed on its own (`beb7e5afc3`),
before the commit that turns the suite green (`eb2094f908`),
so the history holds both.

### Green

`keep/test-3-the-guard-with-the-mends.log`:
`1411 tests run: 1411 passed, 29 skipped`,
with the same guard in place and every test stating a directory of its own.

The guard's own controls are four tests in `src/test_scratch/stated_state_directory_tests.rs`:

- `a_directory_a_test_states_is_the_one_the_tool_resolves`
- `a_test_that_states_no_directory_has_none`
- `the_guard_answers_the_state_a_test_stated`
- `a_test_that_states_nothing_is_refused` (`#[should_panic]`,
  which is the guard's own red)

The third answer of the cell,
`the_environment_is_this_tests_subject()`,
is controlled where the resolution is read,
`lean_progress_tests::the_state_directory_is_the_state_home_or_the_home_for_that`,
because one process can state one answer.

## 5. Whether this round's own runs wrote to this account's real state directory

**Yes.
The first run did.**

The run this round calls test-1 is the suite on the tree as found,
`keep/test-1-baseline-as-found-with-the-accounts-own-state-directory.log`.
before any edit of this round:
`1407 tests run: 1407 passed, 29 skipped`,
run from `2026-12-01T19:36:20-05:00` to `2026-12-01T19:39:04-05:00`
(the modification times of the kept log).

The listing taken before that run and the listing taken after it differ in one entry:
the size-63 record,
whose modification time moved from `2026-12-02T00:30:22.838665+00:00` to `2026-12-02T00:38:37.574462+00:00`,
and whose inode changed,
which is the shape these records are written in (a staging file and a rename,
`lean_progress::save`).
The write path is named:
`lean_clock::judge_this_pass` writes that record for every process that asks the pass's clock,
a test process that stated no directory resolved this account's,
and 91 tests are the measure of how many asked.
`2026-12-02T00:38:37Z` is `2026-12-01T19:38:37-05:00`,
inside that run.

That record moved once more during the round,
to `2026-12-02T01:35:52.318573+00:00`,
which no run of this round covers:
the test runs of the round are `19:36:20` to `19:39:04`,
`19:42` to `19:45`,
`19:52` to `19:55`,
`20:09` to `20:11`,
`20:19` to `20:21`,
`20:41` to `20:44`,
and `20:47` to `20:49`,
and the guard was in the tree from the second of them.
A probe of the other half of the round's own work
(`keep/probe-1-a-cargo-check-through-the-installed-wrapper.log`) ran a `cargo check` through the installed wrapper and
left the listing identical,
so a build of this repository does not write it.
Other rounds run the same suite from trees without the guard on this machine tonight,
and that write is exactly what such a tree does,
so this round reads the second move as another session's.
It cannot prove that:
who wrote a file is not recorded anywhere this round may read,
and the report says so rather than claiming the round is clean of it.

No file of that directory was changed by hand,
and no run of this round after the guard was in the tree moved the newest modification time:
the two listings around each empty-folder run agree to the microsecond (section 3).

## What was run

Every build,
lint and test ran in its own scope,
of the shape `systemd-run --user --scope --slice=agent-work.slice --expand-environment=no`,
with `MemoryMax`,
`CPUQuota`,
`TasksMax`,
`IOWeight=1` and `RuntimeMaxSec`.
No command of the round used `sudo`,
stopped a unit it did not start,
or removed a folder of this workstation.

- `mise run //package/cargo-shadow/cli:build`:
  `Finished 'release' profile [optimized] target(s) in 30.13s`
  (`keep/build-1-release-baseline.log`).
- `mise run //package/cargo-shadow/cli:test`,
  nine whole runs of the suite,
  each read for its own summary line and,
  where it failed,
  for the names of the tests that failed:
  - `keep/test-1-baseline-as-found-with-the-accounts-own-state-directory.log`:
    `1407 tests run: 1407 passed, 29 skipped`
  - `keep/test-2-the-guard-names-every-test-that-reached-the-accounts-state-directory.log`:
    `1412 tests run: 1321 passed, 91 failed, 29 skipped`,
    the red control
  - `keep/test-3-the-guard-with-the-mends.log`:
    `1411 tests run: 1411 passed, 29 skipped`
  - `keep/test-4-the-whole-suite-with-an-empty-state-directory-for-both-variables.log`:
    `1411 tests run: 1411 passed, 29 skipped`
  - `keep/test-5-the-whole-suite-after-the-merge-of-main.log`:
    `1411 tests run: 1411 passed, 29 skipped`
  - `keep/test-6-the-whole-suite-after-the-code-line-budget-fix.log`:
    `1411 tests run: 1411 passed, 29 skipped`
  - `keep/test-7-the-whole-suite-with-an-empty-state-directory-on-the-final-tree.log`:
    `1411 tests run: 1411 passed, 29 skipped`
  - `keep/test-8-the-whole-suite-after-the-second-merge-of-main.log`:
    `1424 tests run: 1424 passed, 29 skipped`
  - `keep/test-9-the-whole-suite-with-an-empty-state-directory-after-the-second-merge.log`:
    `1424 tests run: 1424 passed, 29 skipped`
  - `keep/test-10-the-whole-suite-after-the-third-merge-of-main.log`:
    `1424 tests run: 1424 passed, 29 skipped`
- `mise run //package/cargo-shadow/cli:lint`:
  `Finished 'dev' profile ... in 6.21s`,
  and again `Finished 'dev' profile [unoptimized + partial debuginfo] target(s) in 0.04s`
  (`keep/lint-1-after-the-merge-of-main.log`).
- `mise run //package/cargo-shadow/cli:lint:clippy`:
  `Finished 'release' profile [optimized] target(s) in 2.90s` (`keep/clippy-1-...`),
  `... in 4.51s` (`keep/clippy-7-after-the-code-line-budget-fix.log`),
  `... in 4.02s` after the second merge (`keep/clippy-8-after-the-second-merge-of-main.log`),
  and `... in 0.16s` after the third (`keep/clippy-9-after-the-third-merge-of-main.log`),
  with `mise run //package/cargo-shadow/cli:lint` answering `Finished 'dev' profile ... in 2.11s`
  (`keep/lint-2-after-the-third-merge-of-main.log`).
  Two red runs of it are kept whole rather than written over:
  `keep/clippy-2-after-the-mends.log` (three errors in a test:
  a `&Own` where a `&Path` was asked for,
  and a test whose body had lost its `root`),
  and `keep/clippy-3-after-the-first-mend-fixes.log`,
  whose three errors are `shadow_unrelated`,
  because a statement landed inside the test before the one it was meant for.
- `mise exec -- monochromatic-lint <files>` over every file this round changed,
  the thirteen `git diff --name-only origin/main...HEAD` names,
  and over this page on its own:
  no finding lies on a line this round wrote,
  and this page has none at all.
  What the run reports elsewhere is one finding per line an earlier round wrote
  (the whole output is `keep/linter-1-on-every-file-this-round-changed.jsonl`):
  - two `markdown/semantic-line-breaks` errors in `src/lean_progress.rs`,
    on prose of the 6845 round,
    at the same lines when the file is taken from `origin/main`
  - three `markdown/semantic-line-breaks-at-no-boundary` warnings in `src/test_scratch.rs`,
    on prose of commits `18373068b4` and `24b16306d0` of 2026-11-30
  - two in `src/lean_idle_trees_tests.rs` and one in `src/lean_rustup_toolchains_tests.rs`,
    all on prose of those two commits
  - `rust/avoidable-closure` unable to check the package at all,
    because `cargo dylint` cannot build `dylint_linting` against this tree's pinned nightly (E0603 in that crate),
    which is the same on `origin/main`;
    this is the run `mise run lint:monochromatic-lint` makes
    (it sets `RUSTUP_TOOLCHAIN` and warms the Dylint driver),
    and it ends red on that one finding for every file of the package.
- `pandoc --from=gfm --to=html5` on this page,
  read once rendered.
- The release build carries no guard:
  `grep --text --count "resolved this tool's own state directory" target/release/cargo-shadow` answers `0`,
  and the same command over the library's test binary answers `2` (the guard's message and its control's expected text).

## What this round did not verify, and why

- Which session wrote this account's clock record at `2026-12-02T01:35:52Z`.
  Nothing on this machine records who wrote a file,
  and the round may not read another session's environment.
  What is measured:
  the round's own unguarded run wrote it inside its window,
  and no run of the round after the guard was in the tree moved it.
- That no other suite on this machine reads the account's directory after this branch merges.
  This branch's guard covers the library's own tests;
  a sibling crate's tests,
  and the installed binary's runs outside a test,
  are not this round's subject.
- The count by a second method on the tree as found.
  The empty-folder arm on the *unguarded* tree would name tests whose verdict moved,
  which is the earlier round's 47 and a subset of the 91 by construction,
  and it would cost another build of that tree;
  the guard's refusal is the stronger measure,
  and the write the earlier measure cannot see is shown by the account's own directory (section 5).
- `rust/avoidable-closure`,
  for the reason the run above gives.
- Anything a person would see:
  no release was built,
  published or run against this account's build folders,
  and `cargo-shadow lean run` never ran outside a test.

## What this round chose that the brief did not decide

- **The guard is a `#[cfg(test)]` arm inside the one resolver,
  not a wrapper the tests call.**
  A wrapper could be bypassed by a test that calls the resolver directly,
  so the arm sits where the resolution happens;
  the cost is that `lean_progress.rs` carries test-only lines,
  and the way not taken is that wrapper plus a control that greps the sources for direct calls,
  which cannot follow a call through `pass_now()` or `sweep_and_cap()`.
- **The four-line `if let` and the one-statement `$HOME` fallback.**
  `rust/max-lines` allows 300 code lines and the file had 298 before the guard,
  so the guard's four lines had to displace two.
  The way not taken is a rewrite of the whole environment resolution into one expression,
  which buys the same two lines and changes more release code than one statement does;
  the other way not taken is a `monochromatic-lint` suppression on the length rule,
  which the repository requires to be justified by a document and which this round could not justify.
- **Six tests of `lean_age_pass_tests` hand the pass a directory of their own rather than six `_own_state` bindings
  beside a `None`.**
  Two of them have "no state directory" as their subject and still hand the pass `None`;
  the difference is that the clock the pass reads is now their own,
  which is what the guard would otherwise refuse.
- **The one test whose subject is the resolution states the environment rather than a directory**,
  and asserts both arms of the fallback instead of a suffix of whatever it read.

## What this round did not run, and why

- `mise run toolchain:install` and `pnpm install`:
  no tool was missing,
  and both are out of a round's hands.
- A container or a guest:
  nothing here needs a service manager,
  a mount or a machine of its own;
  every test worked in a folder of its own under the build output,
  with a `HOME` of its own,
  as the crate's own tests already do.
- The repository's whole test fanout (`mise run test`):
  this round changes one package,
  and rule `CM1` sends a narrow change to that package's task.
- `monochromatic-lint` over the whole tree:
  only the files this round touched are its subject.

## The processes, units, containers and guests this round left

None.
Every build,
lint and test ran in a `systemd-run --user --scope` that ended with its command,
the round started no container and no guest,
and `ps` and `systemctl --user list-units` were read at the end for a process or a unit of the round's own:
neither shows one.
