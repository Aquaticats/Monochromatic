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
use super::super::dead_index_lock::run_in_the_first_process_namespace;
use super::super::merge_isolation::diverged;
use super::diverged_with_remote;
use super::fetch_and_measure::behind_with_mirror_refspec;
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
///  A pull typed while an earlier commit of its branch is held
///  waits behind that commit and lands after it,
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
    std::fs::remove_file(lock.as_path()).expect("the lock goes while the pull is prepared");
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
            let name: String = path
                .file_name()
                .and_then(|name| return name.to_str())
                .unwrap_or("")
                .to_owned();
            if name.ends_with(".open") || name.ends_with(".indexed") {
                out.push_str(&format!(
                    "{}: {}\n",
                    path.display(),
                    std::fs::read_to_string(path.as_path()).unwrap_or_default()
                ));
            }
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
    out.push_str("\n-- reflog --\n");
    out.push_str(&git_text(fixture, repo, &["reflog", "-12"]));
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
