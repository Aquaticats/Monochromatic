//! What:
//!  A removal of a worktree ends by asking `chromapm forget` for the folder it removed,
//!  through the built program and the stand-in `chromapm` of a fixture.
//! Why:
//!  Chromapm records the folders it installed for;
//!  a folder removed without that call is judged later by the evidence of a missing path,
//!  so every way the Git program removes a worktree must tell chromapm.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const fixture = fixture('label'); const repo = aPlainWorktree(fixture);
//! runWrapped(fixture, repo, ['worktree', 'remove', '../topic']);
//! expect(chromapmForgetCalls(fixture)).toEqual([linked]);
//! ```

use super::support::wrapped;
use crate::support_fixture_directories::{
    chromapm_forget_calls,
    fixture,
    remove,
    wait_for_chromapm_forget_calls,
};
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe_without_waiting_for_the_after_commit_work,
};
use crate::support_observation_waiting_for_the_after_commit_work::settle_service_work;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
    stderr_of,
};
use git_policy_cli::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::DELETING_PREFIX;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::age;
use std::ffi::OsStr;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// How long a control waits for a phase marker or a completed deletion.
const WAIT: Duration = Duration::from_secs(30);

/// The pause between two looks of one wait.
const PAUSE: Duration = Duration::from_millis(20);

/// What:
///  A repository with one tracked file and an ordinary linked worktree `../topic`,
///  and that worktree's physical path.
/// Why:
///  The ordinary worktree is the subject of every removal kind these controls cover.
fn a_plain_worktree(fixture: &Fixture) -> (PathBuf, PathBuf) {
    let repo: PathBuf = repository(fixture, OsStr::new("repo"));
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("a tracked file");
    std::fs::write(repo.join(".gitignore"), b"ignored/\n").expect("an ignore rule");
    git(
        fixture,
        repo.as_path(),
        &["add", "--", "tracked.txt", ".gitignore"],
    );
    git(
        fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=tracked"],
    );
    git(
        fixture,
        repo.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../topic"],
    );
    let linked: PathBuf = std::fs::canonicalize(fixture.root.join("topic")).expect("topic");
    age(linked.join("tracked.txt").as_path());
    age(linked.join(".gitignore").as_path());
    git(fixture, linked.as_path(), &["update-index", "--refresh"]);
    return (repo, linked);
}

/// The worktree path as the stand-in chromapm was given it.
fn shown(path: &Path) -> String {
    return path.to_string_lossy().into_owned();
}

/// What:
///  Chromapm was asked about `folder` and about nothing else.
/// Why:
///  The command and the service that ends its removal may each ask,
///  and chromapm answers the second ask with success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(new Set(calls)).toEqual(new Set([folder]));
/// ```
fn assert_asked_only_for(
    calls: &[String],
    folder: &Path,
) {
    let wanted: String = shown(folder);
    assert!(!calls.is_empty(), "chromapm was asked to forget {wanted}");
    assert!(
        calls.iter().all(|call| return *call == wanted),
        "chromapm was asked about {wanted} alone: {calls:?}"
    );
}

/// Wait,
/// bounded,
/// until no entry named with `DELETING_PREFIX` stands in `parent`.
fn wait_for_hidden_gone(parent: &Path) {
    let began: Instant = Instant::now();
    loop {
        let mut hidden: bool = false;
        if let Ok(listing) = std::fs::read_dir(parent) {
            for entry in listing.flatten() {
                let name: String = entry.file_name().to_string_lossy().into_owned();
                if name.starts_with(DELETING_PREFIX) {
                    hidden = true;
                }
            }
        }
        if !hidden {
            return;
        }
        assert!(
            began.elapsed() < WAIT,
            "the hidden folders stayed within {WAIT:?}"
        );
        std::thread::sleep(PAUSE);
    }
}

