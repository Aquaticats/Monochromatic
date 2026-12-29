//! Controls for the two looks that run beside the repository's other work:
//! a held look lets a relink,
//! a prewarm,
//! a sweep and a trash finish,
//! a stop ends a held look and the next service takes it up,
//! and two looks of one kind for one repository never run at once.

use super::*;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work::drain;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_acceptable_records_and_claims::is_acceptable;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_git_handlers::GitHandlers;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_handlers_and_verdicts::WorkHandlers;
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::add_ask_the_commit_service::{
    after_a_try_record_is_published_point,
    before_a_try_record_is_written_point,
    queue_a_try_again,
};
use crate::the_background_commit_helper::running_the_steps_of_one_zfs_add_one_after_another::unfinished_add_attempts::settle_the_unfinished_adds_no_command_waits_for;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::{
    fixture,
    git_context,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::{
    Verdict,
    WorkKind,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::DONE;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::hold_the_point;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next_of;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_settling::settle;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
    AttemptState,
    read_attempt,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    NONCE,
    common_directory_in,
    publish_under,
    record_naming,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::home_folder;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::child_test_process::{
    ChildTest,
    passed,
    started,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::{
    finished_within_at,
    wait_until as wait_while_the_run_works,
};
use monochromatic_starting_and_watching_programs::watching_a_started_program_until_it_stops_making_progress::stop_of_the_service_noticed_by_its_children::{
    prepare_to_notice,
    record_from_a_signal_handler,
};
use std::future::Future;
use std::pin::Pin;
use std::process::{
    Child,
    Stdio,
};
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
use std::time::{
    Duration,
    Instant,
};

/// One hold a control armed on a look thread.
struct HeldLook {
    /// The fault point the look reaches.
    point: String,
    /// Where the thread says it reached the point.
    reached: std::sync::mpsc::Sender<()>,
    /// The end the control sends on to let the thread go.
    let_go: std::sync::mpsc::Receiver<()>,
    /// Set once the look thread has left the hold.
    left: Arc<AtomicBool>,
}

/// The holds of this process,
/// each taken by the first thread that reaches its point.
static HELD_LOOKS: Mutex<Vec<HeldLook>> = Mutex::new(Vec::new());

/// The pairs of look kind and repository whose thread has reached its start.
static LOOKS_REACHED: Mutex<Vec<(LookKind, PathBuf)>> = Mutex::new(Vec::new());

/// Arm a hold on the look at `point` and answer the two ends a control waits on and releases with.
fn hold_the_look(
    point: &str
) -> (
    std::sync::mpsc::Receiver<()>,
    std::sync::mpsc::Sender<()>,
    Arc<AtomicBool>,
) {
    let (reached, reached_wait) = std::sync::mpsc::channel::<()>();
    let (let_go, held) = std::sync::mpsc::channel::<()>();
    let left: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    HELD_LOOKS
        .lock()
        .expect("the hold registry")
        .push(HeldLook {
            point: String::from(point),
            reached,
            let_go: held,
            left: Arc::clone(&left),
        });
    return (reached_wait, let_go, left);
}

/// Note that a look thread of `kind` for `repository` started.
pub(super) fn note_a_look_reached(
    kind: LookKind,
    repository: &Path,
) {
    LOOKS_REACHED
        .lock()
        .expect("the reached registry")
        .push((kind, repository.to_path_buf()));
}

/// How many looks of `kind` for `repository` have started.
fn looks_reached(
    kind: LookKind,
    repository: &Path,
) -> usize {
    return LOOKS_REACHED
        .lock()
        .expect("the reached registry")
        .iter()
        .filter(|(known, path)| return *known == kind && path.as_path() == repository)
        .count();
}

/// Wait at `point` while a control holds the look,
/// or until the service is stopping.
pub(super) fn wait_while_a_control_holds(point: &str) {
    let taken: Option<HeldLook> = {
        let mut registry = HELD_LOOKS.lock().expect("the hold registry");
        let found: Option<usize> = registry.iter().position(|held| return held.point == point);
        found.map(|index| return registry.remove(index))
    };
    let Some(held) = taken else {
        return;
    };
    let _said = held.reached.send(());
    loop {
        match held.let_go.recv_timeout(Duration::from_millis(10)) {
            Ok(()) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                if is_stopping() {
                    break;
                }
            }
        }
    }
    held.left.store(true, Ordering::SeqCst);
}

/// Release a hold when the control ends,
/// a panic included.
struct ReleaseTheHold {
    /// The end that lets the held look go on,
    /// until it is sent once.
    let_go: Option<std::sync::mpsc::Sender<()>>,
    /// Whether the control already released the hold.
    released: Arc<AtomicBool>,
}

impl ReleaseTheHold {
    /// Keep the sender until this value drops.
    fn keeping(let_go: std::sync::mpsc::Sender<()>) -> (ReleaseTheHold, Arc<AtomicBool>) {
        let released: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
        return (
            ReleaseTheHold {
                let_go: Some(let_go),
                released: Arc::clone(&released),
            },
            released,
        );
    }
}

impl Drop for ReleaseTheHold {
    fn drop(&mut self) {
        self.released.store(true, Ordering::SeqCst);
        if let Some(sender) = self.let_go.take() {
            let _sent = sender.send(());
        }
    }
}

/// The work items of the drain control:
/// one of each kind the held look must not keep from finishing.
fn work_item(
    repository_path: &Path,
    common: &Path,
    kind: WorkKind,
    oid: &str,
) -> WorkItem {
    return WorkItem {
        kind,
        repository: repository_path.to_path_buf(),
        git_dir: common.to_path_buf(),
        branch_ref: String::from("refs/heads/main"),
        oid: String::from(oid),
        parent: String::new(),
        created: String::from("2026-01-01T00:00:00.000Z"),
        tries: 0,
        transport: false,
    };
}

/// How many maintenance runs one second of repeated drains may make for one waiting unfinished add.
const MOST_MAINTENANCES_IN_A_SECOND: usize = 2;

/// Handlers that run the production upkeep,
/// starting the two looks,
/// and mark each other kind done.
struct UpkeepStartingLooks {
    /// The real handlers whose upkeep starts the looks.
    real: GitHandlers,
    /// How many maintenance runs were asked of this handler.
    maintenances: Arc<AtomicUsize>,
    /// Whether the relink finished.
    relinked: Arc<AtomicBool>,
    /// Whether the prewarm finished.
    prewarmed: Arc<AtomicBool>,
    /// Whether the sweep finished.
    swept: Arc<AtomicBool>,
    /// Whether the trash finished.
    trashed: Arc<AtomicBool>,
    /// Whether the push finished.
    pushed: Arc<AtomicBool>,
}

impl UpkeepStartingLooks {
    /// Mark `flag` and answer done.
    fn marking(flag: &Arc<AtomicBool>) -> Pin<Box<dyn Future<Output = Verdict> + Send + 'static>> {
        let mine: Arc<AtomicBool> = Arc::clone(flag);
        return Box::pin(async move {
            mine.store(true, Ordering::SeqCst);
            return Verdict::Done;
        });
    }
}

impl WorkHandlers for UpkeepStartingLooks {
    fn push(
        &self,
        _items: &[WorkItem],
    ) -> Verdict {
        self.pushed.store(true, Ordering::SeqCst);
        return Verdict::Done;
    }

    fn maintenance(
        &self,
        item: &WorkItem,
    ) -> Verdict {
        return self.real.maintenance(item);
    }

    fn maintenance_awaiting<'a>(
        &'a self,
        item: &'a WorkItem,
    ) -> Pin<Box<dyn Future<Output = Verdict> + Send + 'a>> {
        self.maintenances.fetch_add(1, Ordering::SeqCst);
        return self.real.maintenance_awaiting(item);
    }

    fn review(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn prewarm_awaiting<'a>(
        &'a self,
        _item: &'a WorkItem,
    ) -> Pin<Box<dyn Future<Output = Verdict> + Send + 'a>> {
        return UpkeepStartingLooks::marking(&self.prewarmed);
    }

    fn relink_awaiting<'a>(
        &'a self,
        _item: &'a WorkItem,
    ) -> Pin<Box<dyn Future<Output = Verdict> + Send + 'a>> {
        return UpkeepStartingLooks::marking(&self.relinked);
    }

    fn trash_awaiting<'a>(
        &'a self,
        _item: &'a WorkItem,
    ) -> Pin<Box<dyn Future<Output = Verdict> + Send + 'a>> {
        return UpkeepStartingLooks::marking(&self.trashed);
    }

    fn landed_sweep_awaiting<'a>(
        &'a self,
        _item: &'a WorkItem,
    ) -> Pin<Box<dyn Future<Output = Verdict> + Send + 'a>> {
        return UpkeepStartingLooks::marking(&self.swept);
    }
}

