//! What:
//!  Controls for the pushes a service owes a repository that no longer exists:
//!  the plans of a deleted repository end,
//!  the plans of a repository that is there and of one behind a mount point that holds nothing stay,
//!  and no other record of the journal is touched.
//! Why:
//!  A plan that stays is a try a service started later spends on a directory nothing can reach,
//! and a journal whose records a cleanup removed is work a person may still want,
//! so each side of both lines has a control here.

use super::*;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::{
    name_of,
    save,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_loaded::load;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};

/// The branch every control's plan pushes.
const BRANCH: &str = "refs/heads/main";

/// The commit every control's plan names,
/// a different one per plan so the lines it gives back can be told apart.
fn commit(named: &str) -> String {
    return format!("{named:0<40}");
}

/// A plan of one branch of one Git directory,
/// as a round that failed to push wrote it.
fn plan(
    git_dir: &Path,
    repository: &Path,
    oid: &str,
) -> StoredPlan {
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        repository: repository.to_path_buf(),
        git_dir: git_dir.to_path_buf(),
        branch_ref: String::from(BRANCH),
        oid: String::from(oid),
        parent: String::from("fedcba9876543210fedcba9876543210fedcba98"),
        created: String::from("2026-11-11T08:55:00.000-05:00"),
        tries: 148,
        transport: false,
    };
    return StoredPlan {
        git_dir: git_dir.to_path_buf(),
        item,
        attempt: 149,
    };
}

/// One repository under `holder` that is then deleted,
/// beside an entry that keeps `holder` holding something.
fn a_deleted_repository(
    holder: &Path,
    name: &str,
) -> (PathBuf, PathBuf) {
    let repository: PathBuf = holder.join(name);
    let git_dir: PathBuf = repository.join(".git");
    std::fs::create_dir_all(git_dir.as_path()).expect("the Git directory of a repository");
    std::fs::write(holder.join("kept.txt"), "another entry").expect("an entry beside it");
    std::fs::remove_dir_all(repository.as_path()).expect("the repository is deleted");
    return (git_dir, repository);
}

/// What:
///  The plan of a deleted repository ends,
///  and the plans of a repository that is there and of one behind a mount point that holds nothing stay.
/// Why:
///   This is the state the owner reported:
/// a unit of a `/tmp` repository deleted hours before,
/// retrying at try 149.
/// The two plans that stay are what the rule must not take:
/// a repository whose push can still run,
/// and a drive that is not mounted yet.
#[test]
fn a_plan_of_a_deleted_repository_ends_and_the_plans_of_repositories_that_are_there_stay() {
    let root: PathBuf = fixture("plans-of-a-gone-repository");
    let journal: PathBuf = root.join("journal");
    let plans: PathBuf =
        journal.join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
    // A repository that is there, whose push a later round must still be able to take.
    let alive_repository: PathBuf = root.join("alive");
    let alive_git_dir: PathBuf = alive_repository.join(".git");
    std::fs::create_dir_all(alive_git_dir.as_path()).expect("a repository that is there");
    // A repository that was deleted under a directory that holds other entries.
    let (gone_git_dir, gone_repository) =
        a_deleted_repository(root.join("work").as_path(), "repository-a");
    // A path behind a mount point that is there and holds nothing, as a drive that is not mounted leaves it.
    let mount_point: PathBuf = root.join("drive");
    std::fs::create_dir_all(mount_point.as_path()).expect("mount point");
    let unmounted_git_dir: PathBuf = mount_point.join("repository/.git");
    let unmounted_repository: PathBuf = mount_point.join("repository");
    for kept in [
        plan(
            alive_git_dir.as_path(),
            alive_repository.as_path(),
            &commit("aaaa"),
        ),
        plan(
            gone_git_dir.as_path(),
            gone_repository.as_path(),
            &commit("bbbb"),
        ),
        plan(
            unmounted_git_dir.as_path(),
            unmounted_repository.as_path(),
            &commit("cccc"),
        ),
    ] {
        save(plans.as_path(), &kept).expect("the plan is kept");
    }
    let ended: Vec<String> = end_plans_of_gone_repositories(journal.as_path());
    assert_eq!(
        ended,
        vec![format!("{BRANCH} of {}", commit("bbbb"))],
        "the push of the deleted repository is the one that ends"
    );
    let mut still_planned: Vec<PathBuf> = load(plans.as_path())
        .into_iter()
        .map(|plan| {
            return plan.git_dir;
        })
        .collect();
    still_planned.sort();
    assert_eq!(
        still_planned,
        vec![alive_git_dir.clone(), unmounted_git_dir.clone()],
        "a repository that is there and a drive that may arrive keep their plans"
    );
    remove(root.as_path());
}

