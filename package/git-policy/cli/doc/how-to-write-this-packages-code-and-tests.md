# How to write this package's code and tests

Every agent round that writes code or tests in `package/git-policy/cli` reads this file whole before its first edit.
It exists because rounds were briefed on what to build and how to prove it,
but not on how to write the code,
and the debt that left was measured on 2026-11-25:
two tests shared one fixture folder,
a test's stand-in child outlived its test and held the run's output open for 45 minutes,
and a test's signal reached its own test binary.
The owner,
that day:
"So pay the debt."

This guide adds to the repository's skill for writing code in a language other than TypeScript,
`.agents/skills/dum-dum-non-ts/SKILL.md`,
which sets the code's shape (the simplest constructs) and its comments (the What,
Why and Gotcha template the crate uses);
load that skill before your first Rust edit,
then write by both.
What follows is what that skill does not cover:
how this crate's tests and children behave.

## Tests hold as threads of one process

`cargo test --lib` runs a module's tests as threads of one process,
and that is how rounds run them on this host.
The container gate runs each test in a process of its own,
so a test that only holds alone passes the gate and fails every threaded run.
Before you report,
run each module you touched threaded
(`cargo test --locked --offline --lib --features test-only-switches <module> -- --skip guest --skip _arm_tests`,
default threads,
guest arms skipped) and name the run's `test result` line.
Run also the module of every control that asserts the answer or the words you changed,
wherever it lives:
search `src` for the sentence or for the step's call with `rg`,
and run each module the search finds beside the modules you touched,
whatever type the commit carries.
On 2026-11-28 a change to what an unforced removal answers left controls of another folder,
`invocation::entry::slot_refusal_spellings`,
failing on `main` (issue 6697),
because the round that made it ran only the modules whose files it had edited;
and a commit typed as documentation rewrote a sentence the release prints,
which a control of that sentence's own module pinned.
The `test-only-switches` feature is what lets a control arm a `CLI_GIT_TEST_ONLY_*` variable,
which a build without it never reads (`src/waits_logs_names_and_checksums_used_everywhere/the_one_read_every_test_only_switch_of_the_program_goes_through/test_only_switches.rs`);
`native.test.host` and the gate pass it,
and the one control that proves a release ignores the switches,
`testing::no_switch_is_read_without_its_feature`,
runs in a build without it.
A test that passes alone and fails threaded is a defect of that test until a measurement shows otherwise
(`AGENTS.md`'s SUF);
report its cause,
never host load.

No round runs the whole library on this host.
Measured on 2026-11-25:
a whole-library threaded run hangs in `process::child_awaited_until_it_exits_the_stop_or_the_ceiling`
and fails three `process::signal_relay` tests on `main`'s own code,
so a round runs the modules it touched and the whole container gate stands in for a whole-library run.
A combined run's output can also carry a `panicked at` line from a thread named `git-policy-worker`
that is not a failure of the run:
the fault-limit controls start the wrapper or the service as a child process on purpose
(`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_fault_limits_tests.rs`),
and that child's runtime thread carries the name (`package/parallel-work-within-a-budget/core-rust/src/running_independent_jobs_side_by_side/lazy_runtime.rs`).
Read the test's own result line before counting such a line as a failure.

## Nothing a test changes may be process-wide

Threads share the process,
so a test never changes the current directory,
the environment,
the umask,
a signal's disposition or a resource limit of its own process.
Give them to the child it starts instead (`Command::current_dir`,
`env`,
`env_clear`,
a `pre_exec` that only calls async-signal-safe functions).
Issue 6454 removed the current-directory changes;
keep them out.

A file that appears in the package folder after a run is a shell line's slip,
not a control's write:
no source of this crate writes a path relative to the process's directory,
and `src/checking_the_source_tree_against_the_rules/no_test_changes_the_process_directory_tests.rs` fails on `set_current_dir(`,
the only call that would make one
(issue 6649,
a file of 17 bytes named `add_route` that a round of 2026-11-28 met and could not trace;
read against `main` on 2026-12-07).

The file creation mask is one of those facts,
so a fixture that writes a file a reader judges must state that file's mode itself.
`std::fs::write` takes a new file's mode from the mask and from nothing else:
a record came out `0644` on a runner whose mask is `022`,
and `0664` on one whose mask is `002`,
so one control proved the reader's ordinary refusal on one machine,
its group-writable refusal on the next,
and named neither (issue 6904).
`src/your_settings_for_this_wrapper/the_settings_file_cli_git_config_jsonc/a_fixture_configuration_only_this_account_may_write.rs` states a configuration's mode,
and the two unreadable record fixtures state a binding record's with the crate's own routine,
`protect_path(path, PRIVATE_FILE_MODE)`,
in `src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/entry_slot_refusals_read_every_spelling_tests.rs` and
`src/extra_working_folders_for_one_project/copying_ignored_files_around_one_git_command/worktree_removal_of_a_bound_clone_tests.rs`:
the crate's rule for a record is `0600`,
`src/making_and_mounting_a_worktree_clone/the_record_and_the_lock_the_zfs_clone_route_keeps/registration_home.rs`.

A signal's disposition is one of those facts,
and the standard library hands the test process its first one:
it sets `SIGPIPE` to its ignore at the start of every Rust program
(`library/std/src/sys/pal/unix/mod.rs:181`),
so a write to a pipe nobody reads only answers `EPIPE`.
A start that cannot run its program puts that default back in the process that tried it:
`Command::exec` runs the standard library's `do_exec` in the caller,
not in a child
(`library/std/src/sys/process/unix/unix.rs:374`),
so `forwarding::replace_process_with_real_git` and `push::start_retry::exec_retrying`
leave `SIGPIPE` at its default when the program is missing or the start is refused,
and every later write to a broken pipe ends every thread of the run
(issue 6604:
a threaded run of ten library modules ended with `signal: 13` after 2,985 of its 7,764 tests,
and the two controls that ran such a start were `src/running_the_real_git_program/running_a_git_command_reading_its_answers_and_naming_git_processes/starting_git_with_the_callers_arguments_tests.rs`'s `unstartable_program_is_an_error`
and `package/starting-and-watching-programs/core-rust/src/a_start_that_is_tried_again_and_output_that_outlives_the_command/start_retry_tests.rs`'s `a_failed_exec_returns_its_error_and_puts_the_signal_action_back`,
which bore its earlier name until 2026-11-27;
the measurement is in `doc/troubleshooting/rust-exec-leaves-sigpipe-at-its-default-in-the-calling-process.md`).
So a control that runs one of those starts,
or a body that ends the process by a signal
(`forwarding::end_as_git_ended`,
`src/asking_the_commit_service_to_save_a_commit/what_one_commit_is_made_of_and_the_record_of_its_attempt/service_commit_input_notes_and_embedded_commit.rs`'s `print_summary`,
`package/starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stop_of_the_service_noticed_by_its_children.rs`'s `end_by_the_signal`),
runs its body in a child of its own (`package/parallel-work-within-a-budget/core-rust/src/running_independent_jobs_side_by_side/process_wide_state_child_test_support.rs`),
reads the action in place before and after with `sigaction` and a null new action
(`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/signal_disposition_of_the_process.rs`),
and `src/checking_the_source_tree_against_the_rules/no_control_leaves_sigpipe_at_its_default_tests.rs` refuses a control that does not.
A control that only reads an action changes nothing,
so it may run in the run's own process.

The same holds for what a test reads:
`crate::run_progress::look` and `look_now` add up every task of this process,
so a control that judges the run's own figures runs its reading in a helper process of the test's own
(`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/helper_process_test_support.rs`),
as issue 6478's descriptor-room control and the `run_progress` controls of issue 6486 do.
The pack decode count is one of them too:
`DECODED_TOTAL` (`src/reading_what_git_saved_on_disk/reading_saved_commits_and_files/reading_a_pack_file.rs`) adds up every entry every pack of this process decoded,
so a control that counts the decodes of its own answer runs its body in a child of its own,
as `repo_read::repo_read_tree_cached::tests::the_directories_the_cache_tree_proves_equal_are_not_read`
and `repo_read::repo_read_query::tests::the_changes_of_a_commit_are_found_without_reading_the_unchanged_directories` do
(issue 6539:
in a threaded run of `repo_read::` the cache tree control counted another test's decodes).
So does a program a control starts that reads standard input:
the run's standard input is the terminal the run was started from,
and a control that starts such a program runs its body in a child of its own,
whose standard input is the null device
(issue 6510's `git add --interactive`,
which printed its `What now>` menu and never ended).

The service's review runner is one more such fact,
and a control hands the code its own instead of starting a child:
`review_item` and its three siblings run the review in `standards_review_run::RUNNER`,
which admits one job and answers every other caller with `Contained::Busy`,
so a threaded run of `service::service_review::tests` failed seven of its sixteen controls
while the gate starts each test in a process of its own and never showed it (issue 6499).
A control declares `static OWN: Containment`
and calls `review_item_in(&OWN, ..)`,
and `src/checking_the_source_tree_against_the_rules/no_control_takes_the_production_runner_tests.rs` refuses a test-only source that takes the
production runner instead.
A control that reviews through the service's real handlers reaches the same runner without naming any of those calls:
`GitHandlers::review` and `GitHandlers::review_awaiting` run their job in it,
so a control that points those handlers' review at a mock gateway hands them a runner of their own,
`with_review_runner(&OWN)`,
and the same guard refuses a control that does not
(issue 6500:
two such controls of `landing::service_work`,
in one process,
answered `1 passed; 1 failed` in each of three runs,
and `2 passed; 0 failed` after the change).

A control that gives this process room for blocking jobs,
holds its bound on them,
or sets any other fact that belongs to the whole process runs its body in a child of its own
(`package/parallel-work-within-a-budget/core-rust/src/running_independent_jobs_side_by_side/process_wide_state_child_test_support.rs`):
the room and the bound are made once for a process,
so two controls of a threaded run cannot both have theirs,
and a run that shares one process left eight of them deadlocked holding each other's places (issue 6487).
That helper is `run_the_body_in_a_child_of_its_own`,
and it starts the test binary on that one test through
`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/child_test_process.rs`,
where it is the only test that process runs,
and the parent's assertion is the child's one passing test.
The setters refuse in any other process and name the starter,
as the descriptor limit's setter does.
The setter of the descriptor limit takes `leave_free(room)` beside it,
because that limit bounds descriptor numbers and not the count of open ones:
a gap an inherited sparse table left below the count stays free under a limit made from that count,
so a control that sets the limit and stops there sweeps a wider room than it names
(`doc/troubleshooting/rlimit-nofile-bounds-descriptor-numbers-not-the-open-count.md`).
The environment is one of those facts,
and a control that changes what it names runs its body through `run_the_body_with_an_environment_of_its_own`
in the same file,
which adds the variables the control states and removes the ones it names.
The route a hand-over finds the commit service by reads two facts of the session,
and a test build reads them from one place only,
`src/what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/session_runtime_directory_and_bus_address.rs`:
an inherited `XDG_RUNTIME_DIR` or `DBUS_SESSION_BUS_ADDRESS` is not read at all,
and the control hands its own in through
`CLI_GIT_TEST_ONLY_SESSION_RUNTIME_DIRECTORY` and `CLI_GIT_TEST_ONLY_SESSION_BUS_ADDRESS`,
which that file reads in place of the inherited pair.
So a body whose control hands in nothing has no route,
and `src/checking_the_source_tree_against_the_rules/no_release_read_of_the_session_places_tests.rs` refuses any other read of either name.
A build made for tests also offers the manager no program of its own:
the executable a process remembers is not compiled there,
because in a test process it is the test binary
(issue 6586:
before that,
a control that handed a trash over wrote its fixture's units into `/run/user/<n>/systemd/user/`,
pointed the account-wide program link at the test binary,
and had the manager run libtest for the fixture five times until the start limit hit,
which is what issue 6582's two controls first met).
So a control whose body routes a hand-over hands in a fixture runtime directory and no bus,
as `worktree_copying`'s two hand-over controls do,
and the hand-over fails with "no commit service can be started from this session",
which is the world those controls are about.
The merge that added the two switches changes a real run in three edge cases:
a runtime directory whose name is not UTF-8 is used where it was ignored,
an empty bus address is passed on and treated as before,
and an empty `XDG_RUNTIME_DIR` on the ZFS add route is refused as not set.
A control whose subject is a route with a program in it passes one to `choose_route` itself,
and `src/asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/service_route_tests.rs` holds both kinds.
A child also inherits the records its parent holds,
so a control whose body reads the chain record closes the record it inherited before it makes its own
(`src/waits_logs_names_and_checksums_used_everywhere/the_chain_of_starts_and_the_cached_git_version/started_as_git_tests.rs`,
issue 6514):
the lookup answers with the first descriptor of that name in `/proc/self/fd`,
and a process holding two read the test process's record rather than the one the control wrote.
A control's child that asks about the chain closes the record it inherited before it asks,
because a marker in that record names a live process above the child,
and the guard reads that start as the child's own chain
(`src/what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/forwarded_git_failed_start_tests.rs`,
issue 6665):
the threaded run of the module met it twice on 2026-11-28,
once through a read of the repository and once through a child a test process waited for,
and `a_child_of_this_test_reads_no_chain_record_another_test_made`
plants each of those markers on purpose to show the answer does not depend on one.
The switch that keeps a control's durability syncs in the page cache is one of those facts:
it belongs to the process,
so a control that sets it runs its body in a child,
and without that a control that proves a sync was refused fails by which test ran first
(issue 6498,
`src/waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/private_storage_syncs_test_support.rs`).
A stand-in for a runtime that refused every thread,
or for a build that outlasted its deadline,
is one too
(`package/parallel-work-within-a-budget/core-rust/src/running_independent_jobs_side_by_side/lazy_runtime.rs`):
`tasks_can_run` and `built_flavor` answer for the whole process,
so a control that arms one runs its body in a child,
and both setters refuse outside it (issue 6511).
A descriptor a control holds open is one of those facts as well,
because a fork copies the whole descriptor table,
and an advisory kernel lock lasts until every copy of its open file description is closed:
a child another test's thread starts between the control's `open` and its `close` keeps the control's `flock`
after the control dropped its own descriptor,
so the older-release conversion control runs its body in a child of its own
(`src/extra_working_folders_for_one_project/converting_a_linked_worktree/worktree_convert_ownership_tests.rs`,
issue 6536).
Measured 2026-11-26 by planting that fork in the control:
the forked child held a copy of the control's descriptor naming `cli-git-convert.lock`,
`/proc/locks` still named the lock once the control closed its own descriptor,
and the second call skipped with "a command of release 0.5.20 or older holds" it.
The window is only the fork to the child's exec,
where the standard library's close-on-exec flag closes the copy,
and a host under load stretches it.
The journal's lock of the fold of an earlier log is one more of those,
and its copy outlives the fork:
`src/waits_logs_names_and_checksums_used_everywhere/adding_the_lines_of_an_earlier_log_to_the_current_log/earlier_log_lines_added_to_current_log.rs` takes an `flock` on the journal for one fold and drops it as the
fold answers,
and a child forked while it was held keeps it without an `exec` to close anything,
so a control that folds one log twice met `LogFold::Busy` where it asserts `LogFold::Folded`.
Measured 2026-11-27 by planting that fork in the control of a log that keeps growing:
`/proc/locks` still named `FLOCK ADVISORY WRITE` for the journal's inode once the control closed its own descriptor,
the next fold answered `left: Busy` against `right: Folded`,
and the same fold answered `Folded` once the planted process was ended.
So every control of that file that folds one log twice runs its body in a child of its own,
and `src/checking_the_source_tree_against_the_rules/no_control_folds_a_log_twice_in_the_run_tests.rs` refuses one that does not
(issue 6602).
The preparation's named steps are one ledger of the whole process too
(`src/reading_what_a_commit_would_save/building_the_private_index_keeping_the_timing_figures_and_making_the_message/prepare_work_spans.rs`):
every preparation notes into it and every timing record empties it,
so a control that counts them runs its body in a child of its own,
and a control that names the ledger without one fails
`src/checking_the_source_tree_against_the_rules/no_control_reads_the_preparation_steps_in_the_run_tests.rs`
(issue 6507).
The commit's four figure ledgers are the same shape
(`src/reading_what_a_commit_would_save/building_the_private_index_keeping_the_timing_figures_and_making_the_message/commit_index_builds.rs`,
`src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_prepare_part_durations.rs`,
`src/reading_what_a_commit_would_save/building_the_private_index_keeping_the_timing_figures_and_making_the_message/commit_build_part_durations.rs` and `src/running_the_real_git_program/the_decisions_records_and_answer_of_one_git_step/transaction_step_durations.rs`,
which `step_time_between` reads while a stretch is open),
so a control that counts its own command's figures runs its body in a child of its own,
and one that names any of them without one fails `src/checking_the_source_tree_against_the_rules/no_control_reads_the_commit_ledgers_in_the_run_tests.rs`
(issue 6509).
The add timing record is one list of the whole process as well
(`src/waits_logs_names_and_checksums_used_everywhere/recording_where_worktree_add_spent_its_time/add_timing_steps.rs`:
`begin` replaces its empty list and `finish` takes it),
and beginning a recording also publishes the step the add's standing notice names,
so a control that begins one runs its body in a child of its own
(`src/waits_logs_names_and_checksums_used_everywhere/recording_where_worktree_add_spent_its_time/add_standing_notice_tests.rs`),
and a control that ran its body beside another's recording read a line holding none of its own work
(issue 6532).
No `source_guard` ban covers that record yet:
the scan such a ban is built on reads every test-only source,
and seven controls of four other files still begin a recording in the run's own process
(`src/waits_logs_names_and_checksums_used_everywhere/recording_where_worktree_add_spent_its_time/add_standing_notice_tests.rs` is issue 6533's,
`src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_tests.rs`,
`src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_ladder_finish_tests.rs` and `src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_ladder_target_tree_skip_tests.rs`).
The two windows a notice reads are one window for the process as well,
so a control that steps a notice takes them before it starts
(`take_the_windows_a_notice_control_reads` in `src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/native_commit_waiting_notice_tests.rs`),
and a control that names `step_started(` without a window of its own fails
`src/checking_the_source_tree_against_the_rules/notice_controls_take_their_window_tests.rs`
(issue 6509).
A control that asserts this process has no descendant left owns a child for the same reason:
every other test's child is a descendant of the same process.
A child makes its own fixtures;
nothing here counts this process's descriptors.
A threaded run moves those counters on other tests' threads,
and the comparison then fails on a figure the control never named
(issues 6511 and 6545).
The four share one comparison,
`the_figures_did_not_move` in `package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/run_progress_tests.rs`,
which refuses a look where a task that is not the control's own moved between two looks
and says which helper runs the body alone.
The thread count of the process is one of those figures,
so `renewals_running_at_once_start_no_thread_each` reads it in a child of its own
(`package/parallel-work-within-a-budget/core-rust/src/running_independent_jobs_side_by_side/process_wide_state_child_test_support.rs`).
And the same rule covers a count of the tasks a control started:
the renewal makes the count of its one task's ending and hands the control a share of it
(`service_claim_renewal_running.rs`,
`ClaimRenewal::endings`),
so a control reads the endings of the task it made and never a count the whole test process shares
(issue 6526).
And a control that asserts how many workers a run's budget allows names the host that budget is derived from,
as `A_HOST_THAT_BOUNDS_NO_WORKER` in `src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_slices.rs` does,
because `HostResources::read` answers the live machine:
the threads it reports are the smaller of the affinity mask and the control group's CPU quota,
so a run in a scope capped below two processors answers one worker,
and a control that read it asserted on the cap the run happened to carry rather than on its fixture
(issue 6537;
the quota's effect on `available_parallelism` is measured in
`doc/troubleshooting/container-nproc-ignores-cpu-quota.md`).
A round's widths are that same answer,
and its memory figure is the one a control trips over:
`HostResources::read` takes the free bytes of this process's control group,
and the page cache a build wrote inside that group is charged to it,
so a run in a capped scope reads no headroom at all and every batch runs one item at a time
(measured for issue 6567:
a threaded `landing::` run whose build filled a 10 GB cap read `memory_available: Some(0)`,
and both side-by-side controls of `src/the_background_commit_helper/after_commit_work_of_the_service/service_work_items_side_by_side_tests.rs` then saw one item inside the
handler;
the same run with a warm build read 23.5 GB free and passed,
`doc/troubleshooting/cgroup-free-memory-counts-the-page-cache-a-build-wrote.md`).
So the batches are sized by a host the caller states:
`drain_pending_awaiting` and `drain_the_slow_work_awaiting` take where the host comes from
(`TheHostOfABatch`,
`package/parallel-work-within-a-budget/core-rust/src/running_independent_jobs_side_by_side/how_many_jobs_may_run_together.rs`),
the shipped round and the slow lane name the machine itself,
so each batch reads it where the batch is sized and not before the round's earlier work ran,
and a control that needs two items beside each other states a host of its own
(`TheHostOfABatch::Stated(A_HOST_THAT_BOUNDS_NO_BATCH)`),
as a control whose subject is a batch that keeps its turn states one that puts a single item at a time
(`TheHostOfABatch::Stated(A_HOST_THAT_RUNS_ONE_ITEM_AT_A_TIME)`),
both hosts in `src/the_background_commit_helper/after_commit_work_of_the_service/service_work_items_side_by_side.rs`.
A control counts those readings (`machine_reads_for_a_control`) to prove a batch reads where it is sized,
and a count of the whole process is read in a child of the control's own.
A width a control states for the whole process
(`hold_the_width_to`,
`src/the_background_commit_helper/after_commit_work_of_the_service/service_work_items_side_by_side.rs`) is a measurement's alone,
because every other test of the run reads it too:
that value was held at one by `a_round_starts_no_housekeeping_item_of_a_batch_after_its_slice_is_spent`
while the side-by-side controls of the same process read it (issue 6567).

The service's stop is one such fact
(`package/starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stop_of_the_service_noticed_by_its_children.rs`):
the signal the handler recorded,
the pipe it wakes the shutdown through,
the level every waiter reads and the count of unfinished work are statics of the whole test process,
so a control that records a stop,
prepares to notice one or reads them runs its body in a child of its own
(`package/parallel-work-within-a-budget/core-rust/src/running_independent_jobs_side_by_side/process_wide_state_child_test_support.rs`),
and so does a control that starts a step a recorded stop would refuse
(`package/starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/passing_signals_to_the_child_tests.rs`).
A threaded `push::` run failed 110 of its 600 tests and a threaded `process::` run failed eleven on 2026-11-26
(issues 6530 and 6531),
because the stop one control recorded was the stop every other control then read.
Measured on 2026-11-27:
a threaded run of `process::stop_of_the_service_noticed_by_its_children::tests` answered
`test result: FAILED. 2 passed; 8 failed`,
and `a_process_that_never_prepared_counts_nothing_and_refuses_nothing` recorded the stop first,
after which every control that needed to record its own found one already there.

A control that holds a fault point of the service
(`service_fault_hooks_test_support.rs`) names the instance it owns in the point itself:
the directory whose instance is read,
the plan the start reads,
the request whose beat reads its note,
the repository a note is written about,
or the record whose trash is emptied
(`instance_read_point`,
`note_read_point`,
`read_at_a_start_point`,
`next_service_note_point`,
`inside_a_slow_step_point`).
The holds are a list of the whole process,
so one slot for a run held nothing of a second control,
and the module of three heartbeat controls failed all three (issue 6497);
the registry refuses a second live hold of one point and names the composition the control must make,
so a control that names one point twice fails at its own first line instead of in another control's wait.

## A control that wants a namespace of its own holds in the gate's container

A control that starts a child under `unshare`,
with the flags `--user --map-root-user --pid --fork --mount --propagation private`,
mounts the procfs of the new PID namespace itself,
with `proc -o subset=pid`,
and never asks `unshare` for `--mount-proc`:
the gate's container overmounts parts of its own `/proc`
(`/proc/sys` read-only among them,
and locked against unmounting),
so the kernel's visibility check refuses a full procfs mount in a user namespace there
(`FS_USERNS_MOUNT_RESTRICTED`,
`proc(5)` "Mount restrictions",
and `doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`),
and a control that needs a number of the namespace's choosing asks for it at the task's own creation
with `clone3(2)`'s `set_tid`,
because `subset=pid` shows no `/proc/sys` and so no `/proc/sys/kernel/ns_last_pid`
(`blocker_end_tests.rs`).
A control that wants a full procfs,
or a writable `/proc/sys`,
fails in the gate's container
or skips where its code lets a refusal pass;
the round that writes one measures it there before it reports.

## One fixture folder per test

A test takes its folder from `src/the_real_git_and_the_stand_ins_a_control_starts/git_fixtures_shared_by_the_controls.rs` (`fixture`),
over `package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/disposable_test_folders.rs` (`fixture_with_prefix`).
`fixture(name)` names the folder `native-unit-<process id>-<the number this call took>-<name>`,
so every call gets a folder of its own:
before the number was there,
two tests that passed one name shared one folder in one process,
and each deleted the other's live folder:
`lock::index_writer_forward`'s two signal tests did,
failing with `DirectoryNotEmpty` and with a `create_dir` panic.
The binary test target's own helper names its folders the same way
(`native-binary-<process id>-<the number this call took>-<name>`,
`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_fixture_directories.rs`).
Never write a fixed path outside the fixture root (no `/tmp`,
no shared name under the build folder).

A fixture is removed through `test_support::remove`,
which waits `REMOVAL_TRIES` pauses of `REMOVAL_PAUSE` while the tree still gains entries
and,
when the tries run out,
fails with every name the fixture still holds,
each with what it is.
A landing does not write on its own thread alone:
`land_group` starts the shadow pool's fill,
the scratch sweep and a shadow drawn ahead on threads of their own,
and the blocking pool makes the markers the next batches' locks are made from,
each of them after the landing has answered.
Measured 2026-11-27 (issue 6568):
the draw made `monochromatic-git-policy-cli-shadow-drawn/main/drawn-<uuid>` inside a control's fixture `.git`
5 ms after the landing returned,
and a teardown that met it mid-write failed with `DirectoryNotEmpty` beside no entry at all,
so the round that met it could not name the writer.
A folder that has to be short,
because a socket's path must fit one socket address,
comes from `runtime_directory_folders.rs`'s `runtime_directory_parent`:
it picks the longest place this account offers that leaves room for the folder's name,
makes the folder exclusively under a random token,
and hands it to the thread's fixtures,
which remove it however the control ends.
No control builds that folder under the home directory itself:
the helper the hung-write controls used put `hw-<process id>-<name>` under the real `~/temp/agent`,
and every control that panicked or failed left one there:
34 of them by 2026-11-27 (issue 6561).

A fixture's overlay names the place the wrapper records what it learned about the real Git in:
`test_support::cache_home` makes one folder of the thread's own,
and `isolated_overlay` names it as `XDG_CACHE_HOME` beside the configuration's own variables.
The wrapper learns where that Git's system configuration and attributes files are,
and records the answer under that place,
so a control's work writes a file of its fixture and never `~/.cache/monochromatic-git-policy-cli`,
and it reads none another session made (issue 6571).
A service whose work runs in the test process reads those facts through `for_context`,
which builds them from the process's variables with the context's overlay over them,
and a control that hands the writing code no place of its own writes the person's home cache:
`src/the_real_git_and_the_stand_ins_a_control_starts/git_fixtures_shared_by_the_controls_tests.rs`'s `the_cache_place_a_fixture_hands_its_work_is_a_folder_of_its_fixture`
starts that code and refuses a place outside the fixture root.

The service's own removal of a whole worktree is the other route,
and it resolves its Git from the process's environment when no caller hands it a setup:
`the_service_git` takes `Option<&GitContext>`,
the release's `delete_subvolume_of` passes `None`,
and every control of that removal passes `Some(&git_context())` to `delete_subvolume_of_with`.
`worktree::worktree_remove_hand_over::tests::a_removal_a_control_starts_writes_nothing_into_the_home_or_the_cache_place_it_was_given`
runs one removal in a child whose `HOME` and `XDG_CACHE_HOME` are empty fixture folders,
and fails when the removal writes below either of them or below this account's own cache place.
`repo_read::repo_read_hook::tests::the_cache_place_a_request_names_wins_over_the_one_this_process_names`
pins the other half:
`attempt` builds the environment its scope and its cache place are read from with `environment_with_overlay`,
so a name the caller's overlay sets wins over this process's own.

A body handed to `run_the_body_in_a_child_of_its_own`,
`run_the_body_where_no_thread_can_start` or `run_the_body_under_umask`
inherits this account's `HOME` and `XDG_CACHE_HOME`,
so a body that resolves Git from the process's environment would write this account's own cache;
a control that needs either place names both through `run_the_body_with_an_environment_of_its_own`.

## A scenario fixture keeps its own arrangement

Each scenario's fixture modules under `package/git-policy/cli.e2e/src/` keep that scenario's own recipe and expected outcomes,
such as `scenario_kept_evidence_git_fixture.rs` and `scenario_claim_settlement_fixture.rs`,
rather than one shared declaration.
A rename source is a selected path for the trace replay's planned operations
(`trace_replay_planning.rs`,
`trace_replay_execution.rs`) and a removed path as well,
so a fixture that names both keeps them in first-seen order.

## A control of a migrated tree expects the program's own record folder to change

Every start of this program writes one record per process under `<common git dir>/cli-git-lock-holders/<pid>.<digest>`,
and the next start of any command in that repository removes the records of the processes that have ended
(`lock_holder_record_reads.rs`,
`RecordedHolders::sweep`).
So a control that migrates a checkout and then runs another command in it sees that folder change
without any program of its own writing there:
the migration's record is in both trees after the last copy,
the next command removes the checkout's copy,
and the old tree keeps its own.
Measured 2026-12-01 on one `c3-16-flex` rented machine:
the record of migration process 27412 was written in second 1796137060,
the migration's catch-up was recorded at 1796137061,
one wrapped command removed the checkout's copy of it,
and the carry of `--remove-old` then named it as an entry absent from the checkout,
older than the catch-up,
and refused (issue 6827).
A control of a migrated tree therefore does not assert that the checkout's `.git` is untouched,
and does not treat that folder as a person's entry:
the carry leaves it alone whole,
and the record's text names a birth identity,
a boot and a machine,
so no control quotes it.

## A fixture commits through the standing Git, in an environment that names no session place

On this machine the `git` a run's own `PATH` finds is the wrapper,
which hands a commit to the commit service of the checkout it runs in,
has this account's user manager start one for that checkout,
and points the shared program link at itself as it does.
Measured 2026-11-27 (issue 6620):
the package's TypeScript checks task (then run through `mise`,
now `pants --no-pantsd run //package/git-policy/cli:native.ts-checks`) committed in four fixture checkouts,
each at `~/temp/agent/git-policy-gate-main-tip-<random>/repo`,
through that wrapper;
the manager started four `monochromatic-git-policy-cli@<instance>` services for them at 14:31:32,
and the link named release `0.6.1-alpha.44` until another wrapper command pointed it back at 14:33:15.
The Rust controls read the test-only switches
(`src/what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/session_runtime_directory_and_bus_address.rs`),
and a released wrapper has none of them.

The issue's first suggestion,
a fixture handing its child a runtime directory of its own and no bus address,
does not carry a commit on its own:
a released wrapper given those two refuses the commit outright,
with "This computer cannot start the commit service on demand,
so this commit was not made" (measured the same day with release `0.6.1-alpha.44`),
because the service is the only writer of a commit.
So a fixture that commits starts the standing Git and never the wrapper,
in an environment that names neither `DBUS_SESSION_BUS_ADDRESS` nor `XDG_RUNTIME_DIR`,
and that gives a runtime directory of the fixture's own where the fixture has one to name.
The one definition of it for TypeScript is `package/test-harness/core/src/git-fixture-environment-for-tests.ts`,
which every package's tests can import at `@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts`;
that module is the shared answer,
as `src/what_the_wrapper_and_the_commit_helper_say_to_each_other/reaching_the_service_of_a_worktree/session_runtime_directory_and_bus_address.rs` is for the controls.
A wrapper that found its way back onto a fixture's `PATH` then has no route to this account's manager,
and refuses the commit in the open instead of handing it to a service the manager started for the fixture.

`package/git-policy/cli.container-tests/src/bin/gate_scope_recording_git_stand_in.rs` holds it:
it records whether a bus address reached it and which runtime directory it was given,
and then runs the standing Git,
so the fixture still makes the commits it asked for.
`throwaway_checkout_git_calls_use_the_standing_git_with_no_session_place`
(`package/git-policy/cli.container-tests/tests/gate_scope_corpus/gate_scope_main_tip_cli_cases.rs`)
gives its fixture and the command it relaunches that environment,
puts the stand-in first on the fixture's search path,
and reads that no bus address reached the fixture's `git`,
that every call was given the fixture's own runtime directory,
and that a `git --version` of the fixture names no wrapper.
The gate scope and install fixtures give their children an `XDG_RUNTIME_DIR` of the fixture's own and no `DBUS_SESSION_BUS_ADDRESS`
(`fixture_environment` in `package/git-policy/cli.container-tests/tests/gate_scope_corpus/gate_scope_fixture_support.rs`,
`installation_file_operation_cases.rs` under `package/git-policy/cli.container-tests/tests/installation_steps_fixture_cases/`).

## A plan a control plants comes from the removal's writer

A control that needs a removal's destruction plan plants it through `src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/the_destruction_plan_a_control_plants.rs`,
which builds the plan a removal's first write leaves and publishes it with `PlanFolder::publish`:
the writer holds every field the grammar holds,
and `publish` reads the record back through the grammar's parser before it lands,
so no control can plant a plan the design refuses.
That file is included by `#[path]` in both test targets,
and the files that plant a plan name the writer's items at the modules they stand in,
`worktree_clone_removal_proof_and_plan::plan_record` and `...::plan_words`,
because the index that re-exported them was removed on 2026-12-08 (`1b61e2b2dd`);
`src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/a_planted_plans_snapshot_line.rs` adds the lines of a later history and stays in the library,
because the binary controls plant a first write and nothing else.

Write a plan's text by hand only where the text is the control's subject:
a record the reader must refuse.
Such a control plants the grammatical plan first and then takes out the one field
or line it is about.

Before 2026-11-27 the controls wrote the three or four fields the add's reader asks
and nothing else,
and when that reader began to require `head=` on 2026-11-25 (`fbd0d43d89`) the
slot-state guest arm planted a plan the reader refused,
so every assertion after its `pending-add` marker read `cannot be proved`
(issue 6595).
`src/removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/the_destruction_plan_a_control_plants_tests.rs` is the host control that would have caught it:
it plants a plan and asks the add's reader and the grammar's reader what they make of it,
for the first write,
for each of the five head words,
and for a history that ends `destroyed`.

## Own every child, end it on every path

A child a test starts is the test's to end,
on success,
on failure and on a panic:
start it with `test_support::spawn_owned`,
whose child is ended with the test thread's fixtures however the test ends,
so a failing assertion cannot leave it running.
A control that needs a signal sent to the wrapper runs the wrapper in such a helper process
and signals only `helper.id()`,
as `package/starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/passing_signals_to_the_child_tests.rs` does:
`lfs::lfs_upload`'s signal control once sent `libc::kill(libc::getpid(), libc::SIGTERM)`,
and `getpid()` is the test binary,
whose signal handlers are process-wide,
so it ended every thread of the run (issue 6463).
Start a stand-in in a process group of its own,
and signal only the process or group the test started and proved,
never a group or session the test binary belongs to,
never by name.
The group is what ends a stand-in on this machine,
and the parent-death signal `spawn_owned` also asks for does not reach every stand-in here:
an `exec` that enters an enforced AppArmor profile clears that signal,
so a child that runs `/bin/sleep` or `git` outlives the test process that was killed outright,
while a child that runs this crate's test binary or `tail` does not
(measured 2026-11-30,
`doc/troubleshooting/git-policy-cli-unit-test-watchdog-judges-progress.md`,
the part "Why `/bin/sleep` outlived the parent-death signal here").
The measurement is the test that part names:
`testing::test_support::tests::measure_which_child_keeps_the_parent_death_signal`.
So no control leans on the parent-death signal for a stand-in that may be a profiled program:
`ThreadFixtures::drop` kills the group,
and a child a shipped call starts itself is ended by that call's own `Drop`.
A child must not keep the test's standard output or error open after the test:
close or redirect the streams it does not need.
`lfs::lfs_upload`'s `git-lfs` stand-in,
which writes its process number and `exec`s `/usr/bin/sleep {HOLD_SECONDS}`,
is the shape that leaked.
A helper whose state a control reads is one the control ends,
never one that ends by itself:
`identity_of_process` and `process_birth_identity` answer nothing for a process that has exited,
so a control that reads one passes or fails by how fast this host woke its thread.
Such a helper waits for its own end:
`sleep` with a hold the control states,
`cat` on a pipe the control holds,
or a child the control forked that waits on a pipe whose only writing end is the control's own
(`src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_start_probe/probe_processes_tests.rs`,
`a_process_group_is_made_and_its_kill_is_a_signal`).
The control closes that end after the call that must end the child,
and the group's number goes to the test thread's owner,
so a failing assertion still leaves the child ended,
and the control kills it before it asserts on what a gone number means.
On 2026-11-27 the record sweep control read the identity of `talk`,
which printed its usage and exited at once,
so the read lost that race whenever the host was slow (issue 6574).
Every other helper a control of this crate expects to be alive is a `sleep` with its own argument,
a `cat` or `tee` on a pipe the control holds,
or a shell running a script that waits.
A child a shipped call starts itself is still the test's to end:
a control of the relay's end rule starts the child with `process_group(0)`,
has that child write down the number of the group it leads,
hands the number to `package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/test_process_owner.rs`'s `own_group_of_number`,
and ends the group before it returns.
The read answers `0` for a child no `SignalGuard` started,
and the owner refuses `0` as well as a number whose group holds no process,
so a control that owned the wrong number fails at that line instead of at the run's end.
Without any of it the control returned with the `sleep` the child had started holding its stream,
and the container gate counted the test as one that leaks (issue 6501,
`src/checking_the_source_tree_against_the_rules/relay_controls_own_the_child_s_group_tests.rs`).

A service a fixture starts is a child of that kind,
and its streams are the ones the run was given unless the start sets its own:
a service whose standard error is the journal's stream sends every line there,
so `doc/troubleshooting/git-policy-cli-test-services-write-into-the-user-journal.md` holds the account of 2026-11-14,
and the support every fixture's service is started through answers both halves
(`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_fixture_service_start.rs`).
A control that reads what its service said gives it a stream of its own,
a file or the fixture's kept pipe (`binary_support_fixture_service_log.rs`),
and never the run's:
`src/checking_the_source_tree_against_the_rules/no_test_service_is_handed_the_runs_streams_tests.rs` refuses the token in every other test source.

A service a wrapped command starts itself is not such a child:
it is detached and its working folder is `/`,
so neither the kill of the fixture's children nor `end_processes_working_in` sees it,
and one run of the built-program tests on 2026-12-24 left thirteen alive.
`test_support::remove` and the drop of a `Fixture` end it by the program it runs,
every program inside the fixture's folder
(`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_fixture_ends_started_services.rs`,
controls in the `_tests.rs` beside it).
A test process that is itself killed runs neither.

A child that is this test binary running one named test goes through `package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/child_test_process.rs`
and nowhere else:
`ChildTest` is the request (`started` hands back the running child,
`finished` waits with a deadline and reads both pipes once the child is gone,
`passed` adds the check that exactly one test ran and passed),
and `package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/test_process_owner.rs` is the ownership it stands on.
Six bodies built that command their own way until 2026-11-25,
and most of their children were owned by nothing (debt ledger item 10).
A child a control starts for its own body is handed that body,
and the parent never calls it:
`run_the_body_in_a_child_of_its_own`,
`run_the_body_where_no_thread_can_start` and `run_the_body_under_umask` take the test's `module_path!()`,
its name and a closure,
so no caller holds an answer it could read inverted.
While those starters answered a yes or a no,
two controls read the answer inverted and ran the bodies written for a process at its limit beside the run's own tests:
the run's thread limit came down for every test (issue 6494),
and a lazy runtime's body built the runtime the whole run shares (issue 6503).
The setters still refuse outside the child and name the starter,
so a body that reached the wrong process fails at its own first line,
which is what the two refusals in `package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/no_threads_child_test_support.rs` and
`src/converting_the_main_checkout/subvolume_file_write_steps_sync_counts_test_support.rs` are for.
A child whose ending is the assertion,
such as one that dies by a signal,
takes `finished`
and judges the ending itself;
a child a control keeps and talks to takes `started`,
and its own waits carry the bounds.
A fixture's Git reads one global configuration,
`src/the_real_git_and_the_stand_ins_a_control_starts/the_global_git_configuration_of_every_fixture.gitconfig`,
through `GIT_CONFIG_GLOBAL`,
so it starts no automatic maintenance:
the detached run's parent exits before its child has closed the output it inherited,
and a bounded query then reads an ended command whose output is still held.
A new fixture environment names that file (`FIXTURE_GLOBAL_CONFIG`),
and a control about maintenance sets `maintenance.auto` in its repository or names another global file.

A Git that reads no such file starts one more child outside any test's reach:
`git commit` starts `git maintenance run --auto` in that repository in the background,
and that runs `git worktree prune --expire 3.months.ago`,
which removes a `.git/worktrees/<name>` directory Git did not make,
recursively and whatever its age,
so a registration a control makes by hand goes while the control still asserts on it
(measured 2026-11-26:
gone 1.237 ms after the commit returned,
in one run of ten,
issue 6518).
A fixture's registration is the one Git's own `worktree add --no-checkout --lock` makes,
and a control whose subject is that registration runs the housekeeping itself,
proving it keeps the registration Git made while removing one made by hand
(`src/making_and_mounting_a_worktree_clone/making_a_clone_of_a_worktree_with_zfs/add_index_tests.rs`).

## A control names only a process it started

A control that hands a shipped call a process names one the control started,
whose number came back from its own `spawn`,
and never this machine's first process,
a number read from a file,
or a group or session the test belongs to.
A control that needs the state "this run may not pin that process" states it itself,
through `process::member_signalled_through_its_pidfd::refuse_the_next_descriptors`,
because the privilege a run happens to hold is no part of the state under test:
the gate's container gives its first process to the suite's own account,
and that process is the program that started the whole suite
(`doc/troubleshooting/a-gate-test-that-signalled-the-first-process-of-its-container.md`).
A control of a call that signals reads the process table either side of it,
the pids it states and the runner above it among the rows,
so a signal that left the fixture is a list of changes rather than a silent pass
(`doc/a-tables-two-reads-hold-two-facts-a-suite-beside-them-can-move-2026-12-06.md`).

## The kernel lists a step command before the driver has recorded it

A driver's step command runs in a process group of its own,
so a signal that ends the driver does not reach it,
and `package/git-policy/cli.container-tests/src/guest_execution_live_steps.rs` keeps a watch that stops every step the driver still has running,
says which command in which group it stopped,
and ends the driver the way the signal ends a program
(`live_steps_interrupt_cases_match_signal_outcomes` in `package/git-policy/cli.container-tests/tests/guest_execution_cases/live_steps.rs` guards it).
The kernel lists a command from the moment it is forked,
while `spawn` answers its caller only once the command has been exec'd:
in two arms measured 2026-11-29 that took 2.2 ms and 7.8 ms after the module's last line before it,
and one arm recorded the step 0.38 ms after `spawn` answered.
So this process runs no line of its own while the command is already in the process table,
and a watch installed after that record is installed 2.6 to 8.2 ms into the command's life.
Node ends a process at once,
without running a handler,
when `SIGINT` or `SIGTERM` arrives while no listener is installed,
so a signal in that stretch ended the driver silently and left its step working.
`keepTheWatchWhileAStepStarts` therefore keeps the watch from before the fork until the wait answers,
and every step starter keeps it before its `spawn`:
`runStepCommand`,
`runQuietStepCommand` and `runVisibleStepCommand`.
A driver that starts or waits for no command still keeps the default action of every signal,
which is what the case of a step that has already ended asserts.

A control that reads `/proc/<pid>/task/<pid>/children` reads that same stretch:
it can see the command before the driver has run the line that records it,
and a signal sent then is a signal the driver has not armed itself for.
Measured 2026-11-29 with a 200 ms delay planted between the fork and the record,
which is what a descheduled host does inside that stretch:
before the fix the driver said nothing and its step was still running at the case's 30 s bound,
and with the watch kept from before the fork it named the command it stopped 191 ms and 206 ms after the signal,
with the step's group gone with the driver.
So a control of a driver's step reads the kernel's list to find the command,
and never as proof that the driver has recorded it:
the state a control asserts is the product's own statement,
and a window between the two belongs to the product.

## A fixture's repository is copied one way, and a file that goes is left out

That child's own words are `git maintenance run --auto --quiet --detach`
(`run-command.c:1980` of Git 2.56.1),
`maintenance.auto` decides whether a commit starts it at all and defaults to true
(`:1961`,
falling back to `gc.auto`,
`:1963`),
and `maintenance.autoDetach` defaults to true and is what detaches it,
so the commit that started it returns first.
It takes `<object database>/maintenance.lock` before it decides whether a task is due
(`builtin/gc.c:1398` and `:1401`) and removes that file as it ends (`:1434`),
so the lock appears and goes under anything that reads the repository in that window.
A copy made with `cp --archive` in that window fails on the file:
on a GitHub-hosted runner one control's copy died with
`cp: cannot stat '<fixture>/.git/objects/maintenance.lock': No such file or directory`
and passed in the next run (issue 6685).

The whole record is `doc/troubleshooting/git-automatic-maintenance-lock-under-a-copy.md`,
including the two answers not taken and what each costs.
The answer taken is that a fixture repository is copied by one helper,
`package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/fixture_repository_copy.rs`'s `copy_a_fixture_repository`,
which both test targets include by `#[path]`:
it walks the tree itself,
keeps each entry's bytes,
permission bits,
times and symbolic links,
and leaves out a listed entry that has gone,
naming it on standard error instead of failing the copy,
which is what `subvolume_sync_pass_state_and_checks.rs`'s `vanished_is_counted` already says of a tree pass.
A control that must change the source between a listing and the reading of its entries passes `after_a_listing`,
and no fixture copy passes one.
Every place that copies a fixture repository calls that helper:
the merge and pull isolation copies,
the landing twins' `copy_beside`,
the index reset scene's `copy_of`,
the repository layout control's copy of a `.git`,
and the index-files control's copy of a checkout.
`rg -n '"cp"' src` and `rg -n '/usr/bin/cp' src` list what is left as of 2026-11-28:
the wrapper's own bytes (`copy_executable`),
a `node_modules` tree,
a package's `target` and `crates` folders,
and a state name that happens to be `cp`;
none of them is a repository's.
A new copy of a fixture repository goes through the helper,
and a `cp --archive` of one is a defect of the control that writes it.

A control that must see every name below a fixture's Git directory takes
`test_support::repository_without_automatic_maintenance`.
That fixture carries `maintenance.auto=false` before its one commit,
because the commit `repository()` makes starts `git maintenance run --auto` detached,
and that run takes and gives up `<object database>/maintenance.lock` after the commit has returned
(`doc/troubleshooting/git-automatic-maintenance-lock-under-a-copy.md`).
The control that asserts the doctor wrote nothing takes that lock itself before the listing it compares,
and it compares the two listings taken after the run gave the lock up,
which is `src/extra_working_folders_for_one_project/running_the_doctor_command_and_deciding_its_exit_status/doctor_tests.rs`'s control of issue 6351.
`src/running_the_real_git_program/clearing_leftover_reference_locks/clearing_all_stale_reference_locks_tests.rs`'s `leftovers` lists every lock below a fixture's Git directory for the same reason.
A control whose subject is what such a run does keeps `repository()`,
whose configuration is exactly what a person's Git writes.

## A verdict on the repository waits until no Git of it is at work

A verdict on the repository reads `git count-objects -v` for garbage in the pack directory,
and Git's own maintenance writes temporary pack,
index and reverse-index files there while it runs.
A poll that waits for the directory to stop changing for a fixed time can see two looks agree
between two writes of a maintenance that is still running,
so `binary_commit_tests.rs`'s `read_the_pack_directory` waits for the process table instead:
`binary_support_git_processes_of_a_repository.rs` reads `/proc` for real Git processes whose working directory or arguments name the fixture repository,
and the verdict is taken only once none is at work,
with a new count whenever a Git appears during the count or a name counted has gone from the listing.
A Git still at work at the wait's sixty-second bound fails the control with its process ID,
command line and working directory,
rather than judging around it.
Garbage the wrapper itself leaves stays red because the read still excuses no name in `assert_nothing_left`.
The control `commit::a_verdict_waits_until_a_running_git_maintenance_of_the_repository_has_ended`
plants a real `git maintenance run --no-detach --task=gc` held at its first `openat`,
and fails if the verdict returns before the hook sees that process at work.

## Every wait has a deadline

A test waits for a condition with a bound and fails at the bound with what it waited for,
never by sleeping for a guess and never without an end.
A bound in an assertion holds under this host's load,
because other sessions build on it all the time (issue 6405 is a bound that did not).
A bound that is the control's own wait,
rather than the code's promise,
is stated as a multiple of the bound the code owes,
so a host that wakes the control's own thread late spends the control's window and never the code's promise
(issue 6519:
the control that proves a reader which stopped reading does not hold the commit waited two seconds,
twice the notice's own maximum,
and failed that way in three threaded `commit::` runs;
it waits thirty times the notice's own bound now,
sized from a measured answer of 500.1 to 501.6 ms).
A control whose window would be over its own wait's work states which ending proves the claim instead,
and lets the code's own end fall inside that window:
`support_observation::tests::a_bound_counts_from_the_commands_own_start` gives its command half its bound
past the moment that bound is spent,
so a wait that counted its bound from its own call waits for the command and answers that it ended by itself,
while a wait that counts from the command's own start ends it at the bound.
The wait's own time is printed for a reader and decides nothing,
because a clock there measures how fast this host woke the control's thread
(measured 2026-11-25,
the same wait at its old bounds:
0.65 to 2.46 ms quiet,
and 233 and 238 ms in two of eight runs here,
which a quarter of a four-second bound did not clear on the gate of 2026-11-25).
A fixture's read of native Git runs under the bound the wrapped commands run under,
and the guard behind that bound watches it:
`NATIVE_GIT_BOUND_SECONDS` is `TIME_BOUND_SECONDS`
(`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_program_names_and_time_bound.rs`),
so its line is the shared one (`binary_supervisor.rs`),
and `native_git_output` waits on the child's own exit and claims the guard's kill
(`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_native_git_command.rs`).
Sixty seconds of wall clock stood there until 2026-11-30,
and the whole gate on `main` at `2005f92347` met it with a fixture's first `git config` write (issue 6479).
A commit the wrapper lands keeps `COMMIT_BOUND_SECONDS`,
because its work happens in the commit service outside the command's process tree,
so tree progress says nothing about it.
A wait the release code ends on a timer of its own is not the wait a scope's quota stretches:
the kernel wakes the caller at the deadline,
and the thread that wakes costs the scope almost no processor time.
Measured 2026-11-30 on the control of the review's ceiling
(`the_runner_stops_waiting_for_a_job_at_its_ceiling`,
`package/git-policy/cli/src/reviewing_landed_commits_against_standards/running_a_review_end_to_end_tests.rs`):
twelve runs in scopes under a `CPUQuota` of 3%,
1% and 0.2% ended their wait between 600.249 ms and 612.430 ms
for a ceiling of 600 ms,
while the process around them took 8.5 s to 9.5 s at 0.2% against 0.61 s unstarved.
So the multiple such an assertion states over the code's own bound is slack the quota cannot spend,
and the window that fails on a starved host is the one over work the quota pays for
(`src/reviewing_landed_commits_against_standards/the_one_https_call_of_a_review_tests.rs` records eight of the client's controls
failing that way at 400 ms).
A fixture's own pipe is waited for at the pipe,
not at the thread of this process that reads it
(issue 6538:
three `repo_read_config_typed` controls failed in five kept threaded runs with
`the query [...] ended, and a descendant of it still holds its output`).
`real_git_within` gave a query's output 250 ms to reach its end,
and the news it waited for was a message from a thread of the test process,
so a host that woke that thread past 250 ms made the answer say a pipe was held when nothing held it.
Measured on 2026-11-27 at this host's load average of 86.0 to 142.5:
over 15398 hand-overs of one query's standard output in one threaded module run,
the median came 0.003 ms after the pipe's end and the worst 110.4 ms,
which the window cleared by 2.3 times.
The window is asked of the pipe itself now (`has_ended_within` in `src/the_real_git_and_the_stand_ins_a_control_starts/fixture_git_pipes_read_beside_the_query.rs`:
the kernel reports a pipe's end the instant its last writing end closes and keeps that news until it is read),
and the reader's hand-over of the bytes is bounded by `REPORTING_THE_END`,
sixty seconds,
which only stops a hang.
A control's own bound then rests on a promise the test's own threads do not have to keep.

A control of a step the kernel holds states both of the facts such a hold gives the wait.
One is the kernel's answer about the process's state,
which `the_kernel_holds` states
(`src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/scratch_step_look_below_control_window.rs`).
The other is the step's end not collected until the control lets it go,
which `hold_the_reap` states
(`package/starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/wait_after_the_stop_saying_the_kernel_holds_it_control_window.rs`).
One without the other tests a wait that never lasts:
the step acts on the `SIGKILL` at once,
the wait after the stop returns before its first look,
and the control passes on a wait it never made.
On 2026-11-27 the never-released control of `src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_preparation_tests.rs` stated only the state,
passed alone in 1.41 s,
and then failed a gate run in 31.9 s,
because a loaded host's own disk wait held the real step and the control allowed the command twenty seconds
(issue 6589).
The gate's log is what measured it:
the line naming process `12876` is the step,
which that control never stated,
so `/proc` itself reported the step in state `D` until the kernel let it go,
about thirty seconds after the `SIGKILL` at 1.3 s.

No control bounds the kernel's release of a step.
The release waits for it with no bound after the stop
(`SPEC.md`,
the owner's answer of 2026-11-10,
"Keep waiting and say so"),
so a control asserts what the release does promise:
the step was ended at the bound the control planted,
its words say the step was waited for,
and the command answers once the control let the reap go,
within a multiple of the wait's own `AFTER_THE_STOP` pause.

A control whose subject is a notice said to a waiting client reads what the client has said while it still waits,
and reads it before the client ends
(`Told` in `src/the_background_commit_helper/landing_commits/service_land_hung_write_tests.rs`):
the text a client ends with cannot tell a person told when the write started from one told as it gave up,
and the control sizes that wait as a multiple of the notice's own bound,
because issue 6524's control waited one ceiling away from a notice due at one second,
and a journal read that waited on storage carried the words past the client's ceiling,
so it counted none.
A control whose subject is a notice a client says asserts only what holds in either order of the messages that decide it,
and holds the answer away with a seam of its own when that notice must be said to a wait that is still on
(`on_objects_written` in `src/the_background_commit_helper/landing_commits/service_land_hung_write_tests.rs`):
the line saying the service has not said where a commit stands is said by a look that found nothing already here,
so a control that demands it asserts which message the host let arrive first,
and it failed that way in one threaded module run of five (issue 6564).
A window a control times never holds work the release code grants no ceiling to,
because no multiple of a ceiling can bound that work:
a commit's landing costs what this host's disk costs,
so a control that answers a commit times that landing unless its window starts after the commit landed.
Measured 2026-11-26 in a threaded `landing::` run:
the nine landings that run logged took 140 ms to 22576 ms,
and a control that timed a commit's whole answer from its submission failed at three seconds
beside a note ceiling of 500 ms (issue 6525).
So a window starts where the note's write began,
once the commit has landed,
and holds only that ceiling and the answer after it,
and a property that cannot be timed that way is asserted structurally instead:
the store named no repository once both answers had come,
so neither answer came from it.
A control whose subject is a wait the release code must never enter waits on the work's own answer
and on the run's own progress,
never on a clock over the work,
and says what it saw when it gave up
(`worktree_copy_settling_tests.rs`,
`the_copy_answered`):
the copy of two ignored entries took 0.478 s at its slowest on this host at a load average of 198 to 281,
and the ten-second patience the control borrowed from the rendezvous helper failed at a load average of 152
(issue 6548).
The state a claim like that rests on is measured,
never inferred:
a writing open of the named pipe with `O_NONBLOCK` fails with `ENXIO` unless a reader holds it open
(`pipe(7)`),
so a reader that holds it is a copy waiting inside the open,
and the writer that releases it also lets that copy's thread end.
A state a control means to test is reached by the control and not by a sleep:
that control offers a line into the queue the writer takes its lines from,
where sleeping three cadences expected a starved notice thread to have offered one
(a thread with three looks in 400 ms never did).
A control whose finding is that one piece of work went out beside another still under way
holds the other work open from the control's own answer and reads the state then,
never a clock over the work it is measuring:
`src/the_background_commit_helper/after_commit_work_of_the_service/service_work_items_side_by_side_tests.rs`'s
`a_push_goes_out_while_a_review_and_a_trash_are_held_claimed` holds its slow review and trash on a
semaphore it releases after the round has answered,
and asserts how many slow items were still inside their hold at that instant and where the remote stood.
The only duration there is the backstop that ends a run which never reaches the release,
sized as the code's own bound on one claim's life (`CLAIM_LEASE`).
A clock over the push instead measures this host's disk,
and a ten-second one failed a forty-second push with nothing wrong (issue 6438's entry 4a).
Code under test bounds its waits too:
every read of a file a person or another program controls opens it so it cannot block (not a named pipe,
not a device;
the type checked through the open handle,
never by a path check before the open) and has a size bound (issues 6415 and 6433).
No blocking work runs on the commit's own thread or on the async runtime (`source_guard`'s runtime guard;
issue 6421).

A control that needs two file times to differ states the difference instead of hoping the clock moved between them
(issue 6520:
the copy compare stamp control wrote the source 0.34 to 0.79 ms after taking its stamp,
this host's ZFS takes a write's change and modification times from the kernel's coarse clock,
and that clock advances once per 1 ms tick,
so the write left the stamp exactly as it was and the final check rightly passed in 6 runs of 6).
`stamped_pair` gives its source a modification time `RECENT_CHANGE_NANOS` before now for that reason,
and the measurement is in `doc/troubleshooting/openzfs-file-times-advance-in-one-millisecond-steps.md`.
The controls of this crate whose assertion needs two file times to differ,
and what each rests on
(2026-11-27,
issue 6593):

- `worktree_copying::worktree_copy_compare::tests::a_source_written_after_the_stamp_fails_the_final_check`
  rests on `settle_the_modification_time`,
  which gives the fixture's source the modification time `RECENT_CHANGE_NANOS` before now.
- Every control that pins the clock with `clock_reads`
  (the `settled_clock` fixture of `index::index_reset_worktree_stat::tests`,
  `index::index_reset_file::tests`'s attributes control,
  the three at `worktree_copying::worktree_copy_stage::tests`,
  and the ones in `worktree::worktree_clean_content_attributes::tests`) rests on the instant it hands the code,
  never on the clock moving.
- `worktree::worktree_snapshot_index_step::tests::the_index_a_source_with_changes_installs_keeps_the_fields_that_prove_an_edit`
  and the controls of `worktree::worktree_dirty_restore::tests` that hide an edit
  rest on `hide_an_edit`'s two stated nanosecond parts of the modification time
  (`HIDDEN_EDIT_RECORDED_NANOS`
  and `HIDDEN_EDIT_EDITED_NANOS`),
  which is what issue 6593 changed.
- `lock::index_lock_evidence::tests::the_change_time_rounds_nanoseconds_down_to_milliseconds`
  is the one left that rests on the file system's own clock:
  it changes a file's permissions up to fifty times and asserts that one change time has a nonzero millisecond part,
  which the clock's offset decides and nothing of the control does.
  It is unchanged,
  and issue 6593 names it.

A control whose subject is the time the record credits to the programs below the step
waits for the looks that credit it
and derives its bound from the record's own counts,
never from a clock:
the credit is the span between the looks that found the program,
one interval for each look after the first,
and a window of wall clock holds fewer of them on a host whose threads wake late.
`until_looks_find_the_step` (`src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/native_commit_waiting_notice_control_window.rs`)
waits for a count of looks that found the step,
and `a_look_of_this_step_waits` in the same file plants the stretch a loaded host put between two of them.
Measured on 2026-11-27:
the control asserted 750 ms of credit inside a 1,200 ms sleep,
which is three intervals of `LOOK_INTERVAL` and is what only a punctual host proves,
and the gate run whose each proved interval was 319.73 ms held four looks in that window instead of five,
three of them finding the step,
so the record proved 639.47 ms and the control failed (issue 6592;
`doc/troubleshooting/git-policy-cli-commit-index-span-control-counts-another-tests-spans.md`).

A control that shortens a deadline the release code keeps itself holds the work that deadline governs before that work starts.
The fence's size read is joined with a deadline measured from the wait and not from the read's start
(`SizeReadBesideTheCheck::answer_within_the_deadline` hands it to `recv_timeout`),
and the join runs after the source check and after `git check-attr`,
so a read started first answers inside a window that began after it did.
The join's control arms `a_control_holds_the_read` before `start_beside_the_check` for that reason
(issue 6603:
a wide threaded `worktree` run answered `3311 passed; 1 failed`,
with the rung held where the control says a held read cannot answer,
and 100 ms of delay planted between the start and the arm reproduced it in a run whose child finished in 0.15 s).

## Write less code

Reuse what the package's shared fixture and helper modules already have before writing a helper,
such as `package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/helper_process_test_support.rs`
and `package/git-policy/cli/src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support.rs`
(`AGENTS.md`'s UTL),
and move a helper you need twice into the shared module instead of copying it.
Return no more than the caller reads (issue 6412).
Delete code nothing calls,
with the text that describes it (`AGENTS.md`'s XSU;
issue 6430).
A file over the linter's `rust/max-lines` splits into sibling modules by role,
never by stripping docs (MXL).
Name files,
folders and functions by what they do (MKY,
VGW),
derive values from named constants (MGN),
and take no lock where atomic rename,
`O_EXCL` or one owner per item will do (NLK).
A list of names,
sites or words is a slice,
`const NAMES: &[&str] = &[...]`,
never `[&str; 47]`:
a hand-counted length is a magic number every added entry has to edit
(found 2026-11-25 in the raw-read guard's list,
beside 277 such arrays crate-wide;
ledger item 19).
An array keeps a fixed length only where the length is the meaning,
such as a header of a fixed byte width.

## A split keeps each item's reach and its platform gate

A split moves code,
and two facts of every item it moves belong to the split's own diff.

Reach:
an item a sibling calls inside the crate takes `pub(crate)`,
`pub(super)` or `pub(in path)`,
never bare `pub`.
The library target is a published surface,
and release `0.6.1-alpha.48` widened it by 31 names a split wrote bare `pub` for,
seven of them private before the split,
with no commit that said it published anything
(`src/checking_the_source_tree_against_the_rules/nothing_becomes_nameable_from_outside_tests.rs`).

A round that moves or publishes an item runs the whole `source_guard` module before it reports
(the section "Run the whole `source_guard` module before you report" gives the task and its flags),
because that module reads the published surface and no module of the moved item's own folder runs the control
that compares it with the list.

Gate:
a new `mod` line carries the `#[cfg(...)]` of the file it left,
and a struct or a trait a split made out of one gated function carries the gate itself where the file also holds an
ungated neighbour (`AddPlan` and `RemovePlan` in `src/running_the_real_git_program/the_repository_locations_and_worktree_command_plans_of_one_command/worktree_command_facts.rs` are gated while `CopyFacts` in
the same file is not).
A gate that goes moves items into the build of a target that never had them,
and nothing here reports it:
the gate's Clippy step and the test suite build the host's own target (`package/git-policy/cli.container-tests/src/test_container_workflow.rs`),
and `native.clippy.windows` is the one task that type-checks another target,
which no gate runs.

The gates do not make a build for another target work either,
so say only what the source shows:
`src/extra_working_folders_for_one_project/removing_a_linked_worktree/worktree_remove_around.rs` names `finish`,
declared in `worktree_remove_clears_the_registration`,
and that module is `#[cfg(target_os = "linux")]`
(`src/extra_working_folders_for_one_project/removing_a_linked_worktree/mod.rs`).

A merge can take a gate away with no textual conflict,
and one did on 2026-11-27:
a merge restored seven platform gates,
seven such attributes in its diff outside tests,
where its commit says 29 items and the handover of that day said 28.
The same merges left a Linux release build differing through two changes only,
argued from the source text and not from a build:
an unused constant left it,
and one tag constant went from 141 copies to 123 with every value the same.

## A published name takes a line in the list beside the surface control

`src/checking_the_source_tree_against_the_rules/nothing_becomes_nameable_from_outside_tests.rs` holds the library target's published surface to
`source_guard/items_nameable_from_outside_release.txt`:
a name another crate can reach without a line fails,
a line whose name is no longer reachable fails,
and a `pub use` that publishes a name the `pub mod` chain does not already reach fails without its line.

A line is added only where a release publishes a name on purpose:
write it as `<module path> <kind> <name>` under a reason of its own that names the commit which added it.
A name a re-export publishes is written as `<module path> pub use <target>::<published name>` instead.
A name a split needs only inside the crate takes `pub(crate)`,
`pub(super)` or `pub(in path)`,
and no line.

The reader's own top doc states the reading:
a bare `pub` item at the first column of a file the `pub mod` chain reaches,
whatever count of qualifiers stands before its kind,
as `pub async fn`,
`pub const unsafe fn` and `pub extern "C" fn` do;
a `pub` field,
a method or an associated constant of a type that chain publishes,
read in a body that opens its `{` on the declaration's own line or on a later one,
which is how a long generic list is written;
an item written on the same line as the attribute above it;
a `#[macro_export] macro_rules!`,
with or without parentheses inside the attribute;
and a `pub use` over any number of lines,
one entry per name it publishes,
with an `as` rename read as the published name,
a glob written `pub use <module>::*`,
and a re-export written without a leading path read from the module that writes it.
A gate keeps a name out only where it holds only when testing,
so `#[cfg(test)]` and `#[cfg(all(test, unix))]` keep one out
and `#[cfg(all(not(test), unix))]` does not.
A `mod` line the reader cannot place stops every scan of the tree with the line named,
rather than being stepped over:
the visibilities it reads are `mod`,
`pub mod`,
`pub(crate) mod` and `pub(super) mod`,
so `pub(in crate::a) mod x;`,
`pub(self) mod x;`
and a `mod` line with text after its `;` are errors.

The reading was widened on 2026-11-27 to the shapes above:
154 of 155 published names it could not see had no line in the list,
a function with `async` before `fn`,
a name another listed item already has,
a field,
a method,
and a `pub use` written over several lines.

After each of two structure branches merges,
`native.check` runs on the merged tree before the next merge:
a narrowed item or a changed excuse can break the build through a merge with no textual conflict.

Two facts of the reading are decisions a reader has to see in the list:
a name behind a feature gate counts as published,
because a gate keeps a name out only where it holds only when testing,
so the list holds the three names such gates carry today
(`foundation::test_only_switches fn value`,
`fn value_in` and `worktree::worktree_clone_conversion_fence_measurement_routes fn fence_of_the_measurement_route`);
and a member is keyed by its type's bare name,
so a `pub` type in a module nothing publishes has its `pub` members read as published whenever a published
type elsewhere writes the same name.
A member of a type whose only public path is a `pub use` facade is read too,
at the facade's path and under the name the facade gives it,
from the module the statement names;
a facade that names an inline `mod` body or a module no chain and no root glob reaches publishes a type whose
members the reading sees nowhere.

What the reading still cannot see,
and why,
is in that same doc:
a `pub` field written in a tuple-like struct's parentheses,
a member of a type a facade names through an inline `mod` body or through a module the tree cannot resolve,
a `pub trait`'s methods and a `pub enum`'s variants,
an item inside an inline `mod name { ... }`,
the names a glob carries out of a module no `pub mod` chain reaches,
the second path a re-export adds when it keeps the name it re-exports,
and a signature or a value that changes under a name that stays.
So a widening in one of those shapes is one only the diff shows,
and a changed signature or constant value never shows at all.

## Show that a guard works

A guard counts once it is shown failing without its code:
commit the control,
take the guarded line out,
run,
restore (`AGENTS.md`'s GFP).
A green run counts only when its output names the expected tests (TRV).

The two rules above are enforced,
not only written down:
`src/checking_the_source_tree_against_the_rules/lists_are_slices_tests.rs` fails on a `const` whose element type names a text reference
and whose length is a number,
whatever layout the declaration uses,
`src/checking_the_source_tree_against_the_rules/test_children_owned_tests.rs` fails on a test file that starts a child
which neither `spawn_owned` nor `own_group` owns,
and on any signal whose target is `getpid()`,
`getpgrp()`,
`std::process::id()` or `0`.
The sites the tree still holds are one line each in `source_guard/test_children_not_yet_owned.txt`,
with why each is not moved yet,
so moving a site means deleting its line there,
and a new site fails until it is moved or entered with its reason.

The section "Every wait has a deadline" is enforced for test sources the same way:
`src/checking_the_source_tree_against_the_rules/every_test_wait_is_bounded_tests.rs` fails on a test source's `.output()`,
`.status()`,
`.wait()` or `.wait_with_output()` that is given no bound,
which it reads in the argument list the wait is given:
the lines the call's own argument list is written on,
the lines of the argument list of the call that takes the wait as an argument,
and a ceiling the `let` on the line above declares and that call then names.
A `Duration` written beside the wait rather than handed to it is no bound for it (issue 6809).
Its message names `real_git_within`,
`output_of_within_bound`,
`wait_within` and `passed`,
and it fails too on a ledger line whose site is gone,
and on an entry of `BOUNDED_BY_THE_HARNESS` whose function holds no such wait.
The sites the tree still holds are one line each in a file of `source_guard/test_waits_not_yet_bounded/`,
the ledger folder that holds one file for each source folder of the crate and names the site's file,
the function the wait stands in and the call it makes,
so a wait added to a file the ledger lists is a finding while the place it stands in is not counted yet,
and two rounds that pay two folders edit no file of one another.
A round deletes the line of a site in the commit that pays it,
and deletes its folder's file once that file holds no entry,
so a ledger line names what the tree still owes and never what it has paid.
The sites `doc/planning/cli-git-no-unbounded-waits.md` item 35 leaves to nextest's five minutes are the entries of
`BOUNDED_BY_THE_HARNESS` in that control,
so a fixture helper given no bound of its own needs one of those two lists to pass.

## A control that reads another module's source follows that file

Some controls read another module's file with `include_str!` and assert on its text,
and then that file's own module tests are not the ones a change to it breaks:
`src/waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/notice_stream_that_does_not_hold_its_writer_tests.rs` reads `src/the_commit_command/preparing_a_commit_and_running_the_git_it_needs/service_commit_waiting_notices.rs`,
and `src/waits_logs_names_and_checksums_used_everywhere/how_long_the_program_waits_for_git_steps/longest_waits_tests.rs` reads `src/the_commit_command/running_the_commit_command_and_saying_what_the_service_answered/service_commit.rs`.
`src/checking_the_source_tree_against_the_rules/hook_self_invocation_tests.rs` read that file as well until the alpha.48 splits;
it reads every release source of the commit path through the shared scan now,
and the one file it still pins with `include_str!` is `src/main.rs`.
Before a merge,
name every file the change touches and run the module of each test that reads it
(`rg 'include_str!' src` lists them),
beside the module of the file you changed.
The fix for issue 6421 (`700a6e4c02`) rewrote the line that starts the commit's notice stream
and left `the_commit_command_hands_its_waiting_notices_to_this_stream` asserting the line it replaced,
so the whole container gate on `main` at `132843d9d1` failed in a module that fix never ran.

The search a merge owes is wider than that grep:
a control may also read a source file while it runs
(`std::fs::read_to_string` of a path under `src`),
and the guards that read a part of the tree do it through the shared scan of
`src/checking_the_source_tree_against_the_rules/source_scan_banned_lines_tests.rs`,
or,
where a guard lists the tree itself,
through `src/checking_the_source_tree_against_the_rules/source_scan_tests.rs`.
`rg 'read_to_string' src --glob '*_tests.rs'` lists the ones outside `source_guard`.

A call a control requires belongs to the folder that asks it and not to one file of that folder
because a split moves the call into a sibling file and leaves behind the file it left.
The round for issue 6540 moved `output_of_within_bound` out of `src/reading_what_git_saved_on_disk/asking_the_real_git_which_settings_files_it_reads/git_system_config.rs`
into `src/reading_what_git_saved_on_disk/asking_the_real_git_which_settings_files_it_reads/git_system_config_asking.rs` (`e58254244d`).
A control that still named the file it left failed the whole gate on `main` (issue 6573).
`src/checking_the_source_tree_against_the_rules/the_one_shot_git_questions_are_asked_through_the_captured_run_tests.rs` finds the call across the module now:
`release_sources_holding` and `modules_the_scope_no_longer_reads` read the files the build itself reaches.
The control requires the call in one of the module's release files
and refuses `Command::output` in any of them.
That fails when the call leaves the folder or a caller goes back to `Command::output`
and passes when a split moves the call between the folder's files.
That move is what the claim is about.

No check over this text can replace running those modules.
A needle a control requires may also be a sentence the program prints
and so a scan cannot tell a pin over source from an assertion about a running program.
The search of 2026-11-27 that guessed from literal needles found 58 places where a required
literal was absent from the file read and every one of those modules passes.
Reading the splits of 2026-11-26 and 2026-11-27 against every control that reads a source file found one stale control.
The files that `include_str!` one are what `rg 'include_str!' src` prints,
the files outside `source_guard` that read one at run time are what the search above prints,
and the rest are in `source_guard`,
whose whole module runs.
Every one of those modules ran once and threaded,
and only the control above was stale.

## A guard over part of the tree states its scope, its excuses and its anchor

`src/checking_the_source_tree_against_the_rules/source_scan_banned_lines_tests.rs` answers four questions for a ban over part of the release tree:
which release sources the ban covers,
which of their code lines hold what it forbids,
which entries excuse one,
and whether the scope still reaches the code the ban is about.
A guard that states its scope as prefixes reads the tree through it
(`release_sources_under`,
`release_sources_holding`),
so a file a split makes inside a scope is covered the day it lands (issue 6599).
Not every guard does:
some list the tree themselves with `release_sources_in` or `classified_sources` of `src/checking_the_source_tree_against_the_rules/source_scan_tests.rs`,
some read a few files with `include_str!`,
and one walks `src` with its own `files_below`
(`src/checking_the_source_tree_against_the_rules/no_start_at_login_tests.rs`),
and each of those says in its own doc what its reading covers.

Scope.
`release_sources_under(prefixes)` covers a place and names it as a folder (`landing/`) or as the start of a
file's name;
`release_sources_holding(words)` covers a lane and names the words a file of that lane says.
Write in the guard what a file would have to look like to be missed:
a folder scope misses the file that moves out of the folder,
a prefix misses a file of the same module named without the prefix,
and a lane misses a file that does the banned thing without naming its words.
Where the folder above the files closes that hole,
name the folder
(`standards_review/`,
`worktree_clone_add_route/`);
where it does not,
because that folder holds other code that does the same thing for its own reasons,
the guard's top doc says what a reader has to check.

Excuses.
`MayHold { file, text, line, why }` names one file,
one banned text or name,
the line that one use is written on,
and the reason it may.
The line is what an entry names rather than a count of uses:
a use removed and another of the same text added to the same file is a finding twice over,
because the line the entry names holds nothing and the new use is excused by nothing,
where a count would have kept the file excused.
Each entry covers one finding,
so a second line written exactly like an excused one needs its own entry.
A line `rustfmt` reflows makes the entry stale,
which the guard reports,
and the entry and the reflow are one commit's work.
`entries_that_match_nothing` fails an entry no finding took,
so the list can only shrink.

A guard over test sources excuses a site by what the source keeps when an edit writes lines above it:
`every_test_wait_is_bounded_tests.rs`'s `Harness { file, item, call, why }` names the function the wait stands in and
the call it makes,
never the number of the line it sits on,
because an entry naming a line is made stale by every edit earlier in the file.
The scan answers that function (`item_a_line_declares`),
so a wait that moved into another function is still a finding.
That guard's ledger,
the folder `source_guard/test_waits_not_yet_bounded/`,
holds one file for each source folder of the crate,
naming each site the same three ways and counting it for the place it names rather than for the file,
so a wait written into a function the ledger does not count is a finding although the file's own count of waits has not
risen (issue 6809).
The guard reads every `.txt` file of that folder at run time,
so a round that pays one folder's lines changes a file of the tree and no source of the guard.

Anchor.
`anchors_the_scope_no_longer_holds(sources, anchors)` fails when no file of the scope holds a text that proves
the scope is still the code the ban is about,
and a scope that reached nothing would pass every tree.

A banned text is a substring of one line of code,
and a line whose first characters are `//` is not code.
A ban on a call is `lines_calling_one_of`,
which reads the name where the line spells the call:
the last segment of a path (`fs::symlink`),
the call (`symlink(`,
with the whitespace Rust allows before its arguments),
and the call with its types written out (`symlink::<_, _>(`).
The name is read only where no byte of a longer name touches it,
so `link` is a finding and `hard_link`,
`read_link`,
`unlink` and `is_symlink` are not.
That is what makes a rename's import (`use std::os::unix::fs::symlink as make_link;`) and a function taken as a
value (`let f = std::os::unix::fs::symlink;`) findings:
the call they then make cannot be told from any other call,
and the line that brings the name into scope can.
A `use` list may also write that rename in braces (`use std::os::unix::fs::{symlink as make_link};`),
where the name follows a brace rather than a path,
so `name as` is read as a spelling of the call.
A ban on a name no other use shares is `lines_naming_one_of`,
which reads it wherever the line writes it,
so a type in a signature and in a `use` list is a finding too;
`UnixStream` and `Stderr` are read that way,
and `link` and `stderr` are not,
because this crate has a field named `link` and local variables named `stderr`.
Three spellings no reader of lines sees,
and each guard whose scope could hold one says so in its top doc:
a call a macro written outside the scope expands to,
a name a glob import (`use super::*;`) brings into scope without writing it,
and a call whose name and `(` a line break separates.
The alpha.50 read planted nine spellings against these guards on 2026-11-27,
and the call reader reads each of these now but the macro:
a renamed import,
a function taken as a value,
a call with its types written out,
another crate's name for the same call,
a handle reached through a module,
and a key passed through a constant.
A spelling a guard can be made to read,
it reads and plants a control for:
the commit path's ban reads a direct `syscall` call,
because `libc::syscall(libc::SYS_symlinkat, ...)` writes the system call's name inside a longer constant;
the login guard reads the manager's program however its literal is spelled,
bare or as a path,
on the call's own line or on the next one,
and refuses the import that brings the type of a start in under another name;
and the note guard reads a write by descriptor number (`libc::STDERR_FILENO`),
the three macros that write standard error without asking for a stream,
and the paths that open the same handle.
The read of alpha.52 planted six spellings the guards let through and each is read now:
the link guard reads `std::fs::soft_link`;
the note guard reads `eprintln!`,
`eprint!`,
`/dev/stderr`,
`/dev/fd/2` and `/proc/self/fd/2`,
and `eprintln!` is refused in every release source by the door's own guard
(`src/checking_the_source_tree_against_the_rules/diagnostic_door_tests.rs`) besides;
and the login guard reads the import that renames the type and a literal on the line after its `(`.
The read of alpha.53 found `dbg!` read by nothing while it writes standard error on the caller's own thread,
so the note guard reads it now (that read's L5),
and it found the login guard answering one start three times,
so that reading answers one finding per start (its L6).

## Walk the sources through the one walk, never a recursive read

Every source folder holds a `uses/` folder of links to the folders its code uses,
so a read that follows a link reaches the same module once per chain of links above it.
Measured 2026-11-27:
a recursive read of the source tree returned 165,978 entries and 163,498 `.rs` names
where the tree holds 4,234 entries and 3,905 Rust sources,
and joining that much text ended the planted-controls unit test with `RangeError: Invalid string length`
(issue 6580).
A Rust reader of this package that reads the sources walks them through
`package/git-policy/cli.container-tests/src/source_layout_source_tree.rs` (`source_tree_files`),
which enters each folder once,
never descends a link,
and gives the files in code unit order.
A fixture folder a reader makes itself is not the source tree,
so a reader of one may list it directly.

A Rust test that reads this crate's sources walks them through the shared scan of `source_guard`:
`source_scan_tests::discover` lists every `.rs` file under a root once,
`source_scan_tests::classified_sources` adds the module tree's answer about which of them are test-only,
and `source_scan_tests::source_text` reads one listed file.
`discover` enters each folder once,
reads nothing through a symbolic link,
skips a `uses` link that names a folder below the root and refuses every other link,
and its control `the_walk_reaches_a_linked_back_source_once_where_a_recursive_read_reaches_it_again`
(`src/checking_the_source_tree_against_the_rules/source_scan_walk_tests.rs`) holds a fixture of one source file and one link back into the tree:
the walk lists that file once and the `read_dir` recursion the walk replaces reaches it once per link above it.
No test of this crate lists a source folder with a `read_dir` recursion of its own,
and every walk of one asks an entry's own type with `entry.file_type()`,
never `path.is_dir()`,
which follows a link.
A check that looks for a needle reads one file at a time and holds that file's text alone.
Measured 2026-11-27 (issue 6598):
the sources were 3,905 Rust files of 46,090,082 bytes when these readings were taken,
and the control that held them all read through the `uses` links read 165,978 entries,
104,219 files and 888,676,493 bytes,
holding 890.5 MiB of resident memory for 22.1 s of a suite that runs for about sixteen minutes;
the same control reads one file at a time now,
in 0.8 to 7.7 s and 27.2 to 28.0 MiB.
A control that builds a tree from the sources reads them the same way,
because a walk that descends one link builds that tree forty times over:
`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_worktree_clone_zfs_measurement_tests.rs` read 163,706 files and 1,658,426,907 bytes of `src`
where the tree held 4,110 files and 49,829,839 bytes.

A test that needs one Rust file by the module that declares it goes through
`package/git-policy/cli.container-tests/src/source_layout_rust_module.rs` (`rust_source_file_of_module`):
it reads the module tree of every target `Cargo.toml` declares,
through `scan_target_modules` of `package/mutation-test/cli-cargo-mutants/src/rust_module_target_scan.rs`,
and answers the one file whose module carries the name asked for,
with the module path that names it.
A `uses` link is no `mod` declaration and is never read,
so nothing here multiplies through the link folders,
and a name is the one part of a module a split leaves alone:
three tests that named the box their file stood in read nothing on a clone of `main`
that the every-folder move had run over on 2026-12-09.
Two files declaring one name,
and no file declaring it,
are refused with a sentence naming the name,
the count and each place,
so a planted copy in another box fails rather than passing as the crate's own,
and a module the move **renamed** is refused the same way:
that red names the split round that owes the new name,
because the name is what a test reads.

A planted control names one file and one needle in it,
and a needle goes stale without anything renaming it:
a split moves the guard into a sibling file,
or `cargo fmt` reflows the expression onto other lines.
`package/git-policy/cli.mutation/src/planted_guards_stale_check.rs` (`stale_reasons`) is what reports that,
so it names the control and the file whose text no longer occurs exactly once;
seven controls were stale on 2026-11-27 and the source walk's crash hid every one of them;
four of the seven had moved with a split,
and three were reflowed by `cargo fmt`.
A control whose guard moved names the file that holds the guard now,
and one whose text was reflowed carries the text as the file holds it,
with a comment saying which commit moved what.
A needle that compiles is not the same as a needle a campaign notices:
`pants --no-pantsd export-codegen //package/git-policy/cli:native.mutation.planted` is what proves that.

## A filtered run counts only when it ran the tests you meant

A `cargo test` filter that matches no test prints `ok. 0 passed`,
which proves nothing.
A filtered run counts only when its `test result` line names more than zero passed and the tests you meant,
so filter by the module path libtest prints (`service::service_instance::tests`),
never by a file name.
On 2026-11-26 two merge checks named `worktree_landed_after_a_merge::` and `binary::`,
which match no test in the library target,
and passed nothing until they were run again with filters that matched.

## A doc fence holds TypeScript pseudocode, because no task runs doc tests

A fenced block inside a Rust doc comment holds TypeScript pseudocode under `In TS you'd write (pseudocode):`,
as every other doc fence in this crate does,
and never a Rust example.
The gate's test step runs `cargo nextest`
(`package/git-policy/cli.container-tests/src/container_image_containerfile.rs`,
`RUN_ARGUMENTS`),
which runs no doc test,
and no task in `package/git-policy/cli/BUILD` passes `--doc`,
so a Rust example in a fence is compiled by nothing the gate runs.
An assertion a doc example states belongs in a control beside the code,
where the gate runs it.
A fence written without a language label is read as Rust by the repository's linter,
which then asks for rustdoc on the file and on each `use` in it
(`package/linter/monochromatic-lint/src/processors_fences.rs`,
`fences`).

## A doc fence is closed, and nothing reports one left open

Every doc fence is closed on the line after its last code line,
and no rule reports a fence that is never closed:
CommonMark runs an unterminated fence to the end of its container,
so the lines after it are code to every Markdown rule,
and a fix has nothing to say about the missing closing line.
The repository's configuration and `monochromatic-lint` `0.5.2-alpha.24`
reported nothing for the `//!` fence with the info string `ts` in `src/running_every_check_in_order/the_built_in_policies/policy_forbidden_strings.rs`,
which stayed open from `8ac11438b8` (2026-11-26T19:44:23-05:00) until this round closed it,
while a break planted in the same source was reported in the same run (2026-11-27).
So count the file's doc fence lines before a commit:
an odd count means one is open.

## Search the open branches before deleting anything as unused

Pieces of later steps are built ahead and live on branches until they merge,
so a function,
type or file that nothing on `main` calls may still be called on a branch.
Before you delete one as unused,
search every branch on origin for its name
(`git grep <name> $(git for-each-ref --format='%(refname)' refs/remotes/origin)`).
`1f5aa01430` (2026-11-25T17:25:36-05:00) deleted `the_account_cache` as uncalled,
and step 17's branch called it.

## Format with the root `rustfmt.toml` before each commit

The root `rustfmt.toml` sets the layout,
and this crate was formatted by it in `00b6a940b4` (2026-11-26).
Run `cargo fmt` in the crate before each commit,
and end with `cargo fmt --check` printing nothing.
The package's `format.rust` task is where that runs,
so no round spells the tool itself:
`pants --no-pantsd export-codegen //package/git-policy/cli:format.rust` formats,
and `pants --no-pantsd export-codegen //package/git-policy/cli:format.rust.check` is the check,
which changes nothing.
The check is part of `//package/git-policy/cli:test.unit`,
which a push that touches this package runs,
and the rented gate runs,
so a file laid out differently turns both red.
Both tasks take their `rustfmt` from the toolchain `chromapm.lock.json` names and print which one that is,
so what `format.rust` writes is what the check accepts.
Words after `--` do not reach these tasks:
`format.rust -- --check` formats every file of the crate instead of checking it.
Commit only the files you changed yourself:
`cargo fmt` and `rustfmt <file>` follow each `mod` line into the files below,
so both also change files that had drifted before you came.
The root `rustfmt.toml` sets two unstable options,
so the toolchain is the nightly `rustfmt` that `chromapm.lock.json` pins.
While nothing but a round's own habit ran that check,
seventeen files of this crate drifted that way
(`doc/planning/git-policy-cli-rust-layout-check-in-the-lint-and-the-gate.md`).

## Give a new source file its placement row

After adding or renaming a Rust source file under `package/git-policy/cli/src/`,
and before committing it,
run `pants --no-pantsd run //package/git-policy/cli.container-tests:test.selected` naming
`live_tree_reader_no_tree_reader_and_mover_agree_for_every_source_file`.
The placement data is a record a merge cannot update for a file it brings,
so the writer runs this test before the commit;
the push check runs this suite after a push changes what it reads,
and a new file left unplaced would make that check red.
When the placement reader in `package/git-policy/cli.container-tests/src/source_placement_the_row_of_a_files_own_module.rs` lists a module with no placement or one naming another folder,
it refuses a file with no row of the planning data,
no module of its folder whose name it begins,
no one target for its folder and no row under `package/git-policy/cli/layout-placement/decided/`.
Add the decided row to a file under `package/git-policy/cli/layout-placement/decided/`,
keyed by the path with the data's `native/` level in front.
and sharpen its `why` when the file's reason is narrower than the folder's sentence.
Add no row for a sidecar,
which follows its subject,
or for an index,
which follows the files its folder holds.
A planning row that names another folder than the file stands in is dropped in the same change,
because a planning row records a move and is never rewritten after it.

A new source folder needs two things more,
and its files are refused until both stand:

- its name among the `children` of its group,
  and an entry of its own under `cli/<folder>`,
  in `package/git-policy/cli/layout-placement/the-group-of-each-target-folder.json`;
- a decided row for a file in it.
  Neither the entry nor the row is enough alone.

For a new folder run the whole suite,
`pants --no-pantsd export-codegen //package/git-policy/cli.container-tests:test`,
because several of its tests read the groups.

## Run the source checks before reporting

After changing the package's Rust sources,
run `pants --no-pantsd run //package/git-policy/cli:native.test.host -- checking_the_source_tree_against_the_rules`.
Check that Nextest lists the source tests by name and report its `Summary` line.
The filter `source_guard` became stale when the module moved on 2026-12-10T02:07:25-05:00.
A successful run selecting no tests proves nothing.
Those tests read the release code for patterns no module test sees,
such as a thread started off the async runtime.
On 2026-11-24 a merged branch broke `the_release_code_keeps_blocking_work_off_the_runtime`
because only its own module's tests had run.

## A made-up identifier in a test is assigned to a name

A test that needs a boot id,
a machine id or another value of that shape assigns it to a name first
(`const BOOT: &str = "..."`,
or a `let`),
and uses the name where the value is wanted.
The scan every branch passes before it merges reads a value of that shape as a machine's identifier
unless the line assigns it,
with an `=` in front of the value,
in a test or fixture file
(`definesAConstantInATestFile` in `package/mvm/cli/src/branch-scan.ts`).
A value written straight into a field,
as in `boot: String::from("...")`,
has no assignment in front of it,
so the scan refuses the branch and someone has to rule on a value the test made up.
That has held a merge more than once,
the last time on 2026-12-02.

## No test on the host opens `/dev/zfs`

This machine's home is on a ZFS pool,
and a test that opens `/dev/zfs` on the host acts on that pool.
Before you run a module on the host,
grep it for `OpenedDevice::open(`,
`ZfsDevice::open(`,
`LiveGate`,
`GatePaths::live`,
`before_requests(` and `preflight_the_add(`:
a test that reaches one of them opens the device.
Such arms run in a guest of the round's own,
on a file-backed pool,
and the host run's `--skip guest --skip _arm_tests` keeps the named ones out.

## A rewritten guest driver runs beside `main`'s version

A rewritten guest driver is proved by running it in its guest against `main`'s version,
and comparing the lines that say what an arm did:
the two are the same wherever the rewrite changed nothing.
That reading found the start probe's shared header broken since `dcf5877982`:
an unquoted handler assignment ran the wrapper as a command,
so every arm after `green` stopped at its fourth line,
in `main`'s driver and the rewritten one alike.
`dacca205b6` (2026-11-27T11:57:11-05:00) quoted it,
and those arms run;
that commit is older than `0.6.1-alpha.51`,
so the quoting is not one of the merges of the release after it.

## A unit file beside a guest driver needs no backend named

A unit file written beside a guest driver needs no backend named in its environment to load,
so the guest text it reads is built by a helper handed the backend,
never by a module that resolves one as it loads.

## A round runs no whole container gate

A branch merges into `main` when its round has ended and its report is read:
no whole container gate and no review is a condition of the merge
(`doc/decision/wrapper-merges-and-publishes-do-not-wait-for-reviews-or-mutation-runs.md`),
and one whole gate runs on `main` for each batch of merges.
So a round runs the modules it touched,
its guest arms where its brief asks for them,
and the controls its brief asks for,
red and green,
and says in its report which checks ran and which did not.
A round that adds or renames a file naming `podman` or `docker` as a program also runs
`pants --no-pantsd export-codegen //package/container-limit/core:test.unit`,
whose `package/container-limit/core/src/container-start-sites.unit.test.ts` lists every such tracked file:
it fails until the new path is listed with the role it plays,
and the `advisory-core` workflow that runs it does so only when its admission gate lets a push to `main` through,
so a merge can land without it (issue 6588).

A round that changes any Rust of this package runs the plain `pants --no-pantsd export-codegen //package/git-policy/cli:native.clippy`,
and every feature variant whose lines it touched,
before it ends.
Every finding that task reports is a shape the compiler accepts,
so `cargo check --all-targets` and the repository's linter are green over the same lines and say nothing of it.
Crate split round five ran both of those and no Clippy task on 2026-11-28,
and the whole gate on `main` at its merge `0fdded5bda` (2026-11-28T21:50:53-05:00)
ended `gate-exit-status=1` on eleven findings once its 12,873 tests passed:
ten bindings that shadowed another or did not need their box in the library,
and a `return` its tests left out (issue 6705).

A round that writes or moves a line behind a feature name runs that feature's task
(`native.clippy.test-only-switches`,
`native.clippy.start-probe-raised-deadline`,
`native.clippy.measurement` or `native.clippy.without-zfs-retry` in `package/git-policy/cli/BUILD`)
as well as the plain `pants --no-pantsd export-codegen //package/git-policy/cli:native.clippy`
(`cargo clippy --locked --offline --all-targets -- -D warnings`),
because the gate's Clippy step and every plain run compile without a feature
(`package/git-policy/cli.container-tests/src/test_container_workflow.rs`),
so nothing else lints a line only that build has.
The controls' test-only switches take `pants --no-pantsd export-codegen //package/git-policy/cli:native.clippy.test-only-switches`
(`cargo clippy --locked --offline --all-targets --features test-only-switches -- -D warnings`),
the start probe's raised deadline takes `pants --no-pantsd export-codegen //package/git-policy/cli:native.clippy.start-probe-raised-deadline`
(`cargo clippy --locked --offline --all-targets --features start-probe-raised-deadline -- -D warnings`),
and the fence's measurement routes take `pants --no-pantsd export-codegen //package/git-policy/cli:native.clippy.measurement`
(`cargo clippy --locked --offline --all-targets --features measurement-routes -- -D warnings`).
On 2026-11-27 the switch task failed alone on an unused re-export in `package/parallel-work-within-a-budget/core-rust/src/running_independent_jobs_side_by_side/lazy_runtime.rs`,
whose only namer,
`src/waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/no_switch_is_read_without_its_feature_tests`,
is compiled out where the feature is on (issue 6570);
the raised-deadline task,
added the same day,
failed alone on a test-only import
and a test-only constant that a build with the feature names nowhere
(`src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_start_probe/probe_deadline_tests.rs`,
issue 6575),
and the measurement task was green with nothing to fix.

## One round's check, clippy and tests run on a rented machine

One build of this crate holds 2.6 to 4.8 GiB,
and on 2026-11-29 up to twenty of them ran at once on the one workstation every round shares,
which kept that machine's memory full for hours
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Demanding work goes to rented machines,
the firewall is opened beforehand,
and paused rounds resume by search").
Since that day the crate's check,
its clippy and its tests run on a rented machine,
and one task per action is all a round types.
The machines are Beam's:
spot first,
and on demand when spot has none.
Nothing is made on OVHcloud any more;
the measurements further down name its size `c3-16-flex` because they were taken there.
`package/git-policy/cli.container-tests/src/bin/manage_remote_machine.rs` runs that script,
over `remote_machine_main.rs`,
and the five tasks beside the local ones are `native.rented.check`,
`native.rented.clippy`,
`native.rented.test`,
`native.rented.test.binary`
and `native.rented.destroy`.
The crate has two test targets and a local task for each,
so each has its own action:
`test` runs the words of `native.test.host`,
the library's controls,
and `test.binary` the words of `native.test.binary.host`,
the ones that start the built executable as a program.

A round types these,
in this order,
from the repository top level.
The machine's name is the round's own:
it begins with two lowercase Latin letters and a hyphen,
which are the round's prefix,
and no earlier round has used those two letters,
because a released branch frees its label,
and a machine an earlier round left standing under the same two letters would share the prefix an explicit `destroy --all` ends.
Every machine whose name begins those two letters and the hyphen is this round's,
which is the rule `package/mvm/cli/src/machines-of-round.ts` states,
and `remote_machine_machines_of_a_round.rs` reads the prefix from the machine's own name,
so every command line below keeps the shape it has.
The machine these pages show is `sample-r1`:
the tool refuses a name that does not begin with two lowercase Latin letters and a hyphen,
so the sample reaches no provider and rents nothing,
and a round types its own two letters where the sample has four letters and no hyphen.

```sh
# package/git-policy/cli: the backend, for every call below
export MVM_BACKEND=beam
# package/git-policy/cli: the first call makes the machine, prepares it and builds
pants --no-pantsd run //package/git-policy/cli:native.rented.check -- sample-r1
pants --no-pantsd run //package/git-policy/cli:native.rented.clippy -- sample-r1
pants --no-pantsd run //package/git-policy/cli:native.rented.test -- sample-r1 '<test name filter>'
pants --no-pantsd run //package/git-policy/cli:native.rented.test.binary -- sample-r1 '<test name filter>'
# package/git-policy/cli: this ends the named round's gate machine and its -checks machine
pants --no-pantsd run //package/git-policy/cli:native.rented.destroy -- sample-r1
# package/git-policy/cli: and this ends every machine of the prefix after saying which names it ends
pants --no-pantsd run //package/git-policy/cli:native.rented.destroy -- --all --prefix sample
```

The backend is named the way every guest task of this package names it:
`--backend <kind>` after the action,
or `MVM_BACKEND` in the environment,
and a call that names neither is refused before anything reaches a provider.
The kinds are `beam`,
`gcloud`,
`libvirt`,
`auto` and `ovh`;
`auto` tries this machine first under the `LXO` threshold,
then Beam,
then Google Cloud,
and records which provider each machine went to;
`beam` makes the machine through the `beam` command,
asks for spot first,
and its kernel has no btrfs support,
so the preparation builds btrfs and the modules its Kconfig selects as modules from kernel.org's source of the
running release with `/proc/config.gz`,
checks the tarball against kernel.org's `sha256sums.asc`,
keeps them under `/opt/btrfs-modules/<a release from uname -r>` and loads them with `insmod`;
when Beam changes its kernel the next preparation builds that release's folder,
and a release with no source or digest stops the preparation nonzero naming the release and source,
never leaving a plain directory.
Every action that makes a machine asks for 8 vCPUs and 16 GiB on libvirt and OVHcloud,
8 vCPUs and 32 GiB on Google Cloud and the virtual provider and 4 vCPUs and 16 GiB on Beam,
as the gate does
(`gate_machine_size_words` in `package/git-policy/cli.container-tests/src/rented_options_machine_size.rs`),
because a whole-library run had 8,952 MiB in use at its highest,
a gate that built with eight processors ran out of 16 GiB on 2026-12-23,
and Beam's smallest machine has 8 GiB.
Eight vCPUs built one driver's tests in 267 to 311 seconds,
where two took 910 to 1,111.
No task here names a backend,
and no task counts the project's machines:
the provider's quota in each region is the bound,
and a round keeps one machine at a time.
A round makes that one machine one call at a time,
because the listing a create reads and the create it then asks a provider for are two commands,
so two calls racing under two names of one prefix can both pass the listing and the tool cannot refuse that race:
the refusal of a second machine of the prefix holds only the calls that read the listing after the first one made its machine.
The two questions a round's `destroy` and a round's create ask are about the machines of that round's own prefix,
which are that round's and no other round's.

### What one call does

The first call makes the machine when the listing holds no machine of the round's prefix,
through the ZFS guest recipe's own `create`
(`package/zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts`,
which refuses a name a listing holds,
and removes a machine its own create could not finish).
It then prepares the machine,
checks that this worktree's commit is pushed,
fetches that full commit from its anonymous public remote on the machine,
refuses a commit that is not pushed here with the command that pushes it before a machine is made,
pushes this worktree's snapshot as before with one line saying so when the remote does not answer,
and runs the action's cargo line.
The four cargo lines are `RentedAction::words` in `package/git-policy/cli.container-tests/src/remote_machine_action_words.rs`,
the same words the local tasks in `package/git-policy/cli/BUILD` run:

- `check` runs `cargo check --locked --offline --all-targets`;
- `clippy` runs `cargo clippy --locked --offline --all-targets -- -D warnings`;
- `test` runs `cargo nextest run --locked --offline --lib --features test-only-switches --no-fail-fast`,
  and then whatever filter words the call gave,
  each of which reaches `cargo` as one word whatever it holds;
- `test-binary` runs
  `cargo nextest run --locked --offline --test native_binary --features test-only-switches --no-fail-fast`,
  and then whatever filter words the call gave.

The fail-mode word stands in both test lines because nextest stops at the first failure without it,
and a person who wants the stop gives `--fail-fast` after the machine's name,
which stands in that word's place (the section "A whole run of the executable's target" gives the control that holds
it).

A `check` call runs one line more than `native.check` does,
and it is the only task a round runs that compiles the fuzz
sidecar beside this package (`package/git-policy/cli.fuzz`):
`cargo check --all-targets --locked --offline` in the sidecar's own folder,
which is the first command of the sidecar's `lint.types` task,
after a `cargo fetch --locked` of the sidecar's own lock so that line reaches no network.
The sidecar links this crate by path,
so a trait item or a record this crate moves is a compile error there;
no other check of this package compiles it,
and the sidecar did not compile from 2026-12-02 to 2026-12-04 while every check of this crate stayed green.
`cargo_words_of` and `sidecar_check_lines_of` in `remote_machine_action_words.rs` hold those words beside the four action lines,
`rented_snapshot_entries` in `package/git-policy/cli.container-tests/src/remote_prepare_snapshot_entries.rs` puts the sidecar's manifest,
lock,
sources,
targets,
example and seeds into the snapshot the machine unpacks,
and `sidecar_words_and_action_lines_match_the_flag_terms` and `sidecar_entries_and_manifest_match_the_snapshot_terms` in `package/git-policy/cli.container-tests/tests/remote_prepare_sidecar_terms_tests.rs` fail when the check action stops naming the sidecar,
when its words drift from the sidecar's own task,
or when the snapshot stops carrying what its compile reads.
Measured on one `c3-16-flex` machine on 2026-12-04,
the line adds the sidecar's cold compile to the first `check` call there and a few seconds to the calls after it;
the round's report holds both figures.

On Google Cloud the machine the first call makes is deleted by Google after the time one call of each action
and the removal may take
(`rented_machine_delete_after.rs`),
whether or not the round is done with it,
so a round that outlasts it gets a new machine from its next call and builds from nothing.

The output is the machine's own,
streamed to the call's output while it is written,
and the call ends with the action's exit status.
`mvm exec` answers only once its command has ended,
so the action runs detached in the machine,
and the call reads its log a page at a time.

A second call finds the machine listed and keeps everything the first left:
the tree is replaced whole from the worktree,
and the crate's build folder sits outside it,
so only what changed compiles.
Measured on 2026-11-30 on one `c3-16-flex` machine this round made for the proof,
each pair a first call and a second one after one added comment line in a source file:

- `check`:
  287 seconds for the whole first call,
  which is the create,
  the preparation and the cold build,
  whose `cargo` line took 1m 51s;
  and 93 seconds for the second,
  which recompiled only `monochromatic-git-policy-cli`,
  in 17.33 seconds;
- `clippy`:
  137 seconds,
  whose `cargo` line took 1m 02s;
  and 98 seconds,
  which recompiled only that crate,
  in 24.81 seconds;
- `test` with the filter `foundation::iso_time`:
  184 seconds,
  whose build took 1m 48s,
  and whose run started 7 tests with 11,873 skipped;
  and 55 seconds,
  whose build was already up to date,
  so its 7 tests started 0.13 seconds in.

The highest memory the machine's own `/proc/meminfo` showed in use while each ran,
which every call prints as its own last line:

- `check`:
  5,694 MiB,
  and 3,533 MiB on the second;
- `clippy`:
  5,989 MiB,
  and 4,630 MiB on the second;
- `test`:
  7,711 MiB,
  and 684 MiB on the second.

Measured on 2026-11-30 on one `c3-16-flex` machine the same round made for the executable's own target,
after those four calls above had left their build folder there,
with no build setting changed since:

- `check`,
  122 seconds,
  whose `cargo` line took 1m 02s,
  and 5,710 MiB at its highest;
- `clippy`,
  144 seconds,
  whose `cargo` line took 1m 06s,
  and 5,934 MiB;
- `test` with the filters `fondschaft_absent_placeholder` and `foundation::iso_time`,
  163 seconds,
  whose test build took 1m 38s and whose run started 7 tests in 0.026 seconds with 11,877 skipped,
  and 7,828 MiB;
- `test-binary` with the filter `abort_during_an_operation`,
  90 seconds,
  whose build was already up to date and whose run started 32 tests in 2.867 seconds with 1,408 skipped,
  and 775 MiB.

A call that changes one line pays nearly all of its time before the build:
those 55 seconds hold the machine check,
the preparation,
the snapshot of the worktree,
the push and the read of the sample file,
and the build inside them was up to date.

A call that is interrupted says which machine stands,
and prints the line that deletes it,
and so does every call that ends,
so a person never has to remember a name:

```text
git-policy rented machine: SIGTERM ended this call, so 'sample-r1' stands; delete it with: mvm --backend beam destroy sample-r1
```

The machine keeps its build folder until it is destroyed,
and it bills by the second until then,
so a round ends with `native.rented.destroy`.
A machine an interrupted call left behind is deleted by the same task,
whose line the call printed.

That task takes two forms.
With a machine's name it lists the round's prefix with the word `mvm` reads for a listing,
`launcher exec -- mvm --backend beam list --prefix <the round's prefix>`,
ends only that gate machine and `<machine>-checks` when the listing holds them,
says that one never made or already gone counts as done,
exits zero when none of the two is left,
and leaves every other machine of the prefix,
and so every other running round,
alone.
With `--all --prefix <the round's two letters>` it lists the prefix,
says first what it ends and whose round still answers,
runs the guest recipe's destroy step once for each name that listing holds,
and lists the prefix again.
Its last line says nothing of the prefix is left standing only once that second listing named none;
while a name of the prefix stands the call ends nonzero,
and its line names each machine that still stands,
with its own command to end it.
A destroy step that fails does not stop the call:
the machine it failed on is named where it failed,
with what its step said,
and the names after it are ended all the same.
The call then ends nonzero and names every machine whose step failed,
each with the command that ends it.
A listing that fails,
the first or the second,
ends the call nonzero in the destroy's own words:
it names the listing command and the lines it wrote,
says that nothing is known about which machines stand,
and asks for the same call again.
`package/git-policy/cli.container-tests/src/remote_machine_destroy.rs` (`destroy_the_machines_of_the_round`) is those steps.

A call that would make a machine lists the round's prefix before it asks a provider for anything.
The machine of this call's own name listed is the machine the call uses,
as before,
and no create runs.
Any other name of the prefix standing is refused,
with a line naming each machine of that other round and saying to give this round a prefix of its own,
then wait for that round to end,
never offering to destroy the other round's machines,
and no machine is made,
because a round keeps one machine at a time.
The rented gate is the exception:
its package checks run on a second machine named after the gate machine,
and only that checks call allows the gate machine to stand
(`make_the_machine_beside` in `package/git-policy/cli.container-tests/src/remote_machine_create.rs`;
the section "The gate on a rented machine" of the package's README).
A round may still destroy and make another later:
that create finds none of the prefix standing.
A machine name that does not begin with two lowercase Latin letters and a hyphen is refused before anything reaches a
provider,
because those three characters are what say which machines the call may end,
and a name written in another case would name machines no round's listing holds.
`remote_machine_machines_of_a_round.rs` reads the prefix and writes those lines.

### Two calls on one machine at once, and what they share

Two calls may run on one machine at once,
and a round does it:
a `clippy` call and a `test` call started together on one machine were what met issue 6863,
where each printed the other's lines.
Nothing in the script refuses a second call,
and no call waits for another.

Each call's log on the machine is its own.
Every call makes a word of its own,
128 random bits written as hex (`call_token_of` in `package/git-policy/cli.container-tests/src/remote_machine_log_names.rs`),
and names its two logs with it:

- the action's log is `rented-action-<action>-<token>.log` in the machine's `/mnt/shared`,
  so a reader knows which action wrote the file and which call it belongs to (`action_log_of`);
- the shared preparation's log is `rented-prepare-<token>.log`,
  because the preparation runs for every call rather than once per machine (`prepare_log_of`).

A call prints both names as it starts,
so a failure's log is found without a second command:

```text
git-policy rented machine: running clippy on 'sample-r1', whose log of this call is /mnt/shared/rented-action-clippy-9f2c1d0e5b7a4c3f8d6e1a2b3c4d5e6f.log
```

The step file and the launcher are named from the same word:
`<log>.step.sh` and `<log>.launch.sh`,
in `/mnt/shared` and in this worktree's `target/rented-machine-logs`.
So one call's `mvm push` cannot replace the step file another call's launcher is about to run.

A call reads its log's end and its exit status like this:
the step file runs the action's words with both streams written into that call's own log,
and appends one status line when they end,
`DONE=<status>` (`package/git-policy/cli.container-tests/src/guest_script_script_text.rs`,
`detached_script_files`).
The follower asks the machine for the lines it has not printed yet,
a page at a time (`tail --lines=+<n>`),
and the first whole line of a page that is `DONE=` followed by digits ends the wait
and is answered as the action's exit status (`log_page_of` in `package/git-policy/cli.container-tests/src/remote_machine_log_follow.rs` and `done_status_of`).
Every line before it is printed and every line after it is dropped,
because a script's own child may still write after the launcher marked the script's end.
A page that ends in the middle of a line is asked for again from that line's beginning,
so no line prints twice and none is lost.

What two calls of one machine share,
and what that means for a round:

- **the build folder**,
  `~/git-policy-cli-rented/target`,
  which outlives every call.
  `cargo` locks a build directory (`.cargo-build-lock` and `.cargo-lock` in cargo's own binary),
  so two calls' `cargo` lines do not compile at once:
  the second says it is waiting for the file lock and goes on when the first ends.
  That lock is cargo's and it covers a `cargo` line,
  not the rest of what a call does;
- **the tree folder**,
  `~/git-policy-cli-rented/repository`,
  which every call replaces whole before it builds (`tree_steps_lines_of`).
  A call started while another is building replaces the sources under it,
  so two calls at once compile the worktree's tree twice in turn,
  never two trees;
- **the tree comparison of one action**,
  its manifest files (`tree_manifest_files_of` in `package/git-policy/cli.container-tests/src/remote_machine_script.rs`),
  which are keyed by action and not by call.
  Two calls of one action at once adopt each other's comparison;
  two different actions keep one each;
- **the machine's memory readings**,
  `~/git-policy-cli-rented/meminfo-used-mib`,
  which each action truncates at its start and appends to once a second.
  A call's highest figure is therefore the machine's while both calls ran,
  not that call's alone;
- **the machine's shared folder**,
  where every call's own logs and step files sit beside every other call's.

Nothing removes a call's three files from `/mnt/shared`,
so a machine that outlives many calls keeps a few KiB per call there
until `native.rented.destroy` takes the machine away.
That is the price of a name no other call can be at,
and it is why a call never reads what another call left:
the path it opens is one the machine held nothing of before its own step wrote it,
and a log another call left beside it is left exactly as that call left it.

### What a call gives the files it unpacks, and the one line that says which

`tar --extract` gives each file the modification time the round's worktree last wrote it,
in `tree_steps_lines_of` (`package/git-policy/cli.container-tests/src/remote_machine_script.rs`).
Cargo compiles a source only when that time is after the dep-info file the last build wrote,
as the record of the trap walks through with Cargo's own source:
[the record of the trap][issue-6838-record].
A source changed in the worktree while an earlier call's build was running therefore arrives older than that build,
and a call can report success having compiled nothing (issue 6838).

Every call now writes a manifest of the sha256 checksum of every file it unpacked,
compares it with the manifest the last call of **that action** left,
and gives the files whose content differs the machine's own time.
Every other file keeps the time the archive gave it.
The comparison is kept per action because Cargo keeps a fingerprint per unit:
an action's build answer is no answer about another action's units.
A call adopts its own comparison only once its `cargo` line ended zero
(`tree_manifest_adoption_line_of`),
so a build that failed or was interrupted leaves the changed files to be given a time again.
A machine that holds a build folder and no manifest for that action cannot tell the two apart,
so it gives every file the time of its unpack,
which compiles more than it must and never less.
A tree holding a file name `sha256sum` writes escaped (a backslash or a newline) is refused by a line naming the count,
rather than compared wrongly.
The comparison is one pass of `find` and `sha256sum` over the tree:
measured on 2026-12-01 at 139 milliseconds,
over `5,149` files of `65,556,723` bytes on a `c3-16-flex` machine.

Every call prints one line about it,
and a round reads that line in its kept log:

```text
RENTED-MACHINE: sources changed since the last unpack: package/git-policy/cli/src/waits_logs_names_and_checksums_used_everywhere/text_time_and_records_written_like_javascript/utc_time_stamps_like_javascript.rs (given the time of this unpack)
RENTED-MACHINE: sources changed since the last unpack: none (every file keeps the time the last call gave it)
RENTED-MACHINE: sources changed since the last unpack: every file, because this machine holds no tree from an earlier call
```

**The rule a round follows:**
a green run counts only where the call's log names the sources the round changed since the last call,
and shows the crate compiled after the round's last change to it,
not because the call ended zero.
A source the round changed while a call was running is named by the next call.
A line that says none changed while the round has changed a source is a defect to report,
and no round touches its sources to make a call compile them.
A compile of the crate,
read alone,
is not evidence that the tree changed.

#### What each way of mending it cost

Measured on 2026-12-01 on one `c3-16-flex` machine this round made and destroyed,
with the arms alternating in the same round,
each arm a source changed and given a time before the machine's last build,
and the spread on unchanged input measured first:
three calls with the tree byte-identical between them took `117,269`,
`122,508` and `125,423` milliseconds of call,
a spread of `8,154` milliseconds,
or 6.5 percent of the middle,
and 19.95,
20.12 and 20.62 seconds inside `cargo`.

- **the flow as `main` has it:**
  `92,068` and `128,892` milliseconds of call,
  0.17 seconds inside `cargo` both times,
  and no `Checking` line.
  It is the cheapest and it is wrong:
  the crate was never compiled,
  and the call reported success for a tree that had changed.
- **every file given the time of the unpack:**
  `166,046` and `153,466` milliseconds of call,
  55.51 and 55.83 seconds inside `cargo`,
  the crate compiled and every path crate with it.
- **only the files whose content changed:**
  `138,443` and `130,260` milliseconds of call,
  20.28 and 19.92 seconds inside `cargo`,
  the crate compiled and nothing else.

As ratios to that round's control arm:
every file took 1.80 and 1.19 of the control arm's call,
and only the changed files 1.50 and 1.01.
The call's own overhead varies more than the difference between the ways,
the machine check,
the preparation's answers,
the snapshot,
the push and the log included:
the two control calls took `92,068` and `128,892` milliseconds,
a spread of 40 percent,
so the wall time does not separate them.
Cargo's own line does:
0.17 seconds for a call that compiled nothing and was stale,
20.1 seconds for the crate alone,
which is the compile the change asked for,
and 55.6 seconds for the whole tree,
which is 2.8 times as much.
The way taken is the third one:
it never reports a changed tree as fresh,
and it pays the crate's own recompile and no more.
A call on a machine that holds no manifest for its action gives every file the time of its unpack,
which is a cold build of the crate and every path crate.
Measured on 2026-12-01 on one new `c3-16-flex` machine with the merged tree:
`check` 1m 48s of `cargo`,
whose first call also made and prepared the machine,
`clippy` 1m 28s on its own first call there,
and `test` with the filter `foundation::iso_time` 2m 14s,
whose run started 7 tests of `12,040`,
all passing.
That is the cost a round pays once per action per machine,
and it replaces an answer that came from another action's build.

[issue-6838-record]:
../../../../doc/troubleshooting/a-rented-machines-unpack-keeps-each-files-own-time-and-cargo-compiles-nothing.md

### What a rented machine is prepared with

The preparation installs the packages both test targets' controls use,
the SSH programs a real SSH question needs,
the releases `chromapm.lock.json` already pins,
which it reads out of that file rather than typing them into the script:

- `build-essential`,
  for the C code `aws-lc-sys` compiles and for the linker;
- `git` and `git-man`,
  because the hook-event guard reads `/usr/share/man/man5/githooks.5.gz`,
  which Ubuntu ships in `git-man` rather than in `git`;
  the built Git release's own manual pages come from its `git-manpages-<release>.tar.xz`
  and are unpacked into `/usr/local/share/man`,
  and the minimised image's diversion of `/usr/bin/man` is removed so man-db's own program reads them;
- `git-lfs`,
  so the upload controls run for real,
  rather than pass without one;
- `strace` and `lsof`,
  for the controls that trace a command,
  and that list a file's holders;
- `man-db`,
  for the `man --where` the same guard runs;
- `btrfs-progs`,
  for the fixture filesystem below;
- `openssh-client` and `openssh-server`,
  because four terminal controls ask a real SSH question of a throwaway `sshd`;
- `tools.rust.version`'s toolchain with its `clippy` component,
  `tools.cargo:cargo-nextest`'s release,
  `tools.pnpm`'s release,
  which the repair control starts,
  the Pants release the lock's `pants` row pins (`pants_lines_of` in `package/git-policy/cli.container-tests/src/remote_prepare_downloaded_release_lines.rs`),
  and the environment launcher command at `/usr/local/bin/launcher` (`launcher_lines_of`),
  which runs the unpacked tree's own built launcher (`RENTED_ENVIRONMENT_LAUNCHER_ENTRY` in `remote_prepare_downloaded_release_constants.rs`).

Every call asks whether each piece is there and installs only what is missing,
so the first call installs and a later call costs a few answers.
Measured on a Beam machine on 2026-12-17,
the then-pinned release download,
digest check and extraction took 4.7 s,
the Git manual-pages download,
digest check and extraction 0.12 s,
and `mandb --quiet` 0.12 s,
so the new pieces cost about 5 s of a fresh machine's preparation.

Six facts a stock Ubuntu 24.04 image does not have were each found by a whole-library run on the machine,
read out of the controls' own refusals,
and added to the preparation.
Measured on 2026-11-30 on one `c3-16-flex`,
that first run failed 278 of 11,825 controls,
and each fact below removed its own share of them:

- **the account and not root.**
  The action runs as the image's own account,
  `ubuntu`,
  because the crate's controls are written for an account,
  as the container gate's are.
  The machine's root words start the script,
  and `runuser` hands it to that account.
  Measured the same day,
  running them as root failed the same 278 controls,
  two of them different ones:
  this is parity with the gate,
  not a count that moved.
- **a btrfs fixture filesystem.**
  198 controls said the fixture root was not on btrfs.
  The preparation makes a sparse file of `RENTED_BTRFS_IMAGE_SIZE`,
  formats it once,
  mounts it at `RENTED_BTRFS_ROOT` with `user_subvol_rm_allowed`,
  and the action exports `CLI_GIT_TEST_ROOT` to it.
  The rented gate's suite container bind-mounts that folder as its `CLI_GIT_TEST_ROOT` too,
  and names the same folder in `CLI_GIT_REAL_BTRFS_ROOT`,
  so its btrfs and real-subvolume controls run on the same real btrfs filesystem.
  Without that mount option,
  ten controls answered EPERM to a subvolume destroy.
- **the user namespace Ubuntu's AppArmor withholds.**
  53 controls said the host let no unprivileged process make one.
  The preparation answers `kernel.apparmor_restrict_unprivileged_userns=0`,
  where the kernel has that knob.
- **a current Git built and linked over `/usr/bin/git`.**
  Ubuntu 24.04 ships Git 2.43,
  and the fixtures ask for `--ref-format=reftable`,
  which arrived in 2.45,
  and for `:(attr:...)` pathspec magic,
  which came later again.
  The fixtures start `/usr/bin/git` by its absolute path,
  so a search path is not enough:
  the release is built from its own tarball,
  checked against the digest `www.kernel.org` publishes,
  installed under `/opt/git`,
  and linked over that path.
  Its Rust core is left out with `NO_RUST=1`,
  because that build needs `cargo`,
  which a fresh machine has not installed yet.
- **`sh` is bash as it is on the gate's distribution.**
  Four controls start a holder through `sh -c 'exec 3<>/dev/tcp/...'`,
  which is bash's own redirection.
  Ubuntu's `sh` is dash,
  which has no such path,
  so the holder never connected.
  The preparation points `/bin/sh` at bash.
- **the account's own descriptor bound.**
  One control walks a path deeper than a chain may keep,
  and opens one descriptor per component,
  which the stock soft limit of 1024 refuses.
  The action raises its soft limit to the machine's own hard limit,
  so no number is typed here.

A machine at Beam has no btrfs to mount:
its kernel was built without it and brings no module files (measured on 2026-12-16).
The preparation builds btrfs (with POSIX ACL support) and the modules it selects from kernel.org's source of the
running release,
loads them with `insmod`,
keeps them under `/opt/btrfs-modules/<release from uname -r>` so a later call and a machine restart find them again,
and builds a new release's folder when the machine's kernel changes.
A release kernel.org publishes no source or digest for,
a kernel with `CONFIG_MODVERSIONS=y` or `CONFIG_MODULE_SIG_FORCE=y`,
and a kernel still answering no btrfs after loading stop the preparation nonzero with a sentence naming the release and
what a person does next.
That is a test that did not run,
never green and never a known failure.
Where a gate runs without a btrfs fixture root,
its log holds a `BTRFS CONTROL NOT RUN` line for every btrfs control that skipped,
its verdict names the count of distinct controls that did not run,
and the gate is not green unless every skip is the acknowledged control that needs a filesystem other than btrfs.
Run those on a computer with a btrfs filesystem,
which `findmnt --types btrfs` names.
The mount needs the option `user_subvol_rm_allowed`:

```sh
CLI_GIT_TEST_ROOT=<a folder on that filesystem that Git may write to> \
  pants --no-pantsd run //package/git-policy/cli:native.test.host.btrfs -- btrfs
```

Where AppArmor confines Git,
as on the project's workstation,
that folder is one the profile names:
`grep btrfs-fixtures /etc/apparmor.d/local/git` shows it.
In any other folder `git init` answers `Permission denied`,
and most of these tests fail at their first step.
That says nothing about the wrapper.

The real-subvolume arm of issue 6420's controls asks for its own root,
named in `CLI_GIT_REAL_BTRFS_ROOT`,
and not for `CLI_GIT_TEST_ROOT`,
because the fixture-root variable is set on every run,
the workstation gate's tmpfs included,
so only a second variable can say "this run has a real subvolume".
The rented gate's suite container sets both variables to the same bind-mounted btrfs folder,
so those controls run there too;
the workstation gate sets only `CLI_GIT_TEST_ROOT`.
A call that names a directory on btrfs runs those controls for real:

```sh
CLI_GIT_REAL_BTRFS_ROOT=~/git-policy-cli-rented/btrfs-fixture \
  cargo nextest run --locked --offline --lib --features test-only-switches subvolume_no_data_is_lost
```

A call that names nothing prints one `REAL BTRFS CONTROL NOT RUN` line per control and passes,
and a call that names a directory that is not on btrfs fails them with the filesystem it found,
so no real arm can pass without a real subvolume under it.

A whole run of the executable's own target found four more facts the same way,
and each is now installed from its own release rather than from the image's packages.
Measured on a `c3-16-flex` machine this round made for the proof,
that first run started 1,434 controls,
ran them all with `--no-fail-fast`,
and failed 33 of them,
so each count below is the controls one fact removed from that figure:

- **Git's path holds the release itself.**
  A control reads `/proc/<pid>/exe` of the process it started and compares it with `/usr/bin/git`,
  and a link leaves that read naming `/opt/git/bin/git`,
  so the path now holds the built release as one file.
  One control answered its own panic,
  `process {} never became {REAL_GIT}` with the number and path filled in
  (`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_forwarding_tests.rs`,
  `wait_until_git`).
- **a `git-lfs` as new as the crate's own expected bytes.**
  Ubuntu ships 3.4.1,
  whose `git lfs install` writes the older `echo` hook,
  and the crate's `lfs_shim_text` holds the text 3.8.0 writes;
  the words a refused batch prints differ too.
  Three controls failed on the distribution's program,
  and the machine installs 3.8.1 from its own release tarball,
  checked against the digest that release publishes.
- **a `pnpm` the repair control can start.**
  One control starts a real `pnpm` in a fixture and fails,
  naming `CLI_GIT_REAL_TOOLS_ABSENT_ACKNOWLEDGED`,
  where the image has none;
  the machine installs the release `chromapm.lock.json` names,
  from the tarball and digest that lock records,
  so no version is typed here.
  No Node is installed beside it,
  because that tarball carries the runtime it needs.

- **a `pants` and a `launcher` a task can start.**
  The built-file conflict controls rebuild conflicted files by running a configured task in a separate folder
  (`binary_built_files_in_conflict_tests.rs`,
  whose fixture stands in a `pants` program),
  and the package's tasks start `pants` and,
  on the gate machine,
  `launcher`.
  The shared preparation installs the Pants release `chromapm.lock.json` pins
  (`pants_lines_of` in `package/git-policy/cli.container-tests/src/remote_prepare_downloaded_release_lines.rs`),
  links it at `/usr/local/bin/pants` and `/usr/bin/pants`,
  and writes the environment launcher command at `/usr/local/bin/launcher` (`launcher_lines_of`)
  that runs the unpacked tree's own built launcher (`RENTED_ENVIRONMENT_LAUNCHER_ENTRY` in `remote_prepare_downloaded_release_constants.rs`).
- **a `man` that shows a page.**
  The minimised image diverts `/usr/bin/man` to a script that prints a notice,
  and the source release carries no manual pages,
  so `git merge --help` printed the notice and exited 0 without Git's page.
  The machine restores man-db's own `man`
  and unpacks the release's `git-manpages-<release>.tar.xz` into `/usr/local/share/man`,
  where both `git merge --help` and `man githooks` find it.
- **an OpenSSH whose `sshd` reads what the terminal controls write.**
  Four controls of the executable's target write `PerSourcePenalties` into a throwaway `sshd`'s configuration,
  which the image's own 9.6p1 refuses as a bad option,
  so that server never listened there.
  The machine builds 10.6p2 into `/opt/openssh` and installs it with the release's own `install-nokeys`,
  and the action names that prefix in `CLI_GIT_OPENSSH_DIRECTORY`,
  so those four start the built `sshd` and never the machine's own.
  Nothing of the preparation writes `/usr/sbin/sshd`,
  `/etc/ssh`,
  a host key or a unit:
  that path is where the machine's own SSH package keeps its server,
  and a preparation that linked its build over it took two machines' SSH away on 2026-11-30
  (`doc/troubleshooting/a-rented-machine-answers-no-ssh-after-an-openssh-build-in-its-preparation.md`).

What the ZFS guest recipe's own preparation does is left out,
because no action here opens `/dev/zfs`:
the OpenZFS userspace and module build,
`pahole` and the kernel headers under it,
the autotools and development packages that build OpenZFS,
and the fixture root and kernel-release assert the recipe makes.
Node is left out too,
which the container gate's image carries,
because no test of either target of this crate starts it.

A read of the provider that fails once is not the machine's answer,
and a call that meets one refuses with `mvm`'s own words,
naming the machine:
running the same command again is what such a refusal asks for,
and the machine's work is kept.

### What cannot run there

A machine rented for these four actions has no ZFS pool,
so one control of the library's target cannot do its work there:

- `subvolume::fs_kind::tests::zfs_a_real_mount_answers_with_its_kind`,
  which asks for a ZFS fixture root.

The action's own script states the absence
(`package/git-policy/cli.container-tests/src/remote_machine_script.rs` exports `CLI_GIT_ZFS_ABSENT_ACKNOWLEDGED=1` beside the fixture root),
because the root a rented machine prepares is its own btrfs filesystem and never a ZFS dataset,
as `native.test.host.btrfs` states it for its btrfs root.
So the control prints one `ZFS CONTROL NOT RUN: ...` line and passes there,
and a run that stated nothing would fail it with the filesystem it found.
The whole-library run recorded below failed it because that run stated nothing.

Measured on 2026-12-01,
a rented machine's kernel answers by image:
the catalogue's `Ubuntu 24.04` image,
which the recipe's own create boots,
answered `ENOTTY` (`errno: 25`) to `NS_GET_ID` and `ENOSYS` (`errno: 38`) to `listns`,
and its release was `6.8.0-136-generic`;
the catalogue's `Ubuntu 26.04` image booted `7.0.0-28-generic`,
which answered an id to `NS_GET_ID` and listed that machine's own mount namespaces.
So the walk's controls read no id on a machine of the recipe's own image,
where
`worktree_clone_forced_removal::taskless_namespace_walk::tests::a_tasks_namespace_answers_its_id_or_this_kernel_has_none`
prints a `CONTROL NOT RUN` line naming that refusal rather than failing,
and `worktree_clone_forced_removal::taskless_namespace_walk::tests::a_table_with_no_task_answers_no_id`,
which reads no task's namespace,
runs there as it does everywhere.
A control that asks the running kernel states what it does on a kernel without the call.

The gate's machine is the catalogue's `Ubuntu 26.04`,
which the section above names and gives the reason for,
so both walk controls run there and answer ids,
and a machine of the recipe's own image is the one that prints `CONTROL NOT RUN`.

A round runs the ZFS control,
and the walk's two,
here on this workstation,
because the recipe's own image boots the kernel that answers no id:

```sh
# package/git-policy/cli: the ZFS control a rented machine cannot run, and the walk's controls, here
pants --no-pantsd run //package/git-policy/cli:native.test.host -- subvolume::fs_kind::tests::zfs_a_real_mount_answers_with_its_kind
pants --no-pantsd run //package/git-policy/cli:native.test.host -- worktree_clone_forced_removal::taskless_namespace_walk::tests::a_tasks_namespace_answers_its_id_or_this_kernel_has_none
pants --no-pantsd run //package/git-policy/cli:native.test.host -- worktree_clone_forced_removal::taskless_namespace_walk::tests::a_table_with_no_task_answers_no_id
```

The executable's own target has eight such controls on the same machine:

- eight ask for a ZFS fixture root,
  which a machine with no pool cannot give them,
  and each prints its `ZFS CONTROL NOT RUN` line and passes where the run states the absence,
  which the rented actions' own script does;
  a run that states nothing fails each with the directory it found and the variable that acknowledges the absence:
  `worktree_clone_zfs::a_dataset_without_block_cloning_ends_in_gits_checkout_not_a_byte_copy`,
  `worktree_clone_zfs::a_destination_on_the_second_dataset_is_refused_and_git_fills_the_worktree`,
  `worktree_clone_zfs::a_different_key_cross_dataset_pair_does_not_qualify`,
  `worktree_clone_zfs::a_mounted_clone_is_no_source_for_a_checkout_dataset_slot`,
  `worktree_clone_zfs::a_same_dataset_add_is_served_by_clones_that_share_blocks`,
  `worktree_clone_zfs::a_same_key_cross_dataset_pair_does_not_qualify`,
  `worktree_clone_zfs::a_slot_a_mounted_clone_occupies_is_refused`,
  and `worktree_clone_zfs_measurement::a_clean_same_dataset_add_saves_disk_against_gits_checkout`.

The four controls that ask a real SSH question of a throwaway `sshd` run on a rented machine as well as here,
since the machine builds 10.6p2 into `/opt/openssh` and the action names it in `CLI_GIT_OPENSSH_DIRECTORY`:
`ssh_terminal::a_key_nobody_can_unlock_is_skipped_for_one_that_works_behind_a_proxy_command`,
`ssh_terminal::a_key_without_a_passphrase_connects_through_the_wrapper_with_no_agent`,
`ssh_terminal::a_typed_command_over_ssh_at_a_terminal_asks_no_passphrase`,
and `ssh_terminal::an_unknown_host_key_is_refused_at_a_terminal_and_never_asked`.
Those four ask their question of the `sshd` the prefix holds,
which is what lets a machine run them at all.

The ZFS eight cannot run on this workstation either,
and the guard that stops them there is `on_zfs_or_acknowledged`
(`src/the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_support_zfs_controls.rs`):
it panics unless `CLI_GIT_ZFS_FIXTURE_GUEST` names the throwaway guest whose datasets may change,
so the controls belong to the ZFS guest recipe's arms,
which is where the recipe sets it.
A round names each group by its own filter:

```sh
# package/git-policy/cli: the executable's two groups of controls, where each belongs
pants --no-pantsd run //package/git-policy/cli:native.test.binary.host -- worktree_clone_zfs:: worktree_clone_zfs_measurement::
pants --no-pantsd run //package/git-policy/cli:native.test.binary.host -- ssh_terminal::
```

The first of those two lines is the command a guest with a ZFS fixture root runs;
on this workstation each of the eight stops at the guard,
naming the guest variable it needs.

A whole-library run on the machine is the command a round types with no filter at all.
Measured on 2026-11-30 on a machine this round made for it,
with `origin/main` at `863149c964` merged into the branch,
that call took 377 seconds,
of which the test build took 1m 14s and the run 230.6 seconds,
and its highest memory in use was 8,952 MiB.
It ran 11,829 tests:
11,821 passed,
55 were skipped,
and 8 failed.

Six of those eight are expectations the crate's text has left behind,
which a run here would show in the same words:

- three in `worktree_copying`,
  because `0acec2725e` (2026-11-30T06:05:50-05:00) made every printed command quote its paths for a shell,
  which prints a safe path bare,
  and the expectation still spells `/repo/topic` in quotes;
- two in `source_guard`,
  because `5db5ae6aea` (2026-11-30T15:08:27-05:00) moved the line an excuse names,
  so the guard reads `package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/fixture_executable.rs:60` and finds no wait there;
- one in `account_companion`,
  whose expected sentence lacks the closing clause the code now prints.

Two controls beside those alternate under a suite this size.
Each was followed to its measured cause on 2026-11-30,
in whole-library runs of this size on a rented machine,
and each holds now.

`worktree::worktree_process_inside::tests::a_real_process_in_a_real_folder_is_found_through_the_hosts_own_entry`
was `a_real_process_in_a_real_folder_is_found_in_the_hosts_own_table`,
and it failed with the answer the walk gave on the left:

```text
  assertion `left == right` failed: the helper is named by its own id
    left: Some(WorkingProcess { pid: 207182, folder: Unreadable, name: "git_policy_cli-" })
   right: Some(WorkingProcess { pid: 207188, folder: Inside, name: "sleep" })
```

The process on the left is another control's helper:
`a_hidden_process_body_waits` is a copy of the test binary that calls `PR_SET_DUMPABLE` 0 and parks,
so the kernel refuses its working folder to this account,
and `process_working_inside` answers it as one that may be inside.
The rule that answers it is the age:
the walk reads the machine's uptime once,
before its loop,
and judges such a process by the start `/proc/<pid>/stat` gives,
so a process that started after that read makes the subtraction negative,
and a clock cannot report a negative age:
it is then as young as the clock can say,
and no folder proves it outside.
That is the right answer for a removal and the wrong shape for a control that wants its own helper named.
`worktree::worktree_process_inside::tests::a_hidden_process_that_started_after_the_tables_uptime_may_be_inside`
states it with a table it writes,
and the three real-process controls of that module read a table the control makes,
whose one numbered entry is a link to the host's own `/proc/<pid>`,
beside links to the machine's `self` entry and its `uptime`
(`a_table_whose_one_entry_is_the_hosts_own_answer_about`):
every answer there is still the kernel's own record of a real process,
and no other process of the run can answer first.

`worktree::worktree_remove::guard_tests::a_registration_holding_a_submodules_repository_is_left_to_git_and_goes_with_one_force`
failed on the ending the route gave:

```text
  assertion `left == right` failed
    left: Refused("... keeps the `modules` folder ... this removal carried no force to delete it. ...")
   right: LeftToGit
```

`Refused` is the answer of the explicit submodule guard,
which `remove_with` reaches only once the cleanliness proof has passed,
and the stand-in those controls run asked the conversion's proof (`worktree_clean::check_clean`)
where a removal makes `check_clean_for_a_removal`:
the removal's first question is the `modules` folder,
and the conversion's face has no such question,
so its verdict came from `tracked.txt`'s stat data alone.
That data is a race of the fixture's own making:
`age()` sets the modification time into the past and the kernel stamps the change time now,
`git reset --hard HEAD~1` before it rewrote the file and the index,
and `git update-index --refresh` then wrote the entry's change time as an end-of-second with a zero nanosecond part,
which `matches_stored` reads as any present value before it compares the seconds.
The face therefore refused when the refreshing run's kernel stamp fell in another second
(`tracked.txt differs from its index entry by size, times or inode`,
with the entry's `1796082301:330686151` against the file's `1796082301.379685299`) and passed when it did not,
so the ending turned on which second the index was written in.
The stand-in now asks the proof the removal makes,
and the control reads that refusal's kind and the stand-in's own answer before it runs the removal.

The runs behind that are whole-library calls on the machine,
each with `--no-fail-fast` from the second on:

- run 1,
  without the flag,
  stopped at its tenth test by nextest's own fail-fast
  and showed nothing of either control;
- run 2 failed the process control and passed the guard control;
- run 3 passed both;
- run 4 failed the guard control and passed the process control,
  whose mend was already in its tree;
- runs 5 to 10 passed both.

On the tree the last run was made from,
with `main` at `682b2ad622` merged in,
a whole run failed the two controls this machine cannot run,
and nothing else:
11,860 tests,
11,858 passed,
2 failed,
55 skipped.
The six stale expectations are gone from that tree:
`main`'s own rounds mended them while this branch worked.
Another family's own work can add one of its own,
as it did twice here:
`conflict::discarded_prune::guard_tests::passes_emptying_one_directory_together_audit_every_copy_once` in run 5,
whose own output was `EntryUnreadable` and "it was replaced while it was being read",
and `worktree_clone_forced_removal::removal_progress_file::tests::each_stage_advances_the_counter_and_is_read_back`
in run 9.
Each of those is its own module's question and was left as it stands.

### A whole run of the executable's target

`native.rented.test.binary` with no filter at all is a whole run of that target,
and a round types that when it changed something every control there touches.
Measured on 2026-11-30 on one `c3-16-flex` machine this round made for it,
with `origin/main` at `4835c2d650` merged into the branch,
the call took 652 seconds,
of which the test build took 1m 55s and the run 320.0 seconds,
and its highest memory in use was 4,660 MiB.
It started 1,447 controls:
1,430 passed,
6 were skipped,
and 17 failed,
the twelve that could not do their work on that machine that day,
which were the ZFS eight and the terminal four,
the four having been made to run there since,
and five that fail for the code's own reason.

Two runs earlier the same day say what the preparation's three programs are worth.
On a machine made before them,
a whole run of the target failed 33 controls;
on one made after them,
27 failed,
which is six fewer:
three on `git-lfs`,
one on the path `/usr/bin/git` answers with,
one on the absence of `pnpm`,
and one that alternates under a suite this size.

Nextest stops at the first failure unless it is told not to,
and a run that stops early reports a whole that is not one:
on 2026-12-04 a whole run of the library on `main`'s tip stopped at its 2,643rd test of 12,346,
and four rounds of that day each reported such a run as a whole.
So both test tasks of this package give the word themselves,
and so do the two rented actions built from their lines
(`native.test.host` and `native.test.binary.host` in `package/git-policy/cli/BUILD`,
and `RentedAction::words` in `package/git-policy/cli.container-tests/src/remote_machine_action_words.rs`).
A round names no word and gets every failure:

```sh
# package/git-policy/cli: every control of the executable's target, and every refusal
pants --no-pantsd run //package/git-policy/cli:native.rented.test.binary -- sample-r1
```

A person who wants the stop gives the word for it after the machine's name,
and it stands where the default stood rather than beside it:

```sh
# package/git-policy/cli: stop at the first failure, as nextest does when told nothing
pants --no-pantsd run //package/git-policy/cli:native.rented.test -- sample-r1 --fail-fast
```

`cargo_words_of` (`package/git-policy/cli.container-tests/src/remote_machine_action_words.rs`) swaps the one word for the other,
because the runner reads an option among the line's own words and never after a positional filter.
Every other word after the machine's name stays a test-name filter,
in the order given,
and a caller's own `--no-fail-fast` stands once.

The five of those seventeen that were faults each take a route an add reaches only on some roots,
and a second round on 2026-12-01 mended each
(`doc/the-five-controls-of-the-executables-target-where-the-fixture-root-can-snapshot-or-reflink.md`,
which holds each failing assertion and both arms after):

- three in `worktree_add_source_proof`,
  `a_worktree_add_proves_its_source_under_the_alternate_directories_a_command_names`,
  `a_worktree_add_proves_its_source_under_the_object_store_a_command_names`
  and `a_worktree_add_proves_its_source_under_the_replacement_base_a_command_names`,
  are reached where a root that can reflink has no mean-file limit,
  which is a btrfs root,
  so the clone rung reads the tree the variables move;
  the code was at fault:
  `worktree_clone_partial_tracked.rs`'s `read_tracked` asked the object database a command's environment names,
  so a held `GIT_OBJECT_DIRECTORY`,
  `GIT_ALTERNATE_OBJECT_DIRECTORIES` or `GIT_REPLACE_REF_BASE` turned the rung's own
  decline into the reader's refusal of a store the source never named.
  It asks `ObjectDatabase::open_of_the_repository_alone` now,
  as the clean check's reader already does;
- `worktree_checkout_workers::an_unset_checkout_workers_gets_parallel_checkout_before_the_subcommand` was reached on a root
  the clone rung can serve an add from,
  which is a btrfs root:
  the rung's first step is real Git's `worktree add --no-checkout`,
  which is no checkout of the tree and so carries no `-c checkout.workers=0`,
  and the line the control read was that step rather than the person's `worktree add`.
  The control was at fault:
  its fixture said "an untracked file,
  so neither rung serves an add",
  and that held on the ZFS fixture root only through the mean-file limit a clean source takes there,
  which the project gives no btrfs root.
  The fixture carries more changed tracked paths than the clone rung's changed-path cut allows on the
  fixture root's own filesystem,
  asked of the build's own cut (`a_source_the_cut_declines`),
  because one tracked file was declined only while that cut was a quarter of the tracked paths everywhere,
  and the floor of 500 the cut took on 2026-12-02 (`58ecc42008`) serves it,
  so Git's own checkout is the line the stand-in records;
- `worktree_clone::a_dirty_ordinary_source_below_the_whole_tree_limit_is_not_cloned` was reached where the clone rung
  has no whole-tree limit at all,
  which the project gives a btrfs root:
  the control's claim is the ZFS and unmeasured-filesystem arm.
  It was at fault:
  it asserted Git's own checkout on a root whose decision clones such a source whatever its size.
  It asks the build's own limit function for the fixture root's filesystem now and runs only where that answer is a
  limit,
  saying so where it is not,
  and `a_dirty_ordinary_source_on_a_root_with_no_whole_tree_limit_is_cloned` states that other arm.

The ten controls of `worktree_removal_around_a_volume` failed in those two earlier runs
and passed in this one,
because the round that mends them landed between:
each makes a volume or a mount point inside a worktree,
expects the removal to end with status 0 after printing the report that names what it left,
and the removal then exited 2 and named the path again as one it cannot take.

One control alternated under a suite this size,
as the library's two do:
`fault_trace::a_worktree_copy_killed_at_each_ioctl_leaves_a_recoverable_repository` failed in one whole run,
passed alone in a run of its own,
and passed in the whole run after it.
The round of 2026-12-01 measured what it raced,
and neither the machine's load nor a defect of the copy was it:
the counting run and the killing run of one sweep are two runs of the flow,
and a fixture whose index is as new as its files makes the placement ladder's clone rung refuse its entries
(`worktree_clean_stat_verdicts::stat_finding`),
so the two runs made different calls and an ordinal named a different call in each.
The fixture now writes its index a whole second after its files,
and the control follows the report the wrapper prints for a checkout a kill cut short
instead of demanding a worktree the wrapper is forbidden to finish.
The measurements and the two facts behind them are in
`package/git-policy/cli/doc/git-policy-cli-a-fault-trace-sweep-counts-one-thread-and-a-racy-index-changes-the-route.md`.

## The whole gate runs on a rented machine, one command per run

The gate is the largest block of this workstation that a routine task takes:
its suite of 13,264 tests took 963.1 seconds in the run of 2026-11-30T18:07:39-05:00,
beside a Clippy container and an image build,
and a whole log of that evening spanned 22 minutes 26 seconds.
So the gate has the route the four everyday actions already had:
one task makes a machine,
prepares it,
checks out the pushed commit from its anonymous public remote on the machine
(or pushes the worktree snapshot with one line when the remote does not answer),
and runs the gate's own steps there
(`package/git-policy/cli.container-tests/src/bin/run_remote_gate.rs` over `remote_verdict_gate.rs`,
`native.rented.gate`,
which `package/git-policy/cli/README.md` lists under "The gate on a rented machine").

```sh
# package/git-policy/cli: one command per run, from the repository top level; the sample name and the sample prefix
# word are refused on purpose, so a pasted example reaches no provider. Beam first, where the gate asks Beam for the
# eight vCPUs and sixteen gibibytes its work needs.
pants --no-pantsd run //package/git-policy/cli:native.rented.gate -- --backend beam --prefix sample sample-r1
# Add --keep-machine when the next call will use the machine at once;
# without it the call destroys the machine at its end.
pants --no-pantsd run //package/git-policy/cli:native.rented.gate -- \
  --backend beam --prefix sample --keep-machine checks sample-r1
pants --no-pantsd run //package/git-policy/cli:native.rented.gate -- --backend beam --prefix sample checks sample-r1
pants --no-pantsd run //package/git-policy/cli:native.rented.gate -- --backend beam --prefix sample destroy sample-r1
```

A gate call destroys its machine once the verdict is known and the logs are copied off,
for a green call,
a red call and a call that stops with an error after the machine was made or found,
because a rented machine bills by the second until it is destroyed.
`--keep-machine` keeps it for a caller that will use it again at once,
and the call's last line says it is billed until it is destroyed.
A log whose pull fails twice keeps the machine because it holds the only copy,
and the call prints how to fetch the logs and destroy it and ends nonzero.
A destroy that cannot be proved gone leaves the gate's verdict as printed,
says the machine may still be billed with the command that destroys it,
and ends the call nonzero;
a machine already gone counts as destroyed
(`finish_the_machine` in `package/git-policy/cli.container-tests/src/remote_verdict_gate_report.rs`).

A whole gate's call ends with the status of three parts,
and zero means all three answered zero.
The three are the gate's own program,
the four controls of a PID namespace its suite's container cannot run,
and the package's two checks.
Each check's answer is the mark its own subshell writes as it ends.
So a check that ended non-zero,
one the deadline stopped,
or one that left no mark is printed by name,
as `check test.unit: exit 1, so this gate is not green`,
and leaves the call red,
as `checks_answer_lines_of` and `gate_verdict_of` in `package/git-policy/cli.container-tests/src/remote_verdict_verdict.rs` decide it.
A call's report prints the run's status whenever the log holds the end mark the script stamped,
and otherwise names the log's last line and the last step the timeline marked.
A call that stopped early says what ended it that way,
as `gate_status_line_of` in `package/git-policy/cli.container-tests/src/rented_options_summary.rs` reads it.
The four files a call reads are copied off the machine with `mvm pull`,
because one command's standard output is captured with a bound on it,
and a gate's log is the largest of the four;
the whole reason is in `doc/a-rented-gates-exit-status-counts-its-run-and-its-checks-2026-12-06.md`.

Every step gives the round's own two lowercase Latin letters with `--prefix`,
and the machine's name begins those two letters and the hyphen after them.
The prefix is a word of the call and never a constant of a source file,
so no round edits this package to name its machines,
and two rounds never disagree about which prefix `main` holds.
A call that gives no prefix is refused before any machine is made,
with a sentence that says what to give,
a word that is not those two letters,
with the hyphen after them if the call gives one,
is refused the same way,
because every machine of a round is matched by those two letters and the hyphen after them,
and a name outside it belongs to another round,
and a name outside the prefix the call gave is refused too.
The word is `mvm`'s own for a listing,
so a round reads one word for one thing on both command lines:
`launcher exec -- mvm --backend beam list --prefix <the round's two letters>`.

The gate's `destroy <machine>` ends that gate machine and `<machine>-checks` and nothing else,
saying that a named machine never made or already gone counts as done and exits zero,
so destroying another name of a busy prefix leaves the running round alone.
Its `destroy --all` says first what it ends and whose round still answers,
ends every machine of the round's prefix,
names each one it left with the command that ends it,
and reads the listing again before it says nothing of the prefix is left,
so a gate round that typed two names leaves neither behind.
Its last line is the one a round acts on,
and a step that failed on a machine the listing read after it no longer names is said as what it is:
the machine is gone,
and its failure is no reason to run the call again.

`checks <machine>` is a round's first call on a fresh machine as well as a call on a machine a gate has run on:
the checks' script lays the pushed tree down itself,
with the four lines the gate's script uses
(remove the folder,
make it,
hand it to the machine's account,
and unpack as that account),
so it needs no `gate` call before it.
It replaces the tree whole,
as the gate's script does,
and the crate's compile output lives beside the tree,
so a `checks` call costs the machine an unpack and a `pnpm install --frozen-lockfile` its account runs
and never a rebuild.
The unpack and the install are the account's,
as they are in the gate's script:
root unpacking the tree,
or installing the workspace's dependencies with the account's home in `HOME`,
leaves files under that home that the account's own tools cannot write,
and each of the two checks then answers,
rather than running,
`failed create_dir_all: ~/.local/state/mise/trusted-configs` and `Permission denied (os error 13)`.
The other way the defect could have been answered is a refusal that names the call which prepares the machine,
which costs a round a whole gate,
whose suite alone took 963.1 seconds in the run of 2026-11-30T18:07:39-05:00,
for a round that wants to mend one check.

A call asks for the size its work needs,
eight vCPUs and sixteen gibibytes on OVHcloud,
libvirt,
Google Cloud and the virtual provider and four vCPUs and sixteen gibibytes on Beam:
OVHcloud through the catalogue flavor `c3-16-flex`,
which `--flavor <size>` may replace
(`launcher exec -- mvm --backend ovh sizes` prints the catalogue's words with the whole hour each is billed at),
and Beam,
Google Cloud,
the virtual provider and libvirt through `mvm create --vcpus <count> --memory 16`
(`gate_machine_size_words` in `package/git-policy/cli.container-tests/src/rented_options_machine_size.rs`).
Beam's account limits concurrent vCPUs,
so it asks for four;
Google Cloud's `CPUS_ALL_REGIONS` quota allows 32 processors at once where Beam's allows 30 (read on 2026-12-23),
so Google Cloud asks for eight;
and the virtual provider shares Google Cloud's eight because it may land there;
libvirt and OVHcloud ask for eight.
`--flavor` on Beam,
Google Cloud,
the virtual provider or libvirt is refused before anything reaches a provider,
with the words saying what to type instead:
`launcher exec -- mvm --backend <kind> sizes --vcpus <count> --memory 16`.

On OVHcloud the machine is made from the provider's catalogue image `Ubuntu 26.04`,
and that is a choice the gate makes for what its controls ask of a kernel
(`gate_machine_create_words` in `package/git-policy/cli.container-tests/src/rented_options_machine_image.rs`).
Beam and libvirt boot their own default Ubuntu 24.04 image,
Google Cloud boots `mvm`'s default `ubuntu-2404-lts-amd64` family from `ubuntu-os-cloud`,
and the virtual provider boots the Ubuntu 24.04 image of whichever provider its create landed on,
so the kernel the call reads and prints after preparation is what the machine answered.
A gate's suite runs in containers on the machine's own kernel,
so the image decides what a control can ask of a kernel at all,
and six controls read three calls of it:
`NS_GET_ID` on a namespace's own entry,
a procfs of a PID namespace's own,
and `statmount(2)`'s source of a mount.
Measured on 2026-12-02,
one small machine per image,
with one probe script of three reads
(`three-kernel-reads.py`,
whose lines are in that record):

- `Ubuntu 22.04.5` booted `5.15.0-186-generic`:
  it answered `ENOTTY` to `NS_GET_ID`,
  and it reported no unique mount number to `statx(2)`,
  so `statmount(2)` could not even be asked there.
- `Ubuntu 24.04.4` booted `6.8.0-136-generic`,
  and that release is the one the recipe's own image carries,
  which is what the four everyday actions' machines boot:
  it answered `ENOTTY` to `NS_GET_ID`,
  and it answered `statmount(2)` without the mount's source,
  with mask `0x8` where the newer kernel answers `0x208`.
- `Ubuntu 26.04 LTS` booted `7.0.0-28-generic`,
  which answered the namespace entry's own id,
  and which answered `statmount(2)` with the mount's root and its own source.
  Its procfs rule still refused a procfs of a namespace's own inside a container of the gate's bounds,
  for a full procfs and for one mounted with `subset=pid`,
  in the words `VFS: Mount too revealing`,
  while a tmpfs in a namespace of the process's own mounted there.

The four everyday actions keep the recipe's default image.
Their controls read none of the three calls,
so their preparation stays what a round measured it to be,
and a machine of that image prints `CONTROL NOT RUN` for the one control that asks:
a kernel answers `NS_GET_ID` with `ENOTTY`,
which the walk refuses as the design's `holder-unendable`,
naming the call and its errno.

OVHcloud moves a catalogue image without asking,
so the image's name is what a call chooses
and the machine's kernel is what it measures;
Beam's kernel is Beam's own and its default image is the one a Beam gate call boots.
Every call prints one line for each:

```text
git-policy rented gate: 'sample-r1' is made from the catalogue's Ubuntu 26.04, the image whose kernel answers NS_GET_ID and statmount(2)'s source; its procfs rule still refuses a procfs of a namespace's own (the measurements are in package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md)
git-policy rented gate: the machine boots kernel <release>, which is the kernel its containers run on and the one the gate's controls ask
```

The second line is `uname --kernel-release` asked of the machine through `mvm exec` after the preparation,
so a reader of one run knows what its containers ran on rather than what the image's name promised.

`doc/the-gate-machines-image-and-what-its-kernel-answers-2026-12-02.md` holds the whole measurement:
the three images' kernels,
the procfs read inside a container of the gate's own bounds,
one whole gate's counts and cost on `Ubuntu 26.04`
(13,488 tests run,
13,480 passed,
8 failed,
and the four stages' lengths),
the six controls of issue 6855 by name,
and the ways to make the four that still fail run,
each with what it lets the container's root reach.

`doc/the-rented-gates-checks-on-a-fresh-machine-2026-12-01.md` holds what a round measured on a rented machine:
a `checks` call as the first call on a fresh machine,
its timeline's four marks,
and the prefix a `gate` call gave its machine.

The gate's two containers are started by `package/git-policy/cli.container-tests/src/bin/run_remote_verification_program.rs`,
over `run_the_gate_program` in `remote_verdict_program.rs`.
Their bounds are the gate's own measured ones
plus one option the machine's engine needs:
`--security-opt apparmor=unconfined`.
A rented machine runs the engine as root,
and a rootful engine installs its default container profile into the kernel,
whose `deny mount,` answers `EACCES` to every mount a control makes in a namespace of its own.
Sixty-eight of the crate's controls read that as `errno: 13` from `MountTmpfs`,
and the executable's own read it as the sentence `unshare` prints,
`unshare: cannot change root filesystem propagation: Permission denied`.
A rootless engine cannot load that profile at all,
so this is the confinement the gate's containers already have on this workstation.
`doc/troubleshooting/podman-apparmor-profile-refuses-a-mount-in-the-container.md`
holds the source lines and the four arrangements measured on a rented machine.

### What a gate's machine is prepared with

A gate's steps are the gate's own modules,
in the order `native.test.container` runs them,
and each needs a program the four everyday actions never start:

- the CachyOS base is pulled and the derived base built by `ensure_test_base` in `package/git-policy/cli.container-tests/src/base_image_command_derived.rs`,
  so the machine needs a container engine.
  Ubuntu 24.04's own `podman` has no `--policy` on `pull`,
  which the gate's first step names,
  so the preparation installs the static release this workstation runs
  (both answered `podman version 6.2.1` on 2026-12-01),
  and copies its own seccomp profile to `/usr/share/containers/seccomp.json`,
  which is the file the gate's containers derive theirs from.
- the checks are the workspace's tasks,
  each started by a `pants --no-pantsd` command of its own through the environment launcher:
  the `test` tasks run the Rust tests of `cli.container-tests`,
  `cli.e2e` and `cli.mutation`,
  `format.rust.check` checks the wrapper's format,
  and `lint.types` runs `cargo check`.
  One command over several targets cancels the others as soon as one fails
  (Pants 2.34 has no option that lets them go on:
  `export-codegen` of an `adhoc_tool` target waits for its dependencies with `try_join_all`),
  and `--no-pantsd` commands in one checkout run beside each other.
  Two of those tests start Node programs of this repository,
  so the machine needs the Node release `chromapm.lock.json` pins (`node_lines` in `package/git-policy/cli.container-tests/src/remote_prepare_gate_prepare_script.rs`),
  the `pnpm` release that lock pins (the same tarball the shared preparation already unpacks),
  and the Pants release and environment launcher the shared preparation already installs.
  The tree the call pushes holds no `node_modules`,
  so the gate's script runs `pnpm install --frozen-lockfile` from the tree's own lockfile before it starts anything.
- the crate's registry sources are vendored into the image build out of the machine's own Cargo cache,
  and every step of the gate runs offline,
  so the script fills that cache with `cargo fetch --locked` before the gate starts.

Each piece asks whether it is already there,
so a second call costs a few answers.

Nothing is prepared for the confinement of the gate's containers:
the engine's container profile is turned off at the container's own start
(`--security-opt apparmor=unconfined`,
`container_bounds_of` in `package/git-policy/cli.container-tests/src/remote_prepare_gate_images_bounds.rs`),
so one line of a start decides it and a machine needs nothing re-prepared to change its mind.
The three ways round the profile were measured on a rented machine on 2026-12-01,
and each costs more than the start line:
keep the profile and lose the controls (what the gate on `main` did,
70 refusals);
load a profile of the project's own without `deny mount,`
(a file to keep level with the engine's template,
which moves with the engine's release);
or run the engine rootless,
which on that machine needs `uidmap` for `newuidmap`,
which the image ships none of,
though `/etc/subuid` and `/etc/subgid` already hold `ubuntu:100000:65536`;
a `Delegate=` drop-in adding the `io` controller,
which the image's `user@.service` does not delegate;
and a login session of the account's own,
because without the `io` controller the engine refuses the gate's own `--blkio-weight=10`
with `crun: open io.weight for writing: No such file or directory`.

### What a rented gate does not carry

- The workstation's `systemd` unit caps.
  They exist because that machine is shared with every other round;
  a rented machine is this run's alone,
  so only the gate's own container bounds are passed,
  with the processor count read from the rented machine and the suite's memory bound following its test threads,
  and every other measure is the workstation's.
- The gate's own verdict line.
  That line is the gate's systemd unit writing its exit status as the log's last line
  (`package/git-policy/cli.container-tests/src/gate_scope_unit.rs`),
  and a rented run has no unit around it:
  the call's own exit status is the gate's,
  and `native.gate.verdict` reads a log a unit wrote.
- `native.release.host-controls`,
  which runs on this workstation's btrfs filesystem and never in a container.
- The suite's ZFS acknowledgement is the image's and not the machine's.
  The gate's image states that its fixture root is not ZFS
  (`package/git-policy/cli.container-tests/src/container_image_containerfile.rs`),
  so the ZFS control prints a line naming itself and passes.
  The image still carries the btrfs acknowledgement,
  so a control on a fixture root without btrfs prints its `BTRFS CONTROL NOT RUN` line.
  On a rented machine the suite container bind-mounts the btrfs folder the preparation mounted at
  `RENTED_BTRFS_ROOT` as its `CLI_GIT_TEST_ROOT`
  and sets `CLI_GIT_REAL_BTRFS_ROOT` to the same folder
  (`fixture_root_arguments` in `package/git-policy/cli.container-tests/src/remote_verdict_program_bounds.rs`),
  so the btrfs and real-subvolume controls run on a real btrfs filesystem there;
  where the machine has no btrfs folder the verdict names the count of controls that did not run and is not green
  unless every skip is the acknowledged control that needs a non-btrfs filesystem.
  The workstation gate keeps the tmpfs fixture root the image's acknowledgements describe.
- AppArmor confinement of the gate's own containers.
  The engines confine a container only when they run as root,
  and this workstation's engine runs as the account,
  so the gate's containers are unconfined on both machines:
  the rented gate asks for it with `--security-opt apparmor=unconfined`,
  and a workstation gate has it because a rootless engine refuses to load the profile.
  What the gate keeps is its own seccomp profile,
  the capabilities the engine drops,
  `--network=none`,
  and its four bounds,
  each read back from inside a running container
  (`container_bounds_of` in `package/git-policy/cli.container-tests/src/remote_prepare_gate_images_bounds.rs`).
- A procfs of a control's own,
  on a machine whose kernel predates the exemption `subset=pid` has.
  Four controls mount a restricted procfs in a PID namespace of their own:
  the gate's container answers `a procfs of this PID namespace is mounted at /proc: Operation not permitted`,
  which is the kernel's "mount too revealing" rule over the paths the engine masks
  (`doc/troubleshooting/a-procfs-of-its-own-is-refused-in-the-gates-container.md`).
  Measured on 2026-12-01 in the gate's own image and bounds:
  with the confinement on,
  the pin control of `worktree_clone_forced_removal::blocker_end` is refused by AppArmor;
  with it off,
  that kernel rule refuses it;
  and with `--security-opt unmask=ALL` added,
  it passes.
  That option is not taken:
  it hands a gate container's root the host's own `/proc/sys`,
  `/proc/kcore` and `/proc/keys`,
  so no container of the gate changes a start option,
  a capability or an AppArmor setting for the four.
  Instead the gate's own program runs exactly those four on the machine itself,
  outside the containers,
  while the base image and the test image are built,
  with their fixtures in the folder `pid-namespace-controls` of the btrfs filesystem,
  apart from the suite's,
  which may still be running
  (`run_the_pid_namespace_controls` in `package/git-policy/cli.container-tests/src/remote_prepare_pid_controls.rs`),
  and the suite's image states that they ran there
  (`CLI_GIT_PID_NAMESPACE_CONTROLS_RAN_ELSEWHERE`,
  `package/disposable-test-folders/core-rust/src/folders_child_processes_and_sinks_a_test_throws_away/pid_namespace_controls_that_ran_elsewhere.rs`).
  A round that writes such a control runs it in the gate to see the step's `PASS` line,
  and runs it threaded on the machine with `native.rented.test` as it runs any other control.

## The size budget, and cutting as you go

The project's owner set a budget on 2026-12-02:
the package's Rust code stays at about 500,000 lines at most,
counted as `tokei` counts code,
and test files are exempt.
The owner's words for how:
"cut and clean as you go".
The record is the last section of
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`.

Measured on that day,
the Rust outside test files was 334,569 lines of code in 2,637 files,
and the test files held 579,883 more.
A test file is one whose name ends `_tests.rs` or `_test.rs`,
or one under a folder named `tests`.
The count is made from the repository's top level:

```sh
# run from the repository's top level
tokei package/git-policy/cli --types Rust --exclude '*_tests.rs' --exclude '*_test.rs' --exclude 'tests'
```

The owner also said that this cutting follows the repository's rules on sizing a remedy to its state
(`SZ1` and `SZ2` in `AGENTS.md`).
So a change that touches an area cuts there by the same sizes:
code that nothing uses goes;
code built for a state nobody has met that loses nothing goes too,
with the tests that hold only it,
and one sentence stating the limit takes its place where its users meet it;
code built for a state nobody has met that could lose work is cut down to the cheapest change that keeps it safe;
and code for a state a real run has met stays.
The cutting is sized the same way:
it is done while working in an area,
and no round is started only to cut.
By "clean" the owner also means refactors:
a change that touches an area leaves its code simpler where that can be done,
by merging what is duplicated and straightening what is roundabout,
in the same proportion and as the work goes.
A change's report says how many lines of code it adds and removes outside test files,
names each state whose code it cut,
and says what it refactored.
The budget is a ceiling,
not room to fill.