/// What:
///  A look held open does not keep a relink,
///  a prewarm,
///  a sweep and a trash from finishing.
/// Why:
///  The look can take many minutes,
///  and the repository's other work must go on beside it.
#[test]
fn a_held_look_does_not_keep_the_other_work_of_the_repository_from_finishing() {
    let root: PathBuf = fixture("looks-beside-the-drain");
    let repository_path: PathBuf = repository(root.as_path(), "repo");
    let common: PathBuf = repository_path.join(".git");
    let kinds: [(WorkKind, &str); 6] = [
        (
            WorkKind::Maintenance,
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        ),
        (WorkKind::Push, "ffffffffffffffffffffffffffffffffffffffff"),
        (WorkKind::Relink, "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"),
        (
            WorkKind::Prewarm,
            "cccccccccccccccccccccccccccccccccccccccc",
        ),
        (
            WorkKind::LandedSweep,
            "dddddddddddddddddddddddddddddddddddddddd",
        ),
        (WorkKind::Trash, "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee"),
    ];
    let work: PathBuf = work_directory(common.as_path());
    for (kind, oid) in kinds {
        let item: WorkItem = work_item(repository_path.as_path(), common.as_path(), kind, oid);
        assert!(
            is_acceptable(&item, common.as_path()),
            "{kind:?} is acceptable"
        );
        enqueue(work.as_path(), &item).expect("the record is queued");
    }
    let point: String = LookKind::GivenUpClones.hold_point(common.as_path());
    let (arrived, let_go, left_the_hold) = hold_the_look(point.as_str());
    let (release, released): (ReleaseTheHold, Arc<AtomicBool>) = ReleaseTheHold::keeping(let_go);
    let relinked: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let prewarmed: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let swept: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let trashed: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let pushed: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let handler: UpkeepStartingLooks = UpkeepStartingLooks {
        real: GitHandlers::new_for_a_test(git_context()),
        maintenances: Arc::new(AtomicUsize::new(0)),
        relinked: Arc::clone(&relinked),
        prewarmed: Arc::clone(&prewarmed),
        swept: Arc::clone(&swept),
        trashed: Arc::clone(&trashed),
        pushed: Arc::clone(&pushed),
    };
    let (drained_sender, drained) = std::sync::mpsc::channel::<()>();
    let common_for_drain: PathBuf = common.clone();
    let runner = std::thread::spawn(move || {
        let _watermark = drain(common_for_drain.as_path(), &handler, &ClaimTime::read());
        let _sent = drained_sender.send(());
    });
    assert!(
        arrived.recv_timeout(Duration::from_secs(30)).is_ok(),
        "the held look reached its start"
    );
    let all_finished = || {
        return relinked.load(Ordering::SeqCst)
            && prewarmed.load(Ordering::SeqCst)
            && swept.load(Ordering::SeqCst)
            && trashed.load(Ordering::SeqCst)
            && pushed.load(Ordering::SeqCst);
    };
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while !all_finished() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    let finished_while_held: bool = all_finished();
    let held_still: bool =
        !left_the_hold.load(Ordering::SeqCst) && !released.load(Ordering::SeqCst);
    drop(release);
    let _drained_within: Result<(), std::sync::mpsc::RecvTimeoutError> =
        drained.recv_timeout(Duration::from_secs(30));
    let _joined = runner.join();
    assert!(
        finished_while_held,
        "a held look does not hold the relink, prewarm, sweep, trash and push back: relinked={}, prewarmed={}, swept={}, trashed={}, pushed={}",
        relinked.load(Ordering::SeqCst),
        prewarmed.load(Ordering::SeqCst),
        swept.load(Ordering::SeqCst),
        trashed.load(Ordering::SeqCst),
        pushed.load(Ordering::SeqCst)
    );
    assert!(
        held_still,
        "the other work finished while the look was still held"
    );
    remove(root.as_path());
}

