//! What:
//!  Controls of the program's own part of a worktree's relink:
//!  the record and the wake that ask the commit service for the tools,
//!  the line the add answers when the service holds them,
//!  and what the add does when no service takes the record.
//! Why:
//!  The library takes the program's part as a value its caller hands it
//!  (`doc/planning/cli-git-source-layout-target-tree.md`,
//!  section "Round 5's rest:
//!  five questions of the round that wrote its briefs,
//!  decided,
//!  and the rows measured"),
//!  and a library file may name no file of the program,
//!  so the controls whose subject is the program's part stand here,
//!  beside the file they cover,
//!  and the library's own test files hand a stand-in
//!  (`package_repair_tests.rs`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const theRepairServedByThisProgram = () => new TheRepairServedByThisProgram();
//! ```

use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::the_git_facts_a_package_repair_is_given::the_repairs_a_new_worktree_gets_tests::{
    Scene,
    a_repository_at,
    fake_pnpm,
    named_records,
    scene,
    the_repair_of_with,
    with_a_recording_stale_launcher,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::{
    Finding,
    Outcome,
    WhatTheRepairDid,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    PENDING,
    state_directory,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairSwitch;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_notice_sinks::SharedSink;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;

/// What:
///  The program's own part of a repair,
///  as the program's own callers hand it to the library.
/// Why:
///  A control whose subject is the program's part must exercise the program's own value,
///  and only a test file of the program may name it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theProgram = () => theRepairServedByThisProgram();
/// ```
fn the_program() -> std::sync::Arc<
    dyn monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair,
>{
    return crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_hand_over::the_repair_served_by_this_program();
}

/// A worktree whose copy was never relinked would hold the source's links for the person's next command,
/// so the add does that work itself;
/// a record left queued names only a path,
/// and a service draining it later would start the install in whatever directory holds that path by then.
#[test]
fn a_repair_no_service_took_runs_here_and_leaves_no_record() {
    let scene: Scene = scene("repair-relink-record");
    a_repository_at(&scene);
    with_a_recording_stale_launcher(&scene);
    fake_pnpm(&scene, 0);
    let mut sink: SharedSink = SharedSink::default();
    let as_the_library_takes_it: std::sync::Arc<
        dyn monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::TheProgramsOwnPartOfARepair,
    > = the_program();
    let did: WhatTheRepairDid = the_repair_of_with(
        &scene,
        RepairSwitch::default(),
        &mut sink,
        &as_the_library_takes_it,
    );
    let findings: Vec<Finding> = did.findings;
    let printed: String = sink.text();
    assert_eq!(findings.len(), 2, "{findings:?} {printed}");
    for finding in &findings {
        assert!(
            matches!(finding.outcome, Outcome::Repaired { .. }),
            "{finding:?} {printed}"
        );
    }
    let started: String =
        std::fs::read_to_string(scene.record.as_path()).expect("the tools the add started");
    assert!(
        started.contains("pnpm") && started.contains("mpm-shadow"),
        "{started}"
    );
    let common: PathBuf = scene.destination.join(".git");
    let pending: PathBuf = state_directory(work_directory(common.as_path()).as_path(), PENDING);
    let mut queued: Vec<String> = std::fs::read_dir(pending.as_path())
        .expect("the queue the hand-over wrote")
        .flatten()
        .map(|item| return item.file_name().to_string_lossy().into_owned())
        .collect();
    queued.sort();
    assert_eq!(
        queued,
        Vec::<String>::new(),
        "the record the add did the work for is still queued: {findings:?} {printed}"
    );
    // The line names the add's own work and nothing of a record, because the record it wrote was taken back.
    let work: PathBuf = work_directory(common.as_path());
    assert!(
        !printed.contains(work.to_str().expect("utf8")),
        "a line of a hand-over that left no record names the queue: {printed}"
    );
    assert_eq!(
        named_records(printed.as_str()),
        Vec::<String>::new(),
        "a line of a hand-over that left no record names one: {printed}"
    );
    remove(&scene.root);
}