/// What:
///  A repository its owner moved out of a folder it stood alone in keeps its retry plan.
/// Why:
///  The new proof ends a service and stops units for a repository deleted from an empty folder on the same local filesystem,
///  but a plan is work a person may still want:
///  moving the repository back must bring its push retry back,
///  so the retry plans keep the old proof and do not end the plan for a folder left empty by a move.
#[test]
fn a_plan_of_a_repository_moved_from_a_folder_left_empty_stays() {
    let runtime: PathBuf = fixture("plans-moved-runtime");
    let root: PathBuf = fixture("plans-moved-repository");
    let holder: PathBuf = root.join("tmp");
    let repository: PathBuf = holder.join("repository");
    let git_dir: PathBuf = repository.join(".git");
    std::fs::create_dir_all(git_dir.as_path()).expect("the Git directory of a repository");
    let instance: String =
        crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of(
            git_dir.as_path(),
        );
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::record_worktree(
        runtime.as_path(),
        instance.as_str(),
        git_dir.as_path(),
    )
    .expect("the note records the filesystem");
    let journal: PathBuf = root.join("journal");
    let plans: PathBuf = journal.join(
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY,
    );
    save(
        plans.as_path(),
        &plan(git_dir.as_path(), repository.as_path(), &commit("aaaa")),
    )
    .expect("the plan is kept");
    let moved: PathBuf = root.join("moved/repository");
    std::fs::create_dir_all(moved.parent().expect("the moved repository's parent"))
        .expect("the moved folder");
    std::fs::rename(repository.as_path(), moved.as_path()).expect("the owner moves the repository");
    assert!(
        holder.is_dir()
            && std::fs::read_dir(holder.as_path())
                .expect("the holder")
                .next()
                .is_none(),
        "the folder the repository stood in is empty"
    );
    const THE_ROOT_HANDED_IN: &str = "CLI_GIT_TEST_THE_MOVED_REPOSITORY_ROOT";
    let named: [(&str, &std::ffi::OsStr); 2] = [
        (
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::session_runtime_directory_and_bus_address::RUNTIME_DIRECTORY_SWITCH,
            runtime.as_os_str(),
        ),
        (THE_ROOT_HANDED_IN, root.as_os_str()),
    ];
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_with_an_environment_of_its_own(
        module_path!(),
        "a_plan_of_a_repository_moved_from_a_folder_left_empty_stays",
        named.as_slice(),
        &[],
        || {
            let moved_root: PathBuf = PathBuf::from(
                std::env::var_os(THE_ROOT_HANDED_IN).expect("the moved repository root"),
            );
            let moved_journal: PathBuf = moved_root.join("journal");
            let ended: Vec<String> = end_plans_of_gone_repositories(moved_journal.as_path());
            assert!(
                ended.is_empty(),
                "a moved repository's retry plan ended: {ended:?}"
            );
            let moved_plans: PathBuf = moved_journal.join(
                crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY,
            );
            assert_eq!(
                load(moved_plans.as_path()).len(),
                1,
                "the moved repository's retry plan stays for a move back"
            );
        },
    );
    remove(root.as_path());
    remove(runtime.as_path());
}

