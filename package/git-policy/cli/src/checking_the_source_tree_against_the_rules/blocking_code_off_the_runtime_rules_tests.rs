//! The forbidden work and the justified exceptions of the scan in `blocking_code_off_the_runtime_tests.rs`.
//! What:
//!  The rules that keep blocked code off the runtime's workers,
//!  and the list of the places the move has not reached yet.
//! Why:
//!  The runtime's workers only await.
//!  A thread a task starts,
//!  a clock a task sleeps on,
//!  a child started without the retry,
//!  and a storage call
//!  or a blocking wait inside a task all hold the worker that would end the very wait they are in,
//!  which turns a bounded wait into a stall (`doc/planning/git-policy-cli-full-tokio.md`,
//! "The place a worker was held,
//! measured").

/// Where a rule reads.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Place {
    /// Every code line of the file.
    Everywhere,
    /// The body of a function that builds or names `std::process::Command`,
    /// which is where a start of a child belongs to a command.
    InACommandFunction,
    /// The body of an `async fn`,
    /// outside the closures handed to the blocking pool:
    /// the code the runtime polls.
    OnATask,
}

/// One kind of forbidden work.
pub(crate) struct Rule {
    /// The name an `ALLOWED` entry gives.
    pub(crate) id: &'static str,
    /// Why the work may not run where the rule reads.
    pub(crate) reason: &'static str,
    /// Where the rule reads.
    pub(crate) place: Place,
    /// Whether a source line holds the forbidden work;
    /// the second text is the line with the next one joined,
    /// for a call split over two lines.
    pub(crate) matches: fn(&str, &str) -> bool,
}

/// Whether `line` holds any of `needles`.
fn holds_any(
    line: &str,
    needles: &[&str],
) -> bool {
    return needles.iter().any(|needle| {
        return line.contains(needle);
    });
}

/// The calls on a repository or user file that can wait on a disk,
/// a lock,
/// a remote mount or a FUSE mount,
/// and so never belong on a worker.
const STORAGE_CALLS: &[&str] = &[
    "std::fs::read(",
    "std::fs::read_to_string(",
    "std::fs::read_link(",
    "std::fs::read_dir(",
    "std::fs::write(",
    "std::fs::metadata(",
    "std::fs::symlink_metadata(",
    "std::fs::remove_file(",
    "std::fs::remove_dir(",
    "std::fs::remove_dir_all(",
    "std::fs::rename(",
    "std::fs::canonicalize(",
    "std::fs::create_dir(",
    "std::fs::create_dir_all(",
    "std::fs::copy(",
    "std::fs::hard_link(",
    "std::fs::try_exists(",
    "std::fs::OpenOptions",
    "File::open(",
    "File::create(",
    "OpenOptions::new()",
    ".sync_all()",
    ".sync_data(",
];

/// The waits that block the thread they run on until something else moves,
/// which on a worker is the task that would move it.
const BLOCKING_WAITS: &[&str] = &[
    "recv_timeout(",
    "thread::sleep(",
    "park_timeout(",
    "thread::park(",
    "futex::wait(",
    "Condvar",
];

/// The starts of the program library that wait on the thread that calls them,
/// each for up to seconds.
/// This scan reads no file of that library,
/// so the call in this crate is the one place it can see them.
const LIBRARY_STARTS_THAT_BLOCK: &[&str] = &[
    "start_and_wait_until_it_answers(",
    "start_as_a_process_of_its_own(",
    "start_through_the_manager(",
    "manager_that_answers(",
];

