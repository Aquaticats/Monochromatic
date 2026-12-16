//! The add's timing record carries every step the repair measured,
//! read from the file the program's own loop writes it to.
//!
//! It stands beside the file an add's timing record is written by,
//! because it drives that recorder and reads the name of its file,
//! and a file the placement data places in `fix-packages-after-copying-a-folder` may name neither
//! (`doc/planning/cli-git-source-layout-target-tree.md`,
//! section "Tests that name a higher crate").

use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::WhatTheRepairDid;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairSwitch;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_notice_sinks::SharedSink;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::the_git_facts_a_package_repair_is_given::the_repairs_a_new_worktree_gets_tests::Scene;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::the_git_facts_a_package_repair_is_given::the_repairs_a_new_worktree_gets_tests::a_repository_at;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::the_git_facts_a_package_repair_is_given::the_repairs_a_new_worktree_gets_tests::fake_pnpm;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::the_git_facts_a_package_repair_is_given::the_repairs_a_new_worktree_gets_tests::scene;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::the_git_facts_a_package_repair_is_given::the_repairs_a_new_worktree_gets_tests::the_repair_of;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;

/// What:
///  A list of step names,
///  each once,
///  in order.
/// Why:
///   The record sums a name over every step that took it,
/// so the repair's list may hold one name twice where the record holds it once,
/// and the control compares the names either side,
/// not how often each was noted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unique = (names: string[]): string[] => [...new Set(names)].sort();
/// ```
fn unique(names: &[String]) -> Vec<String> {
    let mut sorted: Vec<String> = names.to_vec();
    sorted.sort();
    sorted.dedup();
    return sorted;
}

/// What:
///  The add's timing record carries every step name the repair measured,
///  read from the file the program's own loop writes it to.
/// Why:
///   The repair measures its steps and answers them in its report,
/// and the program is the only writer of the record
/// (`doc/planning/cli-git-source-layout-target-tree.md`,
/// "The repair reports its step times"),
/// so a record read is what proves the names reach the file an add writes.
/// The names come from what the repair reports and never from a list typed here,
/// so a name the repair stops measuring and a name the loop stops noting both fail.
/// The body runs in a child of its own,
/// because the recorder it drives is one fact of the whole process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const measured = unique(did.steps.map(([name]) => name));
/// noteTheStepsTheRepairMeasured(did); finishTiming(0);
/// expect(unique(workNamesOf(lastRecordLine(common)))).toEqual(measured);
/// ```
#[test]
fn the_add_s_record_carries_every_step_the_repair_measured() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "the_add_s_record_carries_every_step_the_repair_measured",
        || {
            let scene: Scene = scene("repair-steps-in-the-record");
            a_repository_at(&scene);
            fake_pnpm(&scene, 0);
            // The repository's common Git directory, which is the place an add writes its record to.
            let common: PathBuf = scene.destination.join(".git");
            // Quiet, so no notice of the wait is printed into the sink below.
            crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin(common.clone(), true);
            let mut sink: SharedSink = SharedSink::default();
            let did: WhatTheRepairDid = the_repair_of(&scene, RepairSwitch::default(), &mut sink);
            // What: the names the repair measured, copied out before the value travels to the program's loop.
            // Why:  the loop consumes the report, and this control compares what it was handed with what the record kept.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const measured: string[] = did.steps.map(([name]) => name);
            // ```
            let measured: Vec<String> = did
                .steps
                .iter()
                .map(|(name, _spent)| {
                    return name.clone();
                })
                .collect();
            crate::the_background_commit_helper::running_one_command_and_cleaning_up_the_worktree_it_made::worktree_copy_after_lock::note_the_steps_the_repair_measured(
                did,
            );
            crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::finish(0);
            assert!(
                !measured.is_empty(),
                "the repair measured no step at all, so this control would hold nothing: {}",
                sink.text()
            );
            let text: String =
                std::fs::read_to_string(common.join(crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::ADD_TIMING_FILE))
                    .expect("the add's timing record");
            let line: &str = text.lines().last().expect("a line the recording wrote");
            // What: `serde_json::Value` is the record's line as a tree of JSON values.
            // Why:  the line is JSON, and the names are the keys of its `work` object.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const record = JSON.parse(line);
            // ```
            let record: serde_json::Value = serde_json::from_str(line).expect("one JSON object");
            let noted: Vec<String> = record["work"]
                .as_object()
                .expect("the record's work")
                .keys()
                .cloned()
                .collect();
            assert_eq!(
                unique(noted.as_slice()),
                unique(measured.as_slice()),
                "the record must carry every step the repair measured, and only those"
            );
            remove(&scene.root);
        },
    );
}
