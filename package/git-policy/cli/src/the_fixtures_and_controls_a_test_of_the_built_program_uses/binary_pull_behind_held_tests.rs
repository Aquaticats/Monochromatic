//! What:
//!  A pull typed while an earlier commit of its branch is held waits behind that commit and lands after it.
//! Why:
//!  The pull controls are split by what they cover so each file stays inside the package's code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // pull_isolation split by part.
//! ```

use super::super::commit::{
    git_text,
    remove_settled,
    run_commit,
    wrapped_commit,
};
use crate::support::shorten_reference_lock_wait;
use crate::support_running_a_command_and_reading_the_answer::git;
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE;
use super::super::dead_index_lock::run_in_the_first_process_namespace;
use super::diverged_with_remote;
use crate::support_fixture_directories::fixture;
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  A pull typed while an earlier commit of its branch is held waits behind that commit and lands after it,
///  and one command after the lock goes shows both.
/// Why:
///  A pull that landed first on the same file took the held commit out of the history.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdBehindLock(); const pull = pausedPull(); removeLock(); release(pull); expect(pull.stderr).toContain('held commit'); const s = await status(); expect(merges()).toBe('1'); expect(subjects()).toContain('held change')
/// ```
#[test]
fn a_pull_waits_behind_a_held_commit_and_lands_after_it() {
    for round in 0..10 {
        a_pull_waits_behind_a_held_commit_and_lands_after_it_once(round);
    }
}

/// One round of the pull-behind-a-held-commit control.
fn a_pull_waits_behind_a_held_commit_and_lands_after_it_once(round: usize) {
    let fixture: Fixture = fixture(format!("pull-behind-held-commit-{round}").as_str());
    crate::support::give_service_environment(&fixture, "MONOCHROMATIC_VERBOSE", "true");
    shorten_reference_lock_wait(&fixture);
    let repo: PathBuf = diverged_with_remote(&fixture);
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::create_dir_all(lock.parent().expect("lock folder")).expect("lock folder");
    let lock_file: std::fs::File = std::fs::File::create(lock.as_path()).expect("the lock");
    lock_file
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(120))
        .expect("the lock's age");
    std::fs::write(repo.join("f.txt"), b"f.txt feature\n").expect("held file");
    let held = super::super::commit::run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=held change", "--", "f.txt"],
    );
    let held_said: String = String::from_utf8_lossy(&held.stderr).into_owned();
    assert_eq!(held.code, Some(0), "the commit is held: {held_said}");
    assert!(
        held_said.contains("is held"),
        "the commit is held: {held_said}"
    );
    if let Ok(mut service) = fixture.service.lock() {
        drop(service.take());
    }
    let markers: PathBuf = fixture.root.join("markers");
    std::fs::create_dir(&markers).expect("marker directory");
    let mut command: std::process::Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["pull", "--no-rebase", "--no-edit"],
    );
    command.env(
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE,
        format!("merge-intent:pause:{}", markers.display()),
    );
    command
        .env("MONOCHROMATIC_VERBOSE", "true")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut command).expect("the pull starts");
    let began = std::time::Instant::now();
    while !markers.join("merge-intent.reached").exists() {
        assert!(
            began.elapsed() < std::time::Duration::from_secs(60),
            "the pull never reached the point between computing and applying"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    std::fs::write(markers.join("merge-intent.release"), b"").expect("release the pull");
    let output = crate::support_observation::supervised_wait(child, &[], || {});
    let pull_said: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(
        output.status.code(),
        Some(0),
        "the pull waits behind the held commit: {pull_said}\n{}",
        evidence(&fixture, repo.as_path())
    );
    assert!(
        pull_said.contains("earlier held commit")
            && pull_said.contains("saved on refs/cli-git/kept/"),
        "the pull names the held commit and saves its merge: {pull_said}"
    );
    // The held commit's automatic push and reconcile must not race this control's one command.
    git(
        &fixture,
        repo.as_path(),
        &["config", "branch.main.remote", "."],
    );
    std::fs::remove_file(lock.as_path()).expect("the lock goes after the pull saved its merge");
    let mut status_command: std::process::Command =
        wrapped_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    status_command.env("MONOCHROMATIC_VERBOSE", "true");
    let status: Observed = observe(&mut status_command, b"");
    let status_said: String = String::from_utf8_lossy(&status.stderr).into_owned();
    assert_eq!(
        status.code,
        Some(0),
        "the one command after the lock goes runs: {status_said}\n{}",
        evidence(&fixture, repo.as_path())
    );
    let subjects: String = git_text(&fixture, repo.as_path(), &["log", "--format=%s"]);
    assert_eq!(
        subjects.matches("held change").count(),
        1,
        "the held commit is in the history once: {subjects} (status said: {status_said})\n{}",
        evidence(&fixture, repo.as_path())
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--merges", "--count", "HEAD"]
        )
        .trim(),
        "1",
        "the pull merge landed too: {subjects} (status said: {status_said})\n{}",
        evidence(&fixture, repo.as_path())
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:f.txt"]).trim(),
        "f.txt feature",
        "the merged file holds the feature change"
    );
    remove_settled(&fixture);
}

