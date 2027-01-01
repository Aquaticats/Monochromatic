//! What:
//!  Controls of the look that tells the wrapper's own service's work from a foreign program in a worktree,
//!  and of the jobs the removal names when that work keeps it.
//! Why:
//!  The service's relink is its own work,
//!  and the queue says whether it is at work when the removal has to refuse.

use super::{
    WorktreeProcessLook,
    processes_in_the_worktree_with_wait,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::waiting_for_a_holder_to_leave::TheWaitForAHolderToLeave;
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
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

/// The folders one control of the look needs,
/// made and empty.
struct LookScene {
    /// The fixture's own folder.
    root: PathBuf,
    /// The repository's shared Git folder.
    common: PathBuf,
    /// The worktree's folder below it.
    admin: PathBuf,
    /// The worktree a removal asks about.
    target: PathBuf,
    /// The process table the look reads.
    proc_root: PathBuf,
}

/// Make the folders of one control of the look.
fn a_look_scene(name: &str) -> LookScene {
    let root: PathBuf = fixture(name);
    let common: PathBuf = root.join("common");
    let admin: PathBuf = common.join("worktrees/topic");
    let target: PathBuf = root.join("topic");
    let proc_root: PathBuf = root.join("proc");
    for directory in [&common, &admin, &target, &proc_root] {
        std::fs::create_dir_all(directory.as_path()).expect("a fixture folder");
    }
    return LookScene {
        root,
        common,
        admin,
        target,
        proc_root,
    };
}

/// List a process as working in the scene's worktree,
/// with no record of the process itself.
/// Why:
///  That is what the table shows of a process that ended after the listing named it.
fn a_listed_process_with_no_record(
    scene: &LookScene,
    pid: u32,
) -> PathBuf {
    let entry: PathBuf = scene.proc_root.join(pid.to_string());
    std::fs::create_dir_all(entry.as_path()).expect("a process entry");
    symlink(scene.target.as_path(), entry.join("cwd")).expect("its working folder");
    return entry;
}

/// Write the record of a running process whose parent is `parent`.
fn give_it_a_record(
    entry: &Path,
    pid: u32,
    parent: u32,
) {
    std::fs::write(
        entry.join("stat"),
        format!(
            "{pid} (sleep) S {parent} {pid} {pid} 0 -1 0 0 0 0 0 0 0 0 0 20 0 1 0 100 0 0 0 0 0\n"
        ),
    )
    .expect("the record of the process");
}

/// Look at the scene's worktree with a control's short wait.
fn look_at(
    scene: &LookScene,
    on_first_wait: Box<dyn FnOnce() + Send>,
) -> WorktreeProcessLook {
    let wait: TheWaitForAHolderToLeave =
        TheWaitForAHolderToLeave::over(A_CONTROL_WAIT, A_CONTROL_PAUSE)
            .with_wait_hook(on_first_wait);
    return processes_in_the_worktree_with_wait(
        scene.common.as_path(),
        scene.target.as_path(),
        scene.admin.as_path(),
        scene.proc_root.as_path(),
        wait,
    )
    .expect("the fixture process table is readable");
}

/// A process that ended between the listing and the question whose it is keeps no worktree.
#[test]
fn a_process_that_ended_after_the_listing_keeps_no_worktree() {
    let scene: LookScene = a_look_scene("own-service-look-process-ended");
    let entry: PathBuf = a_listed_process_with_no_record(&scene, 4200);
    let looked: WorktreeProcessLook = look_at(
        &scene,
        Box::new(move || {
            std::fs::remove_dir_all(entry.as_path()).expect("the ended process leaves the table");
        }),
    );
    assert!(
        matches!(looked, WorktreeProcessLook::None),
        "a program that is gone keeps no worktree"
    );
    remove(scene.root.as_path());
}

/// A process whose parent ended while its owner was looked for is asked about again.
#[test]
fn a_process_whose_parent_ended_meanwhile_is_looked_at_again() {
    let scene: LookScene = a_look_scene("own-service-look-parent-ended");
    let entry: PathBuf = a_listed_process_with_no_record(&scene, 4201);
    give_it_a_record(entry.as_path(), 4201, 4202);
    let looked: WorktreeProcessLook = look_at(
        &scene,
        Box::new(move || {
            std::fs::remove_dir_all(entry.as_path()).expect("the child leaves the table too");
        }),
    );
    assert!(
        matches!(looked, WorktreeProcessLook::None),
        "the second look finds nothing in the worktree"
    );
    remove(scene.root.as_path());
}

/// A foreign program that runs keeps the worktree at the first look,
/// with no wait.
#[test]
fn a_running_foreign_program_keeps_the_worktree_at_once() {
    let scene: LookScene = a_look_scene("own-service-look-foreign-runs");
    let entry: PathBuf = a_listed_process_with_no_record(&scene, 4203);
    give_it_a_record(entry.as_path(), 4203, 1);
    let looked: WorktreeProcessLook = look_at(
        &scene,
        Box::new(|| panic!("a running foreign program is not waited for")),
    );
    let WorktreeProcessLook::Foreign(foreign) = looked else {
        panic!("a running foreign program keeps the worktree");
    };
    assert_eq!(foreign.count(), 1, "the one program is named");
    remove(scene.root.as_path());
}

/// A listed process nobody can be asked about for the whole wait still keeps the worktree.
#[test]
fn a_process_that_stays_listed_without_a_record_keeps_the_worktree() {
    let scene: LookScene = a_look_scene("own-service-look-stays-listed");
    let _entry: PathBuf = a_listed_process_with_no_record(&scene, 4204);
    let looked: WorktreeProcessLook = look_at(&scene, Box::new(|| {}));
    let WorktreeProcessLook::Foreign(kept) = looked else {
        panic!("a folder that is not shown to be free is kept");
    };
    assert_eq!(kept.count(), 1, "the listed process is named");
    remove(scene.root.as_path());
}
