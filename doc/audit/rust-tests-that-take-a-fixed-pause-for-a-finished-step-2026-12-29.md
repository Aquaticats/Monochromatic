# Rust tests that take a fixed pause for a finished step

**Written by Pi** on 2026-12-29.
Unapproved and non-final.
No owner acceptance,
edit or rejection yet.

This page answers one question by reading the current tree:
which Rust tests outside `package/git-policy` and `package/game` can go red on a slow computer
although the program is right,
because they take a fixed pause or a fixed small limit for the end of a step in another process,
another thread or on the disk.

Scope:
the places printed by the brief's grep over tracked Rust test files and `#[cfg(test)]` modules,
plus the helpers those places call.
A place is not listed when its pause sits in a polling loop with a generous limit,
when a slow computer can only make the assertion pass
(for example a sleep before an assertion that something did not happen),
or when the last limit is half a minute or more.
Times are ordered smallest first.

## The list

- `package/mutation-test/cli-cargo-mutants/tests/gate_slot_command_tests.rs:119` (50 ms).
  - Test:
    `captured_command_cases_match`,
    through `check_signal_row`.
  - Step taken for finished:
    the gate's signal relay has published the child before SIGTERM is sent.
  - Red on a slow computer:
    `"{id}: gate status"` or `"{id}: worker must be ended with its group"`.
  - Event to wait for:
    the gate's relay record for the child pid.

- `package/async-prompt/cli/tests/pwsh_hook.rs:598` (100 ms).
  - Test:
    `an_early_result_waits_for_the_next_prompt_to_be_drawn`.
  - Step taken for finished:
    the previous command's output has reached the pseudoterminal bytes.
  - Red on a slow computer:
    `"the previous command's output must be present before the next prompt; bytes: {}"`.
  - Event to wait for:
    the terminal bytes contain `PREVIOUS-COMMAND-OUTPUT`.

- `package/cargo-shadow/cli/src/contain_counterexample_tests.rs:632` (100 ms).
  - Test:
    `a_grandchild_adopted_during_the_run_that_the_run_did_not_start_survives`.
  - Step taken for finished:
    the shell's `echo $! > pid_file` has written a readable number.
  - Red on a slow computer:
    `wait_while_a_helper_lives` panics with `"never held a process id"`.
  - Event to wait for:
    the pid file parses as an integer.

- `package/starting-and-watching-programs/core-rust/src/starting_a_background_server_apart_from_the_command_that_needs_it/server_start_as_a_process_of_its_own_tests.rs:220` (200 ms).
  - Test:
    `the_started_process_leaves_the_commands_session_and_writes_to_its_file`.
  - Step taken for finished:
    the detached server has written `from-the-server` into its log file.
  - Red on a slow computer:
    `.expect("the output file is there")` or `"the server's output is in its file: {written}"`.
  - Event to wait for:
    the log file contains `from-the-server`.

- `package/starting-and-watching-programs/core-rust/src/starting_a_background_server_apart_from_the_command_that_needs_it/server_start_as_a_process_of_its_own_tests.rs:250` (200 ms).
  - Test:
    `a_program_that_is_not_there_ends_the_start_and_leaves_its_file`.
  - Step taken for finished:
    the middle process has created the log file.
  - Red on a slow computer:
    `"the file the output was to go to is there"`.
  - Event to wait for:
    the log path exists.

- `package/podman-shadow/cli/src/manager_xdg_folders_tests.rs:171` (200 ms).
  - Test:
    `a_path_that_is_not_a_socket_answers_nothing_at_once`.
  - Step taken for finished:
    the refused connect to a plain file has returned.
  - Red on a slow computer:
    `"the question took {elapsed:?}"`.
  - Event to wait for:
    the connect/read error is returned.

- `package/music-player/desktop-app/src/search_service_tests.rs:373` (250 ms release,
  1500 ms debug).
  - Test:
    `typing_during_a_slow_scan_finds_known_and_new_tracks_within_the_bar`.
  - Step taken for finished:
    every query answer arrives from the indexing worker within the bar.
  - Red on a slow computer:
    `"slowest keystroke {slowest:?} is over the {bar:?} bar; {} samples"`.
  - Event to wait for:
    each answer's sequence number on the receiver.