/// What:
///  A pull held at merge-intent while the held commit lands on the branch makes its merge again on the new tip
///  and lands it once.
/// Why:
///  The merge computed on the old tip must neither land on a branch the held commit moved nor stay behind as a
///  merge that never lands;
///  the round that finds the branch moved is made again on the commit the held commit left.
///  One round stays for that,
///  because the race for a merge the branch already holds is brought about on purpose by
///  `a_pull_whose_merge_another_command_lands_succeeds`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdPullAtIntent(); removeLock(); waitUntilMainMoved(); releasePull(); expect(pull.code).toBe(0); expect(merges()).toBe('1'); expect(parent()).toBe(held)
/// ```
#[test]
fn a_pull_whose_branch_moved_by_the_held_commit_lands_on_the_new_tip() {
    let fixture: Fixture = fixture("pull-moved-by-held-commit");
    crate::support::give_service_environment(&fixture, "MONOCHROMATIC_VERBOSE", "true");
    shorten_reference_lock_wait(&fixture);
    let repo: PathBuf = diverged_with_remote(&fixture);
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::create_dir_all(lock.parent().expect("lock folder")).expect("lock folder");
    let lock_file: std::fs::File = std::fs::File::create(lock.as_path()).expect("the lock");
    lock_file
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(120))
        .expect("the lock's age");
    std::fs::write(repo.join("f.txt"), b"f.txt feature\n").expect("held file");
    let held = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=held change", "--", "f.txt"],
    );
    assert_eq!(
        held.code,
        Some(0),
        "the commit is held: {}",
        String::from_utf8_lossy(&held.stderr)
    );
    let before: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"])
        .trim()
        .to_owned();
    if let Ok(mut service) = fixture.service.lock() {
        drop(service.take());
    }
    let markers: PathBuf = fixture.root.join("markers-moved");
    std::fs::create_dir(&markers).expect("marker directory");
    let mut pull = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["pull", "--no-rebase", "--no-edit"],
    );
    pull.env(
        PHASE_SIGNAL_VARIABLE,
        format!("merge-intent:pause:{}", markers.display()),
    );
    pull.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let pull_child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut pull)
        .expect("the pull starts");
    let began = std::time::Instant::now();
    while !markers.join("merge-intent.reached").exists() {
        assert!(
            began.elapsed() < std::time::Duration::from_secs(60),
            "the pull reaches merge-intent"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    // Keep the automatic push of the held commit from merging the old branch with the remote:
    // this control is about the pull making its round again on the head the held commit left.
    git(
        &fixture,
        repo.as_path(),
        &["config", "branch.main.remote", "."],
    );
    std::fs::remove_file(lock.as_path()).expect("the lock goes while the pull is prepared");
    let moved: std::time::Instant = std::time::Instant::now();
    loop {
        let now: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"]);
        let (held_records, _damaged) = git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::list(repo.join(".git").as_path());
        if now.trim() != before && held_records.is_empty() {
            break;
        }
        assert!(
            moved.elapsed() < std::time::Duration::from_secs(60),
            "the service lands the held commit while the pull is held"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let moved_commit: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"])
        .trim()
        .to_owned();
    git(
        &fixture,
        repo.as_path(),
        &["config", "branch.main.remote", "origin"],
    );
    std::fs::write(markers.join("merge-intent.release"), b"").expect("release the pull");
    let output = crate::support_observation::supervised_wait(pull_child, &[], || {});
    let said: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(
        output.status.code(),
        Some(0),
        "the pull lands its merge again on the moved tip: {said}\n{}",
        evidence(&fixture, repo.as_path())
    );
    assert!(
        said.contains("merging again on the current branch"),
        "the pull makes its round again on the new tip: {said}"
    );
    let subjects: String = git_text(&fixture, repo.as_path(), &["log", "--format=%s"]);
    assert_eq!(
        subjects.matches("held change").count(),
        1,
        "the held commit is in the history once: {subjects}"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--merges", "--count", "HEAD"]
        )
        .trim(),
        "1",
        "the merge lands once on the moved tip: {subjects}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "HEAD^1"]).trim(),
        moved_commit,
        "the merge sits on the held commit"
    );
    remove_settled(&fixture);
}

/// What:
///  A pull whose merge the branch already holds under another commit id succeeds and says the merge is in the branch.
/// Why:
///  The commit service's reconcile merge can land a merge of the same two commits under its own commit id
///  between this pull computing its merge and its fast-forward;
///  a merge never fails for a reason that passes.
///  This test guards the `AlreadyLanded` arm of `settle_a_failed_step`:
///  without it the pull refuses the merge the branch already holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pull = pausedPullAt('merge-intent'); landAnotherMergeOfTheSameParents(); release(pull); expect(pull.code).toBe(0); expect(pull.stderr).toContain('the merge is in the branch'); expect(merges()).toBe('1')
/// ```
#[test]
fn a_pull_whose_merge_another_command_lands_succeeds() {
    let fixture: Fixture = fixture("pull-merge-landed-another-way");
    crate::support::give_service_environment(&fixture, "MONOCHROMATIC_VERBOSE", "true");
    shorten_reference_lock_wait(&fixture);
    let repo: PathBuf = diverged_with_remote(&fixture);
    let old: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"])
        .trim()
        .to_owned();
    let target: String = git_text(&fixture, repo.as_path(), &["rev-parse", "feature"])
        .trim()
        .to_owned();
    let markers: PathBuf = fixture.root.join("markers-landed-another-way");
    std::fs::create_dir(&markers).expect("marker directory");
    let mut pull = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["pull", "--no-rebase", "--no-edit"],
    );
    pull.env(
        PHASE_SIGNAL_VARIABLE,
        format!("merge-intent:pause:{}", markers.display()),
    );
    pull.env("MONOCHROMATIC_VERBOSE", "true")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut pull)
        .expect("the pull starts");
    let began = std::time::Instant::now();
    while !markers.join("merge-intent.reached").exists() {
        assert!(
            began.elapsed() < std::time::Duration::from_secs(60),
            "the pull reaches merge-intent"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    // Another command lands a merge of the same two commits under its own commit id, moving branch, index and checkout.
    let tree: String = git_text(
        &fixture,
        repo.as_path(),
        &["merge-tree", "--write-tree", old.as_str(), target.as_str()],
    )
    .trim()
    .to_owned();
    let other: String = git_text(
        &fixture,
        repo.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            old.as_str(),
            "-p",
            target.as_str(),
            "-m",
            "another merge of the same work",
        ],
    )
    .trim()
    .to_owned();
    git(
        &fixture,
        repo.as_path(),
        &["reset", "--hard", other.as_str()],
    );
    std::fs::write(markers.join("merge-intent.release"), b"").expect("release the pull");
    let output = crate::support_observation::supervised_wait(child, &[], || {});
    let said: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(
        output.status.code(),
        Some(0),
        "the pull accepts the merge the branch already holds: {said}\n{}",
        evidence(&fixture, repo.as_path())
    );
    assert!(
        said.contains("the merge is in the branch"),
        "the pull says the merge is in the branch: {said}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "main"])
            .trim()
            .to_owned(),
        other,
        "the branch keeps the merge another command landed"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--merges", "--count", "HEAD"]
        )
        .trim(),
        "1",
        "the branch holds one merge"
    );
    remove_settled(&fixture);
}