/// The variable in which one control hands another the fixture it planted.
const FIXTURE_OF_THE_STOPPED_SERVICE: &str = "TEST_ONLY_FIXTURE_OF_THE_STOPPED_SERVICE";

/// The name of the control that stands in for the service before.
const THE_CONTROL_THAT_IS_STOPPED: &str = "a_stop_of_the_service_ends_a_look_and_keeps_its_work";

/// Plant one unfinished add that no pool can settle,
/// so its try ends with words.
fn plant_an_unfinished_add(root: &Path) -> PathBuf {
    let common: PathBuf = common_directory_in(root);
    let slot: PathBuf = root.join(".claude").join("worktrees").join("topic");
    std::fs::create_dir_all(slot.join(".git").as_path()).expect("the copied administration");
    let registration: PathBuf = common.join("worktrees").join("topic");
    std::fs::create_dir_all(registration.as_path()).expect("the registration");
    std::fs::write(registration.join("index"), b"DIRC").expect("the published index");
    let record = record_naming(
        Phase::Mounted,
        slot.as_path(),
        registration.as_path(),
        Some(b"gitdir: /fixture/.git/worktrees/topic\n".to_vec()),
    );
    publish_under(common.as_path(), &record, "topic");
    return common;
}

/// Wait until `done` holds,
/// judged by the run's own progress rather than a clock,
/// and fail with `what` when the run stops working for `STILL_WORKING_WINDOW`.
fn wait_until_within(
    what: &str,
    done: &dyn Fn() -> bool,
) {
    assert!(wait_while_the_run_works(done), "waited for {what}");
}

/// What:
///  A stop of the service ends a look that is held open and leaves its work for the next service.
/// Why:
///  The look is work the service started,
///  so a stop ends it cleanly and nothing it had not done is lost.
///  The stop is a state of the whole process,
///  so the body runs in a child of its own.
///  `the_next_service_takes_up_what_a_stopped_look_left` hands it the fixture whose work the next service then takes up.
#[test]
fn a_stop_of_the_service_ends_a_look_and_keeps_its_work() {
    run_the_body_in_a_child_of_its_own(module_path!(), THE_CONTROL_THAT_IS_STOPPED, || {
        let handed: Option<PathBuf> =
            std::env::var_os(FIXTURE_OF_THE_STOPPED_SERVICE).map(PathBuf::from);
        let common: PathBuf = match handed.as_ref() {
            Some(root) => root.join(".git"),
            None => plant_an_unfinished_add(fixture("looks-stop-ends-a-look").as_path()),
        };
        prepare_to_notice().expect("the stop can be noticed");
        let point: String = LookKind::UnfinishedAdds.hold_point(common.as_path());
        let (arrived, let_go, _left) = hold_the_look(point.as_str());
        let (_release, _released): (ReleaseTheHold, Arc<AtomicBool>) =
            ReleaseTheHold::keeping(let_go);
        let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        start_the_looks_beside_the_service(
            common.as_path(),
            Path::new("/nonexistent-real-git"),
            Some(Arc::clone(&busy)),
        );
        assert!(
            arrived.recv_timeout(Duration::from_secs(30)).is_ok(),
            "the held look reached its start"
        );
        wait_until_within(
            "the other look to finish while the held look keeps the service alive",
            &|| return busy.load(Ordering::SeqCst) == 1,
        );
        assert_eq!(
            busy.load(Ordering::SeqCst),
            1,
            "the held look keeps the service alive after the other look ended"
        );
        assert!(
            record_from_a_signal_handler(libc::SIGTERM),
            "the stop is recorded"
        );
        wait_until_within("the stopped look to let go", &|| {
            return busy.load(Ordering::SeqCst) == 0;
        });
        let home: PathBuf = home_folder(common.as_path());
        assert!(
            read_attempt(home.as_path(), "topic", Some(NONCE)).is_none(),
            "the stopped look wrote nothing of the add it did not reach"
        );
        if handed.is_none() {
            remove(common.parent().expect("the fixture root"));
        }
    });
}

