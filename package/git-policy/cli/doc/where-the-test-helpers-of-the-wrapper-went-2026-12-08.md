# Where the test helpers of the wrapper's `src/native/testing` went, and what each one is called now

Status:
unapproved and non-final.
Written by the crate split's round 10 (2026-12-08),
which lifted the Git-free half of `package/git-policy/cli/src/native/testing/` into
`package/disposable-test-folders/core-rust` as `monochromatic-disposable-test-folders`
(`doc/planning/cli-git-source-layout-target-tree.md`,
sections "disposable-test-folders" and "Which libraries are lifted").

The records written before the lift still name the old paths,
because a record of what a round found keeps the text it was written with (`AGENTS.md` rule `WR6`).
This page is where a reader of any of them is sent:
it holds every path that moved,
with the one that holds the same file now.
The files the rows keep in the program are listed at the end,
so a reader who finds a name in neither list knows it was never part of the lift.

## The library's folder

Every path below is under
`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/`,
which this page calls `<the folder>`.
Its index is `<the folder>/mod.rs`,
and it lists its files in the order one may use the next.

## The release files, with the name the placement data gives each

- `src/native/testing/a_child_that_reports_itself.rs` -> `<the folder>/a_child_that_reports_itself.rs`
- `src/native/testing/a_printed_command_and_its_words.rs` -> `<the folder>/a_printed_command_and_its_words.rs`
- `src/native/testing/a_task_of_a_number_the_control_asks_for.rs` -> `<the folder>/a_task_of_a_number_the_control_asks_for.rs`
- `src/native/testing/a_writer_a_nested_namespace_gives_its_number.rs` -> `<the folder>/a_writer_a_nested_namespace_gives_its_number.rs`
- `src/native/testing/argument_limit.rs` -> `<the folder>/argument_limit.rs`
- `src/native/testing/child_ended_with_its_whole_group.rs` -> `<the folder>/child_ended_with_its_whole_group.rs`
- `src/native/testing/child_test_process.rs` -> `<the folder>/child_test_process.rs`
- `src/native/testing/descriptor_limit_child_test_support.rs` -> `<the folder>/descriptor_limit_child_test_support.rs`
- `src/native/testing/disposable_test_folders.rs` -> `<the folder>/disposable_test_folders.rs`
- `src/native/testing/file_size_limit_child_test_support.rs` -> `<the folder>/file_size_limit_child_test_support.rs`
- `src/native/testing/fixture_executable.rs` -> `<the folder>/fixture_executable.rs`
- `src/native/testing/fixture_inode.rs` -> `<the folder>/fixture_inode.rs`
- `src/native/testing/fixture_repository_copy.rs` -> `<the folder>/fixture_repository_copy.rs`
- `src/native/testing/fixture_root_taking_any_name.rs` -> `<the folder>/fixture_root_taking_any_name.rs`
- `src/native/testing/fixture_support_shared_by_both_test_targets.rs` -> `<the folder>/fixture_support_shared_by_both_test_targets.rs`
- `src/native/testing/helper_process_test_support.rs` -> `<the folder>/helper_process_test_support.rs`
- `src/native/testing/mounting_the_proc_of_this_pid_namespace.rs` -> `<the folder>/mounting_the_proc_of_this_pid_namespace.rs`
- `src/native/testing/no_threads_child_test_support.rs` -> `<the folder>/no_threads_child_test_support.rs`
- `src/native/testing/pid_namespace_controls_that_ran_elsewhere.rs` -> `<the folder>/pid_namespace_controls_that_ran_elsewhere.rs`
- `src/native/testing/root_namespace_test_support.rs` -> `<the folder>/root_namespace_test_support.rs`
- `src/native/testing/run_progress.rs` -> `<the folder>/run_progress.rs`
- `src/native/testing/run_progress_ending.rs` -> `<the folder>/run_progress_ending.rs`
- `src/native/testing/run_progress_judge.rs` -> `<the folder>/run_progress_judge.rs`
- `src/native/testing/run_progress_look_figures.rs` -> `<the folder>/run_progress_look_figures.rs`
- `src/native/testing/run_progress_one_look.rs` -> `<the folder>/run_progress_one_look.rs`
- `src/native/testing/run_progress_readers.rs` -> `<the folder>/run_progress_readers.rs`
- `src/native/testing/run_progress_watchdog.rs` -> `<the folder>/run_progress_watchdog.rs`
- `src/native/testing/signal_disposition_of_the_process.rs` -> `<the folder>/signal_disposition_of_the_process.rs`
- `src/native/testing/strace_the_controls_run_under.rs` -> `<the folder>/strace_the_controls_run_under.rs`
- `src/native/testing/test_alive.rs` -> `<the folder>/test_alive.rs`
- `src/native/testing/test_process_owner.rs` -> `<the folder>/test_process_owner.rs`
- `src/native/testing/test_support_wait_bounds.rs` -> `<the folder>/the_bounds_a_controls_wait_gives_up_under.rs`
- `src/native/testing/text_without_the_paths_a_fixture_chose.rs` -> `<the folder>/text_without_the_paths_a_fixture_chose.rs`
- `src/native/testing/ticker_beside_a_wait.rs` -> `<the folder>/ticker_beside_a_wait.rs`
- `src/native/testing/umask_child_test_support.rs` -> `<the folder>/umask_child_test_support.rs`

