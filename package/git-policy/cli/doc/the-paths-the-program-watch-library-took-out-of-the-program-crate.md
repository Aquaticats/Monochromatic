# The paths the program watch library took out of the program crate

Unapproved and non-final.

Round 11 of the crate split lifted `starting-and-watching-programs` out of `package/git-policy/cli`,
into `package/starting-and-watching-programs/core-rust` as `monochromatic-starting-and-watching-programs`
(`doc/planning/cli-git-source-layout-target-tree.md`,
section "Which libraries are lifted").

A record that cites a file of this library keeps its text (`AGENTS.md` rule `WR6`),
and this page is where such a record sends its reader:
every file of the library at the path it stood at,
and at the path it stands at now.
The module path a reader writes in Rust is the crate name,
the target folder,
and the file name without `.rs`,
as `monochromatic_starting_and_watching_programs::<target folder>::<file name>`.

## The files, by the path each stood at

Each line names a file at the path it stood at under `package/git-policy/cli/src`,
then at the path it stands at under `package/starting-and-watching-programs/core-rust/src`.

- `src/foundation/shown_so_it_cannot_rewrite_the_line_tests.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/shown_so_it_cannot_rewrite_the_line_tests.rs`
- `src/foundation/shown_so_it_cannot_rewrite_the_line.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/shown_so_it_cannot_rewrite_the_line.rs`
- `src/lock/holder_scan_evidence.rs`:
  `src/which_programs_are_running_and_since_when/holder_scan_evidence.rs`
- `src/lock/index_lock_holder_parsers.rs`:
  `src/which_programs_are_running_and_since_when/reading_the_output_of_a_holder_scan.rs`
- `src/lock/index_lock_holders_accounts.rs`:
  `src/which_programs_are_running_and_since_when/index_lock_holders_accounts.rs`
- `src/lock/index_lock_holders_tests.rs`:
  `src/which_programs_are_running_and_since_when/programs_holding_a_file_open_tests.rs`
- `src/lock/index_lock_holders.rs`:
  `src/which_programs_are_running_and_since_when/programs_holding_a_file_open.rs`
- `src/lock/proc_fd_holder_scan_tests.rs`:
  `src/which_programs_are_running_and_since_when/proc_fd_holder_scan_tests.rs`
- `src/lock/proc_fd_holder_scan.rs`:
  `src/which_programs_are_running_and_since_when/proc_fd_holder_scan.rs`
- `src/process/captured_child_run_to_its_end_tests.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/captured_child_run_to_its_end_tests.rs`
- `src/process/captured_child_run_to_its_end.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/captured_child_run_to_its_end.rs`
- `src/process/child_awaited_through_a_pidfd_descriptor_limit_tests.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_through_a_pidfd_descriptor_limit_tests.rs`
- `src/process/child_awaited_through_a_pidfd_stopping_the_child_and_the_processes_it_started_tests.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_through_a_pidfd_stopping_the_child_and_the_processes_it_started_tests.rs`
- `src/process/child_awaited_through_a_pidfd_stopping_the_child_and_the_processes_it_started.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_through_a_pidfd_stopping_the_child_and_the_processes_it_started.rs`
- `src/process/child_awaited_through_a_pidfd_tests.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_through_a_pidfd_tests.rs`
- `src/process/child_awaited_through_a_pidfd.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_through_a_pidfd.rs`
- `src/process/child_awaited_until_it_exits_or_the_service_is_stopped.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_until_it_exits_or_the_service_is_stopped.rs`
- `src/process/child_awaited_until_it_exits_the_stop_or_the_ceiling_tests.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_until_it_exits_the_stop_or_the_ceiling_tests.rs`
- `src/process/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs`
- `src/process/child_number_told_at_start_tests.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/child_number_told_at_start_tests.rs`
- `src/process/child_number_told_at_start.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/child_number_told_at_start.rs`
- `src/process/child_waited_for_within_a_ceiling_tests.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/child_waited_for_within_a_ceiling_tests.rs`
- `src/process/child_waited_for_within_a_ceiling.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/child_waited_for_within_a_ceiling.rs`
- `src/process/descriptor_of_a_process_that_may_hold_the_file.rs`:
  `src/which_programs_are_running_and_since_when/descriptor_of_a_process_that_may_hold_the_file.rs`
- `src/process/descriptor_record_tests.rs`:
  `src/which_programs_are_running_and_since_when/descriptor_record_tests.rs`
- `src/process/descriptor_record.rs`:
  `src/which_programs_are_running_and_since_when/descriptor_record.rs`
