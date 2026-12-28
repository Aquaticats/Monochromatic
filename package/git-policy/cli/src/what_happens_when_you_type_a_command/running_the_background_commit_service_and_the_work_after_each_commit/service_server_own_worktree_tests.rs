//! Controls for a service whose own worktree is deleted while it serves:
//! it asks for its own socket to be stopped and ends,
//! so the socket unit does not listen for a directory that is gone.
//! A worktree that is there,
//! and one whose repository is on a device that is not mounted,
//! keep the service serving.
//! The stop is a control's own function,
//! so no manager is asked anything.

use super::*;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_batch_and_idle_limits::IDLE_EXIT;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_serve_settings::ServeSettings;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// The instance of the controls.
const INSTANCE: &str = "0000000000000000000000000000000c";

/// The file a control's stop writes,
/// beside the instance it was asked about.
const STOPPED_FILE: &str = "stopped-instance";

/// The most a control waits for the service to end:
/// far beyond what the loop needs,
/// so only a hang reaches it.
const PATIENCE: Duration = Duration::from_secs(60);

/// How often the controls' service looks at its worktree:
/// short,
/// so a control ends in moments.
const CHECK: Duration = Duration::from_millis(20);

/// A stop that names no manager and writes who it was asked about instead,
/// so a control reads it from the journal it shares with the service.
fn record_the_stop(
    instance: &str,
    journal: &Path,
) -> bool {
    std::fs::write(journal.join(STOPPED_FILE), instance).expect("the control's stop is recorded");
    return true;
}

/// One disposable world:
/// a checkout whose Git directory exists,
/// a journal directory,
/// and a socket for the service to listen on.
struct World {
    root: PathBuf,
    git_dir: PathBuf,
    journal: PathBuf,
    socket: PathBuf,
}

fn world(name: &str) -> World {
    let home: PathBuf = PathBuf::from(std::env::var_os("HOME").expect("a home directory"));
    // The socket's path must fit the kernel's 108 bytes, which the fixture tree's depth does not allow.
    let root: PathBuf = home
        .join("temp/agent")
        .join(format!("ow-{}-{name}", std::process::id()));
    let _stale = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).expect("short directory");
    let git_dir: PathBuf = root.join("checkout/.git");
    std::fs::create_dir_all(&git_dir).expect("the worktree's Git directory");
    // A checkout holds files; one that holds nothing at all looks like the mount point of a drive that is not mounted.
    std::fs::write(root.join("checkout/a-file"), b"").expect("a file of the checkout");
    let journal: PathBuf = root.join("journal");
    std::fs::create_dir_all(&journal).expect("journal");
    return World {
        socket: root.join("s"),
        root,
        git_dir,
        journal,
    };
}

impl World {
    /// The settings of a service of this world whose idle exit cannot be the reason it ends.
    fn settings(&self) -> ServeSettings {
        let mut settings: ServeSettings = ServeSettings::new(IDLE_EXIT);
        settings.instance = Some(String::from(INSTANCE));
        settings.own_git_dir = Some(self.git_dir.clone());
        settings.own_units_stop = record_the_stop;
        settings.own_worktree_check = CHECK;
        return settings;
    }

    /// Starts the service on a thread of its own and gives the thread.
    fn serve(&self) -> std::thread::JoinHandle<()> {
        let listener: UnixListener = UnixListener::bind(&self.socket).expect("bind");
        let context: LandContext = LandContext {
            git: crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context(),
            journal: self.journal.clone(),
            on_objects_written: None,
            lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
        };
        let settings: ServeSettings = self.settings();
        return std::thread::spawn(move || {
            serve(listener, &context, &settings);
        });
    }

    /// The instance the control's stop was asked about,
    /// nothing when it was not asked.
    fn stopped(&self) -> Option<String> {
        return std::fs::read_to_string(self.journal.join(STOPPED_FILE)).ok();
    }
}