/// What:
///  The next service takes up the add whose look ended with the stop of another service.
/// Why:
///  A stopped look writes no record,
///  so nothing tells the next service to leave the add alone.
///  The stopped service is a run of `a_stop_of_the_service_ends_a_look_and_keeps_its_work` in a process of its own,
///  because a stop recorded here would stop the looks of this process too.
#[test]
fn the_next_service_takes_up_what_a_stopped_look_left() {
    let root: PathBuf = fixture("looks-stop-taken-up");
    let common: PathBuf = plant_an_unfinished_add(root.as_path());
    let module: &str = module_path!()
        .split_once("::")
        .expect("a module below the crate")
        .1;
    let stopped: String = format!("{module}::{THE_CONTROL_THAT_IS_STOPPED}");
    let _ended = passed(ChildTest {
        exact_test: stopped.as_str(),
        environment: &[(FIXTURE_OF_THE_STOPPED_SERVICE, root.as_os_str())],
        ..ChildTest::default()
    });
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    start_the_looks_beside_the_service(
        common.as_path(),
        Path::new("/nonexistent-real-git"),
        Some(Arc::clone(&busy)),
    );
    let home: PathBuf = home_folder(common.as_path());
    wait_until_within("the next service to take the add up and finish", &|| {
        return busy.load(Ordering::SeqCst) == 0
            && read_attempt(home.as_path(), "topic", Some(NONCE))
                .is_some_and(|attempt| return attempt.state != AttemptState::Running);
    });
    let attempt = read_attempt(home.as_path(), "topic", Some(NONCE)).expect("the try's record");
    assert_eq!(
        attempt.state,
        AttemptState::Stays,
        "the next service took the add up and recorded why it cannot settle"
    );
    remove(root.as_path());
}

/// What:
///  Two looks of one kind for one repository never run at once.
/// Why:
///  Each look asks a great deal of the disk,
///  and a second one beside the first would double it.
#[test]
fn two_looks_at_once_do_not_happen() {
    let root: PathBuf = fixture("looks-two-at-once");
    let common: PathBuf = common_directory_in(root.as_path());
    let given_up_point: String = LookKind::GivenUpClones.hold_point(common.as_path());
    let unfinished_point: String = LookKind::UnfinishedAdds.hold_point(common.as_path());
    let (given_up_arrived, given_up_let_go, _given_up_left) =
        hold_the_look(given_up_point.as_str());
    let (unfinished_arrived, unfinished_let_go, _unfinished_left) =
        hold_the_look(unfinished_point.as_str());
    let (given_up_release, _given_up_released): (ReleaseTheHold, Arc<AtomicBool>) =
        ReleaseTheHold::keeping(given_up_let_go);
    let (unfinished_release, _unfinished_released): (ReleaseTheHold, Arc<AtomicBool>) =
        ReleaseTheHold::keeping(unfinished_let_go);
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    start_the_looks_beside_the_service(
        common.as_path(),
        Path::new("/nonexistent-real-git"),
        Some(Arc::clone(&busy)),
    );
    assert!(
        given_up_arrived
            .recv_timeout(Duration::from_secs(30))
            .is_ok(),
        "the given-up clone look reached its start"
    );
    assert!(
        unfinished_arrived
            .recv_timeout(Duration::from_secs(30))
            .is_ok(),
        "the unfinished-add look reached its start"
    );
    start_the_looks_beside_the_service(
        common.as_path(),
        Path::new("/nonexistent-real-git"),
        Some(Arc::clone(&busy)),
    );
    assert_eq!(
        busy.load(Ordering::SeqCst),
        2,
        "a second start begins no second look of either kind"
    );
    drop(given_up_release);
    drop(unfinished_release);
    wait_until_within("both looks to end", &|| {
        return busy.load(Ordering::SeqCst) == 0;
    });
    assert_eq!(
        looks_reached(LookKind::GivenUpClones, common.as_path()),
        2,
        "the asked look looked once more for the given-up clones"
    );
    assert_eq!(
        looks_reached(LookKind::UnfinishedAdds, common.as_path()),
        2,
        "the asked look looked once more for the unfinished adds"
    );
    assert!(
        settle_the_unfinished_adds_no_command_waits_for(
            common.as_path(),
            Path::new("/nonexistent-real-git"),
        )
        .is_empty(),
        "the fixture holds no unfinished add to settle"
    );
    remove(root.as_path());
}

/// One unfinished-add upkeep record for `slot` in `repository_path`'s queue.
fn unfinished_add_item(
    repository_path: &Path,
    common: &Path,
) -> WorkItem {
    let mut item: WorkItem = work_item(
        repository_path,
        common,
        WorkKind::Maintenance,
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    );
    item.branch_ref = String::from(
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_ids_and_names::UNFINISHED_ADD_REFERENCE,
    );
    item.parent = String::from("topic");
    return item;
}

/// How many pending records the work queue of `common` holds.
fn pending_records(common: &Path) -> usize {
    let Ok(listing) = std::fs::read_dir(work_directory(common).join("pending")) else {
        return 0;
    };
    return listing.flatten().count();
}

fn handler_counting(maintenances: &Arc<AtomicUsize>) -> UpkeepStartingLooks {
    return UpkeepStartingLooks {
        real: GitHandlers::new_for_a_test(git_context()),
        maintenances: Arc::clone(maintenances),
        relinked: Arc::new(AtomicBool::new(false)),
        prewarmed: Arc::new(AtomicBool::new(false)),
        swept: Arc::new(AtomicBool::new(false)),
        trashed: Arc::new(AtomicBool::new(false)),
        pushed: Arc::new(AtomicBool::new(false)),
    };
}

/// Wait until the attempt record of a planted unfinished add says a try ended.
fn wait_for_try_end(home: &Path) {
    wait_until_within("the try to end", &|| {
        return read_attempt(home, "topic", Some(NONCE))
            .is_some_and(|attempt| return attempt.state != AttemptState::Running);
    });
}