/// An ordinary plain removal tells chromapm to forget the folder it removed.
#[test]
fn an_ordinary_removal_forgets_the_removed_folder() {
    let fixture: Fixture = fixture("removal-forget-plain");
    let (repo, linked) = a_plain_worktree(&fixture);
    let removed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "remove", "../topic"],
    );
    assert_eq!(removed.code, Some(0), "{}", stderr_of(&removed));
    let calls: Vec<String> = wait_for_chromapm_forget_calls(&fixture);
    assert_asked_only_for(calls.as_slice(), linked.as_path());
    settle_service_work(repo.as_path());
    remove(&fixture);
}

/// A forced removal of a dirty worktree tells chromapm to forget the folder it removed.
#[test]
fn a_forced_removal_forgets_the_removed_folder() {
    let fixture: Fixture = fixture("removal-forget-forced");
    let (repo, linked) = a_plain_worktree(&fixture);
    std::fs::write(linked.join("untracked.txt"), b"mine\n").expect("a dirty worktree");
    let removed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "remove", "--force", "../topic"],
    );
    assert_eq!(removed.code, Some(0), "{}", stderr_of(&removed));
    let calls: Vec<String> = wait_for_chromapm_forget_calls(&fixture);
    assert_asked_only_for(calls.as_slice(), linked.as_path());
    settle_service_work(repo.as_path());
    remove(&fixture);
}

/// A refused removal changes nothing and asks chromapm to forget nothing.
#[test]
fn a_refused_removal_forgets_nothing() {
    let fixture: Fixture = fixture("removal-forget-refused");
    let (repo, linked) = a_plain_worktree(&fixture);
    std::fs::write(linked.join("untracked.txt"), b"mine\n").expect("a dirty worktree");
    let removed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "remove", "../topic"],
    );
    assert_ne!(
        removed.code,
        Some(0),
        "the removal is refused: {}",
        stderr_of(&removed)
    );
    assert!(linked.join("untracked.txt").is_file(), "the worktree stays");
    assert!(
        chromapm_forget_calls(&fixture).is_empty(),
        "a refusal asks chromapm to forget nothing"
    );
    remove(&fixture);
}

/// A worktree whose folder somebody deleted by hand is forgotten when the command finds it gone.
#[test]
fn a_folder_deleted_by_hand_is_forgotten() {
    let fixture: Fixture = fixture("removal-forget-deleted");
    let (repo, linked) = a_plain_worktree(&fixture);
    std::fs::remove_dir_all(linked.as_path()).expect("delete the folder by hand");
    let removed: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["worktree", "remove", "--force", "../topic"],
    );
    assert_eq!(removed.code, Some(0), "{}", stderr_of(&removed));
    let calls: Vec<String> = wait_for_chromapm_forget_calls(&fixture);
    assert_asked_only_for(calls.as_slice(), linked.as_path());
    settle_service_work(repo.as_path());
    remove(&fixture);
}

/// A removal a kill cut short is forgotten when the next command finishes it.
#[test]
fn a_removal_finished_after_a_kill_is_forgotten() {
    let fixture: Fixture = fixture("removal-forget-kill");
    let (repo, linked) = a_plain_worktree(&fixture);
    let markers: PathBuf = fixture.root.join("markers");
    std::fs::create_dir(markers.as_path()).expect("the markers folder");
    let killed: Observed = observe_without_waiting_for_the_after_commit_work(
        wrapped(&fixture)
            .current_dir(repo.as_path())
            .env(
                PHASE_SIGNAL_VARIABLE,
                format!("plain-removal-renamed:kill:{}", markers.display()),
            )
            .args(["worktree", "remove", "../topic"]),
        b"",
    );
    assert_ne!(
        killed.code,
        Some(0),
        "the command was killed: {}",
        stderr_of(&killed)
    );
    assert!(!linked.exists(), "the rename took the path out of the way");
    let next: Observed = run_wrapped(&fixture, repo.as_path(), &["status", "--short"]);
    assert_eq!(next.code, Some(0), "{}", stderr_of(&next));
    wait_for_hidden_gone(fixture.root.as_path());
    let calls: Vec<String> = wait_for_chromapm_forget_calls(&fixture);
    assert_asked_only_for(calls.as_slice(), linked.as_path());
    settle_service_work(repo.as_path());
    remove(&fixture);
}
