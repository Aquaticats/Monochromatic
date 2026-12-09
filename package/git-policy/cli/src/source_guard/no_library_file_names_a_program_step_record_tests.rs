//! What:
//!  The one thing this round of the crate split is for:
//!  no release file the plan places in `starting-and-watching-programs` names a file the plan places in the program
//!  for the records the watcher reads of the step it watches,
//!  or for the one marker word a step is abandoned with.
//! Why:
//!  A library that reads a program file by name cannot stand alone:
//!  the plan's stand-alone check prints every such use and a surviving library must show none
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "The crate split"),
//!  so the library cannot be lifted while one stands,
//!  and the tree shows no such use either (`AGENTS.md` rules `LYD` and `LYF`),
//!  because a crate boundary never comes between two files of one crate.
//!  The six uses change 1 left open were written on seven code lines of four files
//!  (`doc/planning/cli-git-crate-split-round-6-the-libraries-stand-alone.md`,
//!  section "What is left,
//!  and what closing each use needs");
//!  this control reads the whole library rather than those four files,
//!  and it found three more lines of the same kind in a file the plan's table has no row for.
//!  What this control cannot see,
//!  and why:
//!  its list of the library's files is a copy of the plan's table,
//!  because a control runs where the table is absent (a rented machine unpacks the crates and two root files),
//!  so a release file added to the library and not added to the list is missed,
//!  and a file the list names that moves away stops the control with the path it could not read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const findings = PLACED_IN_THE_LIBRARY.flatMap((file) => linesNamingOneOf(file, PROGRAM_STEP_RECORDS, file));
//! expect(findings).toEqual([]);
//! ```

use super::source_scan_tests::source_text;