- `src/process/holder_identity_parts_and_the_readers_own_facts_tests.rs`:
  `src/which_programs_are_running_and_since_when/holder_identity_parts_and_the_readers_own_facts_tests.rs`
- `src/process/holder_identity_parts_and_the_readers_own_facts.rs`:
  `src/which_programs_are_running_and_since_when/holder_identity_parts_and_the_readers_own_facts.rs`
- `src/process/holder_identity_parts_machine_id_test_support.rs`:
  `src/which_programs_are_running_and_since_when/holder_identity_parts_machine_id_test_support.rs`
- `src/process/member_signalled_through_its_pidfd_tests.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/member_signalled_through_its_pidfd_tests.rs`
- `src/process/member_signalled_through_its_pidfd.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/member_signalled_through_its_pidfd.rs`
- `src/process/open_file_of_a_descriptor_in_a_child_tests.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/open_file_of_a_descriptor_in_a_child_tests.rs`
- `src/process/open_file_of_a_descriptor_in_a_child.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/open_file_of_a_descriptor_in_a_child.rs`
- `src/process/open_file_of_a_descriptor_tests.rs`:
  `src/which_programs_are_running_and_since_when/open_file_of_a_descriptor_tests.rs`
- `src/process/open_file_of_a_descriptor.rs`:
  `src/which_programs_are_running_and_since_when/open_file_of_a_descriptor.rs`
- `src/process/output_capture_tests.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/child_output_kept_in_files_tests.rs`
- `src/process/output_capture.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/child_output_kept_in_files.rs`
- `src/process/process_identity_tests.rs`:
  `src/which_programs_are_running_and_since_when/telling_one_process_from_a_reused_number_tests.rs`
- `src/process/process_identity.rs`:
  `src/which_programs_are_running_and_since_when/telling_one_process_from_a_reused_number.rs`
- `src/process/process_start_tests.rs`:
  `src/which_programs_are_running_and_since_when/when_a_process_started_tests.rs`
- `src/process/process_start.rs`:
  `src/which_programs_are_running_and_since_when/when_a_process_started.rs`
- `src/process/process_tree_other_tests.rs`:
  `src/which_programs_are_running_and_since_when/process_tree_other_tests.rs`
- `src/process/process_tree_tests.rs`:
  `src/which_programs_are_running_and_since_when/a_process_and_the_programs_below_it_tests.rs`
- `src/process/process_tree_thread_child_lists.rs`:
  `src/which_programs_are_running_and_since_when/process_tree_thread_child_lists.rs`
- `src/process/process_tree.rs`:
  `src/which_programs_are_running_and_since_when/a_process_and_the_programs_below_it.rs`
- `src/process/process_use_targets_and_answers.rs`:
  `src/which_programs_are_running_and_since_when/process_use_targets_and_answers.rs`
- `src/process/process_use_tests.rs`:
  `src/which_programs_are_running_and_since_when/which_programs_use_a_file_or_folder_tests.rs`
- `src/process/process_use.rs`:
  `src/which_programs_are_running_and_since_when/which_programs_use_a_file_or_folder.rs`
