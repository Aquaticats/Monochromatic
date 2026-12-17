//! Controls for the ceilings of the waits for a foreign `index.lock`:
//! each wait takes the ceiling derived from its own measurement.
//! Why:
//!  On 2026-11-07 four commits waited 678 to 1,229 s because the landing waited a full unmeasured ten minutes;
//! the merge,
//! the settling
//!  of earlier batches and the index reconciliation after corrections waited the same ten minutes for the same kind of holder.

use super::*;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::{
    LAST_RESORT,
    SETTLE_CEILING,
};
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::STOP_GRACE;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_client_listen_and_ask_to_retire::START_WAIT;

/// The margin every ceiling of this file keeps over its longest measurement.
const MARGIN: u32 = 5;

/// One minute,
/// the unit the ceilings are rounded up to.
const MINUTE: Duration = Duration::from_secs(60);

/// The smallest whole number of minutes that is at least five times `measured`.
fn derived(measured: Duration) -> Duration {
    return whole_minutes_at_least(measured * MARGIN);
}

/// The merge's wait for a foreign holder is five times the longest self-released foreign wait,
/// in whole minutes.
#[test]
fn the_merge_waits_the_measured_ceiling() {
    assert_eq!(
        MERGE_LOCK_CEILING,
        derived(LONGEST_SELF_RELEASED_FOREIGN_LOCK_WAIT)
    );
    let source: &str = include_str!(
        "../../waiting_your_turn_to_change_git_files/looking_at_the_index_lock_another_program_holds_and_waiting_for_it_to_go/index_holder_wait.rs"
    );
    assert!(source.contains("MERGE_LOCK_CEILING"));
}

/// The settling of earlier batches waits five times the longest settle measured,
/// in whole minutes.
#[test]
fn the_settling_of_earlier_batches_waits_the_measured_ceiling() {
    assert_eq!(SETTLE_LOCK_CEILING, derived(LONGEST_SETTLE_WAIT));
    let source: &str = include_str!(
        "../../what_happens_when_you_type_a_command/reading_a_typed_command_and_deciding_what_runs/management_service_settle_earlier_batches.rs"
    );
    assert!(source.contains("SETTLE_LOCK_CEILING"));
}

/// The index reconciliation after corrections waits five times the longest self-released foreign wait,
/// in whole minutes.
#[test]
fn the_index_reconciliation_waits_the_measured_ceiling() {
    assert_eq!(
        RECONCILE_LOCK_CEILING,
        derived(LONGEST_SELF_RELEASED_FOREIGN_LOCK_WAIT)
    );
    let source: &str =
        include_str!("../../the_background_commit_helper/landing_commits/service_land_follow.rs");
    assert!(source.contains("RECONCILE_LOCK_CEILING"));
}

/// Every foreign-lock wait of the wrapper is the one measured whole minute,
/// the landing's and the three that follow it.
#[test]
fn every_foreign_lock_wait_is_the_measured_whole_minute() {
    assert_eq!(
        LANDING_LOCK_CEILING,
        derived(LONGEST_SELF_RELEASED_FOREIGN_LOCK_WAIT)
    );
    assert_eq!(MERGE_LOCK_CEILING, LANDING_LOCK_CEILING);
    assert_eq!(RECONCILE_LOCK_CEILING, LANDING_LOCK_CEILING);
    assert_eq!(SETTLE_LOCK_CEILING, derived(LONGEST_SETTLE_WAIT));
    assert!(MINUTE <= LANDING_LOCK_CEILING);
    assert!(SETTLE_LOCK_CEILING <= LANDING_LOCK_CEILING);
}