/// What:
///  A plan of a live repository behind a directory this process may not search stays when the gone plans of the journal end.
/// Why:
///  "never discard user data":
/// a service ends the plans of the repositories its own filesystem proves gone,
/// and an access error is not such a proof;
/// the plan it would delete is the only retry record of a push that may still run.
/// The journal of one instance holds the plans of other repositories it was woken for,
/// so this is the sequence a person reaches when a directory of their home refuses the search for a moment.
#[test]
fn a_plan_of_a_repository_behind_a_directory_that_cannot_be_searched_stays() {
    use std::os::unix::fs::PermissionsExt;
    if unsafe { libc::geteuid() } == 0 {
        eprintln!(
            "skipped: a directory that refuses the search does not stop root, so this control proves nothing here"
        );
        return;
    }
    let root: PathBuf = fixture("plans-of-a-denied-repository");
    let journal: PathBuf = root.join("journal");
    let plans: PathBuf =
        journal.join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
    let private: PathBuf = root.join("holder/private");
    let repository: PathBuf = private.join("repository");
    let git_dir: PathBuf = repository.join(".git");
    std::fs::create_dir_all(git_dir.as_path()).expect("the Git directory of a live repository");
    save(
        plans.as_path(),
        &plan(git_dir.as_path(), repository.as_path(), &commit("aaaa")),
    )
    .expect("the plan is kept");
    // The repository itself stays where it is; only the search of its holder is refused, and the holder's own holder holds entries,
    //  which is the reading that would prove a deleted repository.
    std::fs::set_permissions(private.as_path(), std::fs::Permissions::from_mode(0o000))
        .expect("the holder refuses the search");
    let ended: Vec<String> = end_plans_of_gone_repositories(journal.as_path());
    std::fs::set_permissions(private.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the holder is searchable again");
    assert!(git_dir.exists(), "the repository itself was never removed");
    assert_eq!(
        load(plans.as_path()).len(),
        1,
        "the live repository's retry plan was deleted; the cleanup reported {ended:?}"
    );
    assert!(
        ended.is_empty(),
        "an access error was read as proof of deletion: {ended:?}"
    );
    remove(root.as_path());
}

/// What:
///  A valid plan whose own file cannot be read stays when the gone plans of the journal end.
/// Why:
///  "never discard user data":
/// a read that was refused says nothing about the push the file schedules,
/// which may be neither done nor cancelled,
/// and the journal keeps it for the start that can read it.
/// A review of this cleanup read the deletion of such a file into it;
/// the read keeps it since `load` was changed to,
/// and this control holds the promise at the cleanup.
#[test]
fn a_valid_plan_that_cannot_be_read_stays_when_the_gone_plans_end() {
    use std::os::unix::fs::PermissionsExt;
    if unsafe { libc::geteuid() } == 0 {
        eprintln!(
            "skipped: a file that refuses the read does not stop root, so this control proves nothing here"
        );
        return;
    }
    let root: PathBuf = fixture("plans-of-an-unreadable-plan");
    let journal: PathBuf = root.join("journal");
    let plans: PathBuf =
        journal.join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
    let repository: PathBuf = root.join("repository");
    let git_dir: PathBuf = repository.join(".git");
    std::fs::create_dir_all(git_dir.as_path()).expect("the Git directory of a live repository");
    let stored: StoredPlan = plan(git_dir.as_path(), repository.as_path(), &commit("aaaa"));
    save(plans.as_path(), &stored).expect("the plan is kept");
    let only: PathBuf = plans.join(name_of(&stored));
    std::fs::set_permissions(only.as_path(), std::fs::Permissions::from_mode(0o000))
        .expect("the plan refuses the read");
    let _ended: Vec<String> = end_plans_of_gone_repositories(journal.as_path());
    assert!(
        only.exists(),
        "a plan that could not be read is kept, because its push is neither done nor cancelled"
    );
    std::fs::set_permissions(only.as_path(), std::fs::Permissions::from_mode(0o600))
        .expect("the plan is readable again");
    remove(root.as_path());
}

/// What:
///  The other records of the journal are left alone:
///  the records of the batches that landed and the folders of the service's work.
/// Why:
///   Ending a plan must not be the moment a commit a person made is discarded,
/// and the journal is removed only when nothing but the records of landed batches is in it.
#[test]
fn ending_a_plan_leaves_the_other_records_of_the_journal_alone() {
    let root: PathBuf = fixture("plans-of-a-gone-journal");
    let journal: PathBuf = root.join("journal");
    let plans: PathBuf =
        journal.join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY);
    let (gone_git_dir, gone_repository) =
        a_deleted_repository(root.join("work").as_path(), "repository-a");
    save(
        plans.as_path(),
        &plan(
            gone_git_dir.as_path(),
            gone_repository.as_path(),
            &commit("bbbb"),
        ),
    )
    .expect("the plan is kept");
    let landed: PathBuf = journal.join(format!(
        "7.{}",
        crate::the_background_commit_helper::landing_commits::service_journal_file_names::DONE_EXTENSION
    ));
    std::fs::write(landed.as_path(), "seq=7\n").expect("a finished batch");
    let watched: PathBuf = journal.join(crate::pushing_after_a_commit_and_pushing_by_hand::keeping_the_git_directories_the_service_was_woken_for::service_claim_watch::WATCH_DIRECTORY);
    std::fs::create_dir_all(watched.as_path())
        .expect("the folder of the repositories an earlier service was woken for");
    std::fs::write(watched.join("repository"), "a wake it was asked for\n")
        .expect("a note of a wake");
    assert_eq!(end_plans_of_gone_repositories(journal.as_path()).len(), 1);
    assert!(landed.exists(), "the record of a batch that landed stays");
    assert!(
        watched.exists(),
        "the folder of the repositories the service was woken for stays"
    );
    assert_eq!(
        load(plans.as_path()).len(),
        0,
        "only the plan of the deleted repository ended"
    );
    remove(root.as_path());
}