- `package/browser-selector/desktop-app/tests/link_to_window_in_a_hidden_kwin/files_of_links.rs:448` (300 ms).
  - Test:
    `a_link_shows_its_window_within_the_budget`,
    through `trace_links`.
  - Step taken for finished:
    the strace record of the closed traced window is complete.
  - Red on a slow computer:
    `check_the_trace` reports `"the record holds no file a traced client opened, so it saw too little"`.
  - Event to wait for:
    the tracer's exit line for the client and server in `finished_record`.

- `package/ide/app/src/native/waiting_tests.rs:46` and the same file's `Waiting::prompt` at line 110 (400 ms).
  - Tests:
    `native_tree_follows_changes_in_one_of_several_expanded_folders`,
    `native_source_follows_atomic_replace_and_delete_then_recreate`,
    and `native_source_does_not_show_a_deleted_file_before_its_rewrite_finishes`.
  - Step taken for finished:
    the kernel watch notification causes the window to reread a changed file.
  - Red on a slow computer:
    `"a created file did not appear within 400ms"`,
    `"the caret replacement did not appear within 400ms"`,
    or `"the cleared missing-file diagnostic did not appear within 400ms"`.
  - Event to wait for:
    the watcher notification and the next reread of the changed path.

- `package/parallel-work-within-a-budget/core-rust/src/running_independent_jobs_side_by_side/lazy_runtime_tests.rs:666` (400 ms).
  - Test:
    `a_build_that_arrives_while_the_caller_stands_in_is_kept`.
  - Step taken for finished:
    the released build has sent its finished runtime before the stand-in returns.
  - Red on a slow computer:
    `"the runtime that arrived while the caller was in its stand-in was dropped with the channel"`.
  - Event to wait for:
    the build has sent on the built-runtime channel.

- `package/async-prompt/cli/tests/screen_tests_in_fish.rs:1159` (500 ms).
  - Test:
    `a_result_that_arrives_during_a_repaint_still_shows`.
  - Step taken for finished:
    the second slow result has written its file and signalled fish while fish is still drawing.
  - Red on a slow computer:
    `wait_for_screen` fails to see both `SEG-FIRST` and `SEG-SECOND`,
    or the later dim check fails.
  - Event to wait for:
    the second result's own started or signal-written marker.

- `package/nested-wayland-session/cli/src/bus_step_bound_tests.rs:227` (500 ms,
  from `BUS_STEP_BOUND / LATE_FACTOR`).
  - Test:
    `bus_steps_finish_far_inside_the_bound`.
  - Step taken for finished:
    connect,
    signal emit,
    and method call on the private bus have answered.
  - Red on a slow computer:
    `"{step} took {elapsed:?} against a bound of {BUS_STEP_BOUND:?}"`.
  - Event to wait for:
    the signal and method reply on the private bus.

- `package/music-player/desktop-app/src/controller_measures_tests.rs:510` (500 ms).
  - Test:
    `visible_lookup_returns_and_audio_pumps_while_cache_actor_is_held_then_answer_fills_rows`.
  - Step taken for finished:
    the visible lookup call returns while the cache actor is held.
  - Red on a slow computer:
    `"visible lookup waited {lookup_elapsed:?} while the cache actor was held"`.
  - Event to wait for:
    the lookup-return marker before releasing the cache actor.

- `package/music-player/desktop-app/src/controller_measures_tests.rs:575` (500 ms).
  - Test:
    `cache_answer_wakes_the_thread_waiting_for_a_visible_lookup`.
  - Step taken for finished:
    the parked worker thread wakes and receives its lookup answer.
  - Red on a slow computer:
    `"the cache actor woke the waiting thread after {waited:?}"`.
  - Event to wait for:
    the worker has received its answer channel value.