One of those thirty-five also changed its name:
`test_support_wait_bounds.rs` holds the bounds a control's wait gives up under,
and its placement row calls it `the_bounds_a_controls_wait_gives_up_under`,
so a search for the old name finds this line and no file.

## The sidecars that followed their subject

- `src/native/testing/a_writer_a_nested_namespace_gives_its_number_tests.rs` -> `<the folder>/a_writer_a_nested_namespace_gives_its_number_tests.rs`
- `src/native/testing/no_threads_child_test_support_tests.rs` -> `<the folder>/no_threads_child_test_support_tests.rs`
- `src/native/testing/pid_namespace_controls_that_ran_elsewhere_tests.rs` -> `<the folder>/pid_namespace_controls_that_ran_elsewhere_tests.rs`
- `src/native/testing/run_progress_tests.rs` -> `<the folder>/run_progress_tests.rs`
- `src/native/testing/strace_the_controls_run_under_tests.rs` -> `<the folder>/strace_the_controls_run_under_tests.rs`
- `src/native/testing/text_without_the_paths_a_fixture_chose_tests.rs` -> `<the folder>/text_without_the_paths_a_fixture_chose_tests.rs`

## The two sidecars that stayed, and the names they took

Neither could follow its subject,
because each reads the program:
the first needs the quoting of the program's own repair folder,
and the second builds a repository through the program's own Git fixture.
A name ending in `_tests.rs` is a sidecar that follows a subject,
so each took a name that is none,
and a decided row of its own.

- `src/native/testing/a_printed_command_and_its_words_tests.rs` -> `src/native/testing/the_words_a_printed_command_holds_tests.rs`
- `src/native/testing/fixture_repository_copy_tests.rs` -> `src/native/testing/copying_a_fixture_repository_tests.rs`

## The files the rows keep in the program