/// A commit that moved under its own build is built again until the answer ceiling,
/// not for a count of builds,
/// and the commit path's answer to a moved branch names the ceiling.
/// The answer to a moved branch lives in its own file
/// (`the_commit_command/preparing_a_commit_and_running_the_git_it_needs/service_commit_after_a_moved_branch.rs`),
/// so that the loop in `the_commit_command/running_the_commit_command_and_saying_what_the_service_answered/service_commit.rs` stays under the line limit;
/// that move is d5af173797,
/// which kept every condition and every message as it was.
/// The decision the loop asks is `the_commit_command/preparing_a_commit_and_running_the_git_it_needs/service_commit_rebuild_ceiling.rs` (`0bafaea12d`),
/// so `may_rebuild` is read where it is written.
#[test]
fn a_commit_that_moved_under_its_build_is_rebuilt_until_the_answer_ceiling() {
    assert_eq!(MOVED_BRANCH_REBUILD_CEILING, ANSWER_CEILING);
    let decision: &str = include_str!(
        "../../the_commit_command/preparing_a_commit_and_running_the_git_it_needs/service_commit_rebuild_ceiling.rs"
    );
    assert!(
        decision.contains("MOVED_BRANCH_REBUILD_CEILING"),
        "the rebuilding decision takes this ceiling"
    );
    assert!(
        decision.contains("may_rebuild"),
        "the rebuilding decision reads this ceiling"
    );
    // The decision moved to the moved-branch file, and `service_commit.rs` keeps only the loop that runs it;
    // both are checked, because a count of builds must appear in neither.
    let answered: &str = include_str!(
        "../../the_commit_command/preparing_a_commit_and_running_the_git_it_needs/service_commit_after_a_moved_branch.rs"
    );
    let commit: &str = include_str!(
        "../../the_commit_command/running_the_commit_command_and_saying_what_the_service_answered/service_commit.rs"
    );
    assert!(
        answered.contains("may_rebuild"),
        "the answer to a moved branch takes this ceiling"
    );
    assert!(
        !answered.contains("REBUILD_ATTEMPTS")
            && !commit.contains("REBUILD_ATTEMPTS")
            && !decision.contains("REBUILD_ATTEMPTS"),
        "a count of builds no longer ends a commit"
    );
}

/// The scratch repository's `git commit` is stopped at three times the slowest step record that ended by itself,
/// and never sooner than the floor a rotated log cannot lower,
/// so that an ordinary slow disk does not reach it.
/// Measured on 2026-11-12 over the eight generations the timing log held:
/// 3 x 12,735 ms is 38,205 ms,
/// the floor is 60,000 ms,
/// so the ceiling is the floor.
#[test]
fn the_scratch_commit_step_is_stopped_at_a_floor_or_three_times_the_slowest_step_that_ended() {
    assert_eq!(
        SLOWEST_COMMIT_STEP_THAT_ENDED_BY_ITSELF,
        Duration::from_millis(12_735),
        "the slowest step that landed, of 1,433 steps"
    );
    assert_eq!(SCRATCH_COMMIT_STEP_MARGIN, 3);
    assert_eq!(
        SLOWEST_COMMIT_STEP_THAT_ENDED_BY_ITSELF * SCRATCH_COMMIT_STEP_MARGIN,
        Duration::from_millis(38_205)
    );
    assert_eq!(SCRATCH_COMMIT_STEP_CEILING_FLOOR, Duration::from_secs(60));
    assert_eq!(
        SCRATCH_COMMIT_STEP_CEILING, SCRATCH_COMMIT_STEP_CEILING_FLOOR,
        "the floor holds this population above it, so the ceiling is the floor"
    );
    assert_eq!(
        SCRATCH_COMMIT_STEP_CEILING,
        Duration::from_secs(60),
        "one minute, 4.7 times the slowest step that ended by itself"
    );
    assert!(
        SCRATCH_COMMIT_STEP_CEILING
            >= SLOWEST_COMMIT_STEP_THAT_ENDED_BY_ITSELF * SCRATCH_COMMIT_STEP_MARGIN,
        "the ceiling is the later of the margin over the slowest ordinary step and the floor"
    );
    let source: &str = include_str!(
        "../../the_commit_command/preparing_a_commit_and_running_the_git_it_needs/commit_preparation.rs"
    );
    assert!(
        source.contains("SCRATCH_COMMIT_STEP_CEILING"),
        "the step that runs the scratch commit takes this ceiling"
    );
}