/// Waits at most `PATIENCE` for a serving thread to end.
fn ended_within(thread: std::thread::JoinHandle<()>) -> bool {
    let began: Instant = Instant::now();
    while !thread.is_finished() {
        if began.elapsed() >= PATIENCE {
            return false;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let _joined = thread.join();
    return true;
}

/// The Git directory is deleted under a serving service:
/// the service asks for its own socket to be stopped and ends,
/// rather than listen on for a directory that is gone.
#[test]
fn a_service_whose_worktree_is_deleted_while_it_serves_ends_and_asks_for_its_socket_to_be_stopped()
{
    let world: World = world("gone");
    let thread: std::thread::JoinHandle<()> = world.serve();
    // Long enough for several checks with the worktree still there: nothing may be stopped for it.
    std::thread::sleep(CHECK * 5);
    assert_eq!(
        world.stopped(),
        None,
        "a worktree that is there is not stopped"
    );
    std::fs::remove_dir_all(world.git_dir.as_path()).expect("the worktree's Git directory is gone");
    assert!(
        ended_within(thread),
        "the service kept serving a worktree that is gone"
    );
    assert_eq!(
        world.stopped().as_deref(),
        Some(INSTANCE),
        "the service asks for its own socket to be stopped"
    );
    remove(world.root.as_path());
}

/// What:
///  A service that keeps a push plan for a repository that is gone ends at its next check,
///  even though the plan counts the service as busy.
/// Why:
///   This is the measured state of 2026-11-11:
/// units of deleted throwaway repositories logged "push will be tried again ... next_try=149" every 600 s,
/// and a pending plan counts the service busy forever,
/// so the busy answer to a timeout ended every wake before the worktree was asked about.
/// The plan itself ends with the stop the service asks for,
/// which the control for the units of a gone worktree covers.
#[test]
fn a_service_with_a_push_plan_pending_ends_when_its_repository_is_deleted() {
    let world: World = world("gone-with-a-plan");
    // A repository that is then deleted, under a directory that holds an entry of its own.
    let holder: PathBuf = world.root.join("work");
    let repository: PathBuf = holder.join("repository-a");
    let git_dir: PathBuf = repository.join(".git");
    std::fs::create_dir_all(git_dir.as_path()).expect("the Git directory of a repository");
    std::fs::write(holder.join("kept.txt"), "another entry").expect("an entry beside it");
    let plan: crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan =
        crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_store_plan_record::StoredPlan {
            git_dir: git_dir.clone(),
            item: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem {
                kind: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind::Push,
                repository: repository.clone(),
                git_dir: git_dir.clone(),
                branch_ref: String::from("refs/heads/main"),
                oid: String::from("0123456789abcdef0123456789abcdef01234567"),
                parent: String::from("fedcba9876543210fedcba9876543210fedcba98"),
                created: String::from("2026-11-11T08:55:00.000-05:00"),
                tries: 148,
                transport: false,
            },
            attempt: 149,
        };
    crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retry_plans_on_disk::save(
        world
            .journal
            .join(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY)
            .as_path(),
        &plan,
    )
    .expect("the plan is kept");
    std::fs::remove_dir_all(repository.as_path()).expect("the repository is deleted");
    let mut settings: ServeSettings = world.settings();
    settings.own_git_dir = Some(git_dir);
    let listener: UnixListener = UnixListener::bind(&world.socket).expect("bind");
    let context: LandContext = LandContext {
        git: crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context(),
        journal: world.journal.clone(),
        on_objects_written: None,
        lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
    };
    let thread: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        serve(listener, &context, &settings);
    });
    assert!(
        ended_within(thread),
        "a planned push for a repository that is gone kept the service alive after its check"
    );
    assert_eq!(
        world.stopped().as_deref(),
        Some(INSTANCE),
        "the service asks for its own socket to be stopped"
    );
    remove(world.root.as_path());
}

/// What:
///  A service whose repository is deleted,
///  leaving the folder that held it empty,
///  ends at its next look.
/// Why:
///   The tests that made throwaway repositories removed the whole folder under a build folder's empty tmp:
///  the Git directory and the folder that held it were gone,
///  and nothing above held an entry,
///  so the old proof read an unmounted mount point and the service kept waiting for hours.
#[test]
fn a_service_whose_worktree_is_deleted_leaving_its_folder_empty_ends() {
    let world: World = world("empty-folder");
    let holder: PathBuf = world.root.join("tmp");
    let repository: PathBuf = holder.join("throwaway/repository");
    let git_dir: PathBuf = repository.join(".git");
    std::fs::create_dir_all(git_dir.as_path()).expect("the Git directory of a repository");
    let mut settings: ServeSettings = world.settings();
    settings.own_git_dir = Some(git_dir.clone());
    let listener: UnixListener = UnixListener::bind(&world.socket).expect("bind");
    let context: LandContext = LandContext {
        git: crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context(),
        journal: world.journal.clone(),
        on_objects_written: None,
        lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
    };
    let thread: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        serve(listener, &context, &settings);
    });
    std::thread::sleep(CHECK * 5);
    assert_eq!(
        world.stopped(),
        None,
        "a worktree that is there is not stopped"
    );
    // Only what stood in the folder goes: the folder itself stays and is empty, like the mount point of a drive.
    std::fs::remove_dir_all(holder.join("throwaway"))
        .expect("the repository and its folder are gone");
    assert_eq!(
        std::fs::read_dir(holder.as_path())
            .expect("the folder that held it")
            .count(),
        0,
        "the folder that held the repository is there and empty"
    );
    assert!(
        ended_within(thread),
        "the service kept serving a repository deleted from an empty folder"
    );
    assert_eq!(world.stopped().as_deref(), Some(INSTANCE));
    remove(world.root.as_path());
}