/// The forbidden work.
pub(crate) const RULES: &[Rule] = &[
    Rule {
        id: "thread-start",
        reason: "starts a thread; work the runtime can carry is a task, and work it cannot carry is a job of the blocking pool",
        place: Place::Everywhere,
        matches: |line, _joined| {
            return holds_any(
                line,
                &[
                    "thread::spawn(",
                    "thread::Builder",
                    "thread::scope(",
                    "spawn_scoped(",
                ],
            );
        },
    },
    Rule {
        id: "blocking-sleep",
        reason: "pauses on a clock that holds the thread it runs on; a wait the runtime can end is `tokio::time::sleep`",
        place: Place::Everywhere,
        matches: |line, _joined| {
            return holds_any(
                line,
                &["thread::sleep(", "park_timeout(", "std::thread::park("],
            );
        },
    },
    Rule {
        id: "unretried-start",
        reason: "starts a child without the retried start, so a start the system refuses for lack of processes fails \
                 a commit the next attempt would have landed",
        place: Place::InACommandFunction,
        matches: |_line, joined| {
            if joined.contains(".spawn_retrying(")
                || joined.contains(".output_retrying(")
                || joined.contains(".status_retrying(")
                || joined.contains("spawn_retrying_without_blocking(")
            {
                return false;
            }
            return holds_any(
                joined,
                &[".spawn()", ".output()", ".status()", ".wait_with_output()"],
            );
        },
    },
    Rule {
        id: "unretried-built-start",
        reason: "starts the command a builder made (`git_command`) without the retried start, so a start the system \
                 refuses for lack of processes fails what the next attempt would have landed",
        place: Place::Everywhere,
        matches: |_line, joined| {
            if !joined.contains("git_command(") || joined.contains("_retrying(") {
                return false;
            }
            return holds_any(
                joined,
                &[".spawn()", ".output()", ".status()", ".wait_with_output()"],
            );
        },
    },
    Rule {
        id: "storage-read-on-a-task",
        reason: "reads or changes a file on a worker, where a slow disk, a lock or a mount holds the tasks that would \
                 end the wait; a job of the blocking pool carries it instead",
        place: Place::OnATask,
        matches: |line, _joined| {
            return holds_any(line, STORAGE_CALLS);
        },
    },
    Rule {
        id: "blocking-wait-on-a-task",
        reason: "waits on a thread's clock or channel on a worker, where the task that would end the wait cannot run; \
                 the runtime's timer or an awaited channel ends it instead",
        place: Place::OnATask,
        matches: |line, joined| {
            if holds_any(line, BLOCKING_WAITS) {
                return true;
            }
            if !line.contains(".wait()") {
                return false;
            }
            // The project's own child wait is a future a task awaits, and a `select!` arm is awaited too, so only a
            // call that is neither is a wait that holds the worker.
            return !(joined.contains(".await") || joined.contains("=>"));
        },
    },
    Rule {
        id: "blocking-library-start-on-a-task",
        reason: "starts a server through the program library, which waits on the thread that calls it, so a worker that \
                 calls it holds the tasks that would end the wait; a job of the blocking pool carries the call instead",
        place: Place::OnATask,
        matches: |line, _joined| {
            return holds_any(line, LIBRARY_STARTS_THAT_BLOCK);
        },
    },
    Rule {
        id: "plain-tokio-fs",
        reason: "hands the call to the blocking pool through a path that panics where no thread can start; \
                 `run_blocking_job` answers an error there",
        place: Place::Everywhere,
        matches: |line, _joined| {
            return line.contains("tokio::fs");
        },
    },
    Rule {
        id: "block-in-place",
        reason: "panics on a current-thread runtime, which is the runtime the system selects where it refuses threads",
        place: Place::Everywhere,
        matches: |line, _joined| {
            return line.contains("block_in_place");
        },
    },
];

/// One justified exception:
/// the file's relative path,
/// the rule,
/// and why it stays.
pub(crate) struct Allowed {
    /// The file's path relative to `src`,
    /// `/`-separated (`start_retry.rs`,
    /// or `push/start_retry.rs` for a nested one);
    /// a file name alone excuses nothing in a subdirectory.
    pub(crate) file: &'static str,
    /// The rule that file is excused from.
    pub(crate) rule: &'static str,
    /// Why the work is right where it is,
    /// and what removes the entry.
    pub(crate) why: &'static str,
}