/// What:
///  A step the kernel holds in a disk wait is waited for to a bound far from an ordinary slow shelf,
///  and never sooner than the ceiling the commit ran under.
/// Why:
///   Ending a step that is waiting for the disk fails a commit that would have landed,
///  and on 2026-11-11 two commits failed that way,
///  their steps held for 37,153 and 47,978 ms under a 16,332 ms ceiling.
///  Five minutes is 6.2 times the slower of those two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(stallCeilingOf(ceiling).toBe(max(ceiling, 300_000)))
/// ```
#[test]
fn a_step_the_kernel_holds_is_waited_for_to_a_bound_far_from_an_ordinary_slow_disk() {
    assert_eq!(SCRATCH_COMMIT_STEP_STALL_CEILING, Duration::from_secs(300));
    assert!(
        SCRATCH_COMMIT_STEP_STALL_CEILING > SCRATCH_COMMIT_STEP_CEILING * 4,
        "the bound is far above the ceiling a step is noticed at"
    );
    assert!(
        SCRATCH_COMMIT_STEP_STALL_CEILING > Duration::from_millis(47_978) * 6,
        "the bound is 6 times the longest step the kernel ever held here"
    );
    assert_eq!(
        stall_ceiling_of(Duration::from_secs(1)),
        SCRATCH_COMMIT_STEP_STALL_CEILING,
        "a short ceiling is raised to the bound"
    );
    assert_eq!(
        stall_ceiling_of(Duration::from_secs(600)),
        Duration::from_secs(600),
        "a ceiling a person set above the bound is never lowered"
    );
}

/// What:
///  The wait the standing notice uses is the shipped one unless a positive number of seconds is set,
/// and a setting that means nothing leaves it.
/// Why:
///   A control reads the variable to move the notice past its own bound,
/// and a misspelling must not silence the telling:
/// a setting that is missing,
/// is not a number,
/// is zero or is a sign leaves the shipped wait.
#[test]
fn the_standing_notice_takes_a_positive_setting_and_the_shipped_wait_otherwise() {
    assert_eq!(notice_after_of(Some("30")), Duration::from_secs(30));
    assert_eq!(notice_after_of(Some(" 1 ")), Duration::from_secs(1));
    for meaningless in [
        None,
        Some(""),
        Some("abc"),
        Some("0"),
        Some("-5"),
        Some("1.5"),
    ] {
        assert_eq!(
            notice_after_of(meaningless),
            WAITING_NOTICE_AFTER,
            "{meaningless:?}"
        );
    }
    assert_eq!(notice_after_of(None), WAITING_NOTICE_AFTER);
}

/// What:
///  The whole of the work a shutdown does after the line that says the service ends now
///  fits inside the grace the last-resort alarm leaves it,
///  so the alarm stays the last resort and the service's own signal is what ends it.
/// Why:
///   `LAST_RESORT` is the settle bound and one more grace,
///  and the work after the line is three steps:
///  the line's own write,
///  the removal of the markers the service made ahead,
///  and the line that says which removal was given up.
///  Each of them can wait,
///  and a wait that outlived the grace left the end of the service to the alarm
///  (the release gate of 2026-11-15,
///  `doc/troubleshooting/git-policy-cli-container-gate-on-a-zfs-host.md`,
///  "Cause P").
///  The sweep's ceiling is a quarter of the grace,
///  and the two writes are the ceiling every line of this service already has,
///  so the raise of the signal keeps three quarters of the grace whatever those steps do.
///  The shutdown's file is read for the three calls,
///  so a step that is added there without a bound is a finding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(WARNING_WRITE_CEILING + SWEEP_CEILING + WARNING_WRITE_CEILING).toBeLessThanOrEqual(STOP_GRACE)
/// ```
#[test]
fn the_work_a_shutdown_does_after_its_line_fits_inside_the_grace_the_alarm_leaves() {
    assert_eq!(
        SWEEP_CEILING * 4,
        STOP_GRACE,
        "a quarter of the grace the last-resort alarm leaves after the settle bound"
    );
    let after_the_line: Duration = WARNING_WRITE_CEILING + SWEEP_CEILING + WARNING_WRITE_CEILING;
    assert!(
        after_the_line <= STOP_GRACE,
        "every bounded step after the line fits in the grace: {after_the_line:?} of {STOP_GRACE:?}"
    );
    assert!(
        SETTLE_CEILING + after_the_line < LAST_RESORT,
        "the work after the line ends before the last resort does: {after_the_line:?} of {:?}",
        LAST_RESORT - SETTLE_CEILING
    );
    let shutdown: &str = include_str!(
        "../../the_background_commit_helper/what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends/service_server_shutdown_after_a_stop.rs"
    );
    assert!(
        shutdown.contains("sweep.ask(SWEEP_CEILING).await"),
        "the shutdown asks for the sweep within this bound, as a future of the runtime"
    );
    assert!(
        shutdown.contains("start_the_sweep_at_the_stop()"),
        "and the thread it asks is started at the stop, before the settle bound"
    );
    assert!(
        shutdown.contains("work_within(\n            WARNING_WRITE_CEILING,\n"),
        "and every line it writes is waited for no longer than the warnings' own bound"
    );
}

