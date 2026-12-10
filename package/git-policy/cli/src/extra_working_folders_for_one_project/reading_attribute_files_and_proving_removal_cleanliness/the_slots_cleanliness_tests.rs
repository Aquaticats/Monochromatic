//! Controls for Git's own cleanliness reading at a slot:
//! a clean worktree,
//! one holding a modified tracked file,
//! and one holding an untracked file.
//! Why the three:
//!  Git's removal refuses both kinds of change with the same sentence and
//!  deletes a clean worktree without a force
//!  (`builtin/worktree.c:1464` at Git `v2.56.1`),
//!  so each arm is a state a person meets.

use super::*;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use std::path::PathBuf;

/// What:
///  One repository with one commit and one linked worktree of it,
///  whose registration is the one Git made.
/// Why:
///  The proof reads the registration's index and `HEAD`,
///  so a fixture that writes a registration by hand would prove something no
///  worktree meets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [root, worktree, registration] = aRepositoryAndItsWorktree('cleanliness');
/// ```
fn a_repository_and_its_worktree(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let repository: PathBuf = root.join("repo");
    std::fs::create_dir_all(repository.as_path()).expect("the repository folder");
    git(repository.as_path(), &["init", "--quiet"]);
    std::fs::write(repository.join("a.txt"), b"one\n").expect("the tracked file writes");
    std::fs::write(repository.join("b.txt"), b"gone soon\n")
        .expect("the second tracked file writes");
    git(repository.as_path(), &["add", "a.txt", "b.txt"]);
    git(repository.as_path(), &["commit", "--quiet", "-m", "one"]);
    let worktree: PathBuf = root.join("worktree");
    git(
        repository.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "--detach",
            worktree.to_str().expect("the fixture path is text"),
        ],
    );
    let registration: PathBuf = repository.join(".git/worktrees/worktree");
    return (root, worktree, registration);
}

/// One reading of the three places a cleanliness check needs.
pub(super) fn the_places<'a>(
    slot: &'a Path,
    registration: &'a Path,
    common_dir: &'a Path,
) -> TheSlotToCheck<'a> {
    return TheSlotToCheck {
        slot,
        registration,
        common_dir,
    };
}

