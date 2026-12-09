//! What:
//!  Controls that read the crate's own source text.
//! Why:
//!  They guard the layout of every other folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // source_guard/index.ts: one `export * from './file'` per module below.
//! ```

/// The modules a library root reaches,
/// with the visibility of every `mod` declaration on the way,
/// which is what decides whether another crate can name an item.
#[cfg(test)]
#[path = "modules_a_library_root_reaches_tests.rs"]
pub(crate) mod modules_a_library_root_reaches_tests;

/// The names another crate can reach through the library root,
/// read once from the module tree and the `pub use` lines.
#[cfg(test)]
#[path = "nameable_items_of_a_source_tree_tests.rs"]
pub(crate) mod nameable_items_of_a_source_tree_tests;

/// The shapes a split writes that publish a name,
/// and the shapes this reading still cannot see,
/// each on a fixture tree.
#[cfg(test)]
#[path = "surface_shapes_a_split_writes_tests.rs"]
mod surface_shapes_a_split_writes_tests;

/// The names the library target publishes,
/// read from the `pub mod` chains and the public re-exports the source text writes,
/// and the ban on publishing one without a line in the list beside the check.
#[cfg(test)]
#[path = "nothing_becomes_nameable_from_outside_tests.rs"]
mod nothing_becomes_nameable_from_outside_tests;

/// The ban on Git starting the wrapper for a hook,
/// and the pin of the one entry that decides what a start is.
#[cfg(test)]
#[path = "hook_self_invocation_tests.rs"]
mod hook_self_invocation_tests;

/// The pin of the one module that may read a start name,
/// and the wiring assertions no text pin can see.
#[cfg(test)]
#[path = "root_mode_name_tests.rs"]
mod root_mode_name_tests;

/// The pin of every lint-level attribute in release code,
/// because one such attribute can excuse a typed ban in a file no text pin
/// covers.
#[cfg(test)]
#[path = "lint_attribute_tests.rs"]
mod lint_attribute_tests;

/// The pin of the typed ban's own configuration,
/// because a level set to `allow` silences every call the ban names without
/// changing a line of source.
#[cfg(test)]
#[path = "typed_ban_configuration_tests.rs"]
mod typed_ban_configuration_tests;

/// The passage each piece built ahead of its command has in both release
/// documents,
/// because a reader of either one must learn that the piece exists and that no
/// command reaches it.
#[cfg(test)]
#[path = "spec_and_readme_reach_tests.rs"]
mod spec_and_readme_reach_tests;

/// The names the two release documents send a reader to,
/// each held to the release file that defines it,
/// and the names they no longer say;
/// because a split that moves a function leaves a sentence naming one nothing holds.
#[cfg(test)]
#[path = "a_name_a_document_names_is_one_a_release_file_defines_tests.rs"]
mod a_name_a_document_names_is_one_a_release_file_defines_tests;

/// The lock inventory of the service and its support modules:
/// a lock stands only on the inventory,
/// with its reason beside it.
#[cfg(test)]
#[path = "service_lock_inventory_tests.rs"]
mod service_lock_inventory_tests;

/// The crate declares only the one executable the release archive holds;
/// a `[[bin]]` the archive lacks breaks every cargo-binstall install.
#[cfg(test)]
#[path = "release_bins_tests.rs"]
mod release_bins_tests;

/// The door every diagnostic line goes through:
/// it hands each line to the thread that never holds its caller,
/// that thread writes the descriptor rather than the shared handle,
/// and no release file says a line with `eprintln!`.
#[cfg(test)]
#[path = "diagnostic_door_tests.rs"]
mod diagnostic_door_tests;

/// The commit path's notes:
/// no file that says one writes standard error on the command's own thread.
#[cfg(test)]
#[path = "the_commit_path_writes_its_notes_off_its_thread_tests.rs"]
mod the_commit_path_writes_its_notes_off_its_thread_tests;

