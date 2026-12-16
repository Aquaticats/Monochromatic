//! The pnpm repair's controls,
//! which every scene names the directory the repair was started in:
//! when the repair applies,
//! how pnpm is started,
//! and what each end is called.
//!
//! They stand in the program beside `StartDirectory`,
//! because every one of their scenes hands the repair a directory of the program's own read,
//! and a file the placement data places in `fix-packages-after-copying-a-folder` may name none
//! (`doc/planning/cli-git-source-layout-target-tree.md`,
//! section "Tests that name a higher crate").

use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_pnpm::repair_pnpm;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::Finding;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::Outcome;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::Tool;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairEnvironment;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
use std::path::PathBuf;
use std::time::Duration;

/// What:
///  The bound after which a tool of these controls would be announced,
///  which none of them is about:
///  an hour,
///  so no tool a control here waits for is announced while it waits.
/// Why:
///  A notice inside a control would put a line on the process's standard error and make a run's own output say
///  something no control asked for;
///  one name per value keeps a control that is about something else from carrying a figure of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_NOTICE_INSIDE_A_CONTROL = 3_600_000;
/// ```
const NO_NOTICE_INSIDE_A_CONTROL: Duration = Duration::from_secs(3600);

/// What:
///  The longest a tool's start is given in these controls,
///  which none of them is about.
/// Why:
///  The fixture programs a control starts answer their start at once,
///  so a bound no control reaches keeps a start's bound out of what a control measures.
const A_START_NO_CONTROL_REACHES: Duration = Duration::from_secs(60);

/// What:
///  The longest a notice's write is given in these controls,
///  which none of them is about.
/// Why:
///  No control here stops draining a descriptor,
///  so a write a reader could hold is a state only the notice's own control in
///  `the_real_git_and_the_stand_ins_a_control_starts/the_tool_a_repair_runs_tests.rs` builds.
const A_NOTICE_WRITE_NO_CONTROL_REACHES: Duration = Duration::from_millis(250);

/// A destination,
/// a fixture directory for tools,
/// a record file and the environment that searches only that directory.
fn scene(name: &str) -> (PathBuf, PathBuf, PathBuf, RepairEnvironment) {
    let root: PathBuf = fixture(name);
    let destination: PathBuf = root.join("destination");
    let bin: PathBuf = root.join("bin");
    std::fs::create_dir_all(destination.join("node_modules")).expect("node_modules");
    std::fs::create_dir_all(&bin).expect("bin");
    std::fs::write(
        destination.join("pnpm-lock.yaml"),
        b"lockfileVersion: '9.0'\n",
    )
    .expect("lockfile");
    let environment: RepairEnvironment = RepairEnvironment {
        search_path: Some(bin.clone().into_os_string()),
        quiet_window: A_START_NO_CONTROL_REACHES,
        // The program's own window for a tool whose connection is open, which a control must state.
        connected_window: std::time::Duration::from_millis(150_000),
        ceiling: Duration::from_secs(600),
        workers: 1,
        notice_after: NO_NOTICE_INSIDE_A_CONTROL,
        start_ceiling: A_START_NO_CONTROL_REACHES,
        notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        start_directory: Ok(root.to_path_buf()),
    };
    return (root, destination, bin, environment);
}

/// pnpm is started in the worktree with the offline and frozen-lockfile switches,
/// the words the owner asked for.
#[test]
fn starts_pnpm_offline_and_frozen_in_the_worktree() {
    let (root, destination, bin, environment) = scene("pnpm-args");
    let record: PathBuf = root.join("record");
    executable(
        bin.join("pnpm").as_path(),
        format!(
            "#!/bin/sh\necho \"$* in $(pwd -P)\" > '{}'\n",
            record.display()
        )
        .as_bytes(),
    );
    let finding: Finding = repair_pnpm(destination.as_path(), &environment).expect("a finding");
    assert_eq!(finding.tool, Tool::Pnpm);
    assert!(
        matches!(finding.outcome, Outcome::Repaired { .. }),
        "{finding:?}"
    );
    let recorded: String = std::fs::read_to_string(&record).expect("record");
    assert!(
        recorded.contains("install")
            && recorded.contains("--offline")
            && recorded.contains("--frozen-lockfile"),
        "{recorded}"
    );
    assert!(
        recorded
            .trim_end()
            .ends_with(destination.to_str().expect("utf8")),
        "{recorded}"
    );
    remove(&root);
}

