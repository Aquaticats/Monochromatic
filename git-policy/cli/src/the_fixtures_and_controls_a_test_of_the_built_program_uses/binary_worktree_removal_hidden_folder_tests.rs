//! What:
//!  The four places an ordinary worktree's hidden leaving folder must be left out:
//!  the add's copy of ignored files,
//!  `doctor`,
//!  the landed sweep,
//!  and `git worktree list` with an add at the same path.
//! Why:
//!  A removal answers before the commit service deletes the hidden folder,
//!  so the folder stands beside the worktree path until the service catches up.
//!  No scan may carry it,
//!  flag it or name it as a worktree of the person.

use crate::support::wrapped;
use crate::support_fixture_directories::{
    fixture,
    remove,
};
use crate::support_fixture_service::Fixture;
use crate::support_observation::{
    Observed,
    observe,
};
use crate::support_observation_waiting_for_the_after_commit_work::settle_service_work;
use crate::support_running_a_command_and_reading_the_answer::{
    git,
    repository,
    run_wrapped,
    stderr_of,
};
use git_policy_cli::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::record;
use git_policy_cli::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::deleting_name;
use std::ffi::OsString;
use std::path::PathBuf;

/// A name of the shape a removal gives the folder it renames aside.
fn a_hidden_folder_name() -> OsString {
    return deleting_name(u64::from(std::process::id()));
}

/// A repository with one commit,
/// and one ordinary linked worktree that was renamed to the hidden name
/// and whose registration was removed,
/// as a removal that answered leaves it.
fn a_worktree_left_under_the_hidden_name(
    label: &str,
    branch: &str,
) -> (Fixture, PathBuf, PathBuf) {
    let fixture: Fixture = fixture(label);
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("a tracked file");
    git(&fixture, &repo, &["add", "--", "tracked.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=tracked"]);
    let linked: PathBuf = fixture.root.join(branch);
    git(
        &fixture,
        &repo,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            branch,
            linked.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let hidden: PathBuf = fixture.root.join(a_hidden_folder_name());
    std::fs::rename(linked.as_path(), hidden.as_path()).expect("the rename a removal made");
    std::fs::remove_dir_all(repo.join(".git/worktrees").join(branch))
        .expect("the registration the removal ended");
    return (fixture, repo, hidden);
}

/// The add's copy of ignored files leaves out a folder under the hidden name,
/// even after its `.git` pointer is gone,
/// while copying the ordinary ignored state beside it.
#[test]
fn an_add_copy_leaves_out_an_ignored_folder_under_the_hidden_name() {
    let fixture: Fixture = fixture("hidden-left-out-copy");
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join(".gitignore"), b"worktrees/\n").expect("an ignore rule");
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("a tracked file");
    git(&fixture, &repo, &["add", "--", ".gitignore", "tracked.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=tracked"]);
    let hidden: PathBuf = repo.join("worktrees").join(a_hidden_folder_name());
    std::fs::create_dir_all(hidden.as_path()).expect("the hidden ignored folder");
    std::fs::write(hidden.join("left-behind.txt"), b"waiting\n")
        .expect("a file of the hidden folder");
    std::fs::write(repo.join("worktrees/ordinary.txt"), b"copied\n").expect("an ignored file");
    let added: Observed = observe(
        wrapped(&fixture)
            .current_dir(&repo)
            .args(["worktree", "add", "--quiet", "-b", "added", "../added"]),
        b"",
    );
    let said: String = stderr_of(&added);
    assert_eq!(added.code, Some(0), "the add runs: {said}");
    let destination: PathBuf = fixture.root.join("added");
    assert!(
        destination.join("worktrees/ordinary.txt").is_file(),
        "the ignored state beside it is copied: {said}"
    );
    assert!(
        !destination
            .join("worktrees")
            .join(a_hidden_folder_name())
            .exists(),
        "the hidden folder is left out of the copy: {said}"
    );
    remove(&fixture);
}

/// `doctor` leaves the hidden folder out and names it only,
/// if at all,
/// as waiting for deletion.
#[test]
fn doctor_leaves_the_hidden_folder_out() {
    let (fixture, repo, hidden) =
        a_worktree_left_under_the_hidden_name("hidden-left-out-doctor", "topic");
    let doctor: Observed = run_wrapped(
        &fixture,
        repo.as_path(),
        &["monochromatic-git-policy-cli", "doctor", "--every-line"],
    );
    let said: String = format!(
        "{}{}",
        String::from_utf8_lossy(doctor.stdout.as_slice()),
        stderr_of(&doctor)
    );
    assert_eq!(doctor.code, Some(0), "doctor answers: {said}");
    let hidden_text: String = hidden.display().to_string();
    let wrong: Vec<&str> = said
        .lines()
        .filter(|line| {
            return line.contains(hidden_text.as_str()) && !line.contains("waiting for deletion");
        })
        .collect();
    assert!(
        wrong.is_empty(),
        "doctor names the hidden folder only as waiting for deletion when it names it at all: {wrong:?}"
    );
    assert!(
        hidden.join("tracked.txt").is_file(),
        "doctor changes nothing: {said}"
    );
    remove(&fixture);
}