/// The mechanical ban:
/// no release code starts the wrapper,
/// passes it management words or writes shell text.
#[cfg(test)]
#[path = "no_self_invocation_tests.rs"]
mod no_self_invocation_tests;

/// The mechanical ban on changing the directory of the process:
/// a control that wants the code under test to start somewhere passes that directory as an input.
#[cfg(test)]
#[path = "no_test_changes_the_process_directory_tests.rs"]
mod no_test_changes_the_process_directory_tests;

/// The ban on a control reading a starter's marker to decide whether its body runs here:
/// a control hands the starter its body,
/// which runs in a child of the test binary.
#[cfg(test)]
#[path = "only_the_process_wide_starter_reads_its_marker_tests.rs"]
mod only_the_process_wide_starter_reads_its_marker_tests;

/// The ban on a list of text written as an array with a hand-counted length:
/// a list of names,
/// sites or words is a slice,
/// so adding an entry never edits a count beside it.
#[cfg(test)]
#[path = "lists_are_slices_tests.rs"]
mod lists_are_slices_tests;

/// The ban on a control taking the runner the whole service process shares:
/// a control that reviews a commit declares one of its own and reaches the review through `review_item_in`.
#[cfg(test)]
#[path = "no_control_takes_the_production_runner_tests.rs"]
mod no_control_takes_the_production_runner_tests;

/// The ban on a test-only source handing a child the streams the run was given:
/// a control's service that is given them writes into this machine's journal where the run's stream is the journal.
#[cfg(test)]
#[path = "no_test_service_is_handed_the_runs_streams_tests.rs"]
mod no_test_service_is_handed_the_runs_streams_tests;

/// The ban on a fake service manager answering from a value the whole process shares:
/// a control writes the word it wants into the folder its own watch names.
#[cfg(test)]
#[path = "heartbeat_controls_own_their_manager_switch_tests.rs"]
mod heartbeat_controls_own_their_manager_switch_tests;

/// The ban on a control writing the service client's manager stand-in or its stop flag in the process the run holds:
/// such a control starts a child of its own first,
/// whose stand-in and flag hold nothing but what that control wrote (issue 6522).
#[cfg(test)]
#[path = "service_client_controls_own_their_process_wide_state_tests.rs"]
mod service_client_controls_own_their_process_wide_state_tests;

/// The ban on a control asking a question about the whole kill registry in the process the run holds:
/// such a control starts a child of its own first,
/// whose registry no other control planted in.
#[cfg(test)]
#[path = "supervisor_registry_questions_in_a_child_process_tests.rs"]
mod supervisor_registry_questions_in_a_child_process_tests;

/// The ban on a control reading the preparation's named steps in the process the run holds:
/// such a control starts a child of its own first,
/// whose ledger holds nothing but what that control noted.
#[cfg(test)]
#[path = "no_control_reads_the_preparation_steps_in_the_run_tests.rs"]
mod no_control_reads_the_preparation_steps_in_the_run_tests;

/// The ban on a control counting one of a commit's four ledgers in the process the run holds:
/// such a control starts a child of its own first,
/// whose ledgers hold nothing but what that control noted.
#[cfg(test)]
#[path = "no_control_reads_the_commit_ledgers_in_the_run_tests.rs"]
mod no_control_reads_the_commit_ledgers_in_the_run_tests;

/// The ban on a control folding one earlier log twice in the process the run holds:
/// the fold's journal lock is dropped as the fold answers,
/// so such a control starts a child of its own first,
/// which forks nothing while the lock is held.
#[cfg(test)]
#[path = "no_control_folds_a_log_twice_in_the_run_tests.rs"]
mod no_control_folds_a_log_twice_in_the_run_tests;

/// The ban on a control recording,
/// preparing or reading the service's stop in the process the run holds:
/// such a control starts a child of its own first,
/// whose statics hold nothing but what that control recorded.
#[cfg(test)]
#[path = "no_control_records_or_reads_the_service_stop_in_the_run_tests.rs"]
mod no_control_records_or_reads_the_service_stop_in_the_run_tests;