These name a Git command,
a program module or a wrapper type,
so the lift left them where they stand:
`a_blob_name_the_host_git_gives.rs`,
`a_copy_journal_a_control_writes.rs`,
`a_fixture_configuration_only_this_account_may_write.rs`,
`a_journal_socket_of_a_control.rs`,
`a_planted_plans_snapshot_line.rs`,
`an_arm_that_ends_nothing.rs`,
`fixture_content_decision.rs`,
`fixture_environment_naming_a_cache_place.rs`,
`fixture_git_bounded_query.rs`,
`fixture_git_commands.rs`,
`fixture_git_commands_with_no_account_setting.rs`,
`fixture_git_pipes_read_beside_the_query.rs`,
`fixture_git_query_answer.rs`,
`fixture_git_query_bounds.rs`,
`fixture_git_query_ending.rs`,
`fixture_notice_sinks.rs`,
`fixture_repository_makers.rs`,
`fixture_root_taking_any_name_of_unit_tests.rs`,
`fixture_zfs_binding_record.rs`,
`mounted_dataset_table.rs`,
`parallel_test_support.rs`,
`process_wide_state_child_test_support.rs`,
`real_git_lfs_the_run_requires.rs`,
`recording_git.rs`,
`runtime_directory_folders.rs`,
`smart_http_support.rs`,
`standing_slot_mounts.rs`,
`test_support.rs`,
`test_support_dead_copy_owner.rs`,
`the_destruction_plan_a_control_plants.rs`,
`the_unit_files_an_earlier_release_left.rs`,
with the sidecars that stay beside them.

## How a program file names a lifted item

A program file writes the library's path,
and the library's own index names each file:

```text
monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::
    <file>::<item>
```

`src/native/testing/test_support.rs` keeps the names its callers already wrote and reads them from the library,
so a `crate::testing::test_support::fixture` path still names the same function.

## The three placement rows this round moved

`run_progress_one_look`,
`run_progress_readers` and `run_progress_watchdog` were placed in `starting-and-watching-programs`.
They move with `run_progress.rs`,
which declares all three,
because the folder's own `arm_watchdog` and wait bounds reach the run's judgment through them,
and a library
that may use no crate of ours cannot hold half of one module tree.
Their rows say so,
and this page names them so a reader of the round's record is not surprised by a count of thirty-eight.

## The eight unbounded test waits that left with the library

The plan decides that a ledger line follows its file when the file is lifted,
and that the guard
that reads `src/source_guard/test_waits_not_yet_bounded.txt` reads the lifted packages' sources too
(`doc/planning/cli-git-source-layout-target-tree.md`,
decided 2026-12-08T02:33:03-05:00).
The brief `git-policy-cli-the-guard-of-the-unbounded-test-waits-reads-the-lifted-packages-test-source` widens that walk.
Until it does,
the eight waits this round carried out of the program stand in no scan,
and this list is where they are held,
with each one's file under
`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/`
and the line the package holds it at:

- `a_child_that_reports_itself.rs`,
  line 263,
  `passed_after_being_told`,
  `.wait(`;
- `a_writer_a_nested_namespace_gives_its_number.rs`,
  line 506,
  `drop`,
  `.wait(`;
- `child_ended_with_its_whole_group.rs`,
  line 36,
  `end_with_its_group`,
  `.wait(`;
- `child_test_process.rs`,
  line 417,
  `finished`,
  `.wait(`;
- `root_namespace_test_support.rs`,
  line 119,
  `this_host_makes_user_namespaces`,
  `.output(`;
- `run_progress_tests.rs`,
  line 823,
  `the_started_process_verdict`,
  `.wait(`;
- `run_progress_tests.rs`,
  line 1368,
  `child_that_leaves_a_pipe_holder`,
  `.status(`;
- `strace_the_controls_run_under.rs`,
  line 86,
  `runnable_strace`,
  `.output(`.

The entries `HELPERS_IN_SCOPE` and `fixture_executable` left that guard with the files they named,
and this round leaves them out:
both are the guard's own judgement about a helper the program keeps,
not a wait the ledger would count.

## The linter debt this round moved with the files

`monochromatic-lint.config.jsonc` puts `package/disposable-test-folders/core-rust/src/**/*.rs` under the "old-gate-scope" block,
whose one rule turns `rust/require-rustdoc` off.
The exemption is debt that moved with the files,
not a loosening:
every one of those files stood under the same block at `package/git-policy/cli/src/native/testing/`.
The count the round's own comment names,
43 doc comments the package owes,
may only go down:
a file that gains its TSDoc leaves the block,
and the four lifts that follow add their own line the same way,
as debt and never as a decision.