- `package/wg/cli-quicker-exempt/src/leftover_sweep_tests.rs:529` (500 ms).
  - Test:
    `the_real_manager_sweeps_throwaway_scopes_and_spares_the_one_holding_a_process`.
  - Step taken for finished:
    the manager has finished stopping the scopes the sweep asked it to stop.
  - Red on a slow computer:
    a state check sees a scope still active after the sweep.
  - Event to wait for:
    each scope's `ActiveState` from the manager,
    or its disappearance.

- `package/chromapm/cli/src/toolchain/runner/waiting_for_a_program_tests.rs:396` (520 ms,
  20 ms deadline plus 300 ms stop plus 200 ms slack).
  - Test:
    `a_program_the_stop_ends_is_reported_stopped_within_the_bound`.
  - Step taken for finished:
    the stopped program is reported gone by the system.
  - Red on a slow computer:
    `"the whole wait is the deadline plus one stop within its bound: {took:?}"`.
  - Event to wait for:
    the child's exit status and the stop completion.

- `package/chromapm/cli/src/toolchain/repository_link_cause_tests.rs:379` (1 s).
  - Test:
    `a_check_the_system_does_not_report_gone_is_not_waited_for`.
  - Step taken for finished:
    the launcher returns after the fake clock passes the stop bound.
  - Red on a slow computer:
    `"the wait after the stop returned inside its bound: {took:?}"`.
  - Event to wait for:
    the verdict's answer callback or result channel.

- `package/ide/app/src/logging/background_tests.rs:179` (1 s slowest record,
  3 s for all records).
  - Test:
    `a_blocked_output_never_delays_the_logging_thread`.
  - Step taken for finished:
    5000 log calls return while the output gate is still closed.
  - Red on a slow computer:
    `"logging waited for the stalled output: slowest record {slowest:?}, all {total} records {elapsed:?}, output stalled for {stall:?}"`.
  - Event to wait for:
    the logging calls return before the stalled writer receives its release.

- `package/mutation-test/cli-cargo-mutants/tests/bounded_tool_program_supervision.rs:342` (1 s).
  - Test:
    `lingering_descendant_holding_output_does_not_hold_the_wait`.
  - Step taken for finished:
    the directly started parent has ended and its result is read although a descendant still holds the output.
  - Red on a slow computer:
    `"waited {waited:?}"`.
  - Event to wait for:
    the parent process exit and the return of `run_awaiting`.

- `package/music-player/desktop-app/src/session_lost_update_tests.rs:215` (1 s).
  - Test:
    `the_window_does_not_wait_for_the_disk_to_save_a_setting`,
    through `a_save_held_on_the_disk`.
  - Step taken for finished:
    the save thread returns after handing the setting over to the held pipe.
  - Red on a slow computer:
    `.expect("the window's thread is not held by the disk")`.
  - Event to wait for:
    the save thread's `returned` channel message.

- `package/starting-and-watching-programs/core-rust/src/starting_a_background_server_apart_from_the_command_that_needs_it/server_start_through_the_service_manager_tests.rs:520` (1 s).
  - Test:
    `a_probe_whose_child_cannot_be_reaped_answers_within_its_bound`.
  - Step taken for finished:
    the ending of the probe's child has begun off the probe's own path.
  - Red on a slow computer:
    `.expect("the child was ended, off this path")`.
  - Event to wait for:
    the `"the ending began"` message on the ending thread's channel.

- `package/wg/cli-quicker-exempt/src/manager_socket_tests.rs:288` (1 s).
  - Test:
    `a_manager_that_sends_other_messages_does_not_extend_the_call`.
  - Step taken for finished:
    the client call ends at its own timeout,
    not when the noise stops.
  - Red on a slow computer:
    `"the call ended at its own deadline and not when the noise stopped, after {elapsed:?}"`.
  - Event to wait for:
    the call thread sends its completion message.

- `package/mutation-test/cli-cargo-mutants/tests/gate_slot_waiting_tests.rs:120` (1400 ms).
  - Test:
    `waits_for_full_slots_and_wakes_on_directory_change`.
  - Step taken for finished:
    the first waiting notice has been emitted after the grace.
  - Red on a slow computer:
    `"one first notice after the grace"` fails with zero notices.
  - Event to wait for:
    the notice sink receives the first notice.