/// A running look with an unfinished-add record waiting makes no more maintenance in a second,
/// and the look looks once more when it ends so the try comes.
#[test]
fn a_drain_with_a_running_look_does_not_spin_and_the_try_comes_when_it_ends() {
    let root: PathBuf = fixture("looks-running-no-spin");
    let repository_path: PathBuf = repository(root.as_path(), "repo");
    let common: PathBuf = plant_an_unfinished_add(repository_path.as_path());
    let work: PathBuf = work_directory(common.as_path());
    let item: WorkItem = unfinished_add_item(repository_path.as_path(), common.as_path());
    assert!(is_acceptable(&item, common.as_path()));
    enqueue(work.as_path(), &item).expect("the record is queued");
    let point: String = LookKind::UnfinishedAdds.hold_point(common.as_path());
    let (arrived, let_go, _left) = hold_the_look(point.as_str());
    let (release, _released): (ReleaseTheHold, Arc<AtomicBool>) = ReleaseTheHold::keeping(let_go);
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    start_the_looks_beside_the_service(
        common.as_path(),
        Path::new("/nonexistent-real-git"),
        Some(Arc::clone(&busy)),
    );
    assert!(arrived.recv_timeout(Duration::from_secs(30)).is_ok());
    let looks_before: usize = looks_reached(LookKind::UnfinishedAdds, common.as_path());
    let maintenances: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let handler: UpkeepStartingLooks = handler_counting(&maintenances);
    let started: Instant = Instant::now();
    while started.elapsed() < Duration::from_secs(1) {
        let _wait = drain(common.as_path(), &handler, &ClaimTime::read());
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        maintenances.load(Ordering::SeqCst) <= MOST_MAINTENANCES_IN_A_SECOND,
        "at most {MOST_MAINTENANCES_IN_A_SECOND} maintenances ran in a second, and {} ran",
        maintenances.load(Ordering::SeqCst)
    );
    assert_eq!(
        looks_reached(LookKind::UnfinishedAdds, common.as_path()),
        looks_before,
        "no second look started while the first was held"
    );
    let home: PathBuf = home_folder(common.as_path());
    drop(release);
    wait_for_try_end(home.as_path());
    wait_until_within("the look to end", &|| {
        return busy.load(Ordering::SeqCst) == 0;
    });
    assert_eq!(
        looks_reached(LookKind::UnfinishedAdds, common.as_path()),
        looks_before + 1,
        "the look asked for while it ran looked once more"
    );
    remove(root.as_path());
}

/// A pass claim another process holds leaves the unfinished-add record pending without spinning,
/// and the try comes after the claim is given back.
#[test]
fn a_drain_with_a_held_pass_claim_does_not_spin_and_the_try_comes_after_it_is_given_back() {
    let root: PathBuf = fixture("looks-pass-claim-no-spin");
    let repository_path: PathBuf = repository(root.as_path(), "repo");
    let common: PathBuf = plant_an_unfinished_add(repository_path.as_path());
    let work: PathBuf = work_directory(common.as_path());
    let item: WorkItem = unfinished_add_item(repository_path.as_path(), common.as_path());
    assert!(is_acceptable(&item, common.as_path()));
    enqueue(work.as_path(), &item).expect("the record is queued");
    let pass_folder = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::given_up_folder(common.as_path());
    std::fs::create_dir_all(pass_folder.as_path()).expect("the pass folder");
    let mut claim = match crate::converting_the_main_checkout::single_owner_claim::take_claim(
        pass_folder.as_path(),
        std::ffi::OsStr::new(crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::UNFINISHED_ADD_PASS_CLAIM),
    ) {
        Ok(crate::converting_the_main_checkout::single_owner_claim::ClaimOutcome::Held(claim)) => claim,
        _ => panic!("the test takes the pass claim"),
    };
    let maintenances: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let handler: UpkeepStartingLooks = handler_counting(&maintenances);
    let started: Instant = Instant::now();
    while started.elapsed() < Duration::from_secs(1) {
        let _wait = drain(common.as_path(), &handler, &ClaimTime::read());
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        maintenances.load(Ordering::SeqCst) <= MOST_MAINTENANCES_IN_A_SECOND,
        "at most {MOST_MAINTENANCES_IN_A_SECOND} maintenances ran in a second, and {} ran",
        maintenances.load(Ordering::SeqCst)
    );
    wait_until_within("the record left pending", &|| {
        return pending_records(common.as_path()) == 1;
    });
    claim.release().expect("the test gives the pass claim back");
    let home: PathBuf = home_folder(common.as_path());
    wait_until_within("the try to come after the claim", &|| {
        let _wait = drain(common.as_path(), &handler, &ClaimTime::read());
        return read_attempt(home.as_path(), "topic", Some(NONCE))
            .is_some_and(|attempt| return attempt.state != AttemptState::Running);
    });
    remove(root.as_path());
}

