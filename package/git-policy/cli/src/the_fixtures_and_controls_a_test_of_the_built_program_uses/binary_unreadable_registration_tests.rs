//! The built program with a leftover registration whose folder cannot be told (issue 7294):
//! every worktree it cannot concern is removed,
//! and one with that worktree inside it stays.

use super::commit::wrapped_commit;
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
    run_wrapped,
    stderr_of,
};
use git_policy_cli::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::record;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

/// The words of the line that names a leftover registration.
const SAID_OF_A_LEFTOVER: &str = "names no worktree";

/// What the `gitdir` record of the leftover registration is.
#[derive(Clone, Copy, Debug)]
enum Record {
    /// There is no such file,
    /// which a removal cut off inside a registration leaves.
    Missing,
    /// Bytes that are no path and no text.
    Garbage,
    /// A file this account may not read.
    Unreadable,
}

/// Make a registration's record one that names no folder.
/// Answers no when this account reads a file of mode `000` anyway,
/// as root does.
fn break_record(
    repo: &Path,
    name: &str,
    how: Record,
) -> bool {
    let gitdir: PathBuf = repo.join(".git/worktrees").join(name).join("gitdir");
    match how {
        Record::Missing => std::fs::remove_file(&gitdir).expect("no record"),
        Record::Garbage => {
            std::fs::write(&gitdir, b"\xff\xfe not a path\n").expect("a record of garbage");
        }
        Record::Unreadable => {
            std::fs::set_permissions(&gitdir, std::fs::Permissions::from_mode(0o000))
                .expect("a record nobody may read");
            return std::fs::read(&gitdir).is_err();
        }
    }
    return true;
}

fn commit_file(
    fixture: &Fixture,
    directory: &Path,
    name: &str,
    content: &str,
) {
    std::fs::write(directory.join(name), content).expect("the file to commit");
    git(fixture, directory, &["add", "--", name]);
    git(
        fixture,
        directory,
        &["commit", "--quiet", "--message", name],
    );
}

/// A repository with two worktrees,
/// `topic-a` and `topic-b`,
/// each with a commit of its own and each made as the wrapper makes one.
fn two_worktrees(label: &str) -> (Fixture, PathBuf, PathBuf, PathBuf) {
    let fixture: Fixture = fixture(label);
    let repo: PathBuf = fixture.root.join("repo");
    std::fs::create_dir(&repo).expect("the repository directory");
    git(
        &fixture,
        &repo,
        &["init", "--quiet", "--initial-branch=main"],
    );
    commit_file(&fixture, &repo, ".gitignore", ".claude/\n");
    let mut made: Vec<PathBuf> = Vec::new();
    for branch in ["topic-a", "topic-b"] {
        let path: PathBuf = fixture.root.join(branch);
        let text: &str = path.to_str().expect("a fixture path is text");
        git(
            &fixture,
            &repo,
            &["worktree", "add", "--quiet", "-b", branch, text],
        );
        record(&repo.join(".git"), &path).expect("the note of the worktree");
        commit_file(&fixture, &path, branch, "work\n");
        made.push(path);
    }
    let second: PathBuf = made.remove(1);
    return (fixture, repo, made.remove(0), second);
}

/// A registration named `leftover` whose record names no folder.
fn a_leftover(
    fixture: &Fixture,
    repo: &Path,
    how: Record,
) -> bool {
    let path: PathBuf = fixture.root.join("leftover");
    let text: &str = path.to_str().expect("a fixture path is text");
    git(
        fixture,
        repo,
        &["worktree", "add", "--quiet", "--detach", text],
    );
    return break_record(repo, "leftover", how);
}

/// Merge one branch into `main`,
/// wait for the commit service,
/// and answer what the merge and the next command said.
fn merge_and_settle(
    fixture: &Fixture,
    repo: &Path,
    branch: &str,
) -> String {
    let merged: Observed = observe(
        &mut wrapped_commit(fixture, repo, &["merge", "--no-ff", "--no-edit", branch]),
        b"",
    );
    assert_eq!(merged.code, Some(0), "{}", stderr_of(&merged));
    settle_service_work(repo);
    let later: Observed = run_wrapped(fixture, repo, &["status", "--short"]);
    return format!("{}\n{}", stderr_of(&merged), stderr_of(&later));
}

/// Both landed worktrees go as if the leftover were not there,
/// and the leftover is named once.
fn both_landed_worktrees_go(
    label: &str,
    how: Record,
) {
    let (fixture, repo, first, second) = two_worktrees(label);
    if !a_leftover(&fixture, &repo, how) {
        eprintln!("SKIPPED: this account reads a file of mode 000");
        remove(&fixture);
        return;
    }
    let mut said: String = merge_and_settle(&fixture, &repo, "topic-a");
    said.push_str(&merge_and_settle(&fixture, &repo, "topic-b"));
    assert!(!first.exists(), "the first landed worktree is gone: {said}");
    assert!(
        !second.exists(),
        "the second landed worktree is gone: {said}"
    );
    assert_eq!(
        said.matches(SAID_OF_A_LEFTOVER).count(),
        1,
        "the leftover is named once: {said}"
    );
    assert!(
        said.contains("git worktree prune"),
        "with its command: {said}"
    );
    let pruned: Observed = run_wrapped(&fixture, &repo, &["worktree", "prune", "--verbose"]);
    assert_eq!(pruned.code, Some(0), "{}", stderr_of(&pruned));
    assert!(
        !repo.join(".git/worktrees/leftover").exists(),
        "the command named clears it: {}",
        stderr_of(&pruned)
    );
    remove(&fixture);
}