- `package/ide/app/src/native/wrap_tests.rs:486` (1500 ms).
  - Test:
    `opening_fifty_thousand_lines_never_blocks_the_window_thread`.
  - Step taken for finished:
    one window-thread callback completes while the worker measures the file.
  - Red on a slow computer:
    `"a window-thread callback took {slowest:?} while the worker measured the file (opening took {opening:?})"`.
  - Event to wait for:
    the worker's pass report and the window callback return.

- `package/ide/app/src/native/minimap_tests.rs:1251` (1500 ms).
  - Test:
    `fifty_thousand_lines_give_a_bounded_picture_without_blocking_the_window`.
  - Step taken for finished:
    one window-thread timer callback completes before the picture's first image is set.
  - Red on a slow computer:
    `"a window-thread callback took {slowest:?} (first picture after {first:?})"`.
  - Event to wait for:
    the minimap image-set count becomes greater than zero while timing each callback.

- `package/starting-and-watching-programs/core-rust/src/holding_a_child_waiting_for_it_and_reading_an_open_file_through_it/child_awaited_through_a_pidfd_tests.rs:202` (1600 ms,
  4 times 400 ms).
  - Test:
    `many_children_are_awaited_at_once_without_a_thread_each`.
  - Step taken for finished:
    eight children that each sleep 400 ms are awaited together on one current-thread runtime.
  - Red on a slow computer:
    `"the waits ran one after another: {:?}"`.
  - Event to wait for:
    all eight child waits have joined;
    a gate releases the children together to prove overlap.

- `package/file-enforcer/core-rust/src/server_watch_tests.rs:920` (2 s,
  `OPEN_WRITE_SETTLE_BOUND`).
  - Test:
    `watch_save_reaches_its_output_before_the_open_write_bound`.
  - Step taken for finished:
    a closed save has reached its generated output.
  - Red on a slow computer:
    `"a closed save waited {} ms, reaching the {} ms bound of a writer that never closes"`.
  - Event to wait for:
    the generated output `out.txt` contains the saved text.

- `package/file-enforcer/core-rust/src/watch_notification_tests.rs:223` (under 2 s,
  `LATE_ANSWER`).
  - Test:
    `a_late_answer_holds_up_neither_the_start_nor_the_look_for_failures`.
  - Step taken for finished:
    the immediate start and failure-look calls return while the answer thread is still sleeping.
  - Red on a slow computer:
    `"{returned_after:?}"`.
  - Event to wait for:
    the late answer's own "still sleeping" gate,
    not elapsed time.

- `package/ide/app/src/native/annotation_tests.rs:791` (2 s upper,
  700 ms lower).
  - Test:
    `stale_snapshots_disappear_after_reload_and_file_switch`.
  - Step taken for finished:
    held row space is given up about one second after the change.
  - Red on a slow computer:
    `"held space was given up after {waited:?}, not after about one second"`.
  - Event to wait for:
    `row_map.code_top(2)` changes to the released value.

- `package/ide/app/src/native/write_wait_tests.rs:129` (2 s,
  `until_text`).
  - Tests:
    `native_source_does_not_show_an_in_place_save_before_it_finishes` and `native_source_does_not_show_a_deleted_file_before_its_rewrite_finishes`.
  - Step taken for finished:
    the window shows the finished saved or rewritten text.
  - Red on a slow computer:
    `"the window did not show the expected text within 2 s; texts shown: {seen:?}"`.
  - Event to wait for:
    the window source text equals the expected text.

- `package/ide/app/tests/change_watch/boundary.rs:165` (2 s).
  - Test:
    `dropping_the_watcher_removes_its_kernel_watches`.
  - Step taken for finished:
    the kernel watch for the dropped watcher is gone.
  - Red on a slow computer:
    `"a kernel watch outlived the watcher"`.
  - Event to wait for:
    the kernel watch list no longer contains the path.

- `package/nested-wayland-session/cli/src/appearance_accent_tests.rs:156` (2 s,
  `SIGNAL_TIMEOUT`).
  - Test:
    `accent_change_reaches_a_subscriber_in_slints_shape`.
  - Step taken for finished:
    the forwarded `SettingChanged` signal reaches the test receiver.
  - Red on a slow computer:
    `"no SettingChanged arrived"`.
  - Event to wait for:
    the forwarded signal on the receiver.

