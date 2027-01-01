//! What:
//!  A finisher stopped between its look at a saved merge record and its landing,
//!  while a second command runs to its end,
//!  then the first goes on:
//!  one merge lands,
//!  once.
//! Why:
//!  The second command must leave the record to the first finisher's claim
//!  instead of settling a record that is being finished.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! hold(first); await run(status); release(first); expect(merges(HEAD)).toBe('1');
//! ```

use crate::commit::{
    git_text,
    remove_settled,
    run_commit,
    wrapped_commit,
};
use crate::merge_isolation::diverged;
use crate::support_git_processes_of_a_repository::{
    hold_index_lock,
    release_index_lock,
};
use crate::support_running_a_command_and_reading_the_answer::git;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
use std::path::PathBuf;

/// What:
///  Stop one command at `merge-saved-made-again-made`,
///  run a second command to its end,
///  then release the first.
/// Why:
///  Without a claim shared by both paths,
///  the second settles a record the first is still finishing.
#[test]
fn a_finisher_stopped_before_its_landing_leaves_one_merge() {
    let fixture: Fixture = fixture("marker-finisher-one-merge");
    let repo: PathBuf = diverged(&fixture, "repo");
    hold_index_lock(repo.as_path());
    let saved = run_commit(
        &fixture,
        repo.as_path(),
        &["merge", "--no-ff", "--no-edit", "feature"],
    );
    assert_eq!(
        saved.code,
        Some(0),
        "the merge saves itself: {}",
        String::from_utf8_lossy(saved.stderr.as_slice())
    );
    release_index_lock(repo.as_path());
    std::fs::write(repo.join("moved.txt"), b"moved\n").expect("the other session's file");
    git(&fixture, repo.as_path(), &["add", "--", "moved.txt"]);
    git(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=moved", "--", "moved.txt"],
    );
    let moved: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"])
        .trim()
        .to_owned();
    let feature: String = git_text(&fixture, repo.as_path(), &["rev-parse", "feature"])
        .trim()
        .to_owned();
    let markers: PathBuf = fixture.root.join("finisher-markers");
    std::fs::create_dir_all(markers.as_path()).expect("the marker directory");
    let mut first_command = wrapped_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    first_command.env(
        PHASE_SIGNAL_VARIABLE,
        format!("merge-saved-made-again-made:pause:{}", markers.display()),
    );
    first_command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let first = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut first_command)
        .expect("the first command starts");
    let began = std::time::Instant::now();
    while !markers.join("merge-saved-made-again-made.reached").exists() {
        assert!(
            began.elapsed() < std::time::Duration::from_secs(60),
            "the first command reached its marker"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let second = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    assert_eq!(
        second.code,
        Some(0),
        "the second command runs to its end: {}",
        String::from_utf8_lossy(second.stderr.as_slice())
    );
    std::fs::write(markers.join("merge-saved-made-again-made.release"), b"")
        .expect("release the first");
    let output = crate::support_observation::supervised_wait(first, &[], || {});
    let first_said: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(
        output.status.code(),
        Some(0),
        "the first command goes on and ends: {first_said}"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["log", "-1", "--format=%P", "HEAD"]
        )
        .trim(),
        format!("{moved} {feature}"),
        "the merge lands once on the moved target: {first_said}"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--merges", "--count", "HEAD"]
        )
        .trim(),
        "1",
        "one merge is in the history: {first_said}"
    );
    remove_settled(&fixture);
}