/// What:
///  `THE_FILES_THE_PLAN_PLACES_IN_THE_LIBRARY` is each release file of `starting-and-watching-programs`,
///  named by its identity under this crate's `src`,
///  copied from that file's own row of the plan's file table
///  (`doc/planning/cli-git-source-layout-target-tree-files.md`,
///  the block `package/starting-and-watching-programs/core-rust/src/`).
/// Why:
///   The table is the placement this control judges the code against,
///  and it is a document the crate's own tests cannot read where they run,
///  so the list copies it.
///  A file that leaves the crate stops the control with its path rather than passing unseen,
///  and `THE_THREE_FILES_A_LATER_ROUND_ADDED` holds the two the table has no row for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PLACED_IN_THE_LIBRARY: readonly string[] = ['process/captured_child_run_to_its_end.rs', /* ... */];
/// ```
const THE_FILES_THE_PLAN_PLACES_IN_THE_LIBRARY: &[&str] = &[
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/captured_child_run_to_its_end.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/captured_child_run_to_its_end_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_through_a_pidfd.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_through_a_pidfd_descriptor_limit_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_through_a_pidfd_stopping_the_child_and_the_processes_it_started.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_through_a_pidfd_stopping_the_child_and_the_processes_it_started_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_through_a_pidfd_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_until_it_exits_or_the_service_is_stopped.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_until_it_exits_the_stop_or_the_ceiling.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/child_awaited_until_it_exits_the_stop_or_the_ceiling_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/child_number_told_at_start.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/child_number_told_at_start_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/child_output_kept_in_files.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/child_output_kept_in_files_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/child_waited_for_within_a_ceiling.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/child_waited_for_within_a_ceiling_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/open_file_of_a_descriptor_in_a_child.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/open_file_of_a_descriptor_in_a_child_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/passing_signals_to_the_child.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/passing_signals_to_the_child_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/shown_so_it_cannot_rewrite_the_line.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/shown_so_it_cannot_rewrite_the_line_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/signal_relay_child_published_to_the_handler.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/signal_relay_descriptor.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/signal_relay_relayed_child.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/signal_relay_relayed_stop.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/signal_relay_relayed_stop_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/signal_relay_without_relay.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/signal_report.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/signal_report_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/starting_a_program_again_when_processes_run_out.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/starting_a_program_again_when_processes_run_out_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/step_output_ceiling_carried_by_the_wait.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/step_output_held_open_by_a_program_the_step_started.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/step_output_held_open_by_a_program_the_step_started_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/step_output_pipes_attached_before_the_child_starts.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/step_output_read_whole_through_pipes.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/step_output_read_whole_through_pipes_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/starting_programs_catching_signals_and_keeping_their_output/waiting_for_a_step_the_kernel_holds.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/child_watch_drop_time_measurement_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/child_watch_one_shot_clear_hold.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/child_watch_one_shot_run.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/child_watch_one_shot_through_pipes_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/child_watch_output_watched_on_the_runtime.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/child_watch_output_watched_on_the_runtime_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/child_watch_running_task.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/child_watch_signalling_only_the_child_that_was_started.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/child_watch_step_bounds_and_errors_values_a_control_hands.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/child_watch_task_loop_and_notice.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/is_a_thread_at_work.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/is_a_thread_at_work_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/longest_quiet_gaps.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/longest_quiet_gaps_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/measuring_progress_of_a_program_and_what_it_started.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/measuring_progress_of_a_program_and_what_it_started_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/member_signalled_through_its_pidfd.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/member_signalled_through_its_pidfd_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/push_progress_limit_held_for_an_ordering_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/push_progress_meter.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/push_progress_signs.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stop_cause_and_words.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stop_of_the_service_noticed_by_its_children.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stop_of_the_service_noticed_by_its_children_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stop_waits_while_a_member_cannot_be_interrupted.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stop_waits_while_a_member_cannot_be_interrupted_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stop_word.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stop_word_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stuck_children_reaped_when_the_kernel_lets_go.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/stuck_children_reaped_when_the_kernel_lets_go_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/wait_after_the_stop_saying_the_kernel_holds_it.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/wait_after_the_stop_saying_the_kernel_holds_it_control_window.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/wait_notice_clock.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/wait_notice_clock_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/watch_clock_marks_and_stopping.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/watch_step_limits_and_errors.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/watching_a_child_program.rs",
    "../../../starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/watching_a_child_program_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/a_process_and_the_programs_below_it.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/a_process_and_the_programs_below_it_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/descriptor_of_a_process_that_may_hold_the_file.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/descriptor_record.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/descriptor_record_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/holder_identity_parts_and_the_readers_own_facts.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/holder_identity_parts_and_the_readers_own_facts_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/holder_identity_parts_machine_id_test_support.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/holder_scan_evidence.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/index_lock_holders_accounts.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/open_file_of_a_descriptor.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/open_file_of_a_descriptor_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/open_network_connections_and_bytes_sent.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/open_network_connections_and_bytes_sent_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/proc_fd_holder_scan.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/proc_fd_holder_scan_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/process_tree_other_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/process_tree_thread_child_lists.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/process_use_targets_and_answers.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/programs_holding_a_file_open.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/programs_holding_a_file_open_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/reading_the_output_of_a_holder_scan.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/telling_one_process_from_a_reused_number.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/telling_one_process_from_a_reused_number_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/the_file_a_descriptor_holds_open.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/what_a_reader_makes_of_a_holders_identity.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/what_a_reader_makes_of_a_holders_identity_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/when_a_process_started.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/when_a_process_started_tests.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/which_programs_use_a_file_or_folder.rs",
    "../../../starting-and-watching-programs/core-rust/src/which_programs_are_running_and_since_when/which_programs_use_a_file_or_folder_tests.rs",
];

/// What:
///  `THE_FILES_A_LATER_ROUND_ADDED` is the two release files of the library the plan's table has no row for:
///  the relay's child published to the handler,
///  which the data's own rule places with `signal_relay.rs`
///  (`doc/planning/cli-git-source-layout-groups.json`,
///  `after_the_reformat.placement_rules.split_from`,
///  quoted by `doc/planning/cli-git-source-layout-target-tree.md`,
///  the heading of row `passing_signals_to_the_child.rs`),
///  and the wait for a step the kernel holds,
///  which round six's page calls a file of this library
///  (`doc/planning/cli-git-crate-split-round-6-the-libraries-stand-alone.md`,
///  section "What is left,
///  and what closing each use needs").
/// Why:
///   A new module joins the target of the placed module in its folder whose name is its longest prefix,
///  so the table's rows alone would leave the two out and the control would pass over them.
///  The round before this one counted the second as a use of the program,
///  and the first names the program's step record the same way the table's own files do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_TWO_FILES_A_LATER_ROUND_ADDED: readonly string[] = ['process/signal_relay_child_published_to_the_handler.rs', 'process/waiting_for_a_step_the_kernel_holds.rs'];
/// ```
const THE_TWO_FILES_A_LATER_ROUND_ADDED: &[&str] = &[
    "process/signal_relay_child_published_to_the_handler.rs",
    "process/waiting_for_a_step_the_kernel_holds.rs",
];

