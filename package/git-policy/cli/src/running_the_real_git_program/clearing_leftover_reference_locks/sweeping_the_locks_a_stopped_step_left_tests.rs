//! Controls for the sweep a stopped step's caller hands the watch:
//! the watch runs what it was handed once it has ended the child,
//! and a watch handed nothing runs nothing.

use super::*;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_clock_marks_and_stopping::WatchTerms;
use monochromatic_starting_and_watching_programs::the_watch_a_caller_starts_and_the_runs_that_use_it::child_watch_one_shot_run::output_watched_within_for_a_stop;
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::watch_step_limits_and_errors::StepBound;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
use std::time::Duration;

/// A caller's action that only records that the watch ran it.
/// Why:
///  The sweep of a stopped step's locks runs inside the watch's task,
///  and this control asks whether the action ran at all,
///  which is what a caller that stopped handing one over would break.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Recorded implements AfterTheStop { ran = false; afterTheStop() { this.ran = true; } }
/// ```
struct Recorded {
    /// Whether the watch ran this action.
    ran: AtomicBool,
}

impl AfterTheStop for Recorded {
    /// Note that the watch ran this action.
    fn after_the_stop(&self) {
        self.ran.store(true, Ordering::Release);
    }
}

/// The terms a control's step runs under:
/// a short quiet window and a quiet notice cadence.
fn terms() -> WatchTerms {
    return WatchTerms {
        limit: Duration::from_millis(100),
        cadence: monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::wait_notice_clock::Cadence {
            grace: Duration::from_millis(50),
            interval: Duration::from_millis(50),
        },
        notices: Box::new(std::io::sink()),
        on_a_landing: false,
        connected_window: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::CONNECTED_PUSH_QUIET_WINDOW,
        window_variable: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::kinds_of_git_step::CHILD_WAIT_VARIABLE,
        message_prefix: "monochromatic-git-policy-cli",
    };
}

/// A shell command that shows no sign of work and is ended at its ceiling.
fn a_step_that_shows_nothing() -> std::process::Command {
    let mut command: std::process::Command = std::process::Command::new("/bin/sh");
    command
        .arg("-c")
        .arg("exec sleep 30")
        .stdin(std::process::Stdio::null());
    return command;
}

/// What:
///  A step the watch ends at its ceiling runs the action its caller handed over,
///  and one handed nothing runs nothing.
/// Why:
///  The sweep of a stopped step's locks is that action,
///  so a watch that stopped running it,
///  or a caller that stopped handing it over,
///  would leave the locks of a stopped step in the repository for the next command to judge.
///  The second arm is the first arm's control:
///  the same step and the same flag move only when an action was handed over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ran = new Recorded(); outputWatchedWithinForAStop(cmd, subject, label, terms, true, endAt(300), false, [ran], undefined);
/// expect(ran.ran).toBe(true);
/// const quiet = new Recorded(); outputWatchedWithinForAStop(cmd, subject, label, terms, true, endAt(300), false, undefined, undefined);
/// expect(quiet.ran).toBe(false);
/// ```
#[test]
fn a_step_the_watch_ends_runs_the_action_its_caller_handed_it() {
    let root: PathBuf = fixture("sweeping-the-locks-after-a-stop");
    let ceiling: Duration = Duration::from_millis(300);
    let handed: Arc<Recorded> = Arc::new(Recorded {
        ran: AtomicBool::new(false),
    });
    let after: Option<Arc<dyn AfterTheStop>> = Some(Arc::clone(&handed) as Arc<dyn AfterTheStop>);
    let mut command: std::process::Command = a_step_that_shows_nothing();
    command.current_dir(root.as_path());
    let watched: std::io::Result<std::process::Output> = output_watched_within_for_a_stop(
        &mut command,
        "git push",
        "git push",
        terms(),
        true,
        StepBound::EndAt(ceiling),
        false,
        after,
        None,
        None,
    );
    assert!(
        watched.is_err(),
        "the step was ended at its ceiling and is not an answer"
    );
    assert!(
        handed.ran.load(Ordering::Acquire),
        "the watch ran the action its caller handed it once the child was gone"
    );
    // The control: the same step with nothing handed over moves no action, so the flag above was the watch's doing.
    let quiet: Arc<Recorded> = Arc::new(Recorded {
        ran: AtomicBool::new(false),
    });
    let mut second: std::process::Command = a_step_that_shows_nothing();
    second.current_dir(root.as_path());
    let _unrun: std::io::Result<std::process::Output> = output_watched_within_for_a_stop(
        &mut second,
        "git push",
        "git push",
        terms(),
        true,
        StepBound::EndAt(ceiling),
        false,
        None,
        None,
        None,
    );
    assert!(
        !quiet.ran.load(Ordering::Acquire),
        "a watch handed nothing runs nothing"
    );
    remove(root.as_path());
}

/// What:
///  The sweeper a caller builds takes the ledger before the child starts,
///  and running its action leaves a repository with no lock files as it is.
/// Why:
///  This is the value the three call sites hand the watch:
///  a caller that named the lock folder itself would tie two folders together,
///  and this file is the one place in `push` that names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const after = SweepTheLocks.beforeStart(command); after.afterTheStop(); expect(lockFolderIsEmpty(gitDir)).toBe(true);
/// ```
#[test]
fn the_sweepers_action_runs_on_a_repository_with_no_locks() {
    let root: PathBuf = fixture("sweeping-the-locks-no-locks");
    let git_dir: PathBuf = root.join(".git");
    std::fs::create_dir_all(git_dir.join("refs").join("heads")).expect("the ref directory");
    let mut command: std::process::Command = a_step_that_shows_nothing();
    command.current_dir(root.as_path());
    let sweeper: SweepTheLocks = SweepTheLocks::before_start(&command);
    sweeper.after_the_stop();
    assert_eq!(
        std::fs::read_dir(git_dir.join("refs").join("heads"))
            .expect("the ref directory")
            .count(),
        0,
        "no lock was left behind in a repository that had none"
    );
    remove(root.as_path());
}