/// The ban on a control leaving `SIGPIPE` at its default in the process the run holds:
/// such a control starts a child of its own first,
/// so its action reaches no other thread's next write to a pipe nobody reads.
#[cfg(test)]
#[path = "no_control_leaves_sigpipe_at_its_default_tests.rs"]
mod no_control_leaves_sigpipe_at_its_default_tests;

/// The ban on a control taking the process's one queue of log lines in the process the run holds:
/// such a control starts a child of its own first,
/// whose queue holds nothing but what that control handed it.
#[cfg(test)]
#[path = "no_control_takes_the_log_line_queue_in_the_run_tests.rs"]
mod no_control_takes_the_log_line_queue_in_the_run_tests;

/// The ban on a control stepping a notice without the control window that decides its ceiling and its looks:
/// such a control takes the window first or starts a child of its own.
#[cfg(test)]
#[path = "notice_controls_take_their_window_tests.rs"]
mod notice_controls_take_their_window_tests;

/// The ban on a control publishing,
/// ending or reading in the process the run holds the step a waiting add's notice names:
/// such a control starts a child of its own first,
/// whose record holds nothing but what that control published.
#[cfg(test)]
#[path = "standing_notice_controls_own_the_published_step_tests.rs"]
mod standing_notice_controls_own_the_published_step_tests;

/// The ban on a control starting the interactive selection in the process the run holds:
/// such a control starts a child of its own first,
/// whose standard input is the null device and not the terminal the run was started from.
#[cfg(test)]
#[path = "no_control_starts_an_interactive_git_on_the_run_s_input_tests.rs"]
mod no_control_starts_an_interactive_git_on_the_run_s_input_tests;

/// The ban on a control of the Git version cache writing its fixture Git in the process the run holds:
/// such a control starts a child of its own first,
/// so no other thread of the run forks while one of its write descriptors is open.
#[cfg(test)]
#[path = "no_control_writes_a_fixture_git_in_the_run_tests.rs"]
mod no_control_writes_a_fixture_git_in_the_run_tests;

/// The ban on a release file reading a test-only switch itself:
/// every such value is taken through `foundation/test_only_switches.rs`,
/// whose read a release build does not hold.
#[cfg(test)]
#[path = "no_release_read_of_a_test_only_switch_tests.rs"]
mod no_release_read_of_a_test_only_switch_tests;

/// The ban on a document saying a test-only switch is armed in a build the release ships,
/// beside the pin of the places that say what the build does:
/// the call stands in the release executable and the read of the variable does not.
#[cfg(test)]
#[path = "no_document_says_a_marker_is_compiled_into_the_release_tests.rs"]
mod no_document_says_a_marker_is_compiled_into_the_release_tests;

/// The ban on a release file reading this session's runtime directory or its session-bus address outside the
/// one place that reads them:
/// a build made for tests answers those two only from what a control handed in.
#[cfg(test)]
#[path = "no_release_read_of_the_session_places_tests.rs"]
mod no_release_read_of_the_session_places_tests;

/// The ban on the event filter opening anything and on the merge device opening the ZFS device:
/// the filter decides on two strings alone,
/// and the device decides only how many passes run.
#[cfg(test)]
#[path = "event_filter_opens_nothing_tests.rs"]
mod event_filter_opens_nothing_tests;

/// The ban on a sentence that shows a name another program chose without the one escape:
/// the list of the sentences this program has,
/// and the accessors no `format!` may interpolate raw.
#[cfg(test)]
#[path = "every_sentence_that_names_a_process_shows_it_tests.rs"]
mod every_sentence_that_names_a_process_shows_it_tests;

/// Every record folder this program fills is read through `plain_file`:
/// a named pipe at a record's name answers at once instead of holding every wrapped command.
#[cfg(test)]
#[path = "records_read_without_blocking_tests.rs"]
mod records_read_without_blocking_tests;

