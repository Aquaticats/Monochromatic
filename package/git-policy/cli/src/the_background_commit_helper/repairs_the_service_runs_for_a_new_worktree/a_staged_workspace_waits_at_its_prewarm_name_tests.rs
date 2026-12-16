//! A build directory the copy carried is moved aside before the add answers,
//! and the worktree's own state waits at the prewarm name.
//!
//! It stands beside the file that names a prewarm entry's staging folder,
//! because the control compares the folder it found with that name and nothing else may type it,
//! and a file the placement data places in `fix-packages-after-copying-a-folder` may name no program file
//! (`doc/planning/cli-git-source-layout-target-tree.md`,
//! section "Tests that name a higher crate").

use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_one_workspace::CargoTool;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_one_workspace::Done;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_one_workspace::repair_workspace_awaiting;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_workspaces::Workspace;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::the_cargo_repair_of_a_worktree_tests::metadata_of;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::the_cargo_repair_of_a_worktree_tests::recording_cargo;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_answers::ToolLimits;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_names::staging_of;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::the_cargo_repair_of_a_worktree_tests::A_NOTICE_WRITE_NO_CONTROL_REACHES;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::the_cargo_repair_of_a_worktree_tests::A_START_NO_CONTROL_REACHES;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::the_cargo_repair_of_a_worktree_tests::NO_NOTICE_INSIDE_A_CONTROL;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;

/// What:
///  A build directory inside the worktree that the copy carried is moved aside before the add answers,
/// in one rename and with no Cargo run at all,
/// and the workspace is handed over as an entry whose own state is staged.
/// Why:
///   This is the positive control of the test above:
/// the same stand-in records a Cargo run for the worktree whose build directory is absent,
/// and records none at all where the copy carried state a build could trust.
/// Cargo would treat that state as fresh,
///  so it must be out of the way before the add returns,
/// and the rename is what puts it there without a `cargo clean` the add would have to wait for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const done = await repairWorkspaceAwaiting(tool, workspace, worktree, source, undefined); expect(done.staged).toBe(true); expect(existsSync(staging)).toBe(true); expect(recorded).not.toContain('clean')
/// ```
#[test]
fn a_build_directory_the_copy_carried_is_moved_aside_before_the_add_answers() {
    let root: PathBuf = fixture("cargo-repair-carried-state");
    let worktree: PathBuf = root.join("worktree");
    let package: PathBuf = worktree.join("package/tiny");
    let source: PathBuf = root.join("source");
    std::fs::create_dir_all(package.join("target/debug")).expect("the copied build state");
    std::fs::write(package.join("target/debug/copied"), b"the copy's state\n")
        .expect("a file of the copy");
    std::fs::create_dir_all(source.join("package/tiny"))
        .expect("the source's counterpart workspace");
    std::fs::write(
        source.join("package/tiny/Cargo.toml"),
        b"[package]\nname = \"tiny\"\n",
    )
    .expect("the source's manifest");
    let (cargo, calls): (PathBuf, PathBuf) = recording_cargo(
        root.as_path(),
        metadata_of(
            source.as_path(),
            package.join("target").as_path(),
            package.join("target").as_path(),
        )
        .as_str(),
    );
    let tool: CargoTool = CargoTool {
        program: cargo,
        limits: ToolLimits {
            window: A_START_NO_CONTROL_REACHES,
            // The program's own window for a tool whose connection is open, which the app's own control types out
            // because the type it builds has no constant for it.
            connected_window: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::CONNECTED_PUSH_QUIET_WINDOW,
            ceiling: A_START_NO_CONTROL_REACHES,
            notice_after: NO_NOTICE_INSIDE_A_CONTROL,
            start: A_START_NO_CONTROL_REACHES,
            notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        },
    };
    let workspace: Workspace = Workspace {
        root: package.clone(),
        build_directory: package.join("target"),
        target_directory: package.join("target"),
        members: vec![String::from("tiny")],
    };
    // The repository's Git directory of this fixture, whose exclude file names the staging patterns.
    let git_directory: PathBuf = root.join("git-directory");
    std::fs::create_dir_all(git_directory.as_path()).expect("the fixture's Git directory");
    let steps: StepTimesMeasured = StepTimesMeasured::default();
    let done: Done = run_on_runtime(repair_workspace_awaiting(
        &tool,
        &workspace,
        worktree.as_path(),
        source.as_path(),
        Some(git_directory.as_path()),
        crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
        &steps,
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
    ))
    .expect("this process's runtime starts");
    let recorded: String = std::fs::read_to_string(calls.as_path()).unwrap_or_default();
    let cleaned: Vec<&str> = recorded
        .lines()
        .filter(|line: &&str| return line.starts_with("clean "))
        .collect();
    assert!(
        cleaned.is_empty(),
        "the add runs no clean for state it moved aside: {recorded}"
    );
    let Done::HandedOver(entry) = done else {
        panic!("the workspace is handed over to the filling");
    };
    let staged: PathBuf = entry
        .staged_in
        .clone()
        .expect("the entry says where the worktree's own state waits");
    assert_eq!(entry.to, package.join("target"));
    assert!(
        !entry.to.exists(),
        "the copied state is out of the worktree's build directory before the add answers"
    );
    assert_eq!(
        staged,
        staging_of(entry.to.as_path()),
        "the state waits beside the build directory it was taken from"
    );
    let exclude: String = std::fs::read_to_string(git_directory.join("info/exclude"))
        .expect("the repository's exclude file names the staging patterns");
    assert!(
        exclude.contains("*.monochromatic-prewarm/"),
        "the staging name is kept out of the person's `git status`: {exclude}"
    );
    assert!(
        staged.join("debug/copied").is_file(),
        "the copy's state sits at the staging name: {}",
        staged.display()
    );
    remove(root.as_path());
}