- `package/nested-wayland-session/cli/src/appearance_portal_tests.rs:421` and line 444 (2 s,
  `SIGNAL_TIMEOUT`).
  - Test:
    `runtime_switch_emits_setting_changed_only_for_real_changes`.
  - Step taken for finished:
    each `SettingChanged` signal reaches the test receiver after a real switch.
  - Red on a slow computer:
    `"no SettingChanged arrived after switching dark to light"` or `"no SettingChanged arrived after switching light to dark"`.
  - Event to wait for:
    the forwarded signal on the receiver.

- `package/secret-store/cli/src/starting_programs/serving_connections_at_the_door_tests.rs:318` (2 s).
  - Test:
    `a_late_answer_does_not_go_to_the_next_request`.
  - Step taken for finished:
    the timed-out first request returns after its short wait.
  - Red on a slow computer:
    `"the timeout uses the short wait given to it"`.
  - Event to wait for:
    the first request's error return.

- `package/parallel-work-within-a-budget/core-rust/src/running_independent_jobs_side_by_side/lazy_runtime_tests.rs:434` (2.5 s,
  `A_WAIT_NOTHING_ANSWERS / 2`).
  - Test:
    `a_task_that_needs_a_worker_does_not_wait_for_a_runtime_that_nothing_brings`.
  - Step taken for finished:
    the spawn call returns at once when no runtime build is coming.
  - Red on a slow computer:
    `"nothing was coming, so the caller did not wait the bound it was given: {waited:?} of {A_WAIT_NOTHING_ANSWERS:?}"`.
  - Event to wait for:
    the refusal path has run,
    marked by a callback or status rather than elapsed time.

- `package/ide/app/src/logging/background_tests.rs:320` (3 s upper,
  300 ms grace lower).
  - Test:
    `the_exit_flush_gives_up_after_its_grace`.
  - Step taken for finished:
    the exit flush gives up at its grace and returns.
  - Red on a slow computer:
    `"the exit flush waited {waited:?} with a grace of {grace:?}"`.
  - Event to wait for:
    the exit flush thread's completion.

- `package/starting-and-watching-programs/core-rust/src/starting_a_background_server_apart_from_the_command_that_needs_it/server_start_through_the_service_manager_tests.rs:353` (2 s probe plus 2 s margin).
  - Test:
    `a_probe_that_does_not_answer_in_time_is_no_manager`.
  - Step taken for finished:
    the silent manager probe returns after its 2 s bound.
  - Red on a slow computer:
    `"the bound is the bound: {waited:?}"` or `"and the answer costs less than the bound"`.
  - Event to wait for:
    the probe call returns,
    and the quick stand-in's answer arrives.

- `package/starting-and-watching-programs/core-rust/src/starting_a_background_server_apart_from_the_command_that_needs_it/server_start_through_the_service_manager_tests.rs:515` (4 s,
  probe bound plus 2 s).
  - Test:
    `a_probe_whose_child_cannot_be_reaped_answers_within_its_bound`.
  - Step taken for finished:
    the probe answers at its bound while the slow child ending runs off the path.
  - Red on a slow computer:
    `"the probe ends at its bound whatever the child does: {took:?}"`.
  - Event to wait for:
    the ending-began message and the probe's return.

- `package/starting-and-watching-programs/core-rust/src/starting_a_background_server_apart_from_the_command_that_needs_it/server_start_that_waits_until_the_server_answers_tests.rs:669` (7 s,
  3 s first server life plus 4 s wait).
  - Test:
    `the_plain_starts_share_one_wait`.
  - Step taken for finished:
    the first server ends and the second plain start runs inside one 4 s wait.
  - Red on a slow computer:
    `"one wait of {wait:?} for both starts: {took:?}"`.
  - Event to wait for:
    the first server's exit and the second start's marker file.

