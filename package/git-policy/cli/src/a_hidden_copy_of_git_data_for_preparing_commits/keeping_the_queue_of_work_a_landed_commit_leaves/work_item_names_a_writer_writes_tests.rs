//! Controls of the names one queued item says its writer writes:
//! a filling's record,
//! which names the build directory it fills,
//! and a relink's record,
//! which names tools and no path.

use super::*;
// What:     `use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::{fixture, remove, repository, test_support_wait_bounds};`
//           imports the fixture maker and the helper that removes it.
// Why:      A control writes a real queue and a real worktree, so it takes the same fixture every
//           control of this crate takes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fixture, remove, repository } from '../test_support';
// ```
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
// What:     `use std::path::{Path, PathBuf};` imports the borrowed path type and its owned sibling.
// Why:      The filling's paths are built inside a fixture and read as borrowed ones.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '../paths';
// ```
use std::path::{
    Path,
    PathBuf,
};

/// A repository with one tracked file,
/// and the worktree a queue item names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aWorktree(root: string): string;
/// ```
fn a_worktree(root: &Path) -> PathBuf {
    let repo: PathBuf = repository(root, "repo");
    std::fs::write(repo.join("tracked.txt"), b"tracked\n").expect("tracked");
    return repo;
}

/// What:
///  A filling's record names the build directory it fills,
///  and the staging name it moves the worktree's own state into,
///  as the first names below the worktree.
/// Why:
///  Those paths are what a removal holds a folder at a freed name to,
///  and a record that names the worktree and no path would leave every folder where it stands;
///  the record is the one the add itself writes,
///  so the control reads what a real hand-over holds.
#[test]
fn a_filling_s_record_names_the_names_it_writes_at_the_top_of_the_worktree() {
    let root: PathBuf = fixture("writer-names-prewarm");
    let repo: PathBuf = a_worktree(root.as_path());
    let worktree: PathBuf = root.join("wt");
    std::fs::create_dir_all(worktree.as_path()).expect("the worktree");
    let entries: Vec<PrewarmEntry> = vec![
        PrewarmEntry {
            root: worktree.join("one"),
            from: Some(root.join("build-of-one")),
            to: worktree.join(".cache/cli-git-cargo-build/one"),
            members: vec![String::from("one")],
            staged_in: None,
        },
        PrewarmEntry {
            root: worktree.join("two"),
            from: None,
            to: worktree.join("target"),
            members: vec![String::from("two")],
            staged_in: Some(worktree.join("target.cli-git-staged")),
        },
    ];
    let item: WorkItem = crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm::item_of(
        repo.join(".git").as_path(),
        worktree.as_path(),
        entries.as_slice(),
    )
    .expect("the record a filling is queued as");
    assert_eq!(
        the_names_a_writer_writes(&item),
        Some(vec![
            std::ffi::OsString::from(".cache"),
            std::ffi::OsString::from("target"),
            std::ffi::OsString::from("target.cli-git-staged"),
        ]),
        "the record names the build directories and the staging name at the top of the worktree"
    );
    remove(root.as_path());
}

/// What:
///  A relink's record names the tools it runs and no path,
///  so it answers nothing.
/// Why:
///  `pnpm install` and `chromapm install` decide which names they write,
///  and no record of this program says what those are;
///  an answer of "no names" would make the removal take a folder nothing accounted for.
#[test]
fn a_relink_s_record_names_no_path_and_answers_nothing() {
    let root: PathBuf = fixture("writer-names-relink");
    let repo: PathBuf = a_worktree(root.as_path());
    let entry: crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkEntry =
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkEntry {
            root: root.join("wt"),
            search_path: crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::SearchPathOfTheAdd::Unset,
            tools: vec![monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_relink_here::RelinkTool::Pnpm],
            proof: crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::RelinkProof::LinkedWorktree,
        };
    let item: WorkItem = crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_work_item::item_of(
        repo.join(".git").as_path(),
        root.join("wt").as_path(),
        &entry,
        &Ok(std::path::PathBuf::from(root.as_path())),
    )
    .expect("the record a relink is queued as");
    assert_eq!(
        the_names_a_writer_writes(&item),
        None,
        "a relink's record names tools and no name at the top of the worktree"
    );
    // A record of another kind writes nothing into a worktree, so it answers nothing either.
    let mut review: WorkItem = item.clone();
    review.kind = WorkKind::Review;
    assert_eq!(the_names_a_writer_writes(&review), None);
    remove(root.as_path());
}