/// What:
///  Each change the arms put at a slot is refused by this reading and by stock
///  Git's own removal of a plain worktree of the same repository:
///  a staged modification,
///  a staged deletion,
///  a modified file,
///  and an untracked file.
/// Why:
///  The reading has to be Git's own rule,
///  and issue 6674 recorded the opposite
///  for the staged cases on a reading of Git's source that no release from
///  `v2.35.0` to `v2.56.1` holds:
///  `check_clean_worktree` runs `git status --porcelain
///  --ignore-submodules=none` at the worktree (`builtin/worktree.c:1390` at Git
///  `v2.56.1`),
///  and that listing holds a staged change.
///  So the premise is taken from a real invocation here,
///  beside the reading it decides,
///  and a future Git that deletes such a worktree fails this control before an
///  arm reports the wrapper as the one that changed its mind.
#[test]
fn each_change_gits_own_removal_refuses_is_not_clean() {
    for case in [
        "staged-modification",
        "staged-deletion",
        "modified",
        "untracked",
    ] {
        let (root, worktree, registration) = a_repository_and_its_worktree(case);
        let repository: PathBuf = root.join("repo");
        let common: PathBuf = repository.join(".git");
        // A plain worktree of the same repository, changed the same way: stock Git's own removal runs on that one,
        // because a clone at a slot is never handed to it.
        let plain: PathBuf = root.join("plain");
        git(
            repository.as_path(),
            &[
                "worktree",
                "add",
                "--quiet",
                "--detach",
                plain.to_str().expect("the fixture path is text"),
            ],
        );
        for changed in [&worktree, &plain] {
            let slot: PathBuf = changed.clone();
            match case {
                "staged-modification" => {
                    std::fs::write(slot.join("a.txt"), b"staged\n").expect("the edit writes");
                    git(slot.as_path(), &["add", "a.txt"]);
                }
                "staged-deletion" => {
                    git(slot.as_path(), &["rm", "--quiet", "b.txt"]);
                }
                "modified" => {
                    std::fs::write(slot.join("a.txt"), b"changed\n").expect("the edit writes");
                }
                _ => {
                    std::fs::write(slot.join("new.txt"), b"new\n").expect("the file writes");
                }
            }
        }
        let removed: std::process::Output = git_output(
            repository.as_path(),
            &[
                "worktree",
                "remove",
                plain.to_str().expect("the fixture path is text"),
            ],
        );
        assert_eq!(
            removed.status.code(),
            Some(128),
            "stock Git's own removal refuses a worktree with a {case}: {:?}",
            String::from_utf8_lossy(removed.stderr.as_slice())
        );
        let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
            git_context();
        let reading = TheLiveCleanliness {
            context: &context,
        };
        let refused: CleanRefusal = reading
            .the_slot_is_clean(&the_places(
                worktree.as_path(),
                registration.as_path(),
                common.as_path(),
            ))
            .expect_err("the reading refuses what Git's own removal refuses");
        let named: &str = match case {
            "staged-deletion" => "b.txt",
            "untracked" => "new.txt",
            _ => "a.txt",
        };
        assert!(
            refused.reason.contains(named),
            "the refusal names the change a person left ({case}): {refused}"
        );
        // Two plain worktrees hold the state, so the removal that refused one leaves the other for the fixture's own
        // cleanup, which needs the force it names.
        git(
            repository.as_path(),
            &[
                "worktree",
                "remove",
                "--force",
                plain.to_str().expect("the fixture path is text"),
            ],
        );
        remove(root.as_path());
    }
}

/// What:
///  A worktree Git would delete without a force is proved clean,
///  and one holding a modified tracked file or an untracked file is not.
/// Why:
///  The refusal is what stops a removal without force from destroying files a
///  person never committed,
///  and a reading that answered clean for either change would take them.
#[test]
fn a_worktree_with_changes_is_not_clean() {
    let (root, worktree, registration) = a_repository_and_its_worktree("cleanliness-changes");
    let common: PathBuf = root.join("repo/.git");
    let context: crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext =
        git_context();
    let reading = TheLiveCleanliness {
        context: &context,
    };
    let untouched = reading.the_slot_is_clean(&the_places(
        worktree.as_path(),
        registration.as_path(),
        common.as_path(),
    ));
    assert!(
        untouched.is_ok(),
        "a worktree Git added and nobody touched is clean: {untouched:?}"
    );
    std::fs::write(worktree.join("a.txt"), b"changed\n").expect("the edit writes");
    let modified: CleanRefusal = reading
        .the_slot_is_clean(&the_places(
            worktree.as_path(),
            registration.as_path(),
            common.as_path(),
        ))
        .expect_err("a modified tracked file is not clean");
    assert!(modified.reason.contains("a.txt"), "{modified}");
    assert_eq!(
        modified.kind,
        crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusalKind::FileChanged
    );
    std::fs::write(worktree.join("a.txt"), b"one\n").expect("the file is put back");
    std::fs::write(worktree.join("new.txt"), b"untracked\n").expect("the untracked file writes");
    let untracked: CleanRefusal = reading
        .the_slot_is_clean(&the_places(
            worktree.as_path(),
            registration.as_path(),
            common.as_path(),
        ))
        .expect_err("an untracked file is not clean");
    assert!(untracked.reason.contains("new.txt"), "{untracked}");
    assert_eq!(
        untracked.kind,
        crate::running_the_real_git_program::deciding_whether_one_worktree_is_clean_enough_to_copy_from::worktree_clean_stat_verdicts::CleanRefusalKind::Untracked
    );
    remove(root.as_path());
}
