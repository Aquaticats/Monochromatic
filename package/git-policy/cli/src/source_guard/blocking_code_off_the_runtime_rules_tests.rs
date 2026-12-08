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
//!  which turns a bounded
//!  wait into a stall (`doc/planning/git-policy-cli-full-tokio.md`,
//! "The place a worker was held,
//! measured").

/// Where a rule reads.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum Place {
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
pub(super) struct Rule {
    /// The name an `ALLOWED` entry gives.
    pub(super) id: &'static str,
    /// Why the work may not run where the rule reads.
    pub(super) reason: &'static str,
    /// Where the rule reads.
    pub(super) place: Place,
    /// Whether a source line holds the forbidden work;
    /// the second text is the line with the next one joined,
    /// for a call split over two lines.
    pub(super) matches: fn(&str, &str) -> bool,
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

/// The forbidden work.
pub(super) const RULES: &[Rule] = &[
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
pub(super) struct Allowed {
    /// The file's path relative to `src`,
    /// `/`-separated (`start_retry.rs`,
    /// or `push/start_retry.rs` for a nested one);
    /// a file name alone
    ///  excuses nothing in a subdirectory.
    pub(super) file: &'static str,
    /// The rule that file is excused from.
    pub(super) rule: &'static str,
    /// Why the work is right where it is,
    /// and what removes the entry.
    pub(super) why: &'static str,
}

/// The exceptions.
/// Remove an entry when its code goes;
/// the test fails on an entry that matches nothing.
pub(super) const ALLOWED: &[Allowed] = &[
    // The threads of a step the move has not converted yet.
    Allowed {
        file: "commit/native_commit_waiting_notice.rs",
        rule: "thread-start",
        why: "the waiting notice writes from a thread of its own until the commit ends; the notice's own task replaces it when the commit path is a task",
    },
    Allowed {
        file: "parallel_work_within_a_budget/running_independent_jobs_side_by_side/the_build_of_the_process_runtime.rs",
        rule: "thread-start",
        why: "the bounded build of the multi-thread runtime on a helper thread, which the plan's open choice 9 requires so a refused build cannot hang the process",
    },
    Allowed {
        file: "parallel_work_within_a_budget/running_independent_jobs_side_by_side/the_build_of_the_process_runtime.rs",
        rule: "blocking-sleep",
        why: "the fault injector's pause on that same helper thread, which runs before any runtime exists, so `tokio::time::sleep` \
              cannot end it; the entry goes when the injector does",
    },
    Allowed {
        file: "parallel_work_within_a_budget/running_independent_jobs_side_by_side/lazy_runtime.rs",
        rule: "blocking-sleep",
        why: "`await_a_worker_within` waits for a build on the service's own start thread because a task cannot run before that \
              build arrives; `tokio::time::sleep` needs a runtime, so it is not a wait the runtime can end, and the entry goes \
              when that start is a task that awaits the build",
    },
    Allowed {
        file: "commit/commit_objects_pack.rs",
        rule: "thread-start",
        why: "the deflates of one commit's staged blobs, which share nothing and run on as many threads as the machine \
              reports; a job of the blocking pool replaces them when the commit path is a task",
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
        file: "parallel_work_within_a_budget/running_independent_jobs_side_by_side/starting_a_job_on_a_helper_thread.rs",
        rule: "thread-start",
        why: "the helper that starts a thread and runs the work in turn where no thread can start; this is the one thread the runtime step replaces last",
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
        file: "parallel_work_within_a_budget/running_independent_jobs_side_by_side/side_by_side_threads.rs",
        rule: "thread-start",
        why: "the scoped runner of the blocking rounds; the runtime's runner replaces it with the last converted call site",
    },
    Allowed {
        file: "parallel_work_within_a_budget/running_independent_jobs_side_by_side/work_awaited_within_a_ceiling.rs",
        rule: "thread-start",
        why: "a call that can wait in the kernel with no end, on a thread awaited under a ceiling",
    },
    Allowed {
        file: "the_background_commit_helper/landing_commits/service_scratch_renewal.rs",
        rule: "thread-start",
        why: "the renewal of a scratch claim on its own thread while the landing proceeds",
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
        file: "markdown/markdown_linter_guard.rs",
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
        file: "worktree_clone_removal_proof_and_plan/removal_head_destroy.rs",
        rule: "blocking-sleep",
        why: "the pause between two asks of a destroy a mount's last release may still refuse, which a command runs on its own \
              thread outside any runtime task: the removal's order is a synchronous step, so the pause holds no task that would \
              end its wait, and `git worktree remove` awaits nothing while it runs. `tokio::time::sleep` replaces it when the \
              removal's order is polled as a task, where the paused thread would be a worker",
    },
    Allowed {
        file: "starting_and_watching_programs/watching_a_started_program_until_it_stops_making_progress/stuck_children_reaped_when_the_kernel_lets_go.rs",
        rule: "thread-start",
        why: "the one reaper of a child the kernel has not released, whether its starter still holds a `Child` or only the number a \
              raw fork left, whose wait may never end: no job of the blocking pool can carry it, because the pool's threads are \
              bounded and such a job never returns. The child outlives the command that started it, so nothing of the pool \
              replaces the thread",
    },
    Allowed {
        file: "starting_and_watching_programs/watching_a_started_program_until_it_stops_making_progress/is_a_thread_at_work.rs",
        rule: "thread-start",
        why: "the sampler of a thread's own signs of work, whose /proc reads are what the quiet window is judged on",
    },
    Allowed {
        file: "push/child_watch_one_shot_run.rs",
        rule: "thread-start",
        why: "a step left running is watched by a thread of its own",
    },
    Allowed {
        file: "push/manual_push_update_and_query_limits.rs",
        rule: "thread-start",
        why: "the thread that feeds a batch query the request list of a push range",
    },
    Allowed {
        file: "repository_link_check/repository_link_check_walk.rs",
        rule: "thread-start",
        why: "the walk of the link check on its own thread, awaited under a ceiling",
    },
    Allowed {
        file: "standards_review/standards_review_run.rs",
        rule: "thread-start",
        why: "the review's contained thread, the one place the review's process-wide state is held",
    },
    Allowed {
        file: "lock/index_lock_holders.rs",
        rule: "unretried-start",
        why: "the macOS `lsof` scan and the Windows Restart Manager scan only; the owner's \"Ignore Win and mac until I say so.\" keeps them unconverted",
    },
    Allowed {
        file: "starting_and_watching_programs/which_programs_are_running_and_since_when/when_a_process_started.rs",
        rule: "unretried-start",
        why: "the macOS `ps` start and the Windows `powershell.exe` start only; the owner's \"Ignore Win and mac until I say so.\" keeps them unconverted",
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
        file: "invocation/forwarding.rs",
        rule: "blocking-sleep",
        why: "the forwarded command's bounded look at its child; that path builds no runtime and adds nothing to a forwarded Git call",
    },
    Allowed {
        file: "invocation/management_service_stop.rs",
        rule: "blocking-sleep",
        why: "the pause between two looks at whether a commit service's address is free, in the planning of the management \
              word: it runs on the thread that entered the word, before anything is printed, and no task of this program \
              awaits it, so a `tokio::time::sleep` here would need a runtime this call never builds. The wait ends at \
              `STOP_BOUND` (`START_WAIT`, 10 s) and at nothing later, which the control \
              `a_service_that_greets_and_does_not_leave_is_ended_by_the_note_that_names_it` shows by ending inside it. The \
              entry goes when the management words are tasks that await their waits",
    },
    Allowed {
        file: "the_commit_command/service_commit_looking_for_what_landed.rs",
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
        file: "lock/index_holder_wait.rs",
        rule: "blocking-sleep",
        why: "the wait for a holder of index.lock, which the inotify watch replaces",
    },
    Allowed {
        file: "merging_without_touching_your_files/merge_isolation_open_merge.rs",
        rule: "blocking-sleep",
        why: "the wait for the merge another command left open in this checkout: the inotify watch on the Git directory \
              replaces it, and this pause is the fallback where no watch can be set, as the index lock's own wait keeps its \
              pause for the same reason",
    },
    Allowed {
        file: "lock/abandoned_lock_proving.rs",
        rule: "blocking-sleep",
        why: "the pause between asks for the removal's own exclusive `flock` of the lock file, which keeps two commands from removing one stale lock, bounded by `REMOVAL_CLAIM_WAIT` (2 s) and ended at once when the claim is the caller's. No `async fn` encloses it: the removal runs on the service's landing thread and on a command's own thread, so it pauses a thread no runtime owns, and the kernel's `flock` has no timeout on Linux, so a retried ask is what bounds it. The entry goes when the removal is a task, where `tokio::time::sleep` ends the pause",
    },
    Allowed {
        file: "starting_and_watching_programs/starting_programs_catching_signals_and_keeping_their_output/child_awaited_through_a_pidfd.rs",
        rule: "blocking-sleep",
        why: "the pause of the pidfd look loop, for the caller that has no runtime",
    },
    Allowed {
        file: "starting_and_watching_programs/starting_programs_catching_signals_and_keeping_their_output/child_waited_for_within_a_ceiling.rs",
        rule: "blocking-sleep",
        why: "the pause between looks at a child on the synchronous face",
    },
    Allowed {
        file: "starting_and_watching_programs/watching_a_started_program_until_it_stops_making_progress/is_a_thread_at_work.rs",
        rule: "blocking-sleep",
        why: "the sampler's own pause between its /proc reads",
    },
    Allowed {
        file: "push/push_tracking_ref_repair.rs",
        rule: "blocking-sleep",
        why: "the same pause between attempts at a reference lock, on the push a command outside the runtime makes; the \
              service's push takes its awaited twin `bring_up_to_date_awaiting`, which pauses on the runtime's clock, and \
              the entry goes when the synchronous face's last caller is converted",
    },
    Allowed {
        file: "push/bounded_query_input.rs",
        rule: "blocking-sleep",
        why: "the pause between feeds of a query's standard input",
    },
    Allowed {
        file: "push/start_retry.rs",
        rule: "blocking-sleep",
        why: "the one pause the plan keeps: the start retry of the forwarded command, which builds no runtime",
    },
    Allowed {
        file: "fix_packages_after_copying_a_folder/repairing_installed_packages/package_repair_start.rs",
        rule: "blocking-sleep",
        why: "the hold a control sets between a child that has reported itself and the job that started it, which is the interval \
              the audit of 0.6.1-alpha.12 forced. Release code never takes it (`HOLD_AFTER_THE_START` holds no value outside a \
              build for tests), and it runs inside the closure handed to `run_blocking_job`, so it pauses a thread of the blocking \
              pool and no worker of the runtime: the control \
              `a_child_handed_over_after_the_bound_is_stopped_collected_and_never_promised_unrun` answers at its 50 ms bound while \
              the job holds 250 ms. The entry goes with the control that sets that hold",
    },
    Allowed {
        file: "the_background_commit_helper/the_service_program/service_is_gone_after_a_stop.rs",
        rule: "blocking-sleep",
        why: "the pause between looks at a stopped service's end, on the synchronous sweep and removal commands, which build no runtime",
    },
    Allowed {
        file: "waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/fault_points_the_service_can_be_told_to_hit.rs",
        rule: "blocking-sleep",
        why: "the test-only stall holds the removal's own thread, which `subvolume_delete_awaiting` starts with no runtime in it, so `tokio::time::sleep` cannot end it; nothing outside a build with `test-only-switches` reaches it, and the entry goes with the stall",
    },
    Allowed {
        file: "asking_the_commit_service_to_save_a_commit/service_client_send_and_wait.rs",
        rule: "blocking-sleep",
        why: "the client's pause between connects, on the synchronous commit command",
    },
    Allowed {
        file: "asking_the_commit_service_to_save_a_commit/service_client_reach_service.rs",
        rule: "blocking-sleep",
        why: "the client's pause before it asks the unit manager for the service",
    },
    Allowed {
        file: "asking_the_commit_service_to_save_a_commit/service_client_reach_service_the_waits_own_steps.rs",
        rule: "blocking-sleep",
        why: "the same pause of the client, in the file the wait it takes it in lives in",
    },
    Allowed {
        file: "the_background_commit_helper/the_service_program/service_server_start_greeting.rs",
        rule: "blocking-sleep",
        why: "the pause between two looks for a start's greeting, and the pause between the two starts one command makes, on the \
              synchronous commit command's own thread: the start runs where `provision` ran, before the submit, and no task \
              awaits it, so a `tokio::time::sleep` here would pause a worker of a runtime this call never builds. The whole wait \
              ends at the caller's bound (`START_WAIT`, 10 s, or the hand-over's 2 s) and at nothing later, which the control \
              `a_start_that_cannot_greet_names_its_log_within_its_bound` shows. The entry goes when the commit's start is a task \
              that awaits the greeting",
    },
    Allowed {
        file: "the_commit_command/service_commit_starts_the_server.rs",
        rule: "blocking-sleep",
        why: "the pause between looks at whether a service this command ended has stopped taking connections, on the \
              synchronous commit command's own thread beside the client's own pause: the replacement runs where `provision` \
              ran, before the submit, and no task awaits it, so a `tokio::time::sleep` here would pause a worker of a runtime \
              this call never builds. The wait ends at the caller's bound (`START_WAIT`, 10 s) and at nothing later, and the \
              control `a_commit_whose_service_stopped_is_served_by_a_fresh_one` shows the whole replacement ends inside it. \
              The entry goes when the commit's start is a task that awaits the address's freedom",
    },
    Allowed {
        file: "the_background_commit_helper/the_service_program/service_server_start_through_the_manager.rs",
        rule: "thread-start",
        why: "the ending and reaping of a probe child the bound overtook, on a thread of its own so a child inside an \
              uninterruptible call cannot hold the command; a job of the blocking pool replaces it when the commit's start is a \
              task",
    },
    Allowed {
        file: "the_background_commit_helper/the_service_program/service_server_earlier_release_units_the_stop.rs",
        rule: "thread-start",
        why: "the ending and reaping of a manager's client the bound overtook, on a thread of its own so a client inside an \
              uninterruptible call cannot hold the commit, exactly as the probe's child is ended beside it; a job of the \
              blocking pool replaces it when the commit's start is a task",
    },
    Allowed {
        file: "the_background_commit_helper/the_service_program/service_server_earlier_release_units_the_stop.rs",
        rule: "blocking-sleep",
        why: "the pause between two looks at the manager's client, on the synchronous start's own thread: nothing awaits the \
              start, and the whole stop ends at `PROBE_WAIT` (2 s), which the control \
              `a_stop_ask_whose_client_cannot_be_reaped_answers_within_its_bound` shows. The entry goes when the commit's start \
              is a task that awaits the stop",
    },
    Allowed {
        file: "the_background_commit_helper/the_service_program/service_server_start_through_the_manager.rs",
        rule: "blocking-sleep",
        why: "the pause between two looks at the probe child, on the synchronous commit command's own thread: the start runs \
              where `provision` ran, no task awaits it, and the whole wait ends at `PROBE_WAIT` (2 s), which the control \
              `a_probe_that_does_not_answer_in_time_is_no_manager` shows. The entry goes when the commit's start is a task that \
              awaits the probe",
    },
    Allowed {
        file: "the_background_commit_helper/the_service_program/service_server_start_spawns_a_detached_process.rs",
        rule: "blocking-sleep",
        why: "the pause between looks at the middle process, which forks and exits in a few system calls, and the pause of the \
              bounded read of the number it wrote, both on the synchronous commit command's own thread and both bounded by \
              `MIDDLE_PROCESS_WAIT` (2 s). `fork` is not a wait the runtime can end: nothing awaits the child, so the pause is \
              the caller's own and ends at its bound. The entry goes when the start is a task, where the middle process is \
              awaited",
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
        file: "the_background_commit_helper/the_service_program/service_sweep_of_the_markers_at_the_stop.rs",
        rule: "thread-start",
        why: "the removal of the markers the service made ahead, on a thread the stop starts before its settle bound and asks \
              afterwards within `SWEEP_CEILING`. The thread must exist before the grace the last-resort alarm leaves, because a \
              start inside that grace is one more step after the service's own line that no ceiling of the shutdown bounds, \
              and it waits on one message and ends with the process; no job of the blocking pool can be started earlier than \
              the ask either, which is the wait this exists to keep out of the grace. The entry goes when the sweep is a step \
              the shutdown can await under a ceiling from where the stop is told",
    },
    Allowed {
        file: "the_background_commit_helper/the_service_program/service_warm_request_control_window.rs",
        rule: "blocking-sleep",
        why: "the pause between looks for a control's release file while the warm request's look at the processes is parked, and only the control variable `PARK_VARIABLE` (`CLI_GIT_TEST_ONLY_WARM_SCAN_PARK`) arms it: a request without it passes at once. The pause runs inside the job `work_within` wraps, not on a worker of the runtime, and it ends at the control's release file or at `CONTROL_PARK_CEILING` (60 s), so a control that ended leaves no thread parked. The entry goes when the park is replaced by a signal the control sends rather than a file the request polls",
    },
    Allowed {
        file: "waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/phase_markers_for_crash_tests.rs",
        rule: "blocking-sleep",
        why: "the pause between looks at a phase's release, on the synchronous face",
    },
    Allowed {
        file: "extra_working_folders_for_one_project/the_snapshots_a_removal_takes_before_it_goes/worktree_snapshot_ahead_claim.rs",
        rule: "blocking-sleep",
        why: "the pause between looks at the copy the commit service is making, on the add's own synchronous face; the ceiling ends the wait and no worker of the runtime is held by it",
    },
    Allowed {
        file: "worktree_clone_add_route/add_mount.rs",
        rule: "blocking-sleep",
        why: "the pause between mount-table reads for the handler's mount at the caller's slot, on the synchronous ZFS add route that \
              `run_a_zfs_add` enters; it holds the calling command thread, not a worker of the runtime, `MOUNT_WAIT` bounds it and the mount or \
              a read error ends it. The entry goes when the add path is a task, where an awaited `tokio::time::sleep` ends the pause",
    },
    Allowed {
        file: "worktree_clone_add_route/add_route_plan.rs",
        rule: "blocking-sleep",
        why: "the control-only hold between two of the add's steps, on the synchronous ZFS add route that `run_a_zfs_add` enters; it holds the \
              calling command thread, not a worker of the runtime, `CLI_GIT_TEST_ONLY_ZFS_ADD_HOLD_STEP` arms it, the control's release file ends \
              it and `HOLD_BOUND` bounds it. The entry goes when the add path is a task, where an awaited `tokio::time::sleep` ends the pause",
    },
];