/// A held commit that cannot be settled does not count the service busy:
/// the service ends at its idle exit.
#[test]
fn a_service_with_a_conflicting_held_commit_ends_at_its_idle_exit() {
    let world: World = world("held-idle");
    let held: crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held =
        crate::the_fields_of_a_commit_kept_off_its_branch::held_commit_fields::Held {
            seq: 1,
            journal: world.journal.join("other-journal"),
            repository: world.root.join("checkout"),
            common_dir: world.git_dir.clone(),
            git_dir: world.git_dir.clone(),
            reference: crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName::from_text("refs/heads/main"),
            old: String::from("1"),
            new: String::from("2"),
            commits: vec![String::from("2")],
            index: world.git_dir.join("index"),
            reflog: Vec::new(),
            locks: Vec::new(),
            behind: Vec::new(),
            behind_seqs: Vec::new(),
            behind_captures: Vec::new(),
            captures: Vec::new(),
            created: String::from("2026-01-01T00:00:00.000Z"),
            named_paths: Vec::new(),
        };
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::write(
        world.git_dir.as_path(),
        &held,
    )
    .expect("the held record");
    let listener: UnixListener = UnixListener::bind(&world.socket).expect("bind");
    let context: LandContext = LandContext {
        git: crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context(),
        journal: world.journal.clone(),
        on_objects_written: None,
        lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
    };
    let mut settings: ServeSettings = world.settings();
    settings.idle = Duration::from_millis(40);
    settings.own_worktree_check = Duration::from_millis(5);
    let thread: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        serve(listener, &context, &settings);
    });
    assert!(
        ended_within(thread),
        "a held commit that cannot be settled ends the service at its idle exit"
    );
    assert_eq!(world.stopped(), None);
    remove(world.root.as_path());
}

/// A worktree that is still there keeps the service serving:
/// every check finds it and nothing is stopped.
#[test]
fn a_service_whose_worktree_is_there_keeps_serving() {
    let world: World = world("present");
    let thread: std::thread::JoinHandle<()> = world.serve();
    std::thread::sleep(CHECK * 10);
    assert!(
        !thread.is_finished(),
        "a worktree that is there keeps its service"
    );
    assert_eq!(world.stopped(), None);
    remove(world.root.as_path());
}

/// A repository on a device that is not mounted is not gone:
/// its mount point is there and empty,
/// the checkout that held the Git directory is not,
/// and the service keeps serving.
#[test]
fn a_service_whose_worktree_is_on_a_device_that_is_not_mounted_keeps_serving() {
    let world: World = world("unmounted");
    let mount_point: PathBuf = world.root.join("drive");
    std::fs::create_dir_all(mount_point.as_path()).expect("mount point");
    let mut settings: ServeSettings = world.settings();
    settings.own_git_dir = Some(mount_point.join("repository/.git"));
    let listener: UnixListener = UnixListener::bind(&world.socket).expect("bind");
    let context: LandContext = LandContext {
        git: crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context(),
        journal: world.journal.clone(),
        on_objects_written: None,
        lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
    };
    let thread: std::thread::JoinHandle<()> = std::thread::spawn(move || {
        serve(listener, &context, &settings);
    });
    std::thread::sleep(CHECK * 10);
    assert!(
        !thread.is_finished(),
        "a worktree on a device that is not mounted is not gone"
    );
    assert_eq!(world.stopped(), None);
    remove(world.root.as_path());
}