/// Without a copied `node_modules` or without a lockfile there is nothing to relink and nothing is started.
#[test]
fn applies_only_with_a_lockfile_and_node_modules() {
    let (root, destination, bin, environment) = scene("pnpm-applies");
    let record: PathBuf = root.join("record");
    executable(
        bin.join("pnpm").as_path(),
        format!("#!/bin/sh\necho started > '{}'\n", record.display()).as_bytes(),
    );
    std::fs::remove_dir(destination.join("node_modules")).expect("remove node_modules");
    assert!(repair_pnpm(destination.as_path(), &environment).is_none());
    std::fs::create_dir(destination.join("node_modules")).expect("node_modules");
    std::fs::remove_file(destination.join("pnpm-lock.yaml")).expect("remove lockfile");
    assert!(repair_pnpm(destination.as_path(), &environment).is_none());
    assert!(!record.exists());
    remove(&root);
}

/// What:
///  A `node_modules` that is a link out of the worktree starts no install.
/// Why:
///   The copy of the ignored state copies the link,
/// so `pnpm install` in the worktree would rewrite the packages of the directory the link names,
///  which is the source checkout's when both share one.
/// A repair writes only in directories the worktree it serves holds,
/// and the worktree already resolves its packages through the person's own link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// symlink(sourceModules, join(destination, 'node_modules')); assert(repairPnpm(destination, environment) === undefined);
/// ```
#[test]
fn a_node_modules_a_link_carries_out_of_the_worktree_is_not_relinked() {
    let (root, destination, bin, environment) = scene("pnpm-linked-modules");
    let record: PathBuf = root.join("record");
    executable(
        bin.join("pnpm").as_path(),
        format!("#!/bin/sh\necho started > '{}'\n", record.display()).as_bytes(),
    );
    let source_modules: PathBuf = root.join("source/node_modules");
    std::fs::create_dir_all(source_modules.join("leaf")).expect("the source's packages");
    std::fs::remove_dir(destination.join("node_modules")).expect("remove the copied directory");
    std::os::unix::fs::symlink(source_modules.as_path(), destination.join("node_modules"))
        .expect("a link to the source's packages");
    assert!(
        repair_pnpm(destination.as_path(), &environment).is_none(),
        "a link that leaves the worktree starts nothing"
    );
    assert!(
        !record.exists(),
        "pnpm was started against the checkout's packages"
    );
    remove(&root);
}

/// A failing pnpm is a failure whose command names the worktree,
/// so it runs from anywhere.
#[test]
fn a_failure_names_a_command_that_runs_from_anywhere() {
    let (root, destination, bin, environment) = scene("pnpm-fails");
    executable(
        bin.join("pnpm").as_path(),
        b"#!/bin/sh\necho 'ERR_PNPM_NO_OFFLINE_TARBALL' >&2\nexit 1\n",
    );
    let finding: Finding = repair_pnpm(destination.as_path(), &environment).expect("a finding");
    let Outcome::Failed {
        reason,
        run_instead,
    } = finding.outcome
    else {
        panic!("expected a failure")
    };
    assert!(reason.contains("ERR_PNPM_NO_OFFLINE_TARBALL"), "{reason}");
    assert!(
        run_instead.contains(destination.to_str().expect("utf8")) && run_instead.contains("pnpm"),
        "{run_instead}"
    );
    remove(&root);
}

/// A pnpm that shows no sign of work for its window is stopped and reported,
/// not waited for.
#[test]
fn a_slow_pnpm_is_stopped_and_reported() {
    let (root, destination, bin, mut environment) = scene("pnpm-slow");
    environment.quiet_window = Duration::from_millis(300);
    // The install's own children read the search path the repair resolved it on, so the fixture names what it needs
    //  absolutely and reaches nothing else.
    executable(
        bin.join("pnpm").as_path(),
        b"#!/bin/sh\nexec /usr/bin/sleep 30\n",
    );
    let finding: Finding = repair_pnpm(destination.as_path(), &environment).expect("a finding");
    let Outcome::Failed {
        reason,
        ..
    } = finding.outcome
    else {
        panic!("expected a failure")
    };
    assert!(reason.contains("no sign of work"), "{reason}");
    remove(&root);
}
