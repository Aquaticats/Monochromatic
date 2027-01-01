//! Controls of the name a served removal freed:
//! a worktree this program removed around a volume someone else put inside it,
//! and a folder that stands at that name without the removal having left it.

use super::*;
// What:     `use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_create_at;` imports the kernel call that makes a
//           subvolume, which is what a volume this program did not make is in the control below.
// Why:      The volume has to be a real one, because the removal's pass asks the kernel what each
//           entry is and never a list of names.
//
// In TS you'd write (pseudocode):
// ```ts
// import { subvolumeCreateAt } from '../fs_btrfs_ioctl';
// ```
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_create_at;
// What:     `use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_btrfs_fixture_root_a_run_states::btrfs_fixture;` imports the fixture root a control
//           that needs the btrfs ioctls is given, and the loud report where there is none.
// Why:      A subvolume can be made only on btrfs, so the control names its fixture and returns
//           where this run acknowledged that there is none.
//
// In TS you'd write (pseudocode):
// ```ts
// import { btrfsFixture } from '../fs_btrfs_test_support';
// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_btrfs_fixture_root_a_run_states::btrfs_fixture;
// What:     `use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::{
    REAL_GIT,
    fixture,
    git,
    isolated_overlay,
    remove,
    repository,
};`
//           imports the fixture maker and the helpers that start real Git hermetically.
// Why:      The route is served through real Git, so the control makes the repository,
//           its worktree and its endings the way every other control of this folder does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { REAL_GIT, fixture, git, isolatedOverlay, remove, repository } from '../test_support';
// ```
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::REAL_GIT;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
// What:     `use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;` imports the shape of the repository a
//           forwarded command runs in.
// Why:      The facts of one invocation say which worktree the command stands in.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { WorktreeIdentity } from '../worktree_identity';
// ```
use crate::running_the_real_git_program::the_repository_locations_and_worktree_command_plans_of_one_command::worktree_identity::WorktreeIdentity;
// What:     `use crate::the_background_commit_helper::ending_the_service_of_a_worktree_a_removal_took_away::worktree_removal_stops_units::WorktreeAboutToGo;` imports the worktree a
//           removal is about to take, which the run's stop step is handed.
// Why:      The step a control hands in must have the signature the run calls it with, and this
//           control's step does nothing.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { WorktreeAboutToGo } from '../worktree_removal_stops_units';
// ```
use crate::the_background_commit_helper::ending_the_service_of_a_worktree_a_removal_took_away::worktree_removal_stops_units::WorktreeAboutToGo;
// What:     `use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward::{TheRunsOwnSteps,
//           run_forwarded_git_with_its_own_steps};` imports the run this control serves, and the
//           two steps it is handed.
// Why:      The look at the freed name is made inside that run, so the control reaches it by
//           running the same function the release reaches.
//
// In TS you'd write (pseudocode):
// ```ts
// import { type TheRunsOwnSteps, runForwardedGitWithItsOwnSteps } from './worktree_copy_forward';
// ```
use crate::what_happens_when_you_type_a_command::reading_a_typed_command_and_deciding_what_runs::worktree_copy_forward::{
    TheRunsOwnSteps,
    run_forwarded_git_with_its_own_steps,
};
// What:     `use std::ffi::OsString;` imports an owned operating-system string, which a command line
//           is made of. Its borrowed sibling is `&OsStr`; the UTF-8 pair is `String`/`&str`.
// Why:      The arguments of a run are handed as owned strings, so the control builds them as ones.
//
// In TS you'd write (pseudocode):
// ```ts
// // No 1:1 equivalent — a string that may hold any bytes.
// ```
use std::ffi::OsString;
// What:     `use std::path::{Path, PathBuf};` imports the borrowed path type and its owned sibling.
// Why:      A fixture's directories are made once and read as borrowed paths, and the canonical
//           worktree a removal names is an owned one.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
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
        removal_settings: Vec::new(),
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
                &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_of_a_bound_clone::the_removal_of_a_bound_clone,
            stop_units: &|_about: &WorktreeAboutToGo| {},
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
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

