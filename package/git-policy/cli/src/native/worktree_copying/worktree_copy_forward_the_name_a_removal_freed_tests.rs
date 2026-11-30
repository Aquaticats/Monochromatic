//! Controls of the name a served removal freed:
//! a worktree this program removed around a volume someone else put inside it,
//! and a folder that stands at that name without the removal having left it.

use super::*;
use crate::fs_btrfs_ioctl::subvolume_create_at;
use crate::fs_btrfs_test_support::btrfs_fixture;
use crate::test_support::{
    REAL_GIT,
    git,
    isolated_overlay,
    remove,
    repository,
};
use crate::worktree_command_facts::RemovePlan;
use crate::worktree_removal_the_folder_a_removal_left::TheRecordsPresent;
use crate::worktree_removal_the_folder_a_removal_left::the_folder_a_removal_left;
use std::path::{
    Path,
    PathBuf,
};

/// Text arguments as owned operating-system arguments.
fn arguments(values: &[&str]) -> Vec<OsString> {
    return values.iter().map(OsString::from).collect();
}

/// The identity of the main worktree of a repository.
fn main_identity(
    main: &Path,
    common: &Path,
) -> WorktreeIdentity {
    return WorktreeIdentity::MainWorktree {
        common_dir: common.to_path_buf(),
        git_dir: common.to_path_buf(),
        worktree_root: main.to_path_buf(),
    };
}

/// A repository with one tracked file,
/// and its canonical root and common directory.
fn a_repository(root: &Path) -> (PathBuf, PathBuf) {
    let main: PathBuf = repository(root, "main");
    std::fs::write(main.join("tracked.txt"), b"tracked\n").expect("tracked");
    git(main.as_path(), &["add", "--", "tracked.txt"]);
    git(main.as_path(), &["commit", "--quiet", "--message=tracked"]);
    let common: PathBuf = std::fs::canonicalize(main.join(".git")).expect("common");
    return (std::fs::canonicalize(main).expect("canonical main"), common);
}

/// What:
///  A worktree that holds a volume this program did not make is removed around it:
///  the command finishes,
///  the volume and the directory that leads to it stand,
///  and nothing of the volume changed.
/// Why:
///  This is the design's own answer for such a worktree (the decision of 2026-11-12,
///  "Remove around it");
///  the removal looked at the name it freed before it answered and said what it left,
///  so the run must not read that folder a second time as one a program outside wrote into.
///  The volume is a subvolume,
///  which needs a btrfs fixture root,
///  and the same route runs for a mount point (`binary_worktree_removal_around_a_volume_tests.rs`).
#[test]
fn a_removal_around_a_volume_that_stands_answers_success_and_is_not_read_as_a_writer() {
    let Some(root): Option<PathBuf> = btrfs_fixture("forward-removal-around-a-volume") else {
        return;
    };
    let (main, common): (PathBuf, PathBuf) = a_repository(root.as_path());
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../wt"],
    );
    let worktree: PathBuf = std::fs::canonicalize(root.join("wt")).expect("canonical worktree");
    let volume: PathBuf = worktree.join("snap");
    subvolume_create_at(volume.as_path()).expect("a subvolume this program did not make");
    std::fs::write(volume.join("kept.txt"), b"what someone put there\n").expect("a kept file");
    let facts: CopyFacts = CopyFacts {
        identity: main_identity(main.as_path(), common.as_path()),
        common_dir: Some(common.clone()),
        creates: false,
        destination: None,
        add_plan: None,
        remove_plan: Some(RemovePlan {
            target: worktree.clone(),
            operand: worktree.clone().into_os_string(),
            force: true,
        }),
        removal_target: Some(worktree.clone()),
        removal_force: 1,
        quiet: false,
    };
    let finished: ForwardedRun = run_forwarded_git_with_its_own_steps(
        Path::new(REAL_GIT),
        arguments(&[
            "-C",
            main.to_str().expect("utf8"),
            "worktree",
            "remove",
            "--force",
            worktree.to_str().expect("utf8"),
        ])
        .as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        TheRunsOwnSteps {
            the_bound_slots_removal:
                &crate::worktree_removal_of_a_bound_clone::the_removal_of_a_bound_clone,
            stop_units: &|_about: &WorktreeAboutToGo| {},
        },
        &crate::testing::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    // What:     what the look at the freed name answers now that the command has ended.
    // Why:      this is the same reading the served run makes, so it says whether the folder standing there
    //           would have been read as one a program outside wrote into.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.error('the look says: ' + theFolderARemovalLeft(worktree, records));
    // ```
    let records: TheRecordsPresent<'_> = TheRecordsPresent {
        common_dir: common.as_path(),
    };
    eprintln!(
        "the look at the freed name answers: {:?}",
        the_folder_a_removal_left(worktree.as_path(), &records)
    );
    assert_eq!(
        finished,
        ForwardedRun::Ran(0),
        "a worktree removed around a volume someone else put there finished"
    );
    assert!(
        worktree.is_dir(),
        "the worktree's root stands because the volume stands in it"
    );
    assert!(
        volume.join("kept.txt").is_file(),
        "nothing of the volume was touched"
    );
    remove(root.as_path());
}
