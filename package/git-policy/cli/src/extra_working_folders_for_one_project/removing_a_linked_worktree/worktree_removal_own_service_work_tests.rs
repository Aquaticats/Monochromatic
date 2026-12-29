//! What:
//!  Controls of the look that tells the wrapper's own service's work from a foreign program in a worktree,
//!  and of the jobs the removal names when that work keeps it.
//! Why:
//!  The service's relink and the copy of its Cargo build folder are both its own work,
//!  and the queue says which of the two is at work when the removal has to refuse.

use super::{
    WorktreeProcessLook,
    own_service_refusal_sentence,
    processes_in_the_worktree_with_wait,
};
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_own_service_identity::OwnServiceWork;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm::{
    PREWARM_REFERENCE,
    object_name_of,
};
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    state_directory,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_socket_paths_and_unit_names_of_one_service_instance::service_instance::service_unit_instance;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::os::unix::fs::symlink;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// The short wait a control gives the look,
/// so it reaches its refusal quickly.
const A_CONTROL_WAIT: Duration = Duration::from_millis(40);

/// The pause between two looks of a control's wait.
const A_CONTROL_PAUSE: Duration = Duration::from_millis(5);

/// A fake process table with one process working in `target` whose cgroup line names `unit`.
fn a_process_in_a_unit(
    proc_root: &Path,
    pid: u32,
    target: &Path,
    unit: &str,
) -> PathBuf {
    let entry: PathBuf = proc_root.join(pid.to_string());
    std::fs::create_dir_all(entry.as_path()).expect("a process entry");
    symlink(target, entry.join("cwd")).expect("its working folder");
    let uid: u32 = rustix::process::geteuid().as_raw();
    std::fs::write(
        entry.join("cgroup"),
        format!("0::/user.slice/user-{uid}.slice/user@{uid}.service/app.slice/{unit}\n"),
    )
    .expect("its control-group line");
    return entry;
}

/// A claimed work item of `kind` for the worktree `target` in the queue of `common`.
fn a_claimed_work_item(
    common: &Path,
    target: &Path,
    kind: WorkKind,
) -> WorkItem {
    let created: &str = "2026-12-29T00:00:00+00:00";
    let item: WorkItem = WorkItem {
        kind,
        repository: target.to_path_buf(),
        git_dir: common.to_path_buf(),
        branch_ref: String::from(PREWARM_REFERENCE),
        oid: object_name_of(target, created),
        parent: String::new(),
        created: String::from(created),
        tries: 0,
        transport: false,
    };
    let claimed: PathBuf = state_directory(work_directory(common).as_path(), CLAIMED);
    std::fs::create_dir_all(claimed.as_path()).expect("the claimed folder");
    std::fs::write(claimed.join(item.id()), item.encode()).expect("the claimed record");
    return item;
}

/// Processes of the Cargo build folder's copy count as the own service's too,
/// and the refusal names that job.
#[test]
fn a_cargo_build_folder_copy_process_counts_as_the_own_service() {
    let root: PathBuf = fixture("own-service-copy-process");
    let common: PathBuf = root.join("common");
    let admin: PathBuf = common.join("worktrees/topic");
    let target: PathBuf = root.join("topic");
    let proc_root: PathBuf = root.join("proc");
    for directory in [&common, &admin, &target, &proc_root] {
        std::fs::create_dir_all(directory.as_path()).expect("a fixture folder");
    }
    let unit: String = service_unit_instance(instance_of(common.as_path()).as_str());
    let service: PathBuf =
        a_process_in_a_unit(proc_root.as_path(), 4100, target.as_path(), unit.as_str());
    let cargo: PathBuf =
        a_process_in_a_unit(proc_root.as_path(), 4101, target.as_path(), unit.as_str());
    assert!(service.is_dir() && cargo.is_dir());
    let _item: WorkItem =
        a_claimed_work_item(common.as_path(), target.as_path(), WorkKind::Prewarm);
    let wait: TheWaitForAHolderToLeave =
        TheWaitForAHolderToLeave::over(A_CONTROL_WAIT, A_CONTROL_PAUSE);
    let looked: WorktreeProcessLook = processes_in_the_worktree_with_wait(
        common.as_path(),
        target.as_path(),
        admin.as_path(),
        proc_root.as_path(),
        wait,
    )
    .expect("the fixture process table is readable");
    let WorktreeProcessLook::OwnServiceStillThere {
        working,
        work,
    } = looked
    else {
        panic!("a copy process of the own service is no foreign program");
    };
    assert_eq!(working.count(), 2, "both processes are the own service's");
    assert_eq!(work, OwnServiceWork::CargoBuildFolderCopy);
    let sentence: String = own_service_refusal_sentence(work);
    assert!(
        sentence.contains("copying the worktree's Cargo build folder"),
        "{sentence}"
    );
    assert!(sentence.contains("typed again"), "{sentence}");
    remove(root.as_path());
}