/// What:
///  A record whose owner still runs and which nobody works on any more does not keep another saved merge from landing:
///  a command settles the dead owner's saved merge,
///  lands it,
///  and leaves the living owner's record where it is.
/// Why:
///  One leftover record must block nothing else;
///  the service's fast-forward takes the install mark while it writes and moves,
///  so a living record that is nobody's write now holds no record back.
#[test]
fn a_record_whose_owner_still_runs_does_not_keep_another_saved_merge_from_landing() {
    use git_policy_cli::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
        MergeIntent,
        write_merge_intent,
    };
    use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::{
        TransactionOwner,
        current_transaction_owner,
    };
    let fixture: Fixture = fixture("pull-saved-merge-with-live-owner");
    crate::support::give_service_environment(&fixture, "MONOCHROMATIC_VERBOSE", "true");
    shorten_reference_lock_wait(&fixture);
    let repo: PathBuf = diverged_with_remote(&fixture);
    let old: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"])
        .trim()
        .to_owned();
    let feature: String = git_text(&fixture, repo.as_path(), &["rev-parse", "feature"])
        .trim()
        .to_owned();
    let tree: String = git_text(
        &fixture,
        repo.as_path(),
        &["merge-tree", "--write-tree", old.as_str(), feature.as_str()],
    )
    .trim()
    .to_owned();
    let merged: String = git_text(
        &fixture,
        repo.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            old.as_str(),
            "-p",
            feature.as_str(),
            "-m",
            "saved pull merge",
        ],
    )
    .trim()
    .to_owned();
    let side_ref: &str = "refs/cli-git/kept/1";
    git(
        &fixture,
        repo.as_path(),
        &["update-ref", side_ref, merged.as_str()],
    );
    let mut dead_owner: TransactionOwner = current_transaction_owner(
        "11111111-0000-4000-8000-000000000001",
        "2026-12-26T00:00:00.000Z",
    )
    .expect("dead owner");
    dead_owner.owner_identity = String::from("linux:1");
    let saved_intent: MergeIntent = MergeIntent {
        owner: dead_owner,
        repository_root: repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: old.clone(),
        new_oid: merged.clone(),
        side_ref: Some(String::from(side_ref)),
        carried: None,
        typed_ref: Some(String::from("refs/heads/feature")),
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    let saved_record: PathBuf = write_merge_intent(repo.join(".git").as_path(), &saved_intent)
        .expect("the saved merge record");
    let live_owner: TransactionOwner = current_transaction_owner(
        "22222222-0000-4000-8000-000000000002",
        "2026-12-26T00:00:00.000Z",
    )
    .expect("live owner");
    let live_intent: MergeIntent = MergeIntent {
        owner: live_owner,
        repository_root: repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: old.clone(),
        new_oid: feature.clone(),
        side_ref: None,
        carried: None,
        typed_ref: None,
        saved_behind_index_lock: false,
        conflict_paths: None,
    };
    let live_record: PathBuf = write_merge_intent(repo.join(".git").as_path(), &live_intent)
        .expect("the live merge record");
    let markers: PathBuf = fixture.root.join("markers-live-owner");
    std::fs::create_dir(&markers).expect("marker directory");
    let mut status_command: std::process::Command =
        wrapped_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    status_command.env(
        PHASE_SIGNAL_VARIABLE,
        format!("merge-recovery-planned:pause:{}", markers.display()),
    );
    status_command
        .env("MONOCHROMATIC_VERBOSE", "true")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let status_child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut status_command)
        .expect("the status command starts");
    let began = std::time::Instant::now();
    while !markers.join("merge-recovery-planned.reached").exists() {
        assert!(
            began.elapsed() < std::time::Duration::from_secs(60),
            "the command plans the records"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    std::fs::write(markers.join("merge-recovery-planned.release"), b"")
        .expect("release the command");
    let output = crate::support_observation::supervised_wait(status_child, &[], || {});
    let said: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert_eq!(
        output.status.code(),
        Some(0),
        "the command goes on and settles the dead owner's saved merge: {said}\n{}",
        evidence(&fixture, repo.as_path())
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["rev-parse", "main"]).trim(),
        merged,
        "the saved merge lands beside the leftover living record: {said}"
    );
    assert!(
        !saved_record.exists(),
        "the settled merge's record goes: {said}"
    );
    assert!(
        live_record.exists(),
        "the leftover living owner's record stays: {said}"
    );
    remove_settled(&fixture);
}

