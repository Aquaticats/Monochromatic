//! A managed ZFS add writes one line when it answers and none when another route takes over.

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::PathBuf;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_decline::{Answered, Decline};
use crate::running_the_real_git_program::what_a_finished_command_hands_back_and_what_a_forward_carries::a_finished_command::ForwardedRun;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::StepRefusal;

/// What:
/// A successful clone and a refusal both finish a recording.
/// A decline leaves the one line to the ordinary add.
/// Why:
/// The ZFS path answers before the ordinary path begins its recorder.
/// Isolate the process because work measured by the repair is shared across threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(records.map(record => record.exitCode)).toEqual([0, 23, 0]);
/// ```
#[test]
fn a_zfs_attempt_records_only_its_own_answer() {
    use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own;
    use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::{begin_on_route, begin_step, end_step};
    use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::{ADD_TIMING_FILE, finish, note_work};
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_zfs_attempt_records_only_its_own_answer",
        || {
            let root = fixture("zfs-route-timing");
            let common: PathBuf = root.join(".git");
            std::fs::create_dir_all(&common).expect("make the shared Git directory");
            let file: PathBuf = common.join(ADD_TIMING_FILE);
            let served = super::report_zfs_attempt(&common, true, "main checkout", || {
                let entered = begin_step("zfsFill");
                let verified: Result<(), String> =
                    super::end_step_with(begin_step("zfsProof"), Ok(()));
                assert!(verified.is_ok());
                note_work("repair", std::time::Duration::from_millis(7));
                end_step(entered);
                return Ok(Answered::Served(Vec::new()));
            });
            assert_eq!(served, Some(ForwardedRun::Ran(0)));
            let first = std::fs::read_to_string(&file).expect("a served ZFS add wrote its timing");
            let row: serde_json::Value = serde_json::from_str(&first).expect("one timing line");
            assert_eq!(row["notes"]["route"], "zfs");
            assert_eq!(row["notes"]["cloneMade"], "yes");
            assert_eq!(row["notes"]["typedFrom"], "main checkout");
            assert!(row["notes"].get("whyNoClone").is_none());
            assert_eq!(row["exitCode"], 0);
            assert_eq!(row["steps"]["zfsFill"]["calls"], 1);
            assert_eq!(row["steps"]["zfsProof"]["calls"], 1);
            assert_eq!(row["work"]["repair"]["ms"], 7.0);

            let refusal = super::report_zfs_attempt(&common, false, "main checkout", || {
                return super::end_step_with(
                    begin_step("zfsRegistration"),
                    Err(StepRefusal::git(23)),
                );
            });
            assert_eq!(refusal, Some(ForwardedRun::Ran(23)));
            let before_decline =
                std::fs::read_to_string(&file).expect("a refusal wrote its timing");
            let declined = super::report_zfs_attempt(&common, true, "main checkout", || {
                note_work("declined", std::time::Duration::from_millis(11));
                return Ok(Answered::Declined(
                    Decline::a_source_the_proof_could_not_read(String::from("unreadable")),
                ));
            });
            assert_eq!(declined, None);
            assert!(
                !begin_step("orphan").is_recorded(),
                "no recorder remains after a decline"
            );
            assert_eq!(
                std::fs::read_to_string(&file).expect("same log"),
                before_decline
            );

            begin_on_route(
                common,
                true,
                Some(String::from("ordinary checkout")),
                "linked worktree",
            );
            finish(0);
            let text = std::fs::read_to_string(&file).expect("the ordinary add wrote its timing");
            let rows: Vec<serde_json::Value> = text
                .lines()
                .map(|line| {
                    return serde_json::from_str(line).expect("a timing record");
                })
                .collect();
            assert_eq!(rows.len(), 3);
            assert_eq!(rows[1]["exitCode"], 23);
            assert_eq!(rows[1]["steps"]["zfsRegistration"]["calls"], 1);
            assert_eq!(rows[1]["notes"]["route"], "zfs");
            assert_eq!(rows[1]["notes"]["cloneMade"], "no");
            assert_eq!(rows[1]["notes"]["typedFrom"], "main checkout");
            assert_eq!(rows[2]["notes"]["route"], "plain");
            assert_eq!(rows[2]["notes"]["cloneMade"], "no");
            assert_eq!(rows[2]["notes"]["typedFrom"], "linked worktree");
            assert!(
                rows[2]["notes"]["whyNoClone"]
                    .as_str()
                    .is_some_and(|why| return why.contains("unreadable")),
                "the ordinary add's record names why the clone route declined: {}",
                rows[2]
            );
            assert!(rows[2]["work"].get("declined").is_none());
            remove(root.as_path());
        },
    );
}

/// What:
///  A ZFS decline hands its reason to the ordinary add's timing record.
/// Why:
///  The declined route discards its own measurements,
///  so the ordinary route must say why no clone was made.
#[test]
fn a_declined_zfs_route_reason_reaches_the_ordinary_record() {
    use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own;
    use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::add_timing_steps::begin_on_route;
    use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_worktree_add_spent_its_time::where_worktree_add_spent_its_time::{ADD_TIMING_FILE, finish};
    run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_declined_zfs_route_reason_reaches_the_ordinary_record",
        || {
            let root: PathBuf = fixture("zfs-route-decline-reason");
            let common: PathBuf = root.join(".git");
            std::fs::create_dir_all(common.as_path()).expect("make the shared Git directory");
            let declined = super::report_zfs_attempt(&common, true, "main checkout", || {
                return Ok(Answered::Declined(
                    Decline::a_source_the_proof_could_not_read(String::from("unreadable")),
                ));
            });
            assert_eq!(declined, None);
            begin_on_route(common.clone(), true, None, "main checkout");
            finish(0);
            let text: String = std::fs::read_to_string(common.join(ADD_TIMING_FILE))
                .expect("the ordinary add wrote its timing");
            let row: serde_json::Value = text
                .lines()
                .last()
                .map(|line| return serde_json::from_str(line).expect("a timing record"))
                .expect("one timing record");
            assert!(
                row["notes"]["whyNoClone"]
                    .as_str()
                    .is_some_and(|why| return why.contains("unreadable")),
                "the ordinary add's record names why the clone route declined: {row}"
            );
            remove(root.as_path());
        },
    );
}