/// A record whose home cannot be written waits until its pause ends,
/// makes no maintenance while paused,
/// and its try comes once the folder is writable and the pause is over.
#[test]
fn a_drain_with_a_folder_that_cannot_be_written_does_not_spin() {
    use std::os::unix::fs::PermissionsExt as _;
    let root: PathBuf = fixture("looks-unwritable-no-spin");
    let repository_path: PathBuf = repository(root.as_path(), "repo");
    let common: PathBuf = plant_an_unfinished_add(repository_path.as_path());
    let work: PathBuf = work_directory(common.as_path());
    let home: PathBuf = home_folder(common.as_path());
    std::fs::set_permissions(home.as_path(), std::fs::Permissions::from_mode(0o500))
        .expect("the record folder is read-only");
    let item: WorkItem = unfinished_add_item(repository_path.as_path(), common.as_path());
    assert!(is_acceptable(&item, common.as_path()));
    enqueue(work.as_path(), &item).expect("the record is queued");
    let maintenances: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let handler: UpkeepStartingLooks = handler_counting(&maintenances);
    let _first: Option<Duration> = drain(common.as_path(), &handler, &ClaimTime::read());
    wait_until_within("the paused record", &|| {
        return pending_records(common.as_path()) == 1;
    });
    let before: usize = maintenances.load(Ordering::SeqCst);
    let pause: Duration = drain(common.as_path(), &handler, &ClaimTime::read())
        .expect("the drain names the end of the pause");
    assert!(pause > Duration::ZERO, "the pause is still ahead");
    assert!(
        pause <= crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_pauses::FIRST_PAUSE,
        "the first pause is bounded by FIRST_PAUSE: {pause:?}"
    );
    let _still_paused: Option<Duration> = drain(common.as_path(), &handler, &ClaimTime::read());
    assert_eq!(
        maintenances.load(Ordering::SeqCst),
        before,
        "no maintenance runs while the pause stands"
    );
    std::fs::set_permissions(home.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the record folder is writable again");
    let pending = std::fs::read_dir(work.join("pending"))
        .expect("the pending folder")
        .flatten()
        .next()
        .expect("the paused record")
        .path();
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(pending.as_path())
        .expect("the record opens");
    file.set_modified(std::time::SystemTime::now() - Duration::from_secs(1))
        .expect("the pause is over");
    drop(file);
    let _after: Option<Duration> = drain(common.as_path(), &handler, &ClaimTime::read());
    wait_for_try_end(home.as_path());
    assert!(maintenances.load(Ordering::SeqCst) > before, "the try ran");
    remove(root.as_path());
}

/// Wait up to thirty seconds for a held point to be reached.
fn wait_for_hold(reached: tokio::sync::oneshot::Receiver<()>) -> Option<()> {
    return finished_within_at(Duration::from_secs(30), move || {
        return reached.blocking_recv().ok();
    })
    .flatten();
}

/// What:
///  A try record that could not run is published with its pause already set,
///  and a drain that looks while the look is held after publishing leaves it pending and names its wait.
/// Why:
///  A drain that took the record between its publish and its pause settled the next try done without running it,
///  so a wait for the paused record found none for its whole window.
#[test]
fn a_try_record_that_could_not_run_is_published_with_its_pause() {
    use std::os::unix::fs::PermissionsExt as _;
    let root: PathBuf = fixture("looks-record-born-paused");
    let repository_path: PathBuf = repository(root.as_path(), "repo");
    let common: PathBuf = plant_an_unfinished_add(repository_path.as_path());
    let home: PathBuf = home_folder(common.as_path());
    std::fs::set_permissions(home.as_path(), std::fs::Permissions::from_mode(0o500))
        .expect("the record folder is read-only");
    let start_point: String = LookKind::UnfinishedAdds.hold_point(common.as_path());
    let (arrived, let_go, _left) = hold_the_look(start_point.as_str());
    let (release_start, _released_start): (ReleaseTheHold, Arc<AtomicBool>) =
        ReleaseTheHold::keeping(let_go);
    let published_point: String = after_a_try_record_is_published_point(common.as_path(), "topic");
    let (published_reached, published_let_go) = hold_the_point(published_point.as_str());
    let (release_published, _released_published): (ReleaseTheHold, Arc<AtomicBool>) =
        ReleaseTheHold::keeping(published_let_go);
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let _started: bool = start_the_looks_beside_the_service(
        common.as_path(),
        Path::new("/nonexistent-real-git"),
        Some(Arc::clone(&busy)),
    );
    assert!(
        arrived.recv_timeout(Duration::from_secs(30)).is_ok(),
        "the held look reached its start"
    );
    drop(release_start);
    assert!(
        wait_for_hold(published_reached).is_some(),
        "the look published the record and reached the point after it"
    );
    assert_eq!(
        pending_records(common.as_path()),
        1,
        "the record stands pending while the look is held after publishing it"
    );
    let maintenances: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let handler: UpkeepStartingLooks = handler_counting(&maintenances);
    let named_pause: Option<Duration> = drain(common.as_path(), &handler, &ClaimTime::read());
    let pending_after: usize = pending_records(common.as_path());
    drop(release_published);
    wait_until_within("the held look to end", &|| {
        return busy.load(Ordering::SeqCst) == 0;
    });
    std::fs::set_permissions(home.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the record folder is writable again");
    assert_eq!(
        pending_after, 1,
        "the drain left the record pending instead of taking it before its pause"
    );
    let pause: Duration = named_pause.expect("the drain names the end of the pause");
    assert!(
        pause > Duration::ZERO,
        "the pause is still ahead: {pause:?}"
    );
    assert!(
        pause <= crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_pauses::FIRST_PAUSE,
        "the first pause is bounded by FIRST_PAUSE: {pause:?}"
    );
    remove(root.as_path());
}

/// What:
///  Two looks that both passed the check for a pending record publish one pending record,
///  and a look that queues its try again after that record settled done queues a new one.
/// Why:
///  A unique id per call let both looks publish a record,
///  so the queue held pending twice;
///  a done record of the stable id must not swallow the next ask.
#[test]
fn two_looks_that_pass_the_pending_check_publish_one_record() {
    let root: PathBuf = fixture("looks-two-publish-one");
    let common: PathBuf = common_directory_in(root.as_path());
    let work: PathBuf = work_directory(common.as_path());
    let before_point: String = before_a_try_record_is_written_point(common.as_path(), "topic");
    let (before_reached, before_let_go) = hold_the_point(before_point.as_str());
    let (release_before, _released_before): (ReleaseTheHold, Arc<AtomicBool>) =
        ReleaseTheHold::keeping(before_let_go);
    let common_for_first: PathBuf = common.clone();
    let first = std::thread::spawn(move || {
        return queue_a_try_again(common_for_first.as_path(), "topic", true);
    });
    assert!(
        wait_for_hold(before_reached).is_some(),
        "the first look reached the point before writing its record"
    );
    queue_a_try_again(common.as_path(), "topic", true);
    drop(release_before);
    let _joined = first.join();
    assert_eq!(
        pending_records(common.as_path()),
        1,
        "two looks that both passed the pending check leave one pending record"
    );
    let claimed = claim_next_of(work.as_path(), &ClaimTime::read(), &[WorkKind::Maintenance])
        .expect("the pending record is claimed")
        .expect("a pending record was there");
    settle(work.as_path(), &claimed, DONE).expect("the record settles done");
    assert_eq!(
        pending_records(common.as_path()),
        0,
        "the pending record moved to done"
    );
    queue_a_try_again(common.as_path(), "topic", true);
    assert_eq!(
        pending_records(common.as_path()),
        1,
        "a record of the same stable id in done does not stop the next try from being queued"
    );
    remove(root.as_path());
}

const HOLDING_SLOT_CLAIM_FOR_A_CONTROL: &str = "TEST_ONLY_HOLDING_SLOT_CLAIM_FOR_A_CONTROL";
const HOLDING_GIVE_WAY_FOR_A_CONTROL: &str = "TEST_ONLY_HOLDING_GIVE_WAY_FOR_A_CONTROL";

/// The child body that takes the slot claim and waits on its standard input until killed.
#[test]
fn the_child_that_holds_the_slot_claim_for_a_control() {
    let Some(home_text) = std::env::var_os(HOLDING_SLOT_CLAIM_FOR_A_CONTROL) else {
        return;
    };
    let home: PathBuf = PathBuf::from(home_text);
    let _claim = match crate::converting_the_main_checkout::single_owner_claim::take_claim(
        home.as_path(),
        crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::claim_prefix("topic").as_os_str(),
    ) {
        Ok(crate::converting_the_main_checkout::single_owner_claim::ClaimOutcome::Held(claim)) => claim,
        _ => panic!("the child takes the slot claim"),
    };
    std::fs::write(home.join("topic.ready"), b"ready").expect("the child says ready");
    use std::io::Read as _;
    let mut input: String = String::new();
    let _read: std::io::Result<usize> = std::io::stdin().read_to_string(&mut input);
}

/// The child body that leaves a give-way word and waits on its standard input until killed.
#[test]
fn the_child_that_asks_to_give_way_for_a_control() {
    let Some(home_text) = std::env::var_os(HOLDING_GIVE_WAY_FOR_A_CONTROL) else {
        return;
    };
    let home: PathBuf = PathBuf::from(home_text);
    crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::ask_to_give_way(home.as_path(), "topic").expect("the child asks to give way");
    std::fs::write(home.join("topic.ready"), b"ready").expect("the child says ready");
    use std::io::Read as _;
    let mut input: String = String::new();
    let _read: std::io::Result<usize> = std::io::stdin().read_to_string(&mut input);
}

fn child_test_name(name: &str) -> String {
    let module: &str = module_path!()
        .split_once("::")
        .expect("a module below the crate")
        .1;
    return format!("{module}::{name}");
}

fn start_a_child_with_home(
    name: &str,
    variable: &str,
    home: &Path,
) -> Child {
    let exact: String = child_test_name(name);
    let environment: [(&str, &std::ffi::OsStr); 1] = [(variable, home.as_os_str())];
    return started(ChildTest {
        exact_test: exact.as_str(),
        environment: environment.as_slice(),
        standard_input: Stdio::piped(),
        standard_output: Stdio::null(),
        standard_error: Stdio::null(),
        ..ChildTest::default()
    });
}

fn kill_the_child(mut child: Child) {
    let _killed: std::io::Result<()> = child.kill();
    let _reaped: std::process::ExitStatus =
        wait_within(child, Duration::from_secs(30)).expect("the child is reaped");
}

/// A slot claim whose holder is killed leaves a wait in the drain,
/// and the scheduled look makes the try with no command run.
#[test]
fn a_slot_claim_holder_killed_without_a_command_still_brings_the_try() {
    let root: PathBuf = fixture("looks-killed-slot-claim");
    let repository_path: PathBuf = repository(root.as_path(), "repo");
    let common: PathBuf = plant_an_unfinished_add(repository_path.as_path());
    let work: PathBuf = work_directory(common.as_path());
    let home: PathBuf = home_folder(common.as_path());
    let item: WorkItem = unfinished_add_item(repository_path.as_path(), common.as_path());
    assert!(is_acceptable(&item, common.as_path()));
    enqueue(work.as_path(), &item).expect("the record is queued");
    let holder: Child = start_a_child_with_home(
        "the_child_that_holds_the_slot_claim_for_a_control",
        HOLDING_SLOT_CLAIM_FOR_A_CONTROL,
        home.as_path(),
    );
    wait_until_within("the child slot claim", &|| {
        return home.join("topic.ready").exists();
    });
    let maintenances: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let handler: UpkeepStartingLooks = handler_counting(&maintenances);
    let wait: Duration = drain(common.as_path(), &handler, &ClaimTime::read())
        .expect("the drain names a later look");
    assert!(wait >= crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LOOK_AGAIN_AFTER);
    assert!(wait <= crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::WITHDRAW_CEILING);
    assert_eq!(
        maintenances.load(Ordering::SeqCst),
        0,
        "no maintenance while the claim lives"
    );
    kill_the_child(holder);
    let _scheduled_look: Option<Duration> = drain(common.as_path(), &handler, &ClaimTime::read());
    wait_for_try_end(home.as_path());
    assert!(maintenances.load(Ordering::SeqCst) >= 1, "the try ran");
    remove(root.as_path());
}

/// A give-way asker that is killed leaves a wait in the drain,
/// and the scheduled look makes the try with no command run.
#[test]
fn a_give_way_asker_killed_without_a_command_still_brings_the_try() {
    let root: PathBuf = fixture("looks-killed-asker");
    let repository_path: PathBuf = repository(root.as_path(), "repo");
    let common: PathBuf = plant_an_unfinished_add(repository_path.as_path());
    let work: PathBuf = work_directory(common.as_path());
    let home: PathBuf = home_folder(common.as_path());
    let item: WorkItem = unfinished_add_item(repository_path.as_path(), common.as_path());
    assert!(is_acceptable(&item, common.as_path()));
    enqueue(work.as_path(), &item).expect("the record is queued");
    let asker: Child = start_a_child_with_home(
        "the_child_that_asks_to_give_way_for_a_control",
        HOLDING_GIVE_WAY_FOR_A_CONTROL,
        home.as_path(),
    );
    wait_until_within("the child asker", &|| {
        return home.join("topic.ready").exists();
    });
    let maintenances: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let handler: UpkeepStartingLooks = handler_counting(&maintenances);
    let wait: Duration = drain(common.as_path(), &handler, &ClaimTime::read())
        .expect("the drain names a later look");
    assert!(wait >= crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LOOK_AGAIN_AFTER);
    assert_eq!(
        maintenances.load(Ordering::SeqCst),
        0,
        "no maintenance while the ask lives"
    );
    kill_the_child(asker);
    let _scheduled_look: Option<Duration> = drain(common.as_path(), &handler, &ClaimTime::read());
    wait_for_try_end(home.as_path());
    assert!(maintenances.load(Ordering::SeqCst) >= 1, "the try ran");
    remove(root.as_path());
}

/// A service with only a waiting record has a wait in its retry schedule,
/// so it cannot end idle while that record stands,
/// and after the record is gone no wait stands and it can end.
#[test]
fn a_service_with_only_a_waiting_record_keeps_its_wait_and_can_idle_after() {
    let root: PathBuf = fixture("looks-waiting-keeps-busy");
    let repository_path: PathBuf = repository(root.as_path(), "repo");
    let common: PathBuf = plant_an_unfinished_add(repository_path.as_path());
    let work: PathBuf = work_directory(common.as_path());
    let home: PathBuf = home_folder(common.as_path());
    let item: WorkItem = unfinished_add_item(repository_path.as_path(), common.as_path());
    assert!(is_acceptable(&item, common.as_path()));
    enqueue(work.as_path(), &item).expect("the record is queued");
    crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::ask_to_give_way(home.as_path(), "topic")
        .expect("the word to give way stands");
    let maintenances: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let handler: UpkeepStartingLooks = handler_counting(&maintenances);
    let wait: Duration = drain(common.as_path(), &handler, &ClaimTime::read())
        .expect("the drain names a later look");
    let mut retries =
        crate::the_background_commit_helper::after_commit_work_of_the_service::service_retry::RetrySchedule::default();
    retries.replace(&[], vec![(common.clone(), wait)], Instant::now());
    assert!(
        !retries.is_empty(),
        "the wait keeps the service busy so it cannot end idle while the record stands"
    );
    crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::withdraw_the_word_to_give_way(home.as_path(), "topic");
    let _removed: std::io::Result<()> = std::fs::remove_dir_all(work.join("pending"));
    let after: Option<Duration> = drain(common.as_path(), &handler, &ClaimTime::read());
    assert!(
        after.is_none(),
        "no wait stands once the record is gone: {after:?}"
    );
    let mut idle =
        crate::the_background_commit_helper::after_commit_work_of_the_service::service_retry::RetrySchedule::default();
    idle.replace(&[], Vec::new(), Instant::now());
    assert!(idle.is_empty(), "with no wait the service can end idle");
    remove(root.as_path());
}

/// A service that was told to stop starts no look,
/// and holds no work count for one.
#[test]
fn a_stopping_service_starts_no_look() {
    run_the_body_in_a_child_of_its_own(module_path!(), "a_stopping_service_starts_no_look", || {
        let root: PathBuf = fixture("looks-stopping-starts-none");
        let repository_path: PathBuf = repository(root.as_path(), "repo");
        let common: PathBuf = repository_path.join(".git");
        prepare_to_notice().expect("the stop can be noticed");
        assert!(
            record_from_a_signal_handler(libc::SIGTERM),
            "the stop is recorded"
        );
        let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
        let started: bool = start_the_looks_beside_the_service(
            common.as_path(),
            Path::new("/nonexistent-real-git"),
            Some(Arc::clone(&busy)),
        );
        assert!(!started, "no unfinished-add look starts after a stop");
        assert_eq!(looks_reached(LookKind::GivenUpClones, common.as_path()), 0);
        assert_eq!(looks_reached(LookKind::UnfinishedAdds, common.as_path()), 0);
        assert_eq!(busy.load(Ordering::SeqCst), 0, "no look holds the service");
        remove(root.as_path());
    });
}

/// Two services sweeping the unfinished adds at once both finish their rounds:
/// no pass-wide claim makes one report the other as busy and end its round early.
#[test]
fn two_services_at_once_both_finish_the_unfinished_add_sweep() {
    let root: PathBuf = fixture("two-services-unfinished-adds");
    let common: PathBuf = common_directory_in(root.as_path());
    let home: PathBuf = home_folder(common.as_path());
    std::fs::create_dir_all(home.as_path()).expect("the record folder");
    std::fs::write(
        home.join("topic.capture"),
        b"record
",
    )
    .expect("a cut-off record");
    let first_common: PathBuf = common.clone();
    let second_common: PathBuf = common.clone();
    let first = std::thread::spawn(move || {
        return settle_the_unfinished_adds_no_command_waits_for(
            first_common.as_path(),
            Path::new("/nonexistent-real-git"),
        );
    });
    let second = std::thread::spawn(move || {
        return settle_the_unfinished_adds_no_command_waits_for(
            second_common.as_path(),
            Path::new("/nonexistent-real-git"),
        );
    });
    let first_lines: Vec<String> = first.join().expect("the first service ended");
    let second_lines: Vec<String> = second.join().expect("the second service ended");
    for lines in [&first_lines, &second_lines] {
        assert!(
            !lines
                .iter()
                .any(|line| return line.contains("is trying the unfinished adds")),
            "{lines:?}"
        );
    }
    remove(root.as_path());
}