/// What:
///  The pull's saved merge lands on the one merge another finisher published on origin,
///  instead of making a second merge of the same work beside it.
/// Why:
///  Recovery used to make its own merge commit even when the upstream already held a merge
///  of the same parents and tree,
///  leaving the branch and origin diverged by two merges of one piece of work.
#[test]
fn a_pull_merge_landed_and_another_merge_of_its_work_leave_one_merge() {
    let fixture: Fixture = fixture("pull-saved-landed-one-merge");
    crate::support::give_service_environment(&fixture, "MONOCHROMATIC_VERBOSE", "true");
    shorten_reference_lock_wait(&fixture);
    let repo: PathBuf = diverged_with_remote(&fixture);
    git(
        &fixture,
        repo.as_path(),
        &["config", "branch.main.remote", "."],
    );
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::create_dir_all(lock.parent().expect("lock folder")).expect("lock folder");
    let lock_file: std::fs::File = std::fs::File::create(lock.as_path()).expect("the lock");
    lock_file
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(120))
        .expect("the lock's age");
    std::fs::write(repo.join("f.txt"), b"f.txt feature\n").expect("held file");
    let held = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=held change", "--", "f.txt"],
    );
    assert_eq!(
        held.code,
        Some(0),
        "the commit is held: {}",
        String::from_utf8_lossy(&held.stderr)
    );
    if let Ok(mut service) = fixture.service.lock() {
        drop(service.take());
    }
    git(
        &fixture,
        repo.as_path(),
        &["config", "branch.main.remote", "origin"],
    );
    let markers: PathBuf = fixture.root.join("markers-intent");
    std::fs::create_dir(&markers).expect("marker directory");
    let mut pull = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["pull", "--no-rebase", "--no-edit"],
    );
    pull.env(
        PHASE_SIGNAL_VARIABLE,
        format!("merge-intent:pause:{}", markers.display()),
    );
    pull.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let pull_child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut pull)
        .expect("the pull starts");
    let began = std::time::Instant::now();
    while !markers.join("merge-intent.reached").exists() {
        assert!(
            began.elapsed() < std::time::Duration::from_secs(60),
            "the pull reached merge-intent"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    std::fs::write(markers.join("merge-intent.release"), b"").expect("release the pull");
    let pull_output = crate::support_observation::supervised_wait(pull_child, &[], || {});
    let pull_said: String = String::from_utf8_lossy(&pull_output.stderr).into_owned();
    assert_eq!(
        pull_output.status.code(),
        Some(0),
        "the pull saves its merge behind the held commit: {pull_said}"
    );
    assert!(
        pull_said.contains("saved on refs/cli-git/kept/"),
        "the pull saves its merge: {pull_said}"
    );
    if let Ok(mut service) = fixture.service.lock() {
        drop(service.take());
    }
    git(
        &fixture,
        repo.as_path(),
        &["config", "branch.main.remote", "."],
    );
    let records: PathBuf = repo.join(".git/monochromatic-git-policy-cli-merges");
    let held_records: PathBuf = fixture.root.join("held-merge-records");
    std::fs::rename(records.as_path(), held_records.as_path())
        .expect("the saved merge is held aside");
    std::fs::remove_file(lock.as_path()).expect("the lock goes after the pull saved its merge");
    let landed_held = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let landed_said: String = String::from_utf8_lossy(landed_held.stderr.as_slice()).into_owned();
    assert_eq!(
        landed_held.code,
        Some(0),
        "the held commit lands: {landed_said}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "held change",
        "the status command landed the held commit: {landed_said}"
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "branch.main.remote", "origin"],
    );
    let held_commit: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"])
        .trim()
        .to_owned();
    let feature: String = git_text(&fixture, repo.as_path(), &["rev-parse", "feature"])
        .trim()
        .to_owned();
    let tree: String = git_text(
        &fixture,
        repo.as_path(),
        &[
            "merge-tree",
            "--write-tree",
            held_commit.as_str(),
            feature.as_str(),
        ],
    )
    .trim()
    .to_owned();
    let another: String = git_text(
        &fixture,
        repo.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            held_commit.as_str(),
            "-p",
            feature.as_str(),
            "-m",
            "another finisher's merge",
        ],
    )
    .trim()
    .to_owned();
    git(
        &fixture,
        repo.as_path(),
        &[
            "push",
            "--quiet",
            "--force",
            "origin",
            &format!("{another}:refs/heads/main"),
        ],
    );
    git(
        &fixture,
        repo.as_path(),
        &["update-ref", "refs/remotes/origin/main", another.as_str()],
    );
    std::fs::rename(held_records.as_path(), records.as_path()).expect("the saved merge comes back");
    let next: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let next_said: String = String::from_utf8_lossy(next.stderr.as_slice()).into_owned();
    assert_eq!(
        next.code,
        Some(0),
        "the next command lands the saved merge on the finisher's merge: {next_said}"
    );
    let landed: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"])
        .trim()
        .to_owned();
    assert_eq!(
        landed, another,
        "the branch adopts the merge already on origin instead of making a second: {next_said}"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--merges", "--count", &landed]
        )
        .trim(),
        "1",
        "the branch holds one merge behind the held commit: {next_said}"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &[
                "--git-dir",
                fixture
                    .root
                    .join("remote.git")
                    .to_str()
                    .expect("remote path"),
                "rev-parse",
                "refs/heads/main",
            ]
        )
        .trim(),
        another,
        "origin holds the same one merge"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &[
                "--git-dir",
                fixture
                    .root
                    .join("remote.git")
                    .to_str()
                    .expect("remote path"),
                "show",
                "refs/heads/main:f.txt",
            ]
        )
        .trim(),
        "f.txt feature",
        "the merged work reached origin"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &[
                "--git-dir",
                fixture
                    .root
                    .join("remote.git")
                    .to_str()
                    .expect("remote path"),
                "rev-list",
                "--merges",
                "--count",
                "refs/heads/main",
            ]
        )
        .trim(),
        "1",
        "one merge at the end on origin"
    );
    remove_settled(&fixture);
}