/// The ban on a printed command that names an operand with no end-of-options mark:
/// every such command builds its operand part through the crate's two builders,
/// holds a `--` word before the value,
/// or is on a list that only shrinks,
/// each entry naming the class whose reason keeps it (issue 6832).
#[cfg(test)]
#[path = "every_printed_command_ends_its_options_first_tests.rs"]
mod every_printed_command_ends_its_options_first_tests;

/// No release file outside the plain-file reader reads a file with a call that can wait,
/// and the sites that stay are on a list that only shrinks,
/// each entry naming the class whose reason keeps it.
#[cfg(test)]
#[path = "raw_file_reads_tests.rs"]
mod raw_file_reads_tests;

/// The owner's move to tokio needs its workers to await:
/// no thread,
/// no sleeping clock,
/// no unretried child start
/// and no blocking work inside a task.
#[cfg(test)]
#[path = "blocking_code_off_the_runtime_tests.rs"]
mod blocking_code_off_the_runtime_tests;

/// The slot glue a forwarded command reaches reads the command's words before it reads the working
/// directory,
/// a record or the registry,
/// and returns between them;
/// the command's printed answer cannot show that order.
#[cfg(test)]
#[path = "slot_command_reads_its_words_first_tests.rs"]
mod slot_command_reads_its_words_first_tests;

/// The structural check that the review's network client is reachable only from the service run;
/// never in the release build.
#[cfg(test)]
mod standards_review_boundary_tests;

/// The shared base of the checks that read the crate's own source text:
/// a strict walk and the module tree,
/// so a check
/// is right for nested module directories;
/// never in the release build.
#[cfg(test)]
pub(crate) mod source_scan_tests;

/// The one-shot Git questions this crate asks are asked through the captured run,
/// and no release file that asks one blocks a thread on `Command::output`;
/// the files are found by the words such a file writes rather than by the folder it stands in,
/// because the layout rounds carry a folder's files into the target folders their modules belong to;
/// it reads the crate's sources through `source_scan_tests`,
/// which a folder of a lifted library may not name,
/// so it stands here with the program's own scans;
/// never in the release build.
#[cfg(test)]
#[path = "the_one_shot_git_questions_are_asked_through_the_captured_run_tests.rs"]
mod the_one_shot_git_questions_are_asked_through_the_captured_run_tests;

/// Neither query path signals a process by the number it held,
/// read as the code of the two release files the claim is about,
/// through the same source scan,
/// so it stands here for the same reason;
/// never in the release build.
#[cfg(test)]
#[path = "neither_query_path_signals_a_process_by_a_number_tests.rs"]
mod neither_query_path_signals_a_process_by_a_number_tests;

/// Which bytes of a Rust source are code and which sit in a comment or a text literal,
/// read once so every scan of this module reads the same answer;
/// never in the release build.
#[cfg(test)]
#[path = "source_code_places_tests.rs"]
pub(crate) mod source_code_places_tests;

/// The scans that find a test file's unowned child start and its signal to its own process;
/// never in the release build.
#[cfg(test)]
#[path = "test_children_owned_scan_tests.rs"]
pub(crate) mod test_children_owned_scan_tests;

/// The one scan behind the bans on a control that reads a fact belonging to the whole process:
/// a ban states the names that make a control a reader and the calls that excuse it,
/// and the split of a source into its controls happens here;
/// never in the release build.
#[cfg(test)]
#[path = "process_wide_fact_readers_tests.rs"]
pub(crate) mod process_wide_fact_readers_tests;

/// The ledger of the child starts the tree still holds,
/// and the comparison that fails on a new site and on a line whose site is gone;
/// never in the release build.
#[cfg(test)]
#[path = "test_children_owned_ledger_tests.rs"]
pub(crate) mod test_children_owned_ledger_tests;