- `package/starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stuck_children_reaped_when_the_kernel_lets_go_tests.rs:56` (100 ms).
  - Test:
    `a_child_kept_for_a_reaper_is_collected_when_it_ends`.
  - Step taken for finished:
    handing the child to the reaper returns without waiting for the child.
  - Red on a slow computer:
    `"reap_soon waited for the child: {:?}"`.
  - Event to wait for:
    the reaper thread has taken the child,
    reported by a hook.

- `package/starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stuck_children_reaped_when_the_kernel_lets_go_tests.rs:90` (100 ms).
  - Test:
    `a_number_handed_to_a_reaper_is_collected_when_it_ends`.
  - Step taken for finished:
    handing a process number to the reaper returns without waiting.
  - Red on a slow computer:
    `"reap_soon_pid waited for the child: {:?}"`.
  - Event to wait for:
    the reaper thread has taken the number,
    reported by a hook.

- `package/nested-wayland-session/cli/src/a11y_service_tests.rs:262` (5 s).
  - Test:
    `an_exited_helper_makes_the_tree_read_error_name_it`.
  - Step taken for finished:
    the killed registry helper is gone and reports its exit.
  - Red on a slow computer:
    `"{REGISTRYD_NAME} did not appear exited within the bound"`.
  - Event to wait for:
    the helper's process exit.

- `package/nested-wayland-session/cli/src/a11y_service_tests.rs:285` (5 s).
  - Test:
    `an_exited_accessibility_daemon_makes_the_service_error_name_dbus_daemon`.
  - Step taken for finished:
    the killed accessibility daemon is gone and its error names it.
  - Red on a slow computer:
    `"the accessibility dbus-daemon did not appear exited within the bound"`.
  - Event to wait for:
    the daemon's process exit.

- `package/nested-wayland-session/cli/src/launcher_listen_tests.rs:72` (5 s).
  - Test:
    `private_bus_round_trip_records_and_merges_updates`.
  - Step taken for finished:
    the launcher update reaches the log over the private bus.
  - Red on a slow computer:
    `"timed out waiting for a launcher update on the private bus"`.
  - Event to wait for:
    the expected update in the log.

- `package/ide/app/tests/change_watch/support.rs:109` (5 s,
  `ARRIVAL`).
  - Tests:
    the change watch tests that call `Arrival::again`,
    including `created_renamed_and_removed_entries_invalidate_their_folder`,
    `displayed_file_changes_are_settled_only_when_finished`,
    and the recovery tests.
  - Step taken for finished:
    the watcher thread publishes its report of the filesystem change.
  - Red on a slow computer:
    `"{} was not reported: {:?}"`.
  - Event to wait for:
    the watcher has published the expected change.

- `package/windows-firewall/service-messages-rust/src/client_tests.rs:262` (500 ms).
  - Test:
    `missing_pipe_is_not_running_fast`.
  - Step taken for finished:
    the connect attempt to a missing pipe returns its refusal.
  - Red on a slow computer:
    `assert!(started.elapsed() < Duration::from_millis(500))`.
  - Event to wait for:
    the `Err(ClientError::NotRunning)` result.

- `package/windows-firewall/windows-access-rust/src/firewall_fast_removal_tests.rs:180` (2 s,
  `LONGEST_WAIT_MS`).
  - Tests:
    `folder_removal_266_rules_by_name_within_wait`,
    `folder_change_block_to_allow_and_undo_within_wait`,
    `failed_batch_takes_back_266_additions_within_wait`,
    and `partial_folder_removal_removes_only_one_program`.
  - Step taken for finished:
    the firewall service accepts the batch change or reports its refusal.
  - Red on a slow computer:
    `"{label} took {ms:.3} ms, longer than the {LONGEST_WAIT_MS} ms a person may wait"`.
  - Event to wait for:
    the firewall change call returns and the rule list shows the expected state.

## Per-package counts

A place is a non-comment line the brief's grep matched in the package.
All matched places in the packages below were read with the test around them.
Packages `package/git-policy` and `package/game` were left out as the brief asked.

- `package/async-prompt`:
  73 places read,
  2 on the list.
- `package/audio-file-facts`:
  1 place read,
  0 on the list.