/// What:
///  `THE_PROGRAM_STEP_RECORDS` is the last segment of each program file the watcher's step records live in:
///  the one look at the commit's step,
///  the one decision two enforcers of its ceiling make together,
///  the words and records of a step the kernel holds,
///  and the marker word a step is abandoned with.
/// Why:
///   A line names a module by a path of segments,
///  and the segment that decides which file is meant is the last one,
///  so the reading names the four files and matches each as a whole word.
///  The holder of the marker word is a whole request-and-reply file,
///  which the library names only for that one word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROGRAM_STEP_RECORDS: readonly string[] = ['scratch_step_look_below', 'scratch_step_stall_decided_once', 'scratch_step_held_by_the_kernel', 'transaction_git_request_and_reply_types'];
/// ```
const THE_PROGRAM_STEP_RECORDS: &[&str] = &[
    "scratch_step_look_below",
    "scratch_step_stall_decided_once",
    "scratch_step_held_by_the_kernel",
    "transaction_git_request_and_reply_types",
];

/// What:
///  `Finding` is one code line of a library file that names a program step record:
///  the file's identity,
///  the line's number counting from one,
///  and the line.
/// Why:
///   A red control has to name the file and the line to open,
///  one line each,
///  and the count the report quotes is the length of the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Finding = { file: string; number: number; line: string };
/// ```
struct Finding {
    /// The file's `/`-separated identity under `src`.
    file: &'static str,
    /// The line's number,
    /// counting from one.
    number: usize,
    /// The line as written.
    line: String,
}

/// What:
///  `names` answers whether `line` writes `word` as a whole word.
/// Why:
///   The last segment of a module path is a name,
///  and a longer name that holds it is another file:
///  `scratch_step_look_below_control_window` is not `scratch_step_look_below`.
///  The eight characters a Rust identifier may hold tell the two apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function names(line: string, word: string): boolean { return new RegExp(`\\b${word}\\b`).test(line); }
/// ```
fn names(
    line: &str,
    word: &str,
) -> bool {
    // What: `rest` is the part of the line still to read, and `find` gives the next place the word stands.
    // Why:  Every place is asked, because the first one may stand inside a longer name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rest = line;
    // ```
    let mut rest: &str = line;
    while let Some(at) = rest.find(word) {
        // What: The character before the word and the one after it, each read from the line's own bytes.
        // Why:  A word that a letter, a digit or an underscore touches is part of a longer name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = line[at - 1]; const after = line[at + word.length];
        // ```
        let before: Option<char> = rest[..at].chars().next_back();
        let after: Option<char> = rest[at + word.len()..].chars().next();
        let before_is_a_name: bool = before.is_some_and(|c| return c.is_alphanumeric() || c == '_');
        let after_is_a_name: bool = after.is_some_and(|c| return c.is_alphanumeric() || c == '_');
        if !before_is_a_name && !after_is_a_name {
            return true;
        }
        // What: The line from the end of this place on, so the next place is asked.
        // Why:  A word that stood inside a longer name is not a finding, and the line may hold it again outside one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rest = line.slice(at + word.length);
        // ```
        rest = &rest[at + word.len()..];
    }
    // What: No place of the word stood free of a longer name.
    // Why:  The line does not name the file this word is the last segment of.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return false;
}