/// The variable the control of the standing notice sets is the one the client reads.
#[test]
fn the_standing_notice_variable_is_the_one_the_client_reads() {
    assert_eq!(WAITING_NOTICE_VARIABLE, "CLI_GIT_STANDING_NOTICE_SECONDS");
    let source: &str = include_str!(
        "../../asking_the_commit_service_to_save_a_commit/what_one_commit_is_made_of_and_the_record_of_its_attempt/service_commit_input_notes_and_embedded_commit.rs"
    );
    assert!(
        source.contains(
            "waiting_notice_after: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::waiting_notice_after()"
        ),
        "the client's setting is read where the config is made"
    );
}

/// What:
///  A command that only has to tell the service about work whose record it already wrote waits the hand-over's greeting
///  bound,
/// and a command whose own next step depends on the answer keeps the longer start wait.
/// Why:
///   `git worktree remove` took 11.4 s and `git worktree add` 11 to 17 s with a service that answered nothing,
/// though the record was already durable in both cases and 0.13 s and 0.5 s with a service that answered;
/// a wake that keeps the commit's start wait pays it for an answer it does not need
/// (`~/.claude/../sonnet-audits/integration-tip-never-stuck/report.md`,
/// finding 4 of the after-alpha.9 audit).
/// The control reads the sources,
/// because the bound is chosen where the config is made,
/// and a later change back to the commit's wait would meet nothing else.
#[test]
fn a_hand_over_waits_the_greeting_bound_and_never_the_commits_start_wait() {
    assert!(
        HAND_OVER_GREETING_WAIT < START_WAIT,
        "{HAND_OVER_GREETING_WAIT:?} must be shorter than {START_WAIT:?}"
    );
    let stating: [(&str, &str); 6] = [
        (
            "../extra_working_folders_for_one_project/the_trash_a_worktree_removal_sets_aside/worktree_trash_hand_over.rs",
            include_str!(
                "../../extra_working_folders_for_one_project/the_trash_a_worktree_removal_sets_aside/worktree_trash_hand_over.rs"
            ),
        ),
        (
            "../extra_working_folders_for_one_project/removing_a_linked_worktree/worktree_remove_hand_over_queue_and_wake.rs",
            include_str!(
                "../../extra_working_folders_for_one_project/removing_a_linked_worktree/worktree_remove_hand_over_queue_and_wake.rs"
            ),
        ),
        (
            "../the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/package_repair_relink_hand_over_on_the_runtime.rs",
            include_str!(
                "../../the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/package_repair_relink_hand_over_on_the_runtime.rs"
            ),
        ),
        (
            "../the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/package_repair_prewarm.rs",
            include_str!(
                "../../the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/package_repair_prewarm.rs"
            ),
        ),
        (
            "../asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/held_push_release_wakes_the_service.rs",
            include_str!(
                "../../asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/held_push_release_wakes_the_service.rs"
            ),
        ),
        (
            "../pushing_after_a_commit_and_pushing_by_hand/pushing_what_the_commit_service_saved/handing_a_push_to_the_commit_service.rs",
            include_str!(
                "../../pushing_after_a_commit_and_pushing_by_hand/pushing_what_the_commit_service_saved/handing_a_push_to_the_commit_service.rs"
            ),
        ),
    ];
    for (path, source) in stating {
        assert!(
            source.contains("start_wait: HAND_OVER_GREETING_WAIT"),
            "{path} hands its record over with the hand-over's bound"
        );
        assert!(
            !source.contains("start_wait: START_WAIT"),
            "{path} does not pay the commit's start wait for a record it already wrote"
        );
        assert!(
            !source.contains("start_ceiling: START_CEILING"),
            "{path} does not pay the commit's start ceiling either"
        );
        assert!(
            !source.contains("start_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::START_CEILING"),
            "{path} does not pay the commit's start ceiling either"
        );
    }
    // The commit's own after-landing wake is one of these too: the service that answered the commit is running.
    let aftermath: &str = include_str!(
        "../../the_background_commit_helper/the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives/service_landed_aftermath.rs"
    );
    assert!(
        aftermath.contains("start_wait: HAND_OVER_GREETING_WAIT"),
        "the after-landing wake waits the hand-over's bound"
    );
    // The commit's own request keeps the wait its start needs.
    let commit: &str = include_str!(
        "../../asking_the_commit_service_to_save_a_commit/what_one_commit_is_made_of_and_the_record_of_its_attempt/service_commit_input_notes_and_embedded_commit.rs"
    );
    assert!(
        commit.contains("start_wait: START_WAIT"),
        "a commit's own request keeps the start wait"
    );
    assert!(
        commit.contains("start_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::START_CEILING"),
        "and the start ceiling"
    );
}