/// What:
///  A `git status` typed while the service is landing a held commit under its own
///  marked `index.lock` answers for the branch that commit lands,
///  although the service stands before its branch write.
/// Why:
///  The status command settles held commits itself,
///  and one short look that meets the service's hold used to answer
///  for the branch before the held commit,
///  although the next command after the lock goes must move the branch
///  before it answers:
///  a person whose commit is held and who sees `git status` return
///  must be able to trust what it says
///  (run 53217003543,
///  `a_pull_merge_landed_and_another_merge_of_its_work_leave_one_merge`).
///  The order is planted with the service's own stall:
///  it stands after it took the index lock and before it writes the branch,
///  so the branch still names the old commit and the lock is the service's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdCommit(); removeRefLock(); waitForServiceStall(); const s = await status(); expect(log1()).toBe('held change');
/// ```
#[test]
fn a_status_typed_while_the_service_lands_a_held_commit_answers_for_its_branch() {
    let fixture: Fixture = fixture("status-while-service-lands-held");
    crate::support::give_service_environment(&fixture, "MONOCHROMATIC_VERBOSE", "true");
    crate::support::give_service_environment(
        &fixture,
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::STALL_VARIABLE,
        "held-before-the-branch-write",
    );
    crate::support::give_service_environment(
        &fixture,
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::STALL_MILLISECONDS_VARIABLE,
        "3000",
    );
    shorten_reference_lock_wait(&fixture);
    let repo: PathBuf = diverged_with_remote(&fixture);
    // The held commit's automatic push and reconcile must not race this control's one command.
    git(
        &fixture,
        repo.as_path(),
        &["config", "branch.main.remote", "."],
    );
    let service: crate::support_fixture_service::FixtureService =
        crate::support_fixture_service_start::start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    *fixture.service.lock().expect("the fixture's service lock") = Some(service);
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::create_dir_all(lock.parent().expect("lock folder")).expect("lock folder");
    let lock_file: std::fs::File = std::fs::File::create(lock.as_path()).expect("the lock");
    lock_file
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(120))
        .expect("the lock's age");
    std::fs::write(repo.join("f.txt"), b"f.txt feature\n").expect("held file");
    let held = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=held change", "--", "f.txt"],
    );
    assert_eq!(
        held.code,
        Some(0),
        "the commit is held: {}",
        String::from_utf8_lossy(&held.stderr)
    );
    std::fs::remove_file(lock.as_path()).expect("the reference lock goes");
    let said: String = crate::support_fixture_service_log::service_log_once_it_says(
        fixture.root.as_path(),
        "test stall at held-before-the-branch-write",
        std::time::Duration::from_secs(60),
    );
    assert!(
        said.contains("test stall at held-before-the-branch-write"),
        "the service stands before its branch write, holding its index lock: {said}"
    );
    assert!(
        repo.join(".git/index.lock").exists(),
        "the service's index lock stands while it stalls"
    );
    let status: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let status_said: String = String::from_utf8_lossy(&status.stderr).into_owned();
    assert_eq!(
        status.code,
        Some(0),
        "the status command runs: {status_said}"
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["log", "-1", "--format=%s"]).trim(),
        "held change",
        "the status command waited for the service's landing before it answered: {status_said}\n{}",
        evidence(&fixture, repo.as_path())
    );
    remove_settled(&fixture);
}

/// What:
///  A `git status` typed while the service stands in the middle of an ordinary
///  landing,
///  holding its marked `index.lock` and with no held commit of this
///  worktree,
///  answers while that lock still stands.
/// Why:
///  Only a held commit being landed makes the next command wait:
///  its branch answer would name the old tip otherwise.
///  An ordinary landing moves no record this command settles,
///  so waiting for its lock would hold every `git status` and `git diff`
///  beside somebody's commit up to the merge ceiling,
///  for nothing this command needs.
///  The order is planted with the service's own stall at `before-ref`:
///  it stands after it took the index lock and before it writes the branch,
///  and the commit that started the landing runs in a child of this control,
///  because that commit waits for the service's answer while the status runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// startOrdinaryCommit(); waitForServiceStall(); const s = await status(); expect(indexLock()).toBe(true);
/// ```
#[test]
fn a_status_during_an_ordinary_landing_answers_while_the_service_holds_its_lock() {
    let fixture: Fixture = fixture("status-while-service-lands-ordinary");
    crate::support::give_service_environment(&fixture, "MONOCHROMATIC_VERBOSE", "true");
    crate::support::give_service_environment(
        &fixture,
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::STALL_VARIABLE,
        "before-ref",
    );
    crate::support::give_service_environment(
        &fixture,
        git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::STALL_MILLISECONDS_VARIABLE,
        "10000",
    );
    let repo: PathBuf = diverged_with_remote(&fixture);
    let service: crate::support_fixture_service::FixtureService =
        crate::support_fixture_service_start::start_fixture_service(&fixture);
    service.serve(&fixture, repo.join(".git").as_path());
    *fixture.service.lock().expect("the fixture's service lock") = Some(service);
    std::fs::write(repo.join("f.txt"), b"f.txt feature\n").expect("ordinary file");
    let mut commit_command: std::process::Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &[
            "commit",
            "--quiet",
            "--message=ordinary change",
            "--",
            "f.txt",
        ],
    );
    commit_command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let commit_child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        &mut commit_command,
    )
    .expect("the ordinary commit starts");
    let said: String = crate::support_fixture_service_log::service_log_once_it_says(
        fixture.root.as_path(),
        "test stall at before-ref",
        std::time::Duration::from_secs(60),
    );
    assert!(
        said.contains("test stall at before-ref"),
        "the service stands before its branch write, holding its index lock: {said}"
    );
    assert!(
        repo.join(".git/index.lock").exists(),
        "the service's index lock stands while it stalls"
    );
    let (held_records, _damaged) = git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::list(repo.join(".git").as_path());
    assert_eq!(
        held_records.len(),
        0,
        "no commit is held beside this ordinary landing"
    );
    let status: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let status_said: String = String::from_utf8_lossy(&status.stderr).into_owned();
    assert_eq!(
        status.code,
        Some(0),
        "the status command runs: {status_said}"
    );
    assert!(
        repo.join(".git/index.lock").exists(),
        "the status answered while the service still held its index lock: {status_said}\n{}",
        evidence(&fixture, repo.as_path())
    );
    let landed = crate::support_observation::supervised_wait(commit_child, &[], || {});
    assert_eq!(
        landed.status.code(),
        Some(0),
        "the ordinary commit lands once the stall ends: {}",
        String::from_utf8_lossy(&landed.stderr)
    );
    remove_settled(&fixture);
}

