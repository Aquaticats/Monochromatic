//! The two listings a package repair is given by the program and never reads itself:
//! the tracked manifests,
//! named from the top of the worktree whatever pathspec modes the caller set,
//! and read as a job of the process's blocking pool rather than on the task that polls the repairs.
//!
//! They stand beside the Git facts a repair is given,
//! because every one of them runs the real Git through the program's own context and fixture commands,
//! and a file the placement data places in `fix-packages-after-copying-a-folder` may name neither
//! (`doc/planning/cli-git-source-layout-target-tree.md`,
//! section "Tests that name a higher crate").

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_workspaces::MANIFEST;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::PATIENCE;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::parallel_test_support::hold_the_only_place;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::the_git_facts_a_package_repair_is_given::manifest_directories_awaiting;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::the_switch_that_turns_the_answers_off::SWITCH_VARIABLE;
use crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::{
    recorded_starts,
    recording_context,
};
use std::path::PathBuf;

/// The tracked manifests are named from the top of the worktree and found whatever pathspec modes the caller set:
/// a caller whose `-C` moved Git into a subdirectory must still be answered with `sub/Cargo.toml`,
/// because every name is joined to the destination root.
#[test]
fn the_manifest_listing_answers_from_the_top_under_the_callers_prefix_and_modes() {
    let root: PathBuf = fixture("cargo-manifests-nested-c");
    let destination: PathBuf = repository(root.as_path(), "destination");
    std::fs::create_dir(destination.join("sub")).expect("sub directory");
    std::fs::write(
        destination.join("sub/Cargo.toml"),
        b"[package]\nname = \"sub\"\n",
    )
    .expect("manifest");
    git(destination.as_path(), &["add", "--", "sub/Cargo.toml"]);
    // The caller wrote `-C <destination>/sub`, and two glob modes that disagree in its environment.
    let mut context = git_context();
    context.global_prefix = vec![
        std::ffi::OsString::from("-C"),
        destination.join("sub").into_os_string(),
    ];
    context.overlay.push((
        std::ffi::OsString::from("GIT_GLOB_PATHSPECS"),
        std::ffi::OsString::from("1"),
    ));
    context.overlay.push((
        std::ffi::OsString::from("GIT_NOGLOB_PATHSPECS"),
        std::ffi::OsString::from("1"),
    ));
    let directories: Vec<PathBuf> = run_on_runtime(manifest_directories_awaiting(
        &context,
        destination.as_path(),
    ))
    .expect("this process's runtime starts")
    .expect("the tracked manifests are listed");
    assert_eq!(
        directories,
        vec![destination.join("sub")],
        "the manifest below the top is found by its repository-relative name"
    );
    remove(root.as_path());
}

/// What:
///  The tracked manifests are read as a job of the process's blocking pool,
///  never on the task that polls the three repairs.
/// Why:
///  Whether a listed path is a regular file is a storage question,
/// and this reading shares its task with the pnpm repair's quiet window and ceiling:
/// a filesystem that stops answering would then stop those limits with it
/// (`package_repair_cargo_workspaces.rs`,
/// `directories_of_the_listing`).
///  A control holds the process's only place,
/// so it proves the reading reached the bound by asking for it.
///  The bound belongs to the whole process and is made once,
///  by whichever job asks first,
///  so the body runs in a child of this test binary where this control is that job:
///  in the run's own process another test may have made the budget already,
///  and then the bound this control states changes nothing (issue 6477).
#[test]
fn the_manifest_directories_are_read_as_a_job_of_the_pool() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_manifest_directories_are_read_as_a_job_of_the_pool",
        || {
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::hold_the_blocking_jobs_to(1);
            assert_eq!(
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::budgeted_blocking_jobs(),
                1,
                "this control is the first to ask for the process's places, so the bound is the one it states"
            );
            let root: PathBuf = fixture("cargo-manifest-place");
            let worktree: PathBuf = repository(root.as_path(), "worktree");
            std::fs::write(worktree.join(MANIFEST), b"").expect("manifest");
            std::fs::create_dir_all(worktree.join("member")).expect("member directory");
            std::fs::write(worktree.join("member").join(MANIFEST), b"").expect("member manifest");
            let _staged: String = git_text(
                worktree.as_path(),
                &["add", "--", MANIFEST, "member/Cargo.toml"],
            );
            let (_given_back, finished) = hold_the_only_place();
            let git = git_context();
            let destination: PathBuf = worktree.clone();
            let reading = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime(async move {
                return manifest_directories_awaiting(&git, destination.as_path()).await;
            });
            assert!(
                reading.is_some(),
                "this process's runtime has a worker of its own"
            );
            let asked: bool = finished
                .recv_timeout(PATIENCE)
                .expect("the control that holds the only place answered");
            remove(&root);
            assert!(
                asked,
                "the tracked manifests were read without asking for a place of the process's bound on blocking jobs, so the reading ran on the task that polls the repairs"
            );
        },
    );
}

/// What:
///  The manifest listing of a plain checkout starts no Git process:
///  the in-process reader answers it from the index.
/// Why:
///  An add repairs the packages of the new worktree,
///  and the listing's answer stands in the index the add has just written.
///  The pathspec is written here and by the reader,
///  and this control fails when the two differ.
///  The recording Git's context switches the readers off,
///  so this control takes the switch out again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(await manifestDirectories(git, destination)).toEqual([root, member]); expect(starts('ls-files')).toEqual([]);
/// ```
#[test]
fn the_manifest_listing_of_a_plain_checkout_starts_no_git() {
    let root: PathBuf = fixture("cargo-manifests-no-git-start");
    let destination: PathBuf = repository(root.as_path(), "destination");
    std::fs::write(destination.join(MANIFEST), b"").expect("manifest");
    std::fs::create_dir(destination.join("member")).expect("member directory");
    std::fs::write(destination.join("member").join(MANIFEST), b"").expect("member manifest");
    git(
        destination.as_path(),
        &["add", "--", MANIFEST, "member/Cargo.toml"],
    );
    let (mut context, log) = recording_context(root.as_path());
    context
        .overlay
        .retain(|(name, _value)| return name != SWITCH_VARIABLE);
    let directories: Vec<PathBuf> = run_on_runtime(manifest_directories_awaiting(
        &context,
        destination.as_path(),
    ))
    .expect("this process's runtime starts")
    .expect("the tracked manifests are listed");
    assert_eq!(
        directories,
        vec![destination.clone(), destination.join("member")]
    );
    assert_eq!(
        recorded_starts(log.as_path())
            .into_iter()
            .filter(|start| return start.contains("ls-files"))
            .collect::<Vec<String>>(),
        Vec::<String>::new()
    );
    remove(root.as_path());
}