/// What:
///  A unit the manager reports as running is waited for the whole start ceiling,
///  and the client asks the manager for no restart when nothing greets.
/// Why:
///   A greeting three seconds late was read as a service stopped inside its own process on 2026-11-12,
/// and the restart and reload that followed ended a desktop session that had nothing to do with the commit
///  (`doc/troubleshooting/plasma-session-ended-after-service-manager-timeouts.md`).
/// The silence
///  that is not evidence of a stopped service is no bound at all,
///  and this round cut the manager's restart,
///  so nothing here asks for one.
#[test]
fn a_running_unit_that_greets_nothing_ends_at_the_start_ceiling_without_a_restart() {
    // The wait itself lives in the file the reaching calls, so the control reads that file.
    let reach: &str = include_str!(
        "../../asking_the_commit_service_to_save_a_commit/sending_a_commit_request_to_the_service_and_starting_it/service_client_reach_service_the_waits_own_steps.rs"
    );
    assert!(
        !reach.contains("watch.restart"),
        "the client asks the manager for no restart"
    );
    assert!(
        reach.contains("started.elapsed() >= config.start_ceiling"),
        "and the start ceiling is what ends the wait for a greeting"
    );
    assert!(
        !reach.contains("SERVICE_GREETING_SILENCE"),
        "nothing shorter than the start ceiling may stand in for it"
    );
    assert!(
        !reach.contains("Reload") && !reach.contains("reload"),
        "and nothing here asks the manager to read every unit it holds"
    );
}

/// What:
///  A repair tool is announced before either of the two bounds that end it,
/// and long after a tool that works quickly has finished.
/// Why:
///   The quiet window is the owner's choice of 2026-11-04 and stays 600 s;
/// the notice says what runs and what ends it,
///  and it must come early enough that a person watching an add is not left without a word for ten minutes.
#[test]
fn a_repair_tool_is_announced_well_before_its_bounds_end_it() {
    assert_eq!(REPAIR_TOOL_NOTICE_AFTER, Duration::from_secs(2));
    assert!(
        REPAIR_TOOL_NOTICE_AFTER < monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::REPAIR_TOOL_CEILING,
        "the notice comes long before the ceiling"
    );
    let request: &str = include_str!(
        "../../../../../fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_request.rs"
    );
    assert!(
        request.contains("const TOOL_QUIET_WINDOW: Duration = Duration::from_secs(600);"),
        "the owner's quiet window is still 600 s and this change leaves it alone"
    );
    let command: &str = include_str!(
        "../../../../../fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_command.rs"
    );
    assert!(
        command.contains("REPAIR_TOOL_NOTICE_AFTER"),
        "the run of every repair tool is what waits"
    );
}