/// What:
///  A saved pull lands in the one command after the reference lock goes
///  while the commit service's own live hold on `index.lock` is still landing the held commit.
/// Why:
///  The status used to give that hold one short look,
///  then read the held record again
///  and leave the saved merge waiting for the next command.
///  The control plants the order the service leaves when its lock is removed:
///  the branch already moved to the held commit,
///  its record still stands,
///  and its own marked `index.lock` is held for longer than the short look.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// moveMainToHeld(); writeServiceMarkedIndexLock(); removeAfter(2s, lock);
/// const s = await status(); expect(s.code).toBe(0); expect(merges()).toBe('1');
/// ```
#[test]
fn a_saved_pull_lands_when_the_services_own_hold_on_the_index_ends() {
    let fixture: Fixture = fixture("pull-behind-held-service-index-hold");
    crate::support::give_service_environment(&fixture, "MONOCHROMATIC_VERBOSE", "true");
    shorten_reference_lock_wait(&fixture);
    let repo: PathBuf = diverged_with_remote(&fixture);
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::create_dir_all(lock.parent().expect("lock folder")).expect("lock folder");
    let lock_file: std::fs::File = std::fs::File::create(lock.as_path()).expect("the lock");
    lock_file
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(120))
        .expect("the lock's age");
    std::fs::write(repo.join("f.txt"), b"f.txt feature\n").expect("held file");
    let held = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=held change", "--", "f.txt"],
    );
    let held_said: String = String::from_utf8_lossy(&held.stderr).into_owned();
    assert_eq!(held.code, Some(0), "the commit is held: {held_said}");
    let (held_records, _damaged) = git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::list(repo.join(".git").as_path());
    assert_eq!(
        held_records.len(),
        1,
        "the held commit has a record: {held_said}"
    );
    let held_commit: String = held_records[0].new.clone();
    if let Ok(mut service) = fixture.service.lock() {
        drop(service.take());
    }
    let markers: PathBuf = fixture.root.join("markers-service-index-hold");
    std::fs::create_dir(&markers).expect("marker directory");
    let mut pull: std::process::Command = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["pull", "--no-rebase", "--no-edit"],
    );
    pull.env(
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE,
        format!("merge-intent:pause:{}", markers.display()),
    );
    pull.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let pull_child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut pull).expect("the pull starts");
    let began = std::time::Instant::now();
    while !markers.join("merge-intent.reached").exists() {
        assert!(
            began.elapsed() < std::time::Duration::from_secs(60),
            "the pull reaches merge-intent"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    std::fs::write(markers.join("merge-intent.release"), b"").expect("release the pull");
    let pull_output = crate::support_observation::supervised_wait(pull_child, &[], || {});
    let pull_said: String = String::from_utf8_lossy(&pull_output.stderr).into_owned();
    assert_eq!(
        pull_output.status.code(),
        Some(0),
        "the pull saves its merge: {pull_said}"
    );
    assert!(
        pull_said.contains("saved on refs/cli-git/kept/"),
        "the pull saved its merge: {pull_said}"
    );
    // The held commit's automatic push must not merge the old branch with the remote in this control.
    git(
        &fixture,
        repo.as_path(),
        &["config", "branch.main.remote", "."],
    );
    if let Ok(mut service) = fixture.service.lock() {
        drop(service.take());
    }
    *fixture.service_launch.lock().expect("the service launch") =
        crate::support_resource_limits::ServiceLaunch {
            the_command_starts_it: true,
            ..crate::support_resource_limits::ServiceLaunch::default()
        };
    std::fs::remove_file(lock.as_path()).expect("the reference lock goes");
    git(
        &fixture,
        repo.as_path(),
        &["update-ref", "refs/heads/main", held_commit.as_str()],
    );
    let index_lock: PathBuf = repo.join(".git/index.lock");
    let marked: String = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_marker::marker_text(
        0,
        &git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_identity::own_identity,
    )
    .expect("this process has a marker identity");
    std::fs::write(index_lock.as_path(), marked.as_bytes())
        .expect("the service's marked index lock");
    let mut release: std::process::Command = std::process::Command::new("/bin/sh");
    release
        .arg("-c")
        .arg(format!("sleep 2; rm -- '{}'", index_lock.display()))
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let release_child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut release).expect("the lock release starts");
    let status: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let status_said: String = String::from_utf8_lossy(&status.stderr).into_owned();
    let _released = crate::support_observation::supervised_wait(release_child, &[], || {});
    assert_eq!(
        status.code,
        Some(0),
        "the one command runs: {status_said}\n{}",
        evidence(&fixture, repo.as_path())
    );
    let subjects: String = git_text(&fixture, repo.as_path(), &["log", "--format=%s"]);
    assert_eq!(
        subjects.matches("held change").count(),
        1,
        "the held commit is in the history once: {subjects} (status said: {status_said})"
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--merges", "--count", "HEAD"]
        )
        .trim(),
        "1",
        "the saved merge lands in that command: {subjects} (status said: {status_said})\n{}",
        evidence(&fixture, repo.as_path())
    );
    assert_eq!(
        git_text(&fixture, repo.as_path(), &["show", "HEAD:f.txt"]).trim(),
        "f.txt feature",
        "the merged file holds the feature change"
    );
    remove_settled(&fixture);
}