- `src/process/quiet_ledger_tests.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/longest_quiet_gaps_tests.rs`
- `src/process/quiet_ledger.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/longest_quiet_gaps.rs`
- `src/process/signal_relay_child_published_to_the_handler.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/signal_relay_child_published_to_the_handler.rs`
- `src/process/signal_relay_descriptor.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/signal_relay_descriptor.rs`
- `src/process/signal_relay_relayed_child.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/signal_relay_relayed_child.rs`
- `src/process/signal_relay_relayed_stop_tests.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/signal_relay_relayed_stop_tests.rs`
- `src/process/signal_relay_relayed_stop.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/signal_relay_relayed_stop.rs`
- `src/process/signal_relay_tests.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/passing_signals_to_the_child_tests.rs`
- `src/process/signal_relay_without_relay.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/signal_relay_without_relay.rs`
- `src/process/signal_relay.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/passing_signals_to_the_child.rs`
- `src/process/signal_report_tests.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/signal_report_tests.rs`
- `src/process/signal_report.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/signal_report.rs`
- `src/process/step_output_ceiling_carried_by_the_wait.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/step_output_ceiling_carried_by_the_wait.rs`
- `src/process/step_output_held_open_by_a_program_the_step_started_tests.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/step_output_held_open_by_a_program_the_step_started_tests.rs`
- `src/process/step_output_held_open_by_a_program_the_step_started.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/step_output_held_open_by_a_program_the_step_started.rs`
- `src/process/step_output_pipes_attached_before_the_child_starts.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/step_output_pipes_attached_before_the_child_starts.rs`
- `src/process/step_output_read_whole_through_pipes_tests.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/step_output_read_whole_through_pipes_tests.rs`
- `src/process/step_output_read_whole_through_pipes.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/step_output_read_whole_through_pipes.rs`
- `src/process/stop_of_the_service_noticed_by_its_children_tests.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/stop_of_the_service_noticed_by_its_children_tests.rs`
- `src/process/stop_of_the_service_noticed_by_its_children.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/stop_of_the_service_noticed_by_its_children.rs`
- `src/process/stop_waits_while_a_member_cannot_be_interrupted_tests.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/stop_waits_while_a_member_cannot_be_interrupted_tests.rs`
- `src/process/stop_waits_while_a_member_cannot_be_interrupted.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/stop_waits_while_a_member_cannot_be_interrupted.rs`
- `src/process/stop_word_tests.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/stop_word_tests.rs`
- `src/process/stop_word.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/stop_word.rs`
- `src/process/stuck_children_reaped_when_the_kernel_lets_go_tests.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/stuck_children_reaped_when_the_kernel_lets_go_tests.rs`
- `src/process/stuck_children_reaped_when_the_kernel_lets_go.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/stuck_children_reaped_when_the_kernel_lets_go.rs`
- `src/process/the_file_a_descriptor_holds_open.rs`:
  `src/which_programs_are_running_and_since_when/the_file_a_descriptor_holds_open.rs`
- `src/process/thread_quiet_tests.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/is_a_thread_at_work_tests.rs`
- `src/process/thread_quiet.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/is_a_thread_at_work.rs`
- `src/process/wait_after_the_stop_saying_the_kernel_holds_it_control_window.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/wait_after_the_stop_saying_the_kernel_holds_it_control_window.rs`
- `src/process/wait_after_the_stop_saying_the_kernel_holds_it.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/wait_after_the_stop_saying_the_kernel_holds_it.rs`
- `src/process/waiting_for_a_step_the_kernel_holds.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/waiting_for_a_step_the_kernel_holds.rs`
- `src/process/what_a_reader_makes_of_a_holders_identity_tests.rs`:
  `src/which_programs_are_running_and_since_when/what_a_reader_makes_of_a_holders_identity_tests.rs`
- `src/process/what_a_reader_makes_of_a_holders_identity.rs`:
  `src/which_programs_are_running_and_since_when/what_a_reader_makes_of_a_holders_identity.rs`
- `src/push/child_watch_clock_marks_and_stopping.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/watch_clock_marks_and_stopping.rs`
- `src/push/child_watch_drop_time_measurement_tests.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/child_watch_drop_time_measurement_tests.rs`
- `src/push/child_watch_one_shot_clear_hold.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/child_watch_one_shot_clear_hold.rs`
- `src/push/child_watch_one_shot_run.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/child_watch_one_shot_run.rs`
- `src/push/child_watch_one_shot_through_pipes_tests.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/child_watch_one_shot_through_pipes_tests.rs`
- `src/push/child_watch_output_watched_on_the_runtime_tests.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/child_watch_output_watched_on_the_runtime_tests.rs`
- `src/push/child_watch_output_watched_on_the_runtime.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/child_watch_output_watched_on_the_runtime.rs`
- `src/push/child_watch_running_task.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/child_watch_running_task.rs`
- `src/push/child_watch_signalling_only_the_child_that_was_started.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/child_watch_signalling_only_the_child_that_was_started.rs`
- `src/push/child_watch_step_bounds_and_errors_values_a_control_hands.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/child_watch_step_bounds_and_errors_values_a_control_hands.rs`
- `src/push/child_watch_step_bounds_and_errors.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/watch_step_limits_and_errors.rs`
- `src/push/child_watch_task_loop_and_notice.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/child_watch_task_loop_and_notice.rs`
- `src/push/child_watch_tests.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/watching_a_child_program_tests.rs`
- `src/push/child_watch.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/watching_a_child_program.rs`
- `src/push/push_progress_limit_held_for_an_ordering_tests.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/push_progress_limit_held_for_an_ordering_tests.rs`
- `src/push/push_progress_meter.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/push_progress_meter.rs`
- `src/push/push_progress_signs.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/push_progress_signs.rs`
- `src/push/push_progress_tests.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/measuring_progress_of_a_program_and_what_it_started_tests.rs`
- `src/push/push_progress.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/measuring_progress_of_a_program_and_what_it_started.rs`
- `src/push/start_retry_tests.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/starting_a_program_again_when_processes_run_out_tests.rs`
- `src/push/start_retry.rs`:
  `src/starting_programs_catching_signals_and_keeping_their_output/starting_a_program_again_when_processes_run_out.rs`