/// The control that refuses an unowned child start and a signal to the run's own process,
/// with the ledger of the sites the tree still holds;
/// never in the release build.
#[cfg(test)]
#[path = "test_children_owned_tests.rs"]
mod test_children_owned_tests;

/// The scan that reads one source file of this crate for a child wait that names no bound of its own;
/// never in the release build.
#[cfg(test)]
#[path = "every_test_wait_is_bounded_scan_tests.rs"]
mod every_test_wait_is_bounded_scan_tests;

/// The control that refuses a test source's child wait with no bound,
/// with the ledger of the sites the tree still holds and the entries the harness's five minutes excuses;
/// never in the release build.
#[cfg(test)]
#[path = "every_test_wait_is_bounded_tests.rs"]
mod every_test_wait_is_bounded_tests;

/// The control that refuses a control of the relay's end rule which never owns the group of the child it reads:
/// the relay ends with the child,
/// and what the child left is the test's to end (issue 6501).
#[cfg(test)]
#[path = "relay_controls_own_the_child_s_group_tests.rs"]
mod relay_controls_own_the_child_s_group_tests;

/// The owner's rule that nothing of the wrapper starts at system startup or at login:
/// no install line,
/// no enabling call,
/// only listed members.
#[cfg(test)]
#[path = "no_start_at_login_tests.rs"]
pub(crate) mod no_start_at_login_tests;

/// The crate root holds no source folder named `zfs_compatibility_gate`
/// and the folder rule's allow list names it on no line:
/// step 7 renamed that folder to `the_zfs_kernel_gate`
/// and deleted the five lines that tolerated the folders using it.
#[cfg(test)]
#[path = "the_zfs_compatibility_gate_folder_is_gone_tests.rs"]
mod the_zfs_compatibility_gate_folder_is_gone_tests;

/// The published package holds no copy of the tree under a `uses/` link:
/// cargo follows each link,
/// so `Cargo.toml`'s `include` list must negate the links' targets.
#[cfg(test)]
#[path = "packaged_uses_links_tests.rs"]
mod packaged_uses_links_tests;

/// No release file of `starting-and-watching-programs` names a program file for the step records the watcher
/// reads or for the marker word a step is abandoned with:
/// the plan's stand-alone check for this library,
/// read over the whole library rather than its four files.
#[cfg(test)]
#[path = "no_library_file_names_a_program_step_record_tests.rs"]
mod no_library_file_names_a_program_step_record_tests;

/// No release file of the five libraries names a program file for the five values the program now hands in:
/// the plan's stand-alone check for those libraries,
/// read over the thirteen files that had such a use.
#[cfg(test)]
#[path = "no_library_file_names_a_program_file_for_a_value_the_program_hands_in_tests.rs"]
mod no_library_file_names_a_program_file_for_a_value_the_program_hands_in_tests;

/// No release file of the five libraries writes the program's own name,
/// one of its `CLI_GIT_` variable names or one of its message prefixes,
/// with an excuse list that can only shrink.
#[cfg(test)]
#[path = "no_library_file_writes_the_programs_name_or_its_variable_names_tests.rs"]
mod no_library_file_writes_the_programs_name_or_its_variable_names_tests;

/// The add route names no entry that destroys a clone,
/// an origin snapshot or a snapshot set,
/// which is why its grant table refuses six and warns on the three a removal
/// uses:
/// the step that gives the add a destroying failure path moves those two
/// `destroy` grants into the add's own table,
/// and it removes this check with them.
#[cfg(test)]
#[path = "add_route_issues_no_destroy_tests.rs"]
mod add_route_issues_no_destroy_tests;

/// Every release call that replaces this process puts back the action this process had for
/// `SIGPIPE` when the replacement fails,
/// because every path that goes on after it writes the wrapper's own words.
#[cfg(test)]
#[path = "every_exec_puts_the_signal_action_back_tests.rs"]
mod every_exec_puts_the_signal_action_back_tests;

