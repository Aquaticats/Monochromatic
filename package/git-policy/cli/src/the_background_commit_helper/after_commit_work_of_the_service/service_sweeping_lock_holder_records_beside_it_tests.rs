//! What:
//!  Controls of the task that sweeps the lock-holder records beside a serving service,
//!  run with short times over a planted Git directory.
//! Why:
//!  The sweep's own controls call it directly;
//!  these show the task reaches it,
//!  goes through every slice,
//!  and leaves the folder alone while no sweep is due.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! startSweepingHolderRecords(gitDir, shortTimes); await until(() => readdirSync(folder).length === 1);
//! ```

use super::{
    SweepTimes,
    start_sweeping_finished_records_beside_the_service,
    start_sweeping_holder_records_beside_the_service,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_proof_that_says_which_process_holds_a_lock::lock_holder_records::{
    SELF_KIND,
    folder_of,
    identity_of_process,
    record_text,
};
use crate::waiting_your_turn_to_change_git_files::clearing_the_locks_left_by_processes_that_have_ended::sweeping_every_holder_record_a_slice_at_a_time::WholeFolderSweep;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// How long a control waits for the task before it says the task never swept.
const CEILING: Duration = Duration::from_secs(30);

/// How many finished records are planted:
/// several slices of `SHORT`.
const PLANTED: i64 = 10;

/// The task's times for a control.
const SHORT: SweepTimes = SweepTimes {
    between_looks: Duration::from_millis(20),
    entries_per_slice: 3,
    between_slices: Duration::from_millis(5),
    between_sweeps: Duration::from_secs(60 * 60),
    abandoned_after: Duration::from_secs(60),
};

/// The names left in the record folder.
fn left(common: &Path) -> usize {
    return std::fs::read_dir(folder_of(common))
        .expect("the record folder")
        .count();
}

/// Plant one record of a number no process has,
/// with this process's own namespace,
/// boot and machine.
fn plant_finished(
    common: &Path,
    pid: i64,
) {
    let own: String = identity_of_process(i64::from(std::process::id())).expect("own identity");
    std::fs::write(
        folder_of(common).join(pid.to_string()),
        record_text(&[(SELF_KIND, pid, own)]),
    )
    .expect("a planted record");
}

/// The task sweeps every slice once,
/// and not again until a sweep is due.
#[test]
fn the_task_sweeps_the_whole_folder_and_then_leaves_it_until_a_sweep_is_due() {
    let root: PathBuf = fixture("holder-sweep-task");
    let common: PathBuf = root.join("git");
    std::fs::create_dir_all(folder_of(common.as_path())).expect("the record folder");
    for number in 0..PLANTED {
        plant_finished(common.as_path(), 99_000_000 + number);
    }
    start_sweeping_holder_records_beside_the_service(common.as_path(), SHORT);
    let started: Instant = Instant::now();
    while left(common.as_path()) != 0 {
        assert!(
            started.elapsed() < CEILING,
            "the task never swept the folder"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    // A record planted after the sweep stays: the next sweep is an hour away.
    std::thread::sleep(SHORT.between_looks * 5);
    plant_finished(common.as_path(), 99_100_000);
    std::thread::sleep(SHORT.between_looks * 10);
    assert_eq!(left(common.as_path()), 1);
    remove(root.as_path());
}

/// The task rests between two slices,
/// so a sweep reads no faster than its slices and pauses say:
/// a folder of several slices is not emptied before the pauses between them are over.
#[test]
fn the_task_rests_between_two_slices() {
    let root: PathBuf = fixture("holder-sweep-task-rests");
    let common: PathBuf = root.join("git");
    std::fs::create_dir_all(folder_of(common.as_path())).expect("the record folder");
    for number in 0..PLANTED {
        plant_finished(common.as_path(), 99_000_000 + number);
    }
    let rest: Duration = Duration::from_millis(100);
    let resting: SweepTimes = SweepTimes {
        between_slices: rest,
        ..SHORT
    };
    let records: usize = usize::try_from(PLANTED).expect("a count");
    let pauses: u32 =
        u32::try_from(records.div_ceil(SHORT.entries_per_slice) - 1).expect("a count");
    let started: Instant = Instant::now();
    start_sweeping_holder_records_beside_the_service(common.as_path(), resting);
    while left(common.as_path()) != 0 {
        assert!(
            started.elapsed() < CEILING,
            "the task never swept the folder"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        started.elapsed() >= rest * pauses,
        "the folder was emptied in {:?}, before {pauses} pauses of {rest:?} were over",
        started.elapsed()
    );
    remove(root.as_path());
}

/// A service leaves the folder alone while another sweep of the repository runs,
/// even one whose words have grown old,
/// and sweeps once that one is gone.
#[test]
fn the_task_leaves_the_folder_to_the_sweep_that_runs() {
    let root: PathBuf = fixture("holder-sweep-task-beside-another");
    let common: PathBuf = root.join("git");
    std::fs::create_dir_all(folder_of(common.as_path())).expect("the record folder");
    for number in 0..PLANTED {
        plant_finished(common.as_path(), 99_000_000 + number);
    }
    let other: WholeFolderSweep =
        WholeFolderSweep::begin(common.as_path()).expect("a folder to sweep");
    other.note_running();
    // To this task the other sweep's words are old the moment they are written.
    let impatient: SweepTimes = SweepTimes {
        abandoned_after: Duration::ZERO,
        ..SHORT
    };
    start_sweeping_holder_records_beside_the_service(common.as_path(), impatient);
    std::thread::sleep(SHORT.between_looks * 10);
    assert_eq!(
        left(common.as_path()),
        usize::try_from(PLANTED).expect("a count")
    );
    drop(other);
    let started: Instant = Instant::now();
    while left(common.as_path()) != 0 {
        assert!(
            started.elapsed() < CEILING,
            "the task never swept the folder"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    remove(root.as_path());
}

#[test]
fn the_finished_records_task_sweeps_a_linked_worktrees_own_git_folder() {
    use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
        WorkItem,
        work_directory,
    };
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
        DONE,
        state_directory,
    };
    use std::time::UNIX_EPOCH;
    let root: PathBuf = fixture("linked-finished-sweep-task");
    let common: PathBuf = root.join("git");
    let linked_admin: PathBuf = common.join("worktrees").join("linked");
    std::fs::create_dir_all(linked_admin.as_path()).expect("the linked registration");
    let work: PathBuf = work_directory(linked_admin.as_path());
    let done: PathBuf = state_directory(work.as_path(), DONE);
    std::fs::create_dir_all(done.as_path()).expect("the linked done folder");
    let item: WorkItem = WorkItem {
        kind: WorkKind::Review,
        repository: root.join("linked-checkout"),
        git_dir: linked_admin.clone(),
        branch_ref: String::from("refs/heads/main"),
        oid: format!("{:040x}", 0),
        parent: String::from("p"),
        created: String::from("2026-12-25T00:00:00.000Z"),
        tries: 0,
        transport: false,
    };
    let path: PathBuf = done.join(item.id());
    std::fs::write(path.as_path(), item.encode()).expect("the finished record");
    let file: std::fs::File = std::fs::File::options()
        .write(true)
        .open(path.as_path())
        .expect("the record opens");
    file.set_modified(UNIX_EPOCH + Duration::from_secs(500_000))
        .expect("the record's old time");
    start_sweeping_finished_records_beside_the_service(common.as_path(), SHORT);
    let started: Instant = Instant::now();
    while path.exists() {
        assert!(
            started.elapsed() < CEILING,
            "the task never swept the linked worktree's finished records"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    remove(root.as_path());
}

/// What:
///  A finished or failed records sweep that meets no entry says nothing in the journal.
/// Why:
///   A quiet service wrote one zero-count sweep line per sweep and folder,
///  which filled the journal without saying anything happened.
#[test]
fn a_sweep_that_found_nothing_says_nothing() {
    use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
    let root: PathBuf = fixture("sweep-found-nothing");
    let common: PathBuf = root.join("git");
    let done: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
        work_directory(common.as_path()).as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::DONE,
    );
    let failed: PathBuf = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::state_directory(
        work_directory(common.as_path()).as_path(),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::FAILED,
    );
    std::fs::create_dir_all(done.as_path()).expect("the empty done folder");
    std::fs::create_dir_all(failed.as_path()).expect("the empty failed folder");
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime of one thread");
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        runtime.block_on(async {
            super::sweep_finished_once(common.as_path(), SHORT).await;
            super::sweep_failed_once(common.as_path(), SHORT).await;
        });
    });
    assert!(
        entries.is_empty(),
        "a sweep of empty folders wrote: {:?}",
        entries
            .iter()
            .map(|entry| return entry.message.as_str())
            .collect::<Vec<_>>()
    );
    remove(root.as_path());
}