/// What:
///  A folder that stands at the name the person typed,
///  which Git did not remove and no record of this program names,
///  survives a removal that ended well,
///  and the command reports Git's own success.
/// Why:
///  This is the second case of the second-pass read's M1:
///  under `core.ignorecase` Git's suffix match picks a registered worktree whose path differs from
///  the typed name only by case (`find_worktree_by_suffix` compares with `fspathcmp`,
///  which folds ASCII case when `core.ignorecase` is set,
///  Git `v2.56.1`'s `worktree.c`),
///  while the wrapper compares the bytes.
///  The wrapper therefore serves nothing for the typed name,
///  and a folder of the operand's own spelling that happens to stand there is another person's:
///  before this control's round the plan fell back to that folder,
///  so the look after Git's removal deleted it.
#[test]
fn a_folder_git_did_not_remove_is_kept_and_the_run_reports_gits_own_success() {
    let root: PathBuf = fixture("forward-removal-case-folding");
    let (main, common): (PathBuf, PathBuf) = a_repository(root.as_path());
    // What: the setting that makes Git's suffix match fold the case of the typed name.
    // Why:  it is what a case-insensitive filesystem sets, and this control needs Git to pick a
    //       worktree whose registered path differs from the typed name.
    git(main.as_path(), &["config", "core.ignorecase", "true"]);
    git(
        main.as_path(),
        &["worktree", "add", "--quiet", "-b", "topic", "../hotfix"],
    );
    let registered: PathBuf = std::fs::canonicalize(root.join("hotfix")).expect("the worktree");
    // What: a folder of the typed name's own spelling, holding a person's file.
    // Why:  no registration names it and Git removes another directory, so nothing of it is this
    //       removal's to delete; it stands in the command's start directory, which is where the typed
    //       name resolves.
    let unrelated: PathBuf = main.join("Hotfix");
    std::fs::create_dir_all(unrelated.as_path()).expect("a folder beside the worktree");
    std::fs::write(unrelated.join("mine.txt"), b"bytes only I wrote\n").expect("a person's file");
    let argv: Vec<OsString> = arguments(&[
        "-C",
        main.to_str().expect("utf8"),
        "worktree",
        "remove",
        "Hotfix",
    ]);
    // What: the plan the entry reads for this command, which is the plan the look acts on.
    // Why:  the look is owed only where the plan names the worktree Git removes, and this control has
    //       to run the real planner rather than hand itself the answer.
    let plan: Option<RemovePlan> = crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_plan::parse_remove_plan(
        argv.as_slice(),
        2,
        main.as_path(),
        Some(common.as_path()),
    );
    let facts: CopyFacts = CopyFacts {
        identity: main_identity(main.as_path(), common.as_path()),
        common_dir: Some(common.clone()),
        creates: false,
        destination: None,
        add_plan: None,
        remove_plan: plan,
        removal_target: crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_plan::parse_removal_target(
            argv.as_slice(),
            2,
            Some(main.as_path()),
            Some(common.as_path()),
        ),
        removal_force: 0,
        removal_settings: Vec::new(),
        quiet: false,
    };
    let finished: ForwardedRun = run_forwarded_git_with_its_own_steps(
        Path::new(REAL_GIT),
        argv.as_slice(),
        isolated_overlay().as_slice(),
        Some(&facts),
        TheRunsOwnSteps {
            the_bound_slots_removal:
                &crate::extra_working_folders_for_one_project::copying_ignored_files_around_one_git_command::worktree_removal_of_a_bound_clone::the_removal_of_a_bound_clone,
            stop_units: &|_about: &WorktreeAboutToGo| {},
        },
        &crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::an_arm_that_ends_nothing::TheArmThatEndsNothing,
    );
    assert_eq!(
        finished,
        ForwardedRun::Ran(0),
        "Git removed the worktree its own suffix match picked, and the wrapper reported its success"
    );
    assert!(
        !registered.exists(),
        "the worktree Git's own reading picked is the one that went"
    );
    assert!(
        unrelated.join("mine.txt").is_file(),
        "the folder of the typed name's own spelling stands with the person's bytes in it"
    );
    remove(root.as_path());
}