/// The text with every whitespace character removed,
/// so `args_os ()` reads as `args_os()` and `clippy ::` as `clippy::`.
///
/// Why:
///  A needle and a pinned anchor are about the code,
///  and Rust's meaning does not change with the blanks between its tokens.
pub(super) fn squeezed(text: &str) -> String {
    return text
        .chars()
        .filter(|character| {
            return !character.is_whitespace();
        })
        .collect();
}

/// What:
///  One pinned file's code text:
/// each line as written,
///  a line that is only a comment dropped,
/// leading and trailing blanks trimmed.
/// Why:
///  The two files this reads are held to comments on their own line,
///  which the assertion below checks,
///  so cutting at a leading `//` is exact and no lexer decides what a line is.
///  Every byte of every literal stays,
/// because a module's constants and its format text are behaviour.
pub(super) fn pinned_code_lines(
    source: &str,
    what: &str,
) -> Vec<String> {
    assert_whole_line_comments_only(what, source);
    return source
        .lines()
        .map(|line| {
            let trimmed: &str = line.trim();
            return if trimmed.starts_with("//") {
                String::new()
            } else {
                String::from(trimmed)
            };
        })
        .collect();
}

/// Every `//` in the source begins its own line,
/// so cutting a line at the first one hides nothing,
/// and no block comment spans lines a reader would have to reconstruct.
pub(super) fn assert_whole_line_comments_only(
    what: &str,
    source: &str,
) {
    assert!(
        !source.contains("/*"),
        "{what} holds a block comment, which no line-at-a-time reader can cut exactly"
    );
    for line in source.lines() {
        if let Some(at) = line.find("//") {
            assert!(
                line[..at].trim().is_empty(),
                "a comment starts after code in {what}, and a line-at-a-time reader would cut what follows it: {line}"
            );
        }
    }
}

/// What:
///  The release source files under `root`,
///  as `/`-separated paths relative to it:
///  every file the module tree reaches from a crate root through declarations
///  that no `cfg(test)` gates.
/// Why:
///  A pin over a whole tree cannot be maintained file by file,
///  so the tree's scans classify it once and every one of them reads the same
///  list:
///  test sidecars,
/// binary-level controls and support that only tests compile
///  are told apart by the declarations that reach them,
/// never by file name,
///  and a tree that cannot be fully classified is an error.
pub(super) fn release_sources_in(
    root: &std::path::Path,
    roots: &[crate::source_guard::source_scan_tests::tree::CrateRoot],
) -> Result<Vec<String>, String> {
    let mut found: Vec<String> = Vec::new();
    for file in crate::source_guard::source_scan_tests::tree::classified_sources(root, roots)? {
        if !file.test_only {
            found.push(file.path);
        }
    }
    return Ok(found);
}

/// The pin that the removal's command path reads its one moment through the
/// reader a control can call,
/// and never through the millisecond spelling that reader replaced;
/// never in the release build.
#[cfg(test)]
#[path = "the_removals_moment_comes_through_its_own_reader_tests.rs"]
mod the_removals_moment_comes_through_its_own_reader_tests;

/// The ban on a source folder named `policy` under `src`
/// and on an allow-list line that still names it,
/// which is the pair step 7 of the layout plan leaves behind as it moves the folder's files;
/// never in the release build.
#[cfg(test)]
#[path = "the_policy_folder_stands_no_more_tests.rs"]
pub(crate) mod the_policy_folder_stands_no_more_tests;

/// The ban on a release file the placement data puts in a lifted library naming the program's text helpers,
/// `js_text` and `json_record`,
/// which round 11's lift cannot carry;
/// never in the release build.
#[cfg(test)]
#[path = "no_lifted_library_file_names_a_program_text_helper_tests.rs"]
pub(crate) mod no_lifted_library_file_names_a_program_text_helper_tests;