/// What:
///  A saved pull lands in the one command after the held commit landed
///  although the commit service still holds its own marked `index.lock` while it finishes.
/// Why:
///  The held record is gone and the service's lock still stands for a moment,
///  and the merge install used to read that hold as a reason to leave the saved merge for another command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// landTheHeldCommit(); writeServiceMarkedIndexLock(); removeAfter(2s, lock);
/// const s = await status(); expect(s.code).toBe(0); expect(merges()).toBe('1');
/// ```
#[test]
fn a_saved_pull_lands_while_the_service_finishes_its_own_hold_on_the_index() {
    let fixture: Fixture = fixture("pull-saved-service-finishing-hold");
    crate::support::give_service_environment(&fixture, "MONOCHROMATIC_VERBOSE", "true");
    shorten_reference_lock_wait(&fixture);
    let repo: PathBuf = diverged_with_remote(&fixture);
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::create_dir_all(lock.parent().expect("lock folder")).expect("lock folder");
    let lock_file: std::fs::File = std::fs::File::create(lock.as_path()).expect("the lock");
    lock_file
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(120))
        .expect("the lock's age");
    std::fs::write(repo.join("f.txt"), b"f.txt feature\n").expect("held file");
    let held = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=held change", "--", "f.txt"],
    );
    assert_eq!(
        held.code,
        Some(0),
        "the commit is held: {}",
        String::from_utf8_lossy(&held.stderr)
    );
    let (held_records, _damaged) = git_policy_cli::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::list(repo.join(".git").as_path());
    let held_commit: String = held_records[0].new.clone();
    let held_record: PathBuf = repo.join(".git/monochromatic-git-policy-cli/held-commits");
    if let Ok(mut service) = fixture.service.lock() {
        drop(service.take());
    }
    let markers: PathBuf = fixture.root.join("markers-saved-service-finishing-hold");
    std::fs::create_dir(&markers).expect("marker directory");
    let mut pull = wrapped_commit(
        &fixture,
        repo.as_path(),
        &["pull", "--no-rebase", "--no-edit"],
    );
    pull.env(
        git_policy_cli::waits_logs_names_and_checksums_used_everywhere::stopping_the_program_at_a_named_step_for_tests::phase_markers_for_crash_tests::PHASE_SIGNAL_VARIABLE,
        format!("merge-intent:pause:{}", markers.display()),
    );
    pull.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let pull_child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut pull).expect("the pull starts");
    let began = std::time::Instant::now();
    while !markers.join("merge-intent.reached").exists() {
        assert!(
            began.elapsed() < std::time::Duration::from_secs(60),
            "the pull reaches merge-intent"
        );
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    std::fs::write(markers.join("merge-intent.release"), b"").expect("release the pull");
    let pull_output = crate::support_observation::supervised_wait(pull_child, &[], || {});
    let pull_said: String = String::from_utf8_lossy(&pull_output.stderr).into_owned();
    assert_eq!(
        pull_output.status.code(),
        Some(0),
        "the pull saves its merge: {pull_said}"
    );
    git(
        &fixture,
        repo.as_path(),
        &["config", "branch.main.remote", "."],
    );
    std::fs::remove_file(lock.as_path()).expect("the reference lock goes");
    git(
        &fixture,
        repo.as_path(),
        &["update-ref", "refs/heads/main", held_commit.as_str()],
    );
    for entry in std::fs::read_dir(held_record.as_path()).expect("held records") {
        let path: PathBuf = entry.expect("record").path();
        let _removed = std::fs::remove_file(path);
    }
    let index_lock: PathBuf = repo.join(".git/index.lock");
    let marked: String = git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_marker::marker_text(
        0,
        &git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::service_index_identity::own_identity,
    )
    .expect("this process has a marker identity");
    std::fs::write(index_lock.as_path(), marked.as_bytes())
        .expect("the service's marked index lock");
    let mut release: std::process::Command = std::process::Command::new("/bin/sh");
    release
        .arg("-c")
        .arg(format!("sleep 2; rm -- '{}'", index_lock.display()))
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let release_child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(&mut release).expect("the lock release starts");
    let status: Observed = run_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]);
    let status_said: String = String::from_utf8_lossy(&status.stderr).into_owned();
    let _released = crate::support_observation::supervised_wait(release_child, &[], || {});
    assert_eq!(
        status.code,
        Some(0),
        "the one command runs: {status_said}\n{}",
        evidence(&fixture, repo.as_path())
    );
    assert_eq!(
        git_text(
            &fixture,
            repo.as_path(),
            &["rev-list", "--merges", "--count", "HEAD"]
        )
        .trim(),
        "1",
        "the saved merge lands while the service finishes its hold: {status_said}\n{}",
        evidence(&fixture, repo.as_path())
    );
    remove_settled(&fixture);
}

/// What:
///  The records,
///  journal,
///  service log and process numbers of one pull-behind-held round,
///  for a failure message.
/// Why:
///  A race between two writers of one merge record is told by which process held which record.
fn evidence(
    fixture: &Fixture,
    repo: &Path,
) -> String {
    let mut out: String = String::new();
    out.push_str("\n-- merge records --\n");
    if let Ok(entries) = std::fs::read_dir(repo.join(".git/monochromatic-git-policy-cli-merges")) {
        let mut names: Vec<PathBuf> = entries.flatten().map(|entry| return entry.path()).collect();
        names.sort();
        for path in names {
            out.push_str(&format!(
                "{}: {}\n",
                path.display(),
                std::fs::read_to_string(path.as_path()).unwrap_or_default()
            ));
        }
    }
    out.push_str("\n-- service journal --\n");
    if let Ok(entries) = std::fs::read_dir(fixture.root.join("journal")) {
        let mut names: Vec<PathBuf> = entries.flatten().map(|entry| return entry.path()).collect();
        names.sort();
        for path in names {
            let text: String = std::fs::read_to_string(path.as_path()).unwrap_or_default();
            let kept: String = text.chars().take(4096).collect();
            out.push_str(&format!("{}: {kept}\n", path.display()));
        }
    }
    out.push_str("\n-- services --\n");
    if let Ok(service) = fixture.service.lock()
        && let Some(started) = service.as_ref()
    {
        for (key, child) in started.children.lock().expect("children").iter() {
            out.push_str(&format!("service {} pid {}\n", key.display(), child.id()));
        }
    }
    out.push_str("\n-- service log --\n");
    out.push_str(&std::fs::read_to_string(fixture.root.join("service.log")).unwrap_or_default());
    out.push_str("\n-- history --\n");
    out.push_str(&git_text(
        fixture,
        repo,
        &["log", "--all", "--oneline", "--decorate", "-12"],
    ));
    out.push_str("\n-- reflog of main --\n");
    out.push_str(&git_text(
        fixture,
        repo,
        &[
            "reflog",
            "show",
            "--date=iso",
            "--format=%H %gd %gs",
            "-30",
            "main",
        ],
    ));
    out.push_str("\n-- reflog --\n");
    out.push_str(&git_text(fixture, repo, &["reflog", "-20"]));
    return out;
}