/// What:
///  Every add takes its own snapshot and claims no copy the service made ahead,
/// so no ceiling bounds a wait an add no longer makes.
/// Why:
///   The copy a service made ahead of an add was open to the owner's veto,
/// and when he was asked on 2026-11-11 to keep it or to take a fresh snapshot on every add he answered
/// "Fresh snapshot every add".
/// A ceiling that stayed here would bound a wait no code makes,
/// which is what this control reported at the alpha.11 gate:
/// it asserted that the snapshot rung names the ceiling,
/// and the rung no longer takes one.
#[test]
fn an_add_takes_its_own_snapshot_and_waits_for_none_made_ahead() {
    let finish: &str = include_str!(
        "../../extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_ladder_finish.rs"
    );
    let snapshot: &str = include_str!(
        "../../extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_ladder_finish_snapshot.rs"
    );
    assert!(
        snapshot.contains("take_snapshot("),
        "the snapshot rung takes the add's own snapshot"
    );
    assert!(
        !finish.contains("look_for_a_snapshot_ahead")
            && !snapshot.contains("look_for_a_snapshot_ahead"),
        "the add claims no copy the service made ahead"
    );
    assert!(
        !finish.contains("SNAPSHOT_AHEAD_CEILING") && !snapshot.contains("SNAPSHOT_AHEAD_CEILING"),
        "nothing bounds a wait the add does not make"
    );
    let ceilings: &str = include_str!("longest_waits.rs");
    assert!(
        !ceilings.contains("SNAPSHOT_AHEAD_CEILING"),
        "no ceiling of an add's wait for a copy made ahead is left to bound nothing"
    );
}

/// What:
///  The write that says what a repair tool waits for is bounded,
///  and the repair's run takes that bound.
/// Why:
///   That line is written by the loop that reads the quiet window and the ceiling,
/// and a stream whose reader stopped draining waits in the kernel:
/// an unbounded write there held the loop,
/// so neither bound fired and the tool the repair owns was never stopped.
/// The bound is the commit warning's,
/// because it is the same kind of line at the same measured pace.
#[test]
fn the_notice_of_a_repair_tool_gives_up_its_stream_at_the_warnings_bound() {
    assert_eq!(
        REPAIR_NOTICE_WRITE_CEILING, WARNING_WRITE_CEILING,
        "one measured pace of a line to a stream serves both"
    );
    // The words of a run's notice are the file that builds them, since the run was split by role.
    let words: &str = include_str!(
        "../../../../../fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_command_words.rs"
    );
    // The call is read without the blanks rustfmt places when it puts each argument on a line of its own.
    let code: String = words.split_whitespace().collect();
    assert!(
        code.contains("write_within(limits.notice_write_ceiling,ThePersonsStandardError"),
        "the repair's notice is written within the bound its caller hands it, through a stream of the library's own that holds no lock"
    );
    // That bound is this file's, handed on where the program builds a repair's request.
    let request: &str = include_str!(
        "../../the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/package_repair_prewarm_job.rs"
    );
    assert!(
        request.contains("notice_write_ceiling: REPAIR_NOTICE_WRITE_CEILING"),
        "the request the program builds carries this bound"
    );
}

/// The start of one repair tool is bounded by the wait a client grants a service's own start:
/// both are one program's start on this host,
/// and the repair's run takes that bound from this file.
/// A start that does not answer waits for ever otherwise,
/// because the quiet window,
/// the ceiling and the notice are read from a clock the run reaches only after the start.
#[test]
fn a_repair_tool_start_is_bounded_by_the_service_start_wait() {
    assert_eq!(REPAIR_TOOL_START_CEILING, START_CEILING);
    // The run reads the bound its caller hands it, which is one way to give it.
    let run: &str = include_str!(
        "../../../../../fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_command.rs"
    );
    assert!(
        run.contains("start_within(limits.start, starting)"),
        "the repair's run takes the start bound from the limits its caller hands it"
    );
    // That bound is this file's, handed on where the program builds a repair's request.
    let request: &str = include_str!(
        "../../the_background_commit_helper/repairs_the_service_runs_for_a_new_worktree/package_repair_prewarm_job.rs"
    );
    assert!(
        request.contains("start_ceiling: REPAIR_TOOL_START_CEILING"),
        "the request the program builds carries this bound"
    );
    let start: &str = include_str!(
        "../../../../../fix-packages-after-copying-a-folder/core-rust/src/repairing_installed_packages/package_repair_start.rs"
    );
    assert!(
        start.contains("async fn start_within("),
        "the start of a tool is the bounded one"
    );
}