- `src/push/stop_cause_and_words.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/stop_cause_and_words.rs`
- `src/push/tcp_sockets_tests.rs`:
  `src/which_programs_are_running_and_since_when/open_network_connections_and_bytes_sent_tests.rs`
- `src/push/tcp_sockets.rs`:
  `src/which_programs_are_running_and_since_when/open_network_connections_and_bytes_sent.rs`
- `src/push/wait_progress_tests.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/wait_notice_clock_tests.rs`
- `src/push/wait_progress.rs`:
  `src/watching_a_started_program_until_it_stops_making_progress/wait_notice_clock.rs`

## The background server start left the watch library, 2027-01-01

The folder `src/starting_a_background_server_apart_from_the_command_that_needs_it/` now stands in
`package/server-life/core-rust/src/starting_a_background_server_apart_from_the_command_that_needs_it/`,
in the crate `monochromatic-server-life`.
The paths below name where the files stood in `package/starting-and-watching-programs/core-rust/src` before that move.

## The folders

The library holds three folders,
and the row of `doc/planning/cli-git-source-layout-groups.json`
or of `layout-placement/decided/` that places a file names the one it went to:

- `starting_programs_catching_signals_and_keeping_their_output`:
  starts children,
  relays signals
  and keeps their output in files.
- `watching_a_started_program_until_it_stops_making_progress`:
  watches a child
  and ends it when it shows no sign of work.
- `which_programs_are_running_and_since_when`:
  process facts:
  birth identity,
  start time,
  tree,
  users of a file,
  and network connections.

## The start of a background server, moved after the lift, 2026-12-24T22:52:35-05:00

The two files that start the commit service's program apart from the command that needs it moved into the library,
into a folder of their own,
`src/starting_a_background_server_apart_from_the_command_that_needs_it/`,
because the browser picker (issue 6449) is their second user.
`service_server_start_what_a_start_needs.rs` stayed in the wrapper.
Each line names a file at the path it stood at under `package/git-policy/cli/src`,
then at the path it stands at under `package/starting-and-watching-programs/core-rust/src`.

- `src/what_the_wrapper_and_the_commit_helper_say_to_each_other/finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing/service_server_start_spawns_a_detached_process.rs`:
  `src/starting_a_background_server_apart_from_the_command_that_needs_it/server_start_as_a_process_of_its_own.rs`
- `src/what_the_wrapper_and_the_commit_helper_say_to_each_other/finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing/service_server_start_spawns_a_detached_process_tests.rs`:
  `src/starting_a_background_server_apart_from_the_command_that_needs_it/server_start_as_a_process_of_its_own_tests.rs`
- `src/what_the_wrapper_and_the_commit_helper_say_to_each_other/finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing/service_server_start_through_the_manager.rs`:
  `src/starting_a_background_server_apart_from_the_command_that_needs_it/server_start_through_the_service_manager.rs`
- `src/what_the_wrapper_and_the_commit_helper_say_to_each_other/finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing/service_server_start_through_the_manager_tests.rs`:
  `src/starting_a_background_server_apart_from_the_command_that_needs_it/server_start_through_the_service_manager_tests.rs`

The type `Detached` is now `BackgroundServer`,
with the manager's client beside the program,
`spawn` is now `start_as_a_process_of_its_own`,
and the manager's `start` is now `start_through_the_manager`.

## The order of the two starts, moved after the files, 2026-12-25

The order in which the two starts are tried,
and the waits between them,
moved from `start_seamed` in the wrapper's
`src/asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/service_server_start_by_the_wrapper.rs`
into the library's
`src/starting_a_background_server_apart_from_the_command_that_needs_it/server_start_that_waits_until_the_server_answers.rs`,
again because the browser picker (issue 6449) needs the same order.
The wrapper's `start_within` calls `start_and_wait_until_it_answers` there.
The count of plain starts one command makes,
`STARTS_PER_COMMAND`,
is now the library's `PLAIN_STARTS_PER_CALL`,
and the wait for a greeting,
`waits_for_a_greeting_of`,
is now the library's wait for whatever the caller says an answer is.