/// The ban on a release file the placement data puts in a lifted library naming the program's diagnostic door
/// (`foundation/diagnostic_log`) or its error-line macro (`service_error!`),
/// which the owner's answer of 2026-11-07 closes by `tracing`;
/// never in the release build.
#[cfg(test)]
#[path = "no_lifted_library_file_names_the_programs_diagnostic_door_tests.rs"]
pub(crate) mod no_lifted_library_file_names_the_programs_diagnostic_door_tests;

/// The ban on a release file the placement data puts in a lifted library naming the program's file-saving helpers,
/// `plain_file`,
/// `rename_that_never_replaces`,
/// `private_storage`,
/// which the verdict for `safe-file-saving` folds into the program and the lift cannot carry;
/// never in the release build.
#[cfg(test)]
#[path = "no_lifted_library_file_names_a_program_file_saving_helper_tests.rs"]
pub(crate) mod no_lifted_library_file_names_a_program_file_saving_helper_tests;

/// The ban on a release file the placement data puts in a lifted library naming the program's folder-saving helpers,
/// `a_record_made_durable_with_a_sync` and `a_record_or_folder_the_account_alone_may_read_and_write`,
/// which the verdict for `safe-file-saving` folds into the program and the lift cannot carry;
/// never in the release build.
#[cfg(test)]
#[path = "no_lifted_library_file_names_a_program_folder_saving_helper_tests.rs"]
pub(crate) mod no_lifted_library_file_names_a_program_folder_saving_helper_tests;

/// The ban on a release file the placement data puts in a lifted library naming the program's stop of a push,
/// the lock files a stopped push can leave,
/// or the rule that picks the bound a stalled step is waited for,
/// which `starting-and-watching-programs`' lift cannot carry;
/// never in the release build.
#[cfg(test)]
#[path = "no_lifted_library_file_names_a_program_push_stop_its_locks_or_its_waits_tests.rs"]
pub(crate) mod no_lifted_library_file_names_a_program_push_stop_its_locks_or_its_waits_tests;

/// The ban on a release file the plan places in `fix-packages-after-copying-a-folder` naming a file the plan places
/// in the program,
/// which the decision of 2026-12-07 splits by moving the repair's own work into the library;
/// never in the release build.
#[cfg(test)]
#[path = "no_library_file_names_the_repair_the_service_runs_tests.rs"]
pub(crate) mod no_library_file_names_the_repair_the_service_runs_tests;

/// The ban on either of the two control files split round 5 leaves in
/// `starting-and-watching-programs` naming a file the placement data puts in the program,
/// which that library's lift cannot carry;
/// never in the release build.
#[cfg(test)]
#[path = "the_two_controls_that_named_a_program_test_helper_name_none_of_the_program_tests.rs"]
pub(crate) mod the_two_controls_that_named_a_program_test_helper_name_none_of_the_program_tests;

/// The ban on a file of the library target outside an index file re-exporting a name by name,
/// with the two statements it still excuses;
/// never in the release build.
#[cfg(test)]
#[path = "no_file_outside_an_index_re_exports_a_name_tests.rs"]
pub(crate) mod no_file_outside_an_index_re_exports_a_name_tests;

/// The scan a ban over part of the release tree reads:
/// which sources it covers,
/// which of their code lines hold the text it forbids,
/// which entries excuse one,
/// and the anchor that proves the scope is still the code the ban is about;
/// never in the release build.
#[cfg(test)]
#[path = "source_scan_banned_lines_tests.rs"]
pub(crate) mod source_scan_banned_lines_tests;

/// That scan under the names each ban of this folder calls it by.
pub(crate) use source_scan_banned_lines_tests::{
    HoldingLine,
    MayHold,
    anchors_the_scope_no_longer_holds,
    entries_that_match_nothing,
    lines_calling_one_of,
    lines_holding_one_of,
    lines_naming_one_of,
    lines_no_entry_excuses,
    module_name_of,
    modules_the_scope_no_longer_reads,
    release_sources_holding,
    release_sources_named,
    release_sources_under,
};