#[test]
fn landed_worktrees_go_beside_a_registration_without_a_record() {
    both_landed_worktrees_go("leftover-missing", Record::Missing);
}

#[test]
fn landed_worktrees_go_beside_a_registration_whose_record_is_garbage() {
    both_landed_worktrees_go("leftover-garbage", Record::Garbage);
}

#[test]
fn landed_worktrees_go_beside_a_registration_whose_record_may_not_be_read() {
    both_landed_worktrees_go("leftover-unreadable", Record::Unreadable);
}

/// A typed removal takes a worktree beside each kind of leftover.
#[test]
fn a_typed_removal_goes_beside_a_leftover_registration() {
    for (label, how) in [
        ("leftover-typed-missing", Record::Missing),
        ("leftover-typed-garbage", Record::Garbage),
        ("leftover-typed-unreadable", Record::Unreadable),
    ] {
        let (fixture, repo, first, _second) = two_worktrees(label);
        if a_leftover(&fixture, &repo, how) {
            let observed: Observed =
                run_wrapped(&fixture, &repo, &["worktree", "remove", "../topic-a"]);
            assert_eq!(observed.code, Some(0), "{how:?}: {}", stderr_of(&observed));
            assert!(!first.exists(), "{how:?}: {}", stderr_of(&observed));
        }
        remove(&fixture);
    }
}

/// The registration that cannot be told is of a worktree inside `topic-a`,
/// under an ignored folder where no other check looks:
/// `topic-a` stays with that worktree's files,
/// typed and after its branch landed,
/// while `topic-b` goes.
#[test]
fn a_worktree_inside_whose_record_names_no_folder_keeps_the_outer_one() {
    for (label, how) in [
        ("leftover-inside-missing", Record::Missing),
        ("leftover-inside-garbage", Record::Garbage),
        ("leftover-inside-unreadable", Record::Unreadable),
    ] {
        let (fixture, repo, first, second) = two_worktrees(label);
        let inside: PathBuf = first.join(".claude/worktrees/nested");
        let text: &str = inside.to_str().expect("a fixture path is text");
        git(
            &fixture,
            &first,
            &["worktree", "add", "--quiet", "--detach", text],
        );
        std::fs::write(inside.join("draft"), "nobody else has this\n").expect("work inside");
        if break_record(&repo, "nested", how) {
            let typed: Observed =
                run_wrapped(&fixture, &repo, &["worktree", "remove", "../topic-a"]);
            let refused: String = stderr_of(&typed);
            assert_ne!(typed.code, Some(0), "{how:?}: {refused}");
            assert!(
                refused.contains("is inside it") && refused.contains(text),
                "{how:?}: {refused}"
            );
            let mut said: String = merge_and_settle(&fixture, &repo, "topic-a");
            said.push_str(&merge_and_settle(&fixture, &repo, "topic-b"));
            assert!(inside.join("draft").exists(), "{how:?}: {said}");
            assert!(first.join("topic-a").exists(), "{how:?}: {said}");
            assert!(!second.exists(), "{how:?}: {said}");
            // The command the leftover's line names for a folder that still stands.
            if !matches!(how, Record::Unreadable) {
                let repaired: Observed =
                    run_wrapped(&fixture, &repo, &["worktree", "repair", text]);
                assert_eq!(repaired.code, Some(0), "{how:?}: {}", stderr_of(&repaired));
                let record: String =
                    std::fs::read_to_string(repo.join(".git/worktrees/nested/gitdir"))
                        .expect("repair writes the record again");
                assert!(record.contains("nested"), "{how:?}: {record}");
            }
        }
        remove(&fixture);
    }
}

/// The typed removals the wrapper hands to real Git without its own walk keep it too:
/// one typed with the copy opt-out,
/// one whose name a second registration ends in,
/// ignoring case,
/// and one typed from outside every worktree.
#[test]
fn a_removal_git_alone_performs_keeps_a_worktree_inside_whose_record_is_gone() {
    let (fixture, repo, first, _second) = two_worktrees("leftover-git-alone");
    let inside: PathBuf = first.join(".claude/worktrees/nested");
    let text: &str = inside.to_str().expect("a fixture path is text");
    git(
        &fixture,
        &first,
        &["worktree", "add", "--quiet", "--detach", text],
    );
    std::fs::write(inside.join("draft"), "nobody else has this\n").expect("work inside");
    assert!(break_record(&repo, "nested", Record::Missing));
    let twin: PathBuf = fixture.root.join("elsewhere/TOPIC-A");
    git(
        &fixture,
        &repo,
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            twin.to_str().expect("a fixture path is text"),
        ],
    );
    let git_dir: String = format!("--git-dir={}", repo.join(".git").display());
    let target: &str = first.to_str().expect("a fixture path is text");
    let from_outside: [&str; 4] = [git_dir.as_str(), "worktree", "remove", target];
    let ambiguous: [&str; 3] = ["worktree", "remove", "topic-a"];
    let opted_out: [&str; 4] = ["worktree", "remove", "--no-enforce-worktree-copy", target];
    for (directory, arguments) in [
        (repo.as_path(), opted_out.as_slice()),
        (repo.as_path(), ambiguous.as_slice()),
        (fixture.root.as_path(), from_outside.as_slice()),
    ] {
        let typed: Observed = run_wrapped(&fixture, directory, arguments);
        let said: String = stderr_of(&typed);
        assert_ne!(typed.code, Some(0), "{arguments:?}: {said}");
        assert!(said.contains("is inside it"), "{arguments:?}: {said}");
        assert!(inside.join("draft").exists(), "{arguments:?}: {said}");
    }
    remove(&fixture);
}