- `package/before-enter`:
  16 places read,
  0 on the list.
- `package/browser-selector`:
  75 places read,
  1 on the list.
- `package/cargo-shadow`:
  376 places read,
  1 on the list.
- `package/chromapm`:
  74 places read,
  2 on the list.
- `package/codex-plugin`:
  1 place read,
  0 on the list.
- `package/debounced-folder-watch`:
  24 places read,
  0 on the list.
- `package/desktop-notification`:
  36 places read,
  0 on the list.
- `package/disposable-test-folders`:
  32 places read,
  0 on the list.
- `package/drive-unmount-notice`:
  17 places read,
  0 on the list.
- `package/duplicate-prose`:
  5 places read,
  0 on the list.
- `package/file-enforcer`:
  74 places read,
  2 on the list.
- `package/file-read-ahead`:
  14 places read,
  0 on the list.
- `package/fix-packages-after-copying-a-folder`:
  9 places read,
  0 on the list.
- `package/folder-variables`:
  10 places read,
  0 on the list.
- `package/forbidden-strings`:
  6 places read,
  0 on the list.
- `package/fs-id`:
  1 place read,
  0 on the list.
- `package/fy`:
  4 places read,
  0 on the list.
- `package/hidden-kwin-session`:
  5 places read,
  0 on the list.
- `package/ide`:
  221 places read,
  9 on the list.
- `package/linter`:
  1 place read,
  0 on the list.
- `package/media-controls`:
  56 places read,
  0 on the list.
- `package/mounted-volumes`:
  8 places read,
  0 on the list.
- `package/music-player`:
  839 places read,
  4 on the list.
- `package/mutation-test`:
  36 places read,
  3 on the list.
- `package/nearest-vectors`:
  1 place read,
  0 on the list.
- `package/nested-wayland-session`:
  122 places read,
  6 on the list.
- `package/old-leftover-removal`:
  2 places read,
  0 on the list.
- `package/opened-files`:
  42 places read,
  0 on the list.
- `package/parallel-work-within-a-budget`:
  66 places read,
  3 on the list.
- `package/pnpm-shadow`:
  14 places read,
  0 on the list.
- `package/podman-shadow`:
  45 places read,
  3 on the list.
- `package/search-shadow`:
  13 places read,
  0 on the list.
- `package/secret-store`:
  63 places read,
  1 on the list.
- `package/show-in-file-manager`:
  3 places read,
  0 on the list.
- `package/sound-engine`:
  22 places read,
  0 on the list.
- `package/starting-and-watching-programs`:
  441 places read,
  8 on the list.
- `package/system-monitor`:
  12 places read,
  0 on the list.
- `package/trash-and-put-back`:
  6 places read,
  0 on the list.
- `package/waiting-in-tests`:
  1 place read,
  0 on the list.
- `package/wg`:
  194 places read,
  2 on the list.
- `package/windows-firewall`:
  127 places read,
  2 on the list.

## What was not read whole

No file outside the brief's grep hits and the tests and helpers they reach was read whole.
The large packages `music-player`,
`starting-and-watching-programs`,
`ide`,
`wg` and `windows-firewall`
were read at every matched place and the tests around them,
not file by file from end to end.
The macOS-only ignored tests in `package/drive-unmount-notice/core-rust/src/mac_tests.rs`
were read,
but their three one-second registration sleeps were not put on the list:
the platform is outside this machine's runs,
and reading cannot tell whether the registration answer can exceed the sleep on a slow Mac.
The mooted places that still divide reading are listed here with what would decide each.

- `package/starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/is_a_thread_at_work_tests.rs:89`:
  the writing thread sleeps 200 ms against a 1200 ms quiet window.
  A slow host can delay the writer past the window,
  but only a planted delay on the writer thread can show whether the test turns red.
- `package/music-player/desktop-app/src/ui_file_details_tests.rs:772` and `ui_menu_size_tests.rs:202`:
  the 30 ms and 50 ms pauses before `deliver`.
  Whether a late answer can still arrive after the negative assertion depends on the installed UI thread timing;
  a planted delay on the answer thread would decide.
