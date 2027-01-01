//! Controls for the record a run keeps of the write it is inside when that write is never ended:
//! a landing writes the step file and removes it with the guard,
//! a run that is not a landing writes nothing,
//! the detail of the next write travels with the task that writes it,
//! and the record a context carries is the one its clones answer.

use super::*;
use crate::waiting_your_turn_to_change_git_files::the_state_a_landing_carries_with_its_task::landing_state_carried_by_its_task::in_a_landing;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use std::path::PathBuf;

/// What one step file holds,
/// read from the folder a landing writes it in.
/// Why:
///  A control that reads the file proves the same three lines the clients' words are built from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = readFileSync(join(directory, 'step'), 'utf8').split('\n');
/// ```
fn the_step_file(directory: &Path) -> String {
    return std::fs::read_to_string(directory.join(STEP_FILE).as_path()).expect("the step file");
}

/// A run that is not a landing writes no step file and answers no guard.
#[test]
fn a_run_that_is_not_a_landing_records_nothing() {
    let root: PathBuf = fixture("current-step-record-not-a-landing");
    let record: CurrentStepRecord = CurrentStepRecord::nothing();
    assert!(!record.on_a_landing());
    assert!(
        record.enter("git update-ref --stdin in /repo").is_none(),
        "nothing is announced off a landing"
    );
    assert_eq!(
        std::fs::read_dir(root.as_path())
            .expect("the fixture folder")
            .count(),
        0,
        "no file is written where a run that is not a landing keeps nothing"
    );
    remove(root.as_path());
}

/// A landing writes the moment,
/// the command and its detail,
/// and the guard takes the file away.
#[test]
fn a_landing_writes_the_step_and_its_guard_removes_it() {
    let root: PathBuf = fixture("current-step-record-landing");
    let record: CurrentStepRecord = CurrentStepRecord::in_the_landing_at(root.clone());
    assert!(record.on_a_landing());
    in_a_landing(|| {
        let _detail = detail(String::from("it moves refs/heads/main to abc"));
        let guard = record
            .enter("git update-ref --stdin in /repo")
            .expect("a landing announces its step");
        let written: String = the_step_file(root.as_path());
        let mut lines = written.lines();
        let began: u128 = lines.next().expect("the moment").parse().expect("a number");
        assert!(began > 0, "the moment is not the epoch");
        assert_eq!(lines.next(), Some("git update-ref --stdin in /repo"));
        assert_eq!(lines.next(), Some("it moves refs/heads/main to abc"));
        assert_eq!(lines.next(), None, "three lines and no more");
        drop(guard);
        assert!(
            !root.join(STEP_FILE).exists(),
            "the guard takes the record away with it"
        );
    });
    remove(root.as_path());
}

/// The detail of the next write belongs to the landing's task:
/// a write made outside the landing's scope carries none,
/// and one inside it carries the detail the landing named.
#[test]
fn the_detail_of_the_next_write_travels_with_the_landing() {
    let root: PathBuf = fixture("current-step-record-detail");
    let record: CurrentStepRecord = CurrentStepRecord::in_the_landing_at(root.clone());
    let detail_of_one_write = |name: &str, in_a_landing_scope: bool| -> String {
        // What: one write of the step, answering what the step file held while it ran.
        // Why:  the same body runs inside and outside the landing's scope, so the one difference the control reads is the scope.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const body = () => { using described = detail(`the write of ${name}`); using step = record.enter('git update-ref --stdin in /repo'); return stepFile(root); };
        // ```
        let body = || {
            let _detail = detail(format!("the write of {name}"));
            let guard = record
                .enter("git update-ref --stdin in /repo")
                .expect("a step");
            let written: String = the_step_file(root.as_path());
            drop(guard);
            return written;
        };
        if in_a_landing_scope {
            return in_a_landing(body);
        }
        return body();
    };
    assert!(
        !detail_of_one_write("outside", false).contains("the write of outside"),
        "a write outside the landing's scope carries no detail"
    );
    assert!(
        detail_of_one_write("inside", true).contains("the write of inside"),
        "a write inside it carries the detail the landing named"
    );
    remove(root.as_path());
}

/// A step inside a step leaves the outer one standing when it ends:
///  the update of the index is a step of its own,
///  and a Git command inside it that is never ended is another.
#[test]
fn a_step_inside_a_step_gives_the_outer_record_back() {
    let root: PathBuf = fixture("current-step-record-inside-a-step");
    let record: CurrentStepRecord = CurrentStepRecord::in_the_landing_at(root.clone());
    in_a_landing(|| {
        let outer = record
            .enter("the update of the index in /repo")
            .expect("the outer step");
        let outside: String = the_step_file(root.as_path());
        let inner = record
            .enter("git stash store in /repo")
            .expect("the inner step");
        assert!(the_step_file(root.as_path()).contains("git stash store"));
        drop(inner);
        assert_eq!(
            the_step_file(root.as_path()),
            outside,
            "the outer record stands again, with the moment it began"
        );
        drop(outer);
        assert!(
            !root.join(STEP_FILE).exists(),
            "and goes with its own guard"
        );
    });
    remove(root.as_path());
}

/// The detail's guard clears the detail when the work it describes ends.
#[test]
fn the_details_guard_clears_it() {
    let root: PathBuf = fixture("current-step-record-detail-guard");
    let record: CurrentStepRecord = CurrentStepRecord::in_the_landing_at(root.clone());
    in_a_landing(|| {
        {
            let _described = detail(String::from("a first write"));
            assert!(the_next_write().is_some());
        }
        assert!(
            the_next_write().is_none(),
            "the guard clears the detail it named"
        );
        let _step = record
            .enter("git update-ref -d scratch in /repo")
            .expect("a step");
        assert!(
            !the_step_file(root.as_path()).contains("a first write"),
            "the ended detail is in no later record"
        );
    });
    remove(root.as_path());
}

/// The record travels with the run's context,
/// and a context that names a landing is equal to another.
#[test]
fn the_record_is_part_of_what_the_run_compares() {
    let root: PathBuf = fixture("current-step-record-equality");
    let landing: CurrentStepRecord = CurrentStepRecord::in_the_landing_at(root.clone());
    assert_eq!(landing, CurrentStepRecord::in_the_landing_at(root.clone()));
    assert_ne!(landing, CurrentStepRecord::nothing());
    assert!(landing.on_a_landing());
    remove(root.as_path());
}