/// The same pull behind an empty `index.lock` that nothing holds removes it and takes the working tree along,
/// without waiting.
#[test]
fn a_pull_whose_fetch_moved_the_branch_removes_a_dead_index_lock() {
    let fixture: Fixture = fixture("pull-moved-head-dead-lock");
    let repo: PathBuf = super::fetch_and_measure::behind_with_mirror_refspec(&fixture);
    let lock: PathBuf = repo.join(".git/index.lock");
    std::fs::write(&lock, b"").expect("the lock a killed Git left");
    let ended = run_in_the_first_process_namespace(
        &fixture,
        repo.as_path(),
        &["pull", "--no-rebase", "--no-edit"],
    );
    let said: String = String::from_utf8_lossy(&ended.stderr).into_owned();
    assert_eq!(ended.code, Some(0), "{said}");
    assert!(said.contains("removed the empty index lock"), "{said}");
    assert!(!said.contains("waits for the index lock"), "{said}");
    assert!(!lock.exists(), "the lock is gone");
    assert_eq!(
        std::fs::read_to_string(repo.join("f.txt")).expect("file"),
        "two\n",
        "the working tree followed the fetch"
    );
    remove_settled(&fixture);
}

/// What:
///  `git status` meeting another program's `index.lock` while a held commit and a saved merge wait
///  takes no longer than the same run without the lock.
/// Why:
///  Every command waited up to a minute silently for any standing `index.lock` when a held commit
///  behind it was met beside a saved merge record.
#[test]
fn a_status_meeting_a_foreign_index_lock_does_not_wait_for_it() {
    use git_policy_cli::combining_two_versions_of_the_same_file::the_record_and_the_words_of_a_merge_in_isolation::merge_isolation_journal::{
        MergeIntent,
        write_merge_intent,
    };
    use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::who_owns_a_transaction_folder::owner_record_of_a_folder::current_transaction_owner;
    let fixture: Fixture = fixture("pull-held-foreign-index-lock");
    crate::support::give_service_environment(&fixture, "MONOCHROMATIC_VERBOSE", "true");
    shorten_reference_lock_wait(&fixture);
    let repo: PathBuf = diverged_with_remote(&fixture);
    let old: String = git_text(&fixture, repo.as_path(), &["rev-parse", "main"])
        .trim()
        .to_owned();
    let feature: String = git_text(&fixture, repo.as_path(), &["rev-parse", "feature"])
        .trim()
        .to_owned();
    let tree: String = git_text(
        &fixture,
        repo.as_path(),
        &["merge-tree", "--write-tree", old.as_str(), feature.as_str()],
    )
    .trim()
    .to_owned();
    let merged: String = git_text(
        &fixture,
        repo.as_path(),
        &[
            "commit-tree",
            tree.as_str(),
            "-p",
            old.as_str(),
            "-p",
            feature.as_str(),
            "-m",
            "saved pull merge",
        ],
    )
    .trim()
    .to_owned();
    let lock: PathBuf = repo.join(".git/refs/heads/main.lock");
    std::fs::create_dir_all(lock.parent().expect("lock folder")).expect("lock folder");
    let lock_file: std::fs::File = std::fs::File::create(lock.as_path()).expect("the lock");
    lock_file
        .set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(120))
        .expect("the lock's age");
    std::fs::write(repo.join("f.txt"), b"f.txt feature\n").expect("held file");
    let held = run_commit(
        &fixture,
        repo.as_path(),
        &["commit", "--quiet", "--message=held change", "--", "f.txt"],
    );
    assert_eq!(
        held.code,
        Some(0),
        "the commit is held: {}",
        String::from_utf8_lossy(&held.stderr)
    );
    if let Ok(mut service) = fixture.service.lock() {
        drop(service.take());
    }
    let side_ref: &str = "refs/cli-git/kept/15";
    git(
        &fixture,
        repo.as_path(),
        &["update-ref", side_ref, merged.as_str()],
    );
    let mut dead_owner = current_transaction_owner(
        "11111111-0000-4000-8000-000000000015",
        "2026-12-26T00:00:00.000Z",
    )
    .expect("dead owner");
    dead_owner.owner_identity = String::from("linux:1");
    let intent = MergeIntent {
        owner: dead_owner,
        repository_root: repo.clone(),
        target_ref: Some(String::from("refs/heads/main")),
        old_oid: old.clone(),
        new_oid: merged.clone(),
        side_ref: Some(String::from(side_ref)),
        carried: None,
        typed_ref: None,
        saved_behind_index_lock: true,
        conflict_paths: None,
    };
    write_merge_intent(repo.join(".git").as_path(), &intent).expect("the saved merge record");
    std::fs::remove_file(lock.as_path()).expect("the reference lock goes");
    let index_lock: PathBuf = repo.join(".git/index.lock");
    // A whole index, as another program's commit keeps there through its editor: a cut one that nobody holds is removed.
    let whole: Vec<u8> = std::fs::read(repo.join(".git/index")).expect("the whole index");
    std::fs::write(index_lock.as_path(), whole).expect("a foreign index lock");
    let started: std::time::Instant = std::time::Instant::now();
    let with_lock: Observed = observe(
        &mut wrapped_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]),
        b"",
    );
    let with_lock_time: std::time::Duration = started.elapsed();
    let with_lock_said: String = String::from_utf8_lossy(&with_lock.stderr).into_owned();
    assert_eq!(
        with_lock.code,
        Some(0),
        "status with the lock: {with_lock_said}"
    );
    std::fs::remove_file(index_lock.as_path()).expect("the foreign index lock goes");
    let started_without: std::time::Instant = std::time::Instant::now();
    let without_lock: Observed = observe(
        &mut wrapped_commit(&fixture, repo.as_path(), &["status", "--porcelain=v1"]),
        b"",
    );
    let without_lock_time: std::time::Duration = started_without.elapsed();
    let without_lock_said: String = String::from_utf8_lossy(&without_lock.stderr).into_owned();
    assert_eq!(
        without_lock.code,
        Some(0),
        "status without the lock: {without_lock_said}"
    );
    assert!(
        with_lock_time < without_lock_time + std::time::Duration::from_secs(15),
        "a foreign index lock cost {with_lock_time:?} against {without_lock_time:?} without one: {with_lock_said}"
    );
    remove_settled(&fixture);
}