/// The landed sweep of another worktree leaves a standing hidden folder untouched.
#[test]
fn a_landed_sweep_leaves_the_hidden_folder_out() {
    let (fixture, repo, hidden) =
        a_worktree_left_under_the_hidden_name("hidden-left-out-sweep", "old");
    let landed: PathBuf = fixture.root.join("landed");
    git(
        &fixture,
        &repo,
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            landed.to_str().expect("a UTF-8 fixture path"),
            "main",
        ],
    );
    record(repo.join(".git").as_path(), landed.as_path()).expect("the record of the worktree");
    std::fs::write(landed.join("new.txt"), b"new\n").expect("a file to land");
    git(&fixture, landed.as_path(), &["add", "--", "new.txt"]);
    git(
        &fixture,
        landed.as_path(),
        &["commit", "--quiet", "--message=new"],
    );
    let merged: Observed = observe(
        &mut super::commit::wrapped_commit(
            &fixture,
            repo.as_path(),
            &["merge", "--no-edit", "--no-ff", "--message=land", "topic"],
        ),
        b"",
    );
    let said: String = stderr_of(&merged);
    assert_eq!(merged.code, Some(0), "the merge runs: {said}");
    settle_service_work(repo.as_path());
    let after: Observed = run_wrapped(&fixture, repo.as_path(), &["status", "--short"]);
    assert_eq!(after.code, Some(0), "{}", stderr_of(&after));
    assert!(
        !landed.exists(),
        "the sweep removed the landed worktree: {said}"
    );
    assert!(
        hidden.is_dir(),
        "the hidden folder stands untouched: {said}"
    );
    assert!(
        hidden.join("tracked.txt").is_file(),
        "and so does its content: {said}"
    );
    remove(&fixture);
}

/// An ordinary worktree that the program renames aside for the commit service goes without a word,
/// as Git's own removal does,
/// and above all without one about a btrfs subvolume it never was.
#[test]
fn a_removal_of_an_ordinary_worktree_names_no_subvolume() {
    let fixture: Fixture = fixture("ordinary-removal-words");
    let repo: PathBuf = repository(&fixture, std::ffi::OsStr::new("repo"));
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("a tracked file");
    git(&fixture, &repo, &["add", "--", "tracked.txt"]);
    git(&fixture, &repo, &["commit", "--quiet", "--message=tracked"]);
    for (branch, verbose) in [("told", true), ("quiet", false)] {
        let linked: PathBuf = fixture.root.join(branch);
        git(
            &fixture,
            &repo,
            &[
                "worktree",
                "add",
                "--quiet",
                "-b",
                branch,
                linked.to_str().expect("a UTF-8 fixture path"),
            ],
        );
        // What: the checked-out file is made older than the index, and Git writes that down.
        // Why:  a file as new as the index proves nothing by its times, and the program then leaves the removal to Git.
        std::fs::File::options()
            .write(true)
            .open(linked.join("tracked.txt"))
            .and_then(|file| {
                return file.set_modified(
                    std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_600_000_000),
                );
            })
            .expect("an older checked-out file");
        git(&fixture, linked.as_path(), &["update-index", "--refresh"]);
        let mut command = wrapped(&fixture);
        command
            .current_dir(&repo)
            .args(["worktree", "remove", "--"])
            .arg(linked.as_path());
        if verbose {
            command.env("MONOCHROMATIC_VERBOSE", "true");
        }
        let removed: Observed = observe(&mut command, b"");
        let said: String = stderr_of(&removed);
        assert_eq!(removed.code, Some(0), "the removal runs: {said}");
        assert!(!linked.exists(), "the worktree is gone: {said}");
        assert!(
            !said.contains("btrfs subvolume of the worktree"),
            "an ordinary folder is called no subvolume: {said}"
        );
        if verbose {
            assert!(
                said.contains("was renamed aside for the commit service"),
                "the removal took the way this control is about: {said}"
            );
        } else {
            assert_eq!(said, "", "a removal that succeeded says nothing");
        }
    }
    settle_service_work(repo.as_path());
    remove(&fixture);
}

/// `git worktree list` after an add at the hidden folder's freed path names the new worktree
/// and never the hidden folder.
#[test]
fn git_worktree_list_with_an_add_at_the_same_path_leaves_the_hidden_folder_out() {
    let (fixture, repo, hidden) =
        a_worktree_left_under_the_hidden_name("hidden-left-out-list", "old");
    let added: Observed = observe(
        wrapped(&fixture)
            .current_dir(&repo)
            .args(["worktree", "add", "--quiet", "-b", "again", "../old"]),
        b"",
    );
    let said: String = stderr_of(&added);
    assert_eq!(added.code, Some(0), "the add at the same path runs: {said}");
    let listed: String = String::from_utf8_lossy(
        git(&fixture, &repo, &["worktree", "list", "--porcelain"])
            .stdout
            .as_slice(),
    )
    .into_owned();
    let made: PathBuf = fixture.root.join("old");
    let made_text: String = made.display().to_string();
    assert!(
        listed.contains(made_text.as_str()),
        "the new worktree at the same path is listed: {listed}"
    );
    let hidden_text: String = hidden.display().to_string();
    assert!(
        !listed.contains(hidden_text.as_str()),
        "the hidden folder is never listed as a worktree: {listed}"
    );
    assert!(
        hidden.join("tracked.txt").is_file(),
        "the hidden folder stands"
    );
    remove(&fixture);
}