/// The exceptions.
/// Remove an entry when its code goes;
/// the test fails on an entry that matches nothing.
pub(super) const ALLOWED: &[Allowed] = &[
    Allowed {
        file: "the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/the_mount_request_and_seams_of_a_command_above_an_unmounted_clone.rs",
        rule: "blocking-sleep",
        why: "the pause of the live mount wait clock, a read-only look at a clone's mount that runs on the command's own               thread outside any runtime task; the wait ends at the mount wait's bound, and tokio::time::sleep replaces it               when that look is polled as a task",
    },
    Allowed {
        file: "the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_proof_watching_every_folder.rs",
        rule: "blocking-sleep",
        why: "the pause a build made for tests takes when a control asks a look at every entry to last longer than an add; a release reads no such variable and never pauses, and the look it stands in for reads files on this same thread",
    },
    // The threads of a step the move has not converted yet.
    Allowed {
        file: "the_commit_command/preparing_a_commit_and_running_the_git_it_needs/native_commit_waiting_notice.rs",
        rule: "thread-start",
        why: "the waiting notice writes from a thread of its own until the commit ends; the notice's own task replaces it when the commit path is a task",
    },
    Allowed {
        file: "waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/log_generations_kept_to_a_bound.rs",
        rule: "thread-start",
        why: "one thread trims the log generations; a job of the blocking pool replaces it",
    },
    Allowed {
        file: "waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/notice_stream_that_does_not_hold_its_writer.rs",
        rule: "thread-start",
        why: "the writer of the notice stream, which a reader must never hold",
    },
    Allowed {
        file: "waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/the_queue_and_its_thread.rs",
        rule: "thread-start",
        why: "the writer of the diagnostic lines, which a reader must never hold: the wait belongs to a thread because the \
              line is said wherever the code reaches it, and the process waits for it once and bounded at its end; \
              a bounded write without a thread removes it",
    },
    Allowed {
        file: "waits_logs_names_and_checksums_used_everywhere/lines_printed_for_the_person/the_queue_and_its_thread.rs",
        rule: "thread-start",
        why: "the one thread that writes the service's log lines, and it exists because a caller must never wait for the stream: a landing was held 7.35 s by a full FIFO, and the journal's own disk held commits for 56 to 199 s (the audit of 0.6.1-alpha.14). Its job never returns while the process runs, which a job of the blocking pool cannot be, so nothing of that pool replaces it; the entry goes when the process's log is a stream a write cannot wait on, where a caller writes its own line",
    },
    Allowed {
        file: "waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/scratch_entry_removal.rs",
        rule: "thread-start",
        why: "the removal of a scratch entry on a thread it starts, awaited under a ceiling",
    },
    Allowed {
        file: "what_the_wrapper_and_the_commit_helper_say_to_each_other/the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps/service_scratch_renewal.rs",
        rule: "thread-start",
        why: "the renewal of a scratch claim on its own thread while the landing proceeds",
    },
    Allowed {
        file: "the_background_commit_helper/after_commit_work_of_the_service/service_work_looks_beside_the_drain.rs",
        rule: "thread-start",
        why: "the two looks each last many minutes and may start Git, so neither the runtime's workers nor the four places of the blocking pool may carry them; each runs on a thread of its own, registered with the service's shutdown count, and nothing awaits its answer",
    },
    Allowed {
        file: "the_background_commit_helper/after_commit_work_of_the_service/service_work_worktree_upkeep.rs",
        rule: "thread-start",
        why: "the removal of a whole worktree starts Git, which asks for the runtime this command's waits run on; the refusal is \
              `run_on_runtime`'s `Handle::try_current`, which holds on a thread of the blocking pool, so a job there answers that \
              the runtime was asked for from inside itself and removes nothing (every removal did, until bd06020567); the round \
              awaits the answer on a oneshot under \
              `OBJECT_STEP_CEILING`, so no worker of the runtime is held, and that commit measured a removal at 128 ms from the \
              record to the worktree gone. The entry goes when the removal's Git step is awaited, which makes the removal a job of \
              the blocking pool",
    },
    Allowed {
        file: "running_every_check_in_order/fixing_markdown_in_process/markdown_linter_guard.rs",
        rule: "thread-start",
        why: "the guarded Markdown linter; its thread is also what the no-progress watcher reads",
    },
    Allowed {
        file: "waits_logs_names_and_checksums_used_everywhere/recording_where_worktree_add_spent_its_time/add_standing_notice.rs",
        rule: "thread-start",
        why: "the line a long `git worktree add` prints while it runs, on a thread of its own so a stream nobody drains never holds the add; the add's own task replaces it when the add path is a task",
    },
    Allowed {
        file: "waits_logs_names_and_checksums_used_everywhere/recording_where_worktree_add_spent_its_time/add_standing_notice.rs",
        rule: "blocking-sleep",
        why: "the cadence of that line, a pause of a thread that holds nothing else; `tokio::time::sleep` replaces it when the add path is a task",
    },
    Allowed {
        file: "removing_a_worktree_clone_and_settling_what_it_leaves/proving_a_zfs_clone_may_be_removed/removal_head_destroy.rs",
        rule: "blocking-sleep",
        why: "the pause between two asks of a destroy a mount's last release may still refuse, which a command runs on its own \
              thread outside any runtime task: the removal's order is a synchronous step, so the pause holds no task that would \
              end its wait, and `git worktree remove` awaits nothing while it runs. `tokio::time::sleep` replaces it when the \
              removal's order is polled as a task, where the paused thread would be a worker",
    },
    Allowed {
        file: "pushing_after_a_commit_and_pushing_by_hand/working_out_what_a_typed_push_would_send/one_pushed_ref_and_query_limits.rs",
        rule: "thread-start",
        why: "the thread that feeds a batch query the request list of a push range",
    },
    Allowed {
        file: "rules_about_what_a_command_may_do/checking_the_repository_link/repository_link_check_walk.rs",
        rule: "thread-start",
        why: "the walk of the link check on its own thread, awaited under a ceiling",
    },
    Allowed {
        file: "reviewing_landed_commits_against_standards/running_a_review_end_to_end.rs",
        rule: "thread-start",
        why: "the review's contained thread, the one place the review's process-wide state is held",
    },
    // The pauses of a synchronous face, each waiting for the step that owns its conversion.
    Allowed {
        file: "waits_logs_names_and_checksums_used_everywhere/saving_files_so_a_crash_leaves_no_half_file/name_held_while_one_thread_publishes_it.rs",
        rule: "blocking-sleep",
        why: "the macOS and Windows fallback of the name wait; on Linux the same wait is a futex",
    },
    Allowed {
        file: "removing_a_worktree_clone_and_settling_what_it_leaves/removing_a_clone_the_kernel_will_not_release/a_service_unit_stopped_through_the_accounts_manager.rs",
        rule: "blocking-sleep",
        why: "the pause between looks at a locked holder's unit after its manager was asked to stop it; the stop runs in \
              the forced removal's handler, which is a command of its own and has no task, and the pause becomes a task \
              with the handler's own step",
    },
    Allowed {
        file: "your_settings_for_this_wrapper/the_settings_file_cli_git_config_jsonc/unix_socket_connect_within_a_deadline.rs",
        rule: "blocking-sleep",
        why: "the pause between asks of a socket whose listening queue is full, in the connection a commit makes for a drawn \
              shadow before it builds anything. No `async fn` encloses it, so it pauses a thread a command owns and no worker of \
              the runtime, and the control `a_socket_whose_listener_is_behind_answers_the_deadline` shows the whole ask ends at the \
              caller's own deadline (`DRAWN_ANSWER_DEADLINE`, 250 ms) and not at a wait of its own. The entry goes when that ask \
              is made by a task, where the awaited connect ends the pause",
    },
    Allowed {
        file: "running_the_real_git_program/running_a_git_command_reading_its_answers_and_naming_git_processes/starting_git_with_the_callers_arguments.rs",
        rule: "blocking-sleep",
        why: "the forwarded command's bounded look at its child; that path builds no runtime and adds nothing to a forwarded Git call",
    },
    Allowed {
        file: "what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/management_service_stop.rs",
        rule: "blocking-sleep",
        why: "the pause between two looks at whether a commit service's address is free, in the planning of the management \
              word: it runs on the thread that entered the word, before anything is printed, and no task of this program \
              awaits it, so a `tokio::time::sleep` here would need a runtime this call never builds. The wait ends at \
              `STOP_BOUND` (`START_WAIT`, 10 s) and at nothing later, which the control \
              `a_service_that_greets_and_does_not_leave_is_ended_by_the_note_that_names_it` shows by ending inside it. The \
              entry goes when the management words are tasks that await their waits",
    },
    Allowed {
        file: "the_background_commit_helper/sending_the_commit_request_and_settling_what_landed/service_commit_looking_for_what_landed.rs",
        rule: "blocking-sleep",
        why: "the landing loop's pause between looks; the loop becomes a task with the landing's own step",
    },
    Allowed {
        file: "waiting_your_turn_to_change_git_files/holding_the_index_lock_for_the_commit_service/attempts_and_waiting_for_the_index_lock.rs",
        rule: "blocking-sleep",
        why: "the lock wait of the landing, which the inotify watch replaces",
    },
    Allowed {
        file: "waiting_your_turn_to_change_git_files/holding_the_index_lock_for_the_commit_service/holding_the_lock_after_it_is_placed.rs",
        rule: "blocking-sleep",
        why: "the settle pause of the index hold, one of the poll constants this step removes with its last caller",
    },
    Allowed {
        file: "waiting_your_turn_to_change_git_files/holding_the_index_lock_for_the_commit_service/waiting_for_the_services_hold.rs",
        rule: "blocking-sleep",
        why: "the landing's index wait; a timer of the runtime replaces it with the loop",
    },
    Allowed {
        file: "the_background_commit_helper/landing_commits/service_land_follow.rs",
        rule: "blocking-sleep",
        why: "the pause between looks at the landed index",
    },
    Allowed {
        file: "the_background_commit_helper/landing_commits/service_land_reference_lock.rs",
        rule: "blocking-sleep",
        why: "the pause between looks at the reference lock",
    },
    Allowed {
        file: "waiting_your_turn_to_change_git_files/looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go/index_holder_wait.rs",
        rule: "blocking-sleep",
        why: "the wait for a holder of index.lock, which the inotify watch replaces",
    },
    Allowed {
        file: "waiting_your_turn_to_change_git_files/looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go/index_lock_looks.rs",
        rule: "blocking-sleep",
        why: "the bounded second look at index.lock: the inotify watch on the lock's folder replaces it, and this pause is the fallback where no watch can be set",
    },
    Allowed {
        file: "merging_without_touching_your_files/reading_the_checkout_where_a_merge_or_pull_would_write/merge_isolation_open_merge.rs",
        rule: "blocking-sleep",
        why: "the wait for the merge another command left open in this checkout: the inotify watch on the Git directory \
              replaces it, and this pause is the fallback where no watch can be set, as the index lock's own wait keeps its \
              pause for the same reason",
    },
    Allowed {
        file: "combining_two_versions_of_the_same_file/the_record_and_the_words_of_a_merge_in_isolation/merge_install_guard_waiting.rs",
        rule: "blocking-sleep",
        why: "the wait for another merge installing in this worktree: the inotify watch on the record folder replaces it, and this \
              pause is the fallback where no watch can be set, as the open merge's own wait keeps its pause for the same reason",
    },
    Allowed {
        file: "waiting_your_turn_to_change_git_files/clearing_the_locks_left_by_processes_that_have_ended/abandoned_lock_proving.rs",
        rule: "blocking-sleep",
        why: "the pause between asks for the removal's own exclusive `flock` of the lock file, which keeps two commands from removing one stale lock, bounded by `REMOVAL_CLAIM_WAIT` (2 s) and ended at once when the claim is the caller's. No `async fn` encloses it: the removal runs on the service's landing thread and on a command's own thread, so it pauses a thread no runtime owns, and the kernel's `flock` has no timeout on Linux, so a retried ask is what bounds it. The entry goes when the removal is a task, where `tokio::time::sleep` ends the pause",
    },
    Allowed {
        file: "pushing_after_a_commit_and_pushing_by_hand/pushing_what_the_commit_service_saved/push_tracking_ref_repair.rs",
        rule: "blocking-sleep",
        why: "the same pause between attempts at a reference lock, on the push a command outside the runtime makes; the \
              service's push takes its awaited twin `bring_up_to_date_awaiting`, which pauses on the runtime's clock, and \
              the entry goes when the synchronous face's last caller is converted",
    },
    Allowed {
        file: "running_the_real_git_program/running_a_push_and_stopping_it_when_it_stalls/bounded_query_input.rs",
        rule: "blocking-sleep",
        why: "the pause between feeds of a query's standard input",
    },
    Allowed {
        file: "the_background_commit_helper/what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends/service_is_gone_after_a_stop.rs",
        rule: "blocking-sleep",
        why: "the pause between looks at a stopped service's end, on the synchronous sweep and removal commands, which build no runtime",
    },
    Allowed {
        file: "what_the_wrapper_and_the_commit_helper_say_to_each_other/how_a_control_ends_or_holds_the_background_commit_helper/service_fault.rs",
        rule: "blocking-sleep",
        why: "the test-only stall holds the removal's own thread, which `subvolume_delete_awaiting` starts with no runtime in it, so `tokio::time::sleep` cannot end it; nothing outside a build with `test-only-switches` reaches it, and the entry goes with the stall",
    },
    Allowed {
        file: "asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/service_client_send_and_wait.rs",
        rule: "blocking-sleep",
        why: "the client's pause between connects, on the synchronous commit command",
    },
    Allowed {
        file: "asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/service_client_reach_service.rs",
        rule: "blocking-sleep",
        why: "the client's pause before it asks the unit manager for the service",
    },
    Allowed {
        file: "asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/service_client_reach_service_the_waits_own_steps.rs",
        rule: "blocking-sleep",
        why: "the same pause of the client, in the file the wait it takes it in lives in",
    },
    Allowed {
        file: "the_commit_command/preparing_a_commit_and_running_the_git_it_needs/service_commit_starts_the_server.rs",
        rule: "blocking-sleep",
        why: "the pause between looks at whether a service this command ended has stopped taking connections, on the \
              synchronous commit command's own thread beside the client's own pause: the replacement runs where `provision` \
              ran, before the submit, and no task awaits it, so a `tokio::time::sleep` here would pause a worker of a runtime \
              this call never builds. The wait ends at the caller's bound (`START_WAIT`, 10 s) and at nothing later, and the \
              control `a_commit_whose_service_stopped_is_served_by_a_fresh_one` shows the whole replacement ends inside it. \
              The entry goes when the commit's start is a task that awaits the address's freedom",
    },
    Allowed {
        file: "what_the_wrapper_and_the_commit_helper_say_to_each_other/finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing/service_server_earlier_release_units_the_stop.rs",
        rule: "thread-start",
        why: "the ending and reaping of a manager's client the bound overtook, on a thread of its own so a client inside an \
              uninterruptible call cannot hold the commit, exactly as the probe's child is ended beside it; a job of the \
              blocking pool replaces it when the commit's start is a task",
    },
    Allowed {
        file: "what_the_wrapper_and_the_commit_helper_say_to_each_other/finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing/service_server_earlier_release_units_the_stop.rs",
        rule: "blocking-sleep",
        why: "the pause between two looks at the manager's client, on the synchronous start's own thread: nothing awaits the \
              start, and the whole stop ends at `PROBE_WAIT` (2 s), which the control \
              `a_stop_ask_whose_client_cannot_be_reaped_answers_within_its_bound` shows. The entry goes when the commit's start \
              is a task that awaits the stop",
    },
    Allowed {
        file: "waiting_your_turn_to_change_git_files/holding_the_index_lock_for_the_commit_service/service_index_prestage_making_control_window.rs",
        rule: "blocking-sleep",
        why: "the pause between looks for a control's release file while the step a making takes is parked, and only the control \
              variable `PARK_VARIABLE` (`CLI_GIT_TEST_ONLY_PRESTAGE_MAKING_PARK`) arms it: a making without it passes at once. \
              The park runs inside the job `run_blocking_job` wraps, on a thread of the blocking pool and never on a worker of \
              the runtime, and it ends at the control's release file or at `CONTROL_PARK_CEILING` (60 s), so a control that \
              ended leaves no job parked. The entry goes when the park is replaced by a signal the control sends rather than a \
              file the making polls",
    },
    Allowed {
        file: "the_background_commit_helper/what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends/service_sweep_of_the_markers_at_the_stop.rs",
        rule: "thread-start",
        why: "the removal of the markers the service made ahead, on a thread the stop starts before its settle bound and asks \
              afterwards within `SWEEP_CEILING`. The thread must exist before the grace the last-resort alarm leaves, because a \
              start inside that grace is one more step after the service's own line that no ceiling of the shutdown bounds, \
              and it waits on one message and ends with the process; no job of the blocking pool can be started earlier than \
              the ask either, which is the wait this exists to keep out of the grace. The entry goes when the sweep is a step \
              the shutdown can await under a ceiling from where the stop is told",
    },
    Allowed {
        file: "names_kept_from_the_earlier_release/talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left/service_warm_request_control_window.rs",
        rule: "blocking-sleep",
        why: "the pause between looks for a control's release file while the warm request's look at the processes is parked, and only the control variable `PARK_VARIABLE` (`CLI_GIT_TEST_ONLY_WARM_SCAN_PARK`) arms it: a request without it passes at once. The pause runs inside the job `work_within` wraps, not on a worker of the runtime, and it ends at the control's release file or at `CONTROL_PARK_CEILING` (60 s), so a control that ended leaves no thread parked. The entry goes when the park is replaced by a signal the control sends rather than a file the request polls",
    },
    Allowed {
        file: "waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/phase_markers_for_crash_tests.rs",
        rule: "blocking-sleep",
        why: "the pause between looks at a phase's release, on the synchronous face",
    },
    Allowed {
        file: "extra_working_folders_for_one_project/taking_a_copy_the_service_made_ahead_and_making_one/worktree_snapshot_ahead_claim.rs",
        rule: "blocking-sleep",
        why: "the pause between looks at the copy the commit service is making, on the add's own synchronous face; the ceiling ends the wait and no worker of the runtime is held by it",
    },
    Allowed {
        file: "making_and_mounting_a_worktree_clone/making_a_clone_of_a_worktree_with_zfs/add_mount.rs",
        rule: "blocking-sleep",
        why: "the pause between mount-table reads for the handler's mount at the caller's slot, on the synchronous ZFS add route that \
              `run_a_zfs_add` enters; it holds the calling command thread, not a worker of the runtime, `MOUNT_WAIT` bounds it and the mount or \
              a read error ends it. The entry goes when the add path is a task, where an awaited `tokio::time::sleep` ends the pause",
    },
    Allowed {
        file: "the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/add_proof_recovery_slot_cleanup.rs",
        rule: "blocking-sleep",
        why: "the pause between looks for the handler's end of the recovery slot's record after an unmount it served, on the \
              synchronous recovery route that takes the slot's claim before real Git runs; it holds the calling command thread, \
              not a worker of the runtime, `PROVISIONAL_MOUNT_REQUEST_DEADLINE` bounds it and the end of the record or a missing \
              store ends it. The entry goes when the recovery path is a task, where an awaited `tokio::time::sleep` ends the pause",
    },
    Allowed {
        file: "the_background_commit_helper/running_the_steps_of_one_zfs_add_one_after_another/the_mount_request_and_seams_of_a_command_above_an_unmounted_clone.rs",
        rule: "blocking-sleep",
        why: "the pause between looks for the mount of a worktree another command is bringing back, on the same synchronous recovery \
              route before real Git runs; it holds the calling command thread, not a worker of the runtime, and the mount, a removal's \
              plan or the bound of the wait ends it. The entry goes when the recovery path is a task, where an awaited \
              `tokio::time::sleep` ends the pause",
    },
    Allowed {
        file: "making_and_mounting_a_worktree_clone/making_a_clone_of_a_worktree_with_zfs/add_route_plan.rs",
        rule: "blocking-sleep",
        why: "the control-only hold between two of the add's steps, on the synchronous ZFS add route that `run_a_zfs_add` enters; it holds the \
              calling command thread, not a worker of the runtime, `CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP` arms it, the control's release file ends \
              it and `HOLD_BOUND` bounds it. The entry goes when the add path is a task, where an awaited `tokio::time::sleep` ends the pause",
    },
    Allowed {
        file: "relaying_what_git_writes_while_a_typed_command_runs/relaying_gits_error_stream_while_a_typed_network_command_runs/the_retry_of_a_lost_connection.rs",
        rule: "blocking-sleep",
        why: "the wait between two tries of a person's HTTP(S) command, on the command's own thread before the process replacement \
              or settled run finishes; no task awaits it, the shared six-try bound with waits of 1 to 16 seconds ends it, and the \
              entry goes when the forward path is a task, where `tokio::time::sleep` ends the pause",
    },
    Allowed {
        file: "pushing_after_a_commit_and_pushing_by_hand/working_out_what_a_typed_push_would_send/query_retried_after_a_lost_connection.rs",
        rule: "blocking-sleep",
        why: "the wait between two tries of the manual-push probe's remote query, on the synchronous planning thread before the \
              person's push runs; no task awaits it, the same six-try bound ends it, and the entry goes when the probe is a task, \
              where `tokio::time::sleep` ends the pause",
    },
    Allowed {
        file: "the_background_commit_helper/the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives/held_commit_settle_waits_for_locks.rs",
        rule: "blocking-sleep",
        why: "the fallback pause when no inotify watch can be set on the lock folder; where a watch exists the wait blocks on the lock's removal event with that watch, and the entry goes when the fallback can await a timer",
    },
    Allowed {
        file: "merging_without_touching_your_files/making_the_merge_and_putting_it_in_the_checkout/merge_isolation_apply_stops_moved_branch.rs",
        rule: "blocking-sleep",
        why: "the fallback pause when no inotify watch can be set on the lock folder; where a watch exists the wait blocks on the lock's removal event with that watch, and the entry goes when the fallback can await a timer",
    },
];