/// What:
///  `findings_in` is every code line of the file `file` that names one of `THE_PROGRAM_STEP_RECORDS`.
/// Why:
///  The reading is the plan's own check:
///  every use of a program file by a library file,
///  printed with the line it stands on,
///  and a library must show none.
///  A comment may name a file the file does not use,
///  and this crate writes every comment as whole lines,
///  so a line whose first characters are `//` is not code
///  (`source_guard::source_scan_tests::code_lines` cuts the same way).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function findingsIn(file: string): Finding[] { return sourceText(file).split('\n').flatMap((line, i) => isCode(line) && THE_PROGRAM_STEP_RECORDS.some((name) => names(line, name)) ? [{ file, number: i + 1, line }] : []); }
/// ```
fn findings_in(file: &'static str) -> Vec<Finding> {
    let text: String = source_text(file);
    let mut found: Vec<Finding> = Vec::new();
    // What: Each line of the file with its number, counting from one as every editor counts.
    // Why:  A red control names the line an author opens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.split('\n').forEach((line, index) => { ... });
    // ```
    for (index, line) in text.lines().enumerate() {
        // What: A line that starts with a comment marker is not code, whatever it names.
        // Why:  The doc of a file says why it hands a value over, and it names the file the value comes from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (line.trimStart().startsWith('//')) { continue; }
        // ```
        if line.trim_start().starts_with("//") {
            continue;
        }
        if !THE_PROGRAM_STEP_RECORDS
            .iter()
            .any(|word| return names(line, word))
        {
            continue;
        }
        found.push(Finding {
            file,
            number: index + 1,
            line: line.to_owned(),
        });
    }
    return found;
}

/// What:
///  `THE_PROGRAM_STEP_RECORD_FILES` is the release file each of `THE_PROGRAM_STEP_RECORDS` is written in,
///  by its identity under `src`.
/// Why:
///   The anchor reads each one,
///  so a name whose file moved or was deleted stops the control instead of leaving the ban over nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const THE_PROGRAM_STEP_RECORD_FILES: readonly string[] = ['commit/scratch_step_look_below.rs', 'commit/scratch_step_stall_decided_once.rs', 'commit/scratch_step_held_by_the_kernel.rs', 'transaction/transaction_git_request_and_reply_types.rs'];
/// ```
const THE_PROGRAM_STEP_RECORD_FILES: &[&str] = &[
    "commit/scratch_step_look_below.rs",
    "commit/scratch_step_stall_decided_once.rs",
    "commit/scratch_step_held_by_the_kernel.rs",
    "transaction/transaction_git_request_and_reply_types.rs",
];

/// What:
///  No release file of `starting-and-watching-programs` names a program file for the step records the watcher reads
///  or for the marker word a step is abandoned with.
/// Why:
///  This is the round's one claim,
///  and it is the plan's stand-alone check for this library:
///  the check prints every use of a program file by a library file with the item names,
///  and a surviving library must show none.
///  The control also proves its scope still reaches the code the claim is about:
///  the four program files are still release files,
///  and the library's own watcher files are still part of the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(THE_FILES_THE_PLAN_PLACES_IN_THE_LIBRARY.flatMap(findingsIn).concat(THE_TWO_FILES_A_LATER_ROUND_ADDED.flatMap(findingsIn))).toEqual([]);
/// ```
#[test]
fn no_library_file_names_a_program_step_record() {
    // What: The four program files, read so a moved one stops the control rather than passing.
    // Why:  A name this control no longer finds anywhere would make its silence meaningless
    //       (`anchors_the_scope_no_longer_holds` in the shared scan: a scope that reached nothing would pass every ban).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // THE_PROGRAM_STEP_RECORDS.forEach((name) => expect(sourceText(programFileOf(name)).length).toBeGreaterThan(0));
    // ```
    for file in THE_PROGRAM_STEP_RECORD_FILES.iter().copied() {
        let text: String = source_text(file);
        assert!(
            !text.is_empty(),
            "{file} holds no text, so the ban over the library's files is about code that is no longer there"
        );
    }
    let mut findings: Vec<Finding> = Vec::new();
    for file in THE_FILES_THE_PLAN_PLACES_IN_THE_LIBRARY
        .iter()
        .copied()
        .chain(THE_TWO_FILES_A_LATER_ROUND_ADDED.iter().copied())
    {
        findings.extend(findings_in(file));
    }
    let named: String = findings
        .iter()
        .map(|finding| {
            return format!(
                "{}:{}: {}",
                finding.file,
                finding.number,
                finding.line.trim()
            );
        })
        .collect::<Vec<String>>()
        .join("\n");
    assert!(
        findings.is_empty(),
        "{} code lines of the library name a program step record:\n{named}",
        findings.len()
    );
}
