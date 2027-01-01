//! Controls for the service's slow lane:
//! the round that answers a wake claims the pushes alone,
//! the lane claims the kinds that can take minutes,
//! and a push is taken while the service is inside a trash.
//! Why:
//!  On `2026-11-10` the round of the main checkout emptied trashes for 18 minutes
//! (`18:16:11` to `18:34:47`) and seven landings of `refs/heads/main` waited for it;
//! the day holds four more such intervals,
//! the longest 4 946 s
//!  (`doc/planning/git-policy-cli-push-jams-2026-11-10.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! round(gitDir); expect(trash).not.toHaveRun(); lane(gitDir); expect(trash).toHaveRun();
//! ```

use super::*;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_slow_lane_waited::drain_the_slow_work_awaiting;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::{
    HostResources,
    TheHostOfABatch,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::{
    CLAIM_LEASE,
    ClaimTime,
};
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_claim_renewal_running::Renewal;
use crate::pushing_after_a_commit_and_pushing_by_hand::keeping_the_git_directories_the_service_was_woken_for::service_claim_watch::ClaimWatch;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_round::{
    Assignment,
    RoundDrain,
    drain_directories,
};
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_git_handlers::GitHandlers;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_handlers_and_verdicts::WorkHandlers;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::{
    OTHER_SLOW_KINDS,
    PREWARM_KINDS,
    PUSH_KINDS,
    RELINK_KINDS,
    SERVICE_KINDS,
    SLOW_KINDS,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::{
    claim_next_of,
    claim_next,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::a_filling_waits_for_a_relink_of_its_worktree::filling_waits_for_relink;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::requeue_expired;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    RECOVERING,
    parse_claim_name,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::{
    CopyOwner,
    copy_owner_of_process,
};
use crate::waits_logs_names_and_checksums_used_everywhere::who_claimed_a_queued_push_and_whether_it_still_runs::claimant_record_and_its_push_programs::{
    CLAIMANTS,
    TAG_LENGTH,
};
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use std::process::{
    Child,
    Command,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::claim_expiry_and_temporary_names::TEMPORARY_SUFFIX;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::PLAN_DIRECTORY;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    DONE,
    FAILED,
    PENDING,
    state_directory,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::retrying_a_stopped_push::PushRetries;
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::push_retry_waiting_branches::Retrying;
use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_work_loop_awaiting::work_loop_awaiting;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::wait_until;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::{
    git_context,
    git_text,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_trash_dispose_awaiting::inside_a_slow_step_point;
use std::path::Path;
use std::sync::atomic::{
    AtomicBool,
    AtomicU32,
    AtomicUsize,
    Ordering,
};
use std::time::Duration;

/// The branch every push item of these controls names.
const BRANCH: &str = "refs/heads/main";

/// The pause before a push of these controls is tried again;
/// no control here waits for one.
const PAUSE: Duration = Duration::from_millis(300);

/// A host large enough that neither the CPUs nor the memory bound a round of one repository.
const LARGE_HOST: HostResources = HostResources {
    parallelism: 8,
    memory_available: None,
};

/// A repository directory standing in for a Git directory,
/// with a worktree directory beside it and a work directory.
struct World {
    /// The fixture root,
    /// removed at the end.
    root: PathBuf,
    /// The Git directory the records name.
    common: PathBuf,
    /// The work directory the service drains.
    work: PathBuf,
}

/// One record of `kind` for `world`,
/// acceptable to the service and leaving nothing behind when it runs.
fn record(
    world: &World,
    kind: WorkKind,
    oid: &str,
) -> WorkItem {
    return WorkItem {
        kind,
        repository: world.root.clone(),
        git_dir: world.common.clone(),
        branch_ref: if kind == WorkKind::Push {
            BRANCH.to_string()
        } else {
            String::from("refs/cli-git/trash")
        },
        oid: oid.to_string(),
        parent: String::new(),
        created: String::from("2026-11-10T18:16:51.000Z"),
        tries: 0,
        transport: false,
    };
}

/// A directory standing for a repository,
/// with the records of the kinds given written for it.
fn world(
    name: &str,
    kinds: &[(WorkKind, &str)],
) -> World {
    let root: PathBuf = fixture(name);
    let common: PathBuf = root.join("common");
    let worktree: PathBuf = root.join("worktree");
    std::fs::create_dir_all(&common).expect("the Git directory");
    std::fs::create_dir_all(&worktree).expect("the worktree directory");
    let work: PathBuf = work_directory(common.as_path());
    let world: World = World {
        root,
        common,
        work,
    };
    for (kind, oid) in kinds {
        let item: WorkItem = record(&world, *kind, oid);
        enqueue(world.work.as_path(), &item).expect("the record is written");
    }
    return world;
}

/// The names of the records of `world` in `state`,
/// sorted.
fn names_in(
    world: &World,
    state: &str,
) -> Vec<String> {
    return names_in_at(world.work.as_path(), state);
}

/// The names of the records of the work directory `work` in `state`,
/// sorted.
fn names_in_at(
    work: &Path,
    state: &str,
) -> Vec<String> {
    let mut names: Vec<String> = state_directory(work, state).read_dir().map_or_else(
        |_no_directory| return Vec::new(),
        |listing| {
            return listing
                .flatten()
                .map(|entry| {
                    return entry.file_name().to_string_lossy().into_owned();
                })
                .collect();
        },
    );
    names.sort();
    return names;
}

/// Handlers that count what ran and answer done,
/// holding only what several threads may share.
#[derive(Default)]
struct Counted {
    /// How many pushes ran.
    pushes: AtomicUsize,
    /// How many trashes ran.
    trashes: AtomicUsize,
    /// How many reviews ran.
    reviews: AtomicUsize,
    /// How many fillings ran.
    prewarms: AtomicUsize,
    /// How many relinks ran.
    relinks: AtomicUsize,
}

impl WorkHandlers for Counted {
    fn push(
        &self,
        _items: &[WorkItem],
    ) -> Verdict {
        self.pushes.fetch_add(1, Ordering::SeqCst);
        return Verdict::Done;
    }

    fn trash(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        self.trashes.fetch_add(1, Ordering::SeqCst);
        return Verdict::Done;
    }

    fn review(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        self.reviews.fetch_add(1, Ordering::SeqCst);
        return Verdict::Done;
    }

    fn maintenance(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn prewarm(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        self.prewarms.fetch_add(1, Ordering::SeqCst);
        return Verdict::Done;
    }

    fn relink(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        self.relinks.fetch_add(1, Ordering::SeqCst);
        return Verdict::Done;
    }
}

/// The oids of the records the round's control writes,
/// each named once so an assertion says which record it read.
const THE_ROUNDS_PUSH: &str = "1111111111111111111111111111111111111111";

const THE_ROUNDS_TRASH: &str = "2222222222222222222222222222222222222222";

const THE_ROUNDS_REVIEW: &str = "3333333333333333333333333333333333333333";

/// The oids of the records the lane's control writes.
const THE_LANES_PUSH: &str = "4444444444444444444444444444444444444444";

const THE_LANES_TRASH: &str = "5555555555555555555555555555555555555555";

const THE_LANES_REVIEW: &str = "6666666666666666666666666666666666666666";

/// Whether the record of `kind` and `oid` is in `state` of `world`.
/// Why:
///   The name a record is stored under carries the hash of the destination it is for
/// (`push-<oid>-<destination hash>`),
/// which a control does not write and cannot name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namesIn(world, state).some((name) => name.startsWith(`${kind}-${oid}`))
/// ```
fn record_of(
    world: &World,
    state: &str,
    kind: WorkKind,
    oid: &str,
) -> bool {
    let wanted: String = format!("{}-{oid}", kind.name());
    return names_in(world, state).iter().any(|name| {
        return name.starts_with(wanted.as_str());
    });
}

/// What:
///  The round that answers a wake takes the push and leaves every slow kind where it is,
///  so no step that can take minutes stands between a landing and its push.
/// Why:
///   A round holds the after-commit work until it ends,
/// and the push a landing leaves is claimed by the round its wake starts:
/// a round that claimed a trash goes on emptying it for as long as that takes,
///  and the push of the next landing waits for the whole of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// round(world); expect(counted.pushes).toBe(1); expect(namesIn(world, 'pending')).toEqual(['review-…', 'trash-…'])
/// ```
#[test]
fn the_round_that_serves_the_person_takes_the_push_and_leaves_the_slow_kinds() {
    let world: World = world(
        "slow-lane-the-round",
        &[
            (WorkKind::Push, THE_ROUNDS_PUSH),
            (WorkKind::Trash, THE_ROUNDS_TRASH),
            (WorkKind::Review, THE_ROUNDS_REVIEW),
        ],
    );
    let counted: Arc<Counted> = Arc::new(Counted::default());
    let assignments: Vec<Assignment> = vec![Assignment::plain(world.common.clone())];
    let _waits: Vec<(PathBuf, Duration)> = drain_directories(&RoundDrain {
        directories: assignments.as_slice(),
        handlers: Arc::clone(&counted),
        now: &ClaimTime::read(),
        host: TheHostOfABatch::Stated(LARGE_HOST),
    })
    .waits;
    assert_eq!(
        counted.pushes.load(Ordering::SeqCst),
        1,
        "the round took the push"
    );
    assert_eq!(
        counted.trashes.load(Ordering::SeqCst),
        0,
        "the round claims no trash"
    );
    assert_eq!(
        counted.reviews.load(Ordering::SeqCst),
        0,
        "the round claims no review"
    );
    assert!(
        record_of(&world, DONE, WorkKind::Push, THE_ROUNDS_PUSH),
        "the round settled the push"
    );
    assert_eq!(
        names_in(&world, DONE).len(),
        1,
        "the round settled nothing else"
    );
    assert!(
        record_of(&world, PENDING, WorkKind::Trash, THE_ROUNDS_TRASH),
        "the trash waits for the lane"
    );
    assert!(
        record_of(&world, PENDING, WorkKind::Review, THE_ROUNDS_REVIEW),
        "the review waits for the lane"
    );
    remove(world.root.as_path());
}

/// What:
///  The lane runs the slow kinds the round left,
/// and takes no push.
/// Why:
///   The two claim lists partition the kinds,
/// so no record is run twice and none is left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await lane(world); expect(counted.trashes).toBe(1); expect(namesIn(world, 'pending')).toEqual(['push-…'])
/// ```
#[test]
fn the_lane_runs_the_slow_kinds_the_round_left() {
    let world: World = world(
        "slow-lane-the-lane",
        &[
            (WorkKind::Push, THE_LANES_PUSH),
            (WorkKind::Trash, THE_LANES_TRASH),
            (WorkKind::Review, THE_LANES_REVIEW),
        ],
    );
    let counted: Counted = Counted::default();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime of this thread");
    let _left: Option<Duration> = runtime.block_on(drain_the_slow_work_awaiting(
        world.common.as_path(),
        &counted,
        HOUSEKEEPING_OF_ONE_ROUND,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE,
        TheHostOfABatch::TheMachinesOwn,
    ));
    assert_eq!(
        counted.trashes.load(Ordering::SeqCst),
        1,
        "the lane took the trash"
    );
    assert_eq!(
        counted.reviews.load(Ordering::SeqCst),
        1,
        "the lane took the review"
    );
    assert_eq!(
        counted.pushes.load(Ordering::SeqCst),
        0,
        "the lane takes no push"
    );
    assert_eq!(names_in(&world, PENDING).len(), 1, "only the push waits");
    assert!(
        record_of(&world, PENDING, WorkKind::Push, THE_LANES_PUSH),
        "the push is left to the round"
    );
    remove(world.root.as_path());
}

/// What:
///  The round's kinds and the lane's are the kinds the service runs,
/// each of them in exactly one list.
/// Why:
///   The two lists are written apart,
/// and a kind the service gained but one list did not would wait in `pending` for ever
/// with no step that fails to say so:
/// the round claims the pushes and the lane the rest
///  (`the_background_commit_helper/after_commit_work_of_the_service/service_work_slow_lane.rs`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect([...PUSH_KINDS, ...SLOW_KINDS].sort()).toEqual([...SERVICE_KINDS].sort())
/// ```
#[test]
fn the_two_claim_lists_partition_the_kinds_the_service_runs() {
    let mut claimed: Vec<&str> = Vec::new();
    for kind in PUSH_KINDS.iter().chain(SLOW_KINDS.iter()) {
        claimed.push(kind.name());
    }
    let mut service: Vec<&str> = Vec::new();
    for kind in SERVICE_KINDS {
        service.push(kind.name());
    }
    claimed.sort_unstable();
    service.sort_unstable();
    assert_eq!(
        claimed, service,
        "the round's kinds and the lane's are the service's kinds, each named once"
    );
}

/// What:
///  The prewarm lane,
///  the relink lane and the other slow lane together claim every slow kind,
///  each kind once.
/// Why:
///   The lists are written apart,
/// and a kind added to `SLOW_KINDS` but none of the lanes' lists would wait in `pending` for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect([...PREWARM_KINDS, ...RELINK_KINDS, ...OTHER_SLOW_KINDS].sort()).toEqual([...SLOW_KINDS].sort())
/// ```
#[test]
fn the_slow_lanes_partition_the_slow_kinds() {
    let mut claimed: Vec<&str> = Vec::new();
    for kind in PREWARM_KINDS
        .iter()
        .chain(RELINK_KINDS.iter())
        .chain(OTHER_SLOW_KINDS.iter())
    {
        claimed.push(kind.name());
    }
    let mut slow: Vec<&str> = Vec::new();
    for kind in SLOW_KINDS {
        slow.push(kind.name());
    }
    claimed.sort_unstable();
    slow.sort_unstable();
    assert_eq!(
        claimed, slow,
        "the prewarm lane, the relink lane and the other slow lane are the slow kinds, each named once"
    );
    assert_eq!(
        RELINK_KINDS,
        &[WorkKind::Relink],
        "the relink lane claims only the relink"
    );
    assert!(
        !OTHER_SLOW_KINDS.contains(&WorkKind::Relink),
        "the housekeeping lane never claims a relink"
    );
}

/// A repository tracking a bare remote,
/// with a commit landed on its branch and no push made for it.
struct Stage {
    /// The fixture root,
    /// removed at the end.
    root: PathBuf,
    /// The working repository.
    repo: PathBuf,
    /// The bare remote.
    remote: PathBuf,
    /// The commit to deliver.
    landed: String,
}

/// Build the stage:
/// an initial commit pushed,
/// then a commit landed that no push has carried.
fn stage(name: &str) -> Stage {
    let root: PathBuf = fixture(name);
    let repo: PathBuf = repository(root.as_path(), "repo");
    let remote: PathBuf = root.join("remote.git");
    git(
        root.as_path(),
        &["init", "--bare", "--quiet", remote.to_str().expect("utf-8")],
    );
    git(
        repo.as_path(),
        &["remote", "add", "origin", remote.to_str().expect("utf-8")],
    );
    std::fs::write(repo.join("a.txt"), b"one\n").expect("file");
    git(repo.as_path(), &["add", "--", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=one"]);
    git(
        repo.as_path(),
        &["push", "--quiet", "--set-upstream", "origin", "main"],
    );
    std::fs::write(repo.join("a.txt"), b"two\n").expect("file");
    git(
        repo.as_path(),
        &["commit", "--quiet", "--all", "--message=two"],
    );
    let landed: String = git_text(repo.as_path(), &["rev-parse", "HEAD"])
        .trim()
        .to_owned();
    let staged: Stage = Stage {
        root,
        repo,
        remote,
        landed,
    };
    // The reading of the remote's ref file is what the control waits on, so it is shown to see a push before the control runs.
    assert_ne!(
        remote_tip(&staged),
        staged.landed,
        "no push has carried the landed commit yet"
    );
    return staged;
}

/// The branch tip the remote holds,
/// read from the bare remote's own ref file.
fn remote_tip(stage: &Stage) -> String {
    return std::fs::read_to_string(stage.remote.join("refs").join("heads").join("main"))
        .map(|text| {
            return text.trim().to_owned();
        })
        .unwrap_or_default();
}

/// The trash record one of these controls writes into a repository's work directory.
fn a_trash_record(
    staged: &Stage,
    oid: &str,
) -> WorkItem {
    return WorkItem {
        kind: WorkKind::Trash,
        repository: staged.repo.clone(),
        git_dir: staged.repo.join(".git"),
        branch_ref: String::from("refs/cli-git/trash"),
        oid: oid.to_string(),
        parent: String::new(),
        created: String::from("2026-11-10T18:16:51.000Z"),
        tries: 0,
        transport: false,
    };
}

/// A push record for the stage's landed commit.
fn a_push_record(staged: &Stage) -> WorkItem {
    return WorkItem {
        kind: WorkKind::Push,
        repository: staged.repo.clone(),
        git_dir: staged.repo.join(".git"),
        branch_ref: String::from(BRANCH),
        oid: staged.landed.clone(),
        parent: String::new(),
        created: String::from("2026-11-10T18:20:53.000Z"),
        tries: 0,
        transport: false,
    };
}

/// What:
///  Start the after-commit work as a task of the process's runtime,
/// as the service does,
/// and give the way to wake it and the task itself.
/// Why:
///   The loop is a task,
/// so what reaches it is a channel of wakes,
/// and dropping the sender ends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [wake, running] = startTheLoop(); wake.send([gitDir, null]);
/// ```
fn start_the_loop(
    staged: &Stage
) -> (
    tokio::sync::mpsc::UnboundedSender<Wake>,
    tokio::task::JoinHandle<()>,
) {
    let plans: PathBuf = staged.root.join("journal").join(PLAN_DIRECTORY);
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let handlers: GitHandlers = GitHandlers::new_for_a_test(git_context());
    let (control, taken): (
        tokio::sync::mpsc::UnboundedSender<Wake>,
        tokio::sync::mpsc::UnboundedReceiver<Wake>,
    ) = tokio::sync::mpsc::unbounded_channel::<Wake>();
    let running: tokio::task::JoinHandle<()> =
        monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime(async move {
            let mut receiver = taken;
            work_loop_awaiting(
                &mut receiver,
                &handlers,
                &busy,
                PushRetries::restored(PAUSE, plans.as_path()),
                ClaimWatch::in_memory(),
            )
            .await;
        })
        .expect("the runtime starts the after-commit work");
    return (control, running);
}

/// The end that says the service is inside a trash and the one that lets it go.
struct HeldTrash {
    /// Set once the service is inside the trash.
    arrived: Arc<AtomicBool>,
    /// Sending on it lets the trash go on.
    let_go: tokio::sync::oneshot::Sender<()>,
}

/// What:
///  Hold the service inside the trash `trash` names,
/// on whichever task runs it,
/// without holding the worker of the runtime that task sits on.
/// Why:
///   The hold is a state and not a duration,
/// so "while the trash still runs" is what the control asserts about;
/// the reading that the state was reached is a task of the process's runtime,
///  so the test's own thread needs no runtime.
/// A hold that blocked the thread it is reached on would stop a worker of the runtime,
/// and the push this control watches for would then have nowhere to run:
/// no step of the shipped service blocks a worker while it waits.
///  The point is the one the record names
/// (`inside_a_slow_step_point`),
/// so a control of this module holding a trash of its own arms a point of its own and the two never answer for each
///  other in a threaded run (issue 6543).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { arrived, letGo } = holdInsideATrash(trash); // the service is inside that trash once arrived holds
/// ```
fn hold_inside_a_trash(trash: &WorkItem) -> HeldTrash {
    let (reached, reached_wait) = tokio::sync::oneshot::channel::<()>();
    let (let_go, held) = tokio::sync::oneshot::channel::<()>();
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::hold_awaiting_on_any_thread(
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::HoldAwaitingOnAnyThread {
            point: inside_a_slow_step_point(trash),
            reached,
            let_go: held,
        },
    );
    let arrived: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let told: Arc<AtomicBool> = Arc::clone(&arrived);
    let _watching = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime(async move {
        let _said = reached_wait.await;
        told.store(true, Ordering::SeqCst);
    })
    .expect("the runtime says the trash was reached");
    return HeldTrash {
        arrived,
        let_go,
    };
}

/// What:
///  A landing's push is taken while the service is inside a trash,
/// so no step that can take minutes holds a person's backup.
/// Why:
///   This is the state the journal of `2026-11-10` shows:
/// the round of the main checkout was inside trashes from `18:16:11` to `18:34:47`
/// while seven landings waited for it,
/// and the push that carried them went out only when that round ended
///  (`doc/planning/git-policy-cli-push-jams-2026-11-10.md`).
/// The trash is written first and woken for,
/// the service is held inside it,
/// and only then is the landing's push record written and woken for:
/// a service that runs both in one round pushes nothing until the trash ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wake.send([gitDir, null]); await held.arrived; enqueue(pushItem); wake.send([gitDir, null]); expect(remoteTip()).toBe(landed)
/// ```
#[test]
fn a_push_is_taken_while_the_service_is_inside_a_trash() {
    let staged: Stage = stage("slow-lane-inside-a-trash");
    let git_dir: PathBuf = staged.repo.join(".git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let trash: WorkItem = a_trash_record(&staged, "7777777777777777777777777777777777777777");
    enqueue(work.as_path(), &trash).expect("the trash is written");
    let held: HeldTrash = hold_inside_a_trash(&trash);
    let (wake, running): (
        tokio::sync::mpsc::UnboundedSender<Wake>,
        tokio::task::JoinHandle<()>,
    ) = start_the_loop(&staged);
    wake.send((git_dir.clone(), None))
        .expect("the trash's wake");
    assert!(
        wait_until(&|| {
            return held.arrived.load(Ordering::SeqCst);
        }),
        "the service is inside the trash"
    );
    enqueue(work.as_path(), &a_push_record(&staged)).expect("the push is written");
    wake.send((git_dir, None)).expect("the push's wake");
    assert!(
        wait_until(&|| {
            return remote_tip(&staged) == staged.landed;
        }),
        "the push landed while the trash was still running"
    );
    let _let_go = held.let_go.send(());
    drop(wake);
    assert!(
        wait_until(&|| {
            return running.is_finished();
        }),
        "the after-commit work ends when its queue is closed"
    );
    remove(staged.root.as_path());
}

/// What:
///  The loop's wake settles a trash through the lane,
/// so a repository is not looked at for the same trash for ever.
/// Why:
///   The lane claims the trash a wake names,
/// and the record leaves `pending` with the answer of the step,
/// which is where a service that restarts finds it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wake.send([gitDir, null]); await settled('trash-…'); expect(namesInAt(work, 'pending')).not.toContain('trash-…')
/// ```
#[test]
fn the_lane_settles_the_trash_the_loop_was_woken_for() {
    let staged: Stage = stage("slow-lane-settles-a-trash");
    let git_dir: PathBuf = staged.repo.join(".git");
    let work: PathBuf = work_directory(git_dir.as_path());
    enqueue(
        work.as_path(),
        &a_trash_record(&staged, "8888888888888888888888888888888888888888"),
    )
    .expect("the trash is written");
    let (wake, running): (
        tokio::sync::mpsc::UnboundedSender<Wake>,
        tokio::task::JoinHandle<()>,
    ) = start_the_loop(&staged);
    wake.send((git_dir, None)).expect("the trash's wake");
    // The step settles the record for what it holds, which is what the control reads: the record leaves `pending` without the
    //  round having run any slow kind.
    let settled = |state: &str| -> bool {
        return names_in_at(work.as_path(), state).iter().any(|name| {
            return name.starts_with("trash-8888888888888888888888888888888888888888");
        });
    };
    assert!(
        wait_until(&|| {
            return settled("failed") || settled(DONE);
        }),
        "the lane settled the trash"
    );
    drop(wake);
    assert!(
        wait_until(&|| {
            return running.is_finished();
        }),
        "the after-commit work ends when its queue is closed"
    );
    remove(staged.root.as_path());
}

/// The slice one look of the lane's control may start housekeeping for:
/// nothing,
/// so a look has spent it before it reaches the housekeeping it finds and every item after the first of a look asks to be
///  looked at again.
const A_SLICE_ONE_LOOK_SPENDS: Duration = Duration::ZERO;

/// The trash the lane's control holds its look inside.
const THE_HELDS_TRASH: &str = "9999999999999999999999999999999999999999";

/// The trash that look does not start,
/// which only the look after it can settle.
const THE_LEFT_TRASH: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// What:
///  A look that could not start every housekeeping item it found leaves the rest `pending`,
/// and the lane looks at that repository again by itself after the pause the drain asked for,
/// with no second wake.
/// Why:
///   A trash of one removed worktree is hundreds of thousands of removals,
/// and a look that ran every one of them in turn would keep the lane from every other repository's work for as long as it
///  took
/// (`doc/troubleshooting/git-policy-cli-service-answers-a-commit-late-while-a-round-is-busy.md`).
/// The slice bounds what one look starts
/// (`housekeeping_of_one_round.rs`),
/// so a record it did not start goes back to `pending` and the drain names the pause it wants;
/// the lane is the only thing that will look again,
/// so a lane that dropped that answer would leave the trash waiting for the next wake of any kind.
/// The slice here is nothing rather than a duration to wait out,
/// because the state the control needs is "this look has spent its slice before the housekeeping",
/// which a bound of nothing reaches at every look.
/// The first item of a look starts all the same,
/// and these records are all trashes,
/// so a look that spent its first start on the empty deletion step would defer both of them for ever and the control would
///  never see one settle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lane.ask([gitDir, null]); await held; release(); expect(await settled(first)).toBe(true); expect(await settled(second)).toBe(true)
/// ```
#[test]
fn a_look_that_ran_out_of_its_slice_is_looked_at_again() {
    let staged: Stage = stage("slow-lane-a-slice-then-again");
    let git_dir: PathBuf = staged.repo.join(".git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let held_trash: WorkItem = a_trash_record(&staged, THE_HELDS_TRASH);
    enqueue(work.as_path(), &held_trash).expect("the held trash is written");
    enqueue(work.as_path(), &a_trash_record(&staged, THE_LEFT_TRASH))
        .expect("the left trash is written");
    let held: HeldTrash = hold_inside_a_trash(&held_trash);
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let handlers: GitHandlers = GitHandlers::new_for_a_test(git_context());
    let lane: SlowLane = crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(async move {
        return SlowLane::start_with_slice_and_lease(
            &handlers,
            busy,
            A_SLICE_ONE_LOOK_SPENDS,
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE,
        );
    });
    lane.ask((git_dir, None));
    assert!(
        wait_until(&|| {
            return held.arrived.load(Ordering::SeqCst);
        }),
        "the lane is inside the first trash"
    );
    // The slice is already spent while that trash is held, so the trash behind it is not started by this look.
    let _let_go = held.let_go.send(());
    // The step settles the record for what it holds, which is what this control reads.
    let settled = |oid: &str| -> bool {
        let wanted: String = format!("trash-{oid}");
        return [DONE, FAILED].iter().any(|state| {
            return names_in_at(work.as_path(), *state).iter().any(|name| {
                return name.starts_with(wanted.as_str());
            });
        });
    };
    assert!(
        wait_until(&|| {
            return settled(THE_HELDS_TRASH);
        }),
        "the first trash of a look starts however spent its slice is"
    );
    assert!(
        wait_until(&|| {
            return settled(THE_LEFT_TRASH);
        }),
        "the trash the first look did not start is run by the look the lane takes by itself, with no second wake"
    );
    drop(lane);
    remove(staged.root.as_path());
}

/// The lease the controls of a kept claim give it,
/// so one runs out inside a control instead of the shipped 120 seconds.
const A_LEASE_A_CONTROL_WAITS_OUT: Duration = Duration::from_millis(600);

/// How long past an answer a control waits before it looks again,
/// so the claim the answer named has run out.
const A_MARGIN_PAST_THE_ANSWER: Duration = Duration::from_millis(150);

/// A repository directory with one removal of the subvolume `id` queued,
/// and the id of that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [world, id] = worldWithARemoval('name', 61);
/// ```
fn world_with_a_removal(
    name: &str,
    id: u64,
) -> (World, String) {
    let root: PathBuf = fixture(name);
    let common: PathBuf = root.join("common");
    let parent: PathBuf = root.join("parent");
    std::fs::create_dir(common.as_path()).expect("the Git directory");
    std::fs::create_dir(parent.as_path()).expect("the directory the removal renamed out of");
    let work: PathBuf = work_directory(common.as_path());
    let item: WorkItem =
        crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::removal_item(
            common.as_path(),
            parent.as_path(),
            id,
        );
    enqueue(work.as_path(), &item).expect("the record is written");
    return (
        World {
            root,
            common,
            work,
        },
        item.id(),
    );
}

/// Handlers whose delete answers `said` by the attempt's number counting from one,
/// and count the attempts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Said { subvolumeDelete(item) { return this.said(this.asked.increment()) } }
/// ```
struct Said {
    /// What the delete says,
    /// by the attempt's number counting from one.
    said: Box<dyn Fn(u32) -> Verdict + Send + Sync>,
    /// How many times the delete was asked.
    asked: Arc<AtomicU32>,
}

impl WorkHandlers for Said {
    fn push(
        &self,
        _items: &[WorkItem],
    ) -> Verdict {
        return Verdict::Done;
    }

    fn maintenance(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn review(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn subvolume_delete(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        let attempt: u32 = self.asked.fetch_add(1, Ordering::SeqCst) + 1;
        return (self.said)(attempt);
    }
}

/// The handler of a control and the counter of its attempts.
fn said(answers: impl Fn(u32) -> Verdict + Send + Sync + 'static) -> (Said, Arc<AtomicU32>) {
    let asked: Arc<AtomicU32> = Arc::new(AtomicU32::new(0));
    return (
        Said {
            said: Box::new(answers),
            asked: Arc::clone(&asked),
        },
        asked,
    );
}

/// The number of tries the record claimed in `world` carries,
/// which a recovery at the claim's end writes as one more than the tries before it.
fn tries_of_the_claimed_record(world: &World) -> u32 {
    let names: Vec<String> = names_in(world, CLAIMED);
    let name: &String = names.first().expect("a record is claimed");
    let text: String =
        std::fs::read_to_string(state_directory(world.work.as_path(), CLAIMED).join(name))
            .expect("the claim is a file");
    return WorkItem::decode(text.as_str())
        .expect("the record decodes")
        .tries;
}

/// What:
///  A slow item claimed after the round of the pushes has already read when the claims it answered run out,
/// and answering `Retry` because the condition can pass,
/// is looked at again when its own claim runs out,
/// with no other wake.
/// Why:
///   This is the interleaving the audit of `0.6.1-alpha.12` reproduced:
/// the server queues slow work and then runs the push round
/// (`service_server_work_loop_awaiting.rs`),
/// the push round reads when the claims it answered run out,
/// a slow item claimed after that reading has no timer,
/// and `Retry` keeps the claim (`service_work_settling_with_words.rs`),
/// so the item waited until an unrelated command woke the service:
/// 130 s after a claim whose lease is 120 s it was still the same claim with one attempt.
/// The service's own words promise it is tried again when its claim runs out,
/// so the look that keeps the claim answers the moment it ends,
/// and the look at that moment takes the claim back,
/// claims the record again with one more try,
/// and runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [world] = worldWithARemoval(...); const [handlers, asked] = said((n) => n === 1 ? retry : done)
/// const wait = await laneLook(world); expect(asked).toBe(1); await sleep(wait); await laneLook(world); expect(asked).toBe(2)
/// ```
#[test]
fn a_slow_item_that_answers_a_retryable_answer_is_tried_again_when_its_claim_runs_out() {
    let (world, id): (World, String) = world_with_a_removal("slow-lane-a-kept-claim", 61);
    let (handlers, asked): (Said, Arc<AtomicU32>) = said(|attempt| {
        return if attempt == 1 {
            Verdict::Retry(String::from("the volume is busy"))
        } else {
            Verdict::Done
        };
    });
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime of this thread");
    let answered: Option<Duration> = runtime.block_on(drain_the_slow_work_awaiting(
        world.common.as_path(),
        &handlers,
        HOUSEKEEPING_OF_ONE_ROUND,
        A_LEASE_A_CONTROL_WAITS_OUT,
        TheHostOfABatch::TheMachinesOwn,
    ));
    let waited: Duration = answered.unwrap_or_else(|| {
        panic!("the look that keeps a claim answers when it runs out, or nothing looks at it again")
    });
    assert!(
        waited <= A_LEASE_A_CONTROL_WAITS_OUT,
        "the answer is no later than the claim's end: {waited:?}"
    );
    assert_eq!(
        asked.load(Ordering::SeqCst),
        1,
        "the first look ran the item once"
    );
    assert_eq!(
        names_in(&world, CLAIMED).len(),
        1,
        "the retryable answer keeps the claim"
    );
    std::thread::sleep(waited + A_MARGIN_PAST_THE_ANSWER);
    let _again: Option<Duration> = runtime.block_on(drain_the_slow_work_awaiting(
        world.common.as_path(),
        &handlers,
        HOUSEKEEPING_OF_ONE_ROUND,
        A_LEASE_A_CONTROL_WAITS_OUT,
        TheHostOfABatch::TheMachinesOwn,
    ));
    assert_eq!(
        asked.load(Ordering::SeqCst),
        2,
        "the look at the claim's end runs the item again, with no other wake"
    );
    assert_eq!(
        names_in(&world, DONE),
        vec![id],
        "the item the second attempt finished is done"
    );
    remove(world.root.as_path());
}

/// What:
///  A claim this look could not settle,
/// because the step that moves a settled record could not run,
/// is looked at again when its lease runs out.
/// Why:
///   `Retry` is not the only answer that keeps a claim:
/// a settling step the process could not run leaves the record claimed as well
/// (`service_work_storage_awaited.rs`),
/// and a claim nothing looks at again keeps the work behind it for ever.
/// The file where the `done` directory must be makes every settlement fail,
/// which is the state a step that cannot be run leaves.
/// The look answers the claim's end,
/// and the look at that moment takes the claim back,
/// claims the record with one more try,
/// and runs it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [world] = worldWithARemoval(...); blockSettling(world); const wait = await laneLook(world); await sleep(wait); await laneLook(world); expect(asked).toBe(2)
/// ```
#[test]
fn a_claim_whose_settling_could_not_run_is_looked_at_again_when_its_lease_runs_out() {
    let (world, _id): (World, String) =
        world_with_a_removal("slow-lane-a-claim-that-could-not-be-settled", 62);
    // A file where the `done` directory must be makes every settlement of a finished item fail, so the claim is the look's to
    //  keep and nothing else would ever look at it again.
    let done: PathBuf = state_directory(world.work.as_path(), DONE);
    std::fs::remove_dir(done.as_path()).expect("the empty done directory");
    std::fs::write(done.as_path(), b"in the way").expect("the blocker");
    let (handlers, asked): (Said, Arc<AtomicU32>) = said(|_attempt| {
        return Verdict::Done;
    });
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime of this thread");
    let answered: Option<Duration> = runtime.block_on(drain_the_slow_work_awaiting(
        world.common.as_path(),
        &handlers,
        HOUSEKEEPING_OF_ONE_ROUND,
        A_LEASE_A_CONTROL_WAITS_OUT,
        TheHostOfABatch::TheMachinesOwn,
    ));
    let waited: Duration = answered.unwrap_or_else(|| {
        panic!("the look that could not settle a claim answers when it runs out")
    });
    assert!(
        waited <= A_LEASE_A_CONTROL_WAITS_OUT,
        "the answer is no later than the claim's end: {waited:?}"
    );
    assert_eq!(
        asked.load(Ordering::SeqCst),
        1,
        "the first look ran the item once"
    );
    assert_eq!(
        names_in(&world, CLAIMED).len(),
        1,
        "the claim the settling step could not move is kept"
    );
    std::thread::sleep(waited + A_MARGIN_PAST_THE_ANSWER);
    let _again: Option<Duration> = runtime.block_on(drain_the_slow_work_awaiting(
        world.common.as_path(),
        &handlers,
        HOUSEKEEPING_OF_ONE_ROUND,
        A_LEASE_A_CONTROL_WAITS_OUT,
        TheHostOfABatch::TheMachinesOwn,
    ));
    assert_eq!(
        asked.load(Ordering::SeqCst),
        2,
        "the look at the claim's end claims the record again and runs it"
    );
    assert_eq!(
        tries_of_the_claimed_record(&world),
        1,
        "the recovery at the claim's end queued it with one more try"
    );
    remove(world.root.as_path());
}

/// What:
///  The look at a bare repository's common records answers the end of a claim it keeps,
/// as the look at the directory itself does.
/// Why:
///   A bare repository has no instance whose own Git directory is the common one,
/// so the records its worktrees left there are drained by the look the lane gives the common directory
/// (`drain_the_slow_work_awaiting`),
/// which is a drain of its own.
/// A claim that look keeps is a claim nothing else would look at again,
/// so its answer is what wakes the lane.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [world] = worldWithARemoval(...); makeBare(world.common); const wait = await laneLook(linkedGitDir(world))
/// expect(wait).toBeLessThanOrEqual(lease); expect(asked).toBe(1)
/// ```
#[test]
fn the_lanes_look_at_a_bare_repositorys_common_records_answers_the_end_of_a_claim_it_keeps() {
    let (world, _id): (World, String) = world_with_a_removal("slow-lane-common-kept-claim", 63);
    std::fs::write(world.common.join("config"), "[core]\n\tbare = true\n")
        .expect("the config of a bare repository");
    let linked: PathBuf = world.common.join("worktrees").join("w");
    std::fs::create_dir_all(linked.as_path()).expect("a linked worktree's Git directory");
    std::fs::write(linked.join("commondir"), "../..\n")
        .expect("the commondir the linked Git directory names");
    let (handlers, asked): (Said, Arc<AtomicU32>) = said(|_attempt| {
        return Verdict::Retry(String::from("the volume is busy"));
    });
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime of this thread");
    let answered: Option<Duration> = runtime.block_on(drain_the_slow_work_awaiting(
        linked.as_path(),
        &handlers,
        HOUSEKEEPING_OF_ONE_ROUND,
        A_LEASE_A_CONTROL_WAITS_OUT,
        TheHostOfABatch::TheMachinesOwn,
    ));
    let waited: Duration = answered.unwrap_or_else(|| {
        panic!("the look at a bare repository's common records answers when its claim runs out")
    });
    assert!(
        waited <= A_LEASE_A_CONTROL_WAITS_OUT,
        "the answer is no later than the claim's end: {waited:?}"
    );
    assert_eq!(
        asked.load(Ordering::SeqCst),
        1,
        "the common directory's record ran"
    );
    assert_eq!(
        names_in(&world, CLAIMED).len(),
        1,
        "the retryable answer keeps the claim"
    );
    remove(world.root.as_path());
}

/// What:
///  The round's drain answers the end of a claim it keeps,
/// as the look of the lane does,
/// so the loop that serves the pushes is left with a wake for it.
/// Why:
///   A control of the rule,
/// not of a defect:
/// the round already read the claim ends itself after its drain,
/// and this holds that answer still when the drain became the one place that makes it,
/// so the loop that serves the pushes cannot lose the wake for a claim the drain kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [world] = worldWithARemoval(...); blockSettling(world); const drained = await roundDrain(world); expect(drained.wait).toBeLessThanOrEqual(lease)
/// ```
#[test]
fn the_rounds_drain_answers_the_end_of_a_claim_it_keeps() {
    let (world, _id): (World, String) =
        world_with_a_removal("slow-lane-the-round-keeps-a-claim", 64);
    let done: PathBuf = state_directory(world.work.as_path(), DONE);
    std::fs::remove_dir(done.as_path()).expect("the empty done directory");
    std::fs::write(done.as_path(), b"in the way").expect("the blocker");
    let (handlers, asked): (Said, Arc<AtomicU32>) = said(|_attempt| {
        return Verdict::Done;
    });
    let drained = crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(
        crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_drains_awaiting::drain_planned_with_awaiting(
            world.common.as_path(),
            &handlers,
            &ClaimTime::read(),
            A_LEASE_A_CONTROL_WAITS_OUT,
            Renewal::Timed,
            &Retrying::none(),
            SERVICE_KINDS,
            TheHostOfABatch::TheMachinesOwn,
        ),
    );
    let waited: Duration = drained
        .wait
        .unwrap_or_else(|| panic!("the round answers when to look again for the claim it keeps"));
    assert!(
        waited <= A_LEASE_A_CONTROL_WAITS_OUT,
        "the answer is no later than the claim's end: {waited:?}"
    );
    assert_eq!(
        asked.load(Ordering::SeqCst),
        1,
        "the round ran the item once"
    );
    assert_eq!(
        names_in(&world, CLAIMED).len(),
        1,
        "the claim the settling step could not move is kept"
    );
    remove(world.root.as_path());
}

/// The trash whose handler stops unexpectedly,
/// and the one the same look would run beside it.
const THE_STOPPING_TRASH: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

const THE_TRASH_BEHIND_IT: &str = "cccccccccccccccccccccccccccccccccccccccc";

/// Handlers of which one trash stops unexpectedly and every other item is done,
/// which is the state a look of the lane meets when a handler has a defect.
struct StoppingOnOne;

impl WorkHandlers for StoppingOnOne {
    fn push(
        &self,
        _items: &[WorkItem],
    ) -> Verdict {
        return Verdict::Done;
    }

    fn maintenance(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn review(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn trash(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn trash_awaiting<'a>(
        &'a self,
        item: &'a WorkItem,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
        return Box::pin(async move {
            if item.oid == THE_STOPPING_TRASH {
                tokio::time::sleep(Duration::from_millis(50)).await;
                panic!("a trash handler stopped unexpectedly");
            }
            return Verdict::Done;
        });
    }
}

/// What:
///  One slow item that stops unexpectedly ends that item alone:
///  its record is settled as failed with what happened,
///  the item behind it in the same look is settled as done,
///  and the lane's own look goes on.
/// Why:
///   A wave polls every item of it on one task,
/// so a panic in one item unwound the whole look:
/// the records of the wave stayed claimed,
/// including the ones whose work had finished,
/// and the lane never served that repository again while the service lived.
/// One item's failure,
/// a panic included,
/// ends that item.
#[test]
fn a_slow_item_that_stops_unexpectedly_ends_its_own_record_and_not_the_look() {
    let world: World = world(
        "slow-lane-a-stopping-item",
        &[
            (WorkKind::Trash, THE_STOPPING_TRASH),
            (WorkKind::Trash, THE_TRASH_BEHIND_IT),
        ],
    );
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime of this thread");
    let _left: Option<Duration> = runtime.block_on(drain_the_slow_work_awaiting(
        world.common.as_path(),
        &StoppingOnOne,
        HOUSEKEEPING_OF_ONE_ROUND,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE,
        TheHostOfABatch::TheMachinesOwn,
    ));
    assert!(
        record_of(&world, FAILED, WorkKind::Trash, THE_STOPPING_TRASH),
        "the item whose handler stopped is settled as failed"
    );
    assert!(
        record_of(&world, DONE, WorkKind::Trash, THE_TRASH_BEHIND_IT),
        "the item behind it is settled as done"
    );
    assert!(
        names_in(&world, CLAIMED).is_empty(),
        "no record of the look stays claimed: {:?}",
        names_in(&world, CLAIMED)
    );
    remove(world.root.as_path());
}

/// What:
///  The lane gives its busy count back when a look ends,
///  and a look that panicked gives it back too.
/// Why:
///   The count is what keeps the service from exiting while a claim of the lane is held,
/// so a count raised by a task that panicked would keep the service up for ever
/// and the slow work that look was going to do would never be done.
/// The count is held by the frame that raised it,
/// not by the trap after it.
#[test]
fn the_lane_gives_its_busy_count_back_when_a_look_panicked() {
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let raised: usize = {
        let _counted: TheLaneIsBusy = TheLaneIsBusy::raising(&busy);
        busy.load(Ordering::SeqCst)
    };
    assert_eq!(
        raised, 1,
        "the lane counts itself busy while its work lasts"
    );
    assert_eq!(
        busy.load(Ordering::SeqCst),
        0,
        "the count goes back when that work ends"
    );
    let caught: std::thread::Result<()> =
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _counted: TheLaneIsBusy = TheLaneIsBusy::raising(&busy);
            panic!("a look stopped unexpectedly");
        }));
    assert!(
        caught.is_err(),
        "the control's own panic reached the end of the frame it was raised in"
    );
    assert_eq!(
        busy.load(Ordering::SeqCst),
        0,
        "a look that panicked gives the count back too"
    );
}

/// What:
///  A look that panicked asks to be looked at again after the pause,
///  a look that answered keeps its own answer,
///  and a look that asked for nothing asks for nothing.
/// Why:
///   A look runs the drain,
/// and a defect in it must not end the lane:
/// the records it held keep their lease,
/// so the pause is what brings this repository back to the lane that is still serving the ones behind it.
#[test]
fn a_look_that_panicked_is_looked_at_again() {
    let panicked: Option<Duration> =
        crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(a_look_that_may_panic(async {
            panic!("a look stopped unexpectedly");
        }));
    assert_eq!(
        panicked,
        Some(crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::LOOK_AGAIN_AFTER_DEFERRING),
        "a look that panicked asks to be looked at again after the pause"
    );
    let quiet: Option<Duration> =
        crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(a_look_that_may_panic(async {
            return None;
        }));
    assert_eq!(
        quiet, None,
        "a look that left nothing behind asks for no extra look"
    );
    let asked: Option<Duration> =
        crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(a_look_that_may_panic(async {
            return Some(Duration::from_secs(3));
        }));
    assert_eq!(
        asked,
        Some(Duration::from_secs(3)),
        "a look that asked for a pause keeps its own"
    );
}

/// The upkeep and the trash of the look whose own work stops.
const THE_STOPPING_UPKEEP: &str = "dddddddddddddddddddddddddddddddddddddddd";

const THE_TRASH_THAT_LOOK_NEVER_REACHED: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";

/// Handlers whose upkeep stops unexpectedly and every other item is done.
/// Why:
///   The upkeep runs in the drain's own loop (`service_work_drain_pending_claims.rs`),
/// not as an item of a wave,
/// so a panic there is a panic in the look itself:
/// it is the defect a look must survive,
/// where a wave's panic is kept for its own item.
struct StoppingUpkeep {
    /// Whether the upkeep stops,
    /// so the panic is a condition of a run and not dead code.
    stops: bool,
}

impl WorkHandlers for StoppingUpkeep {
    fn push(
        &self,
        _items: &[WorkItem],
    ) -> Verdict {
        return Verdict::Done;
    }

    fn maintenance(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn maintenance_awaiting<'a>(
        &'a self,
        _item: &'a WorkItem,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
        return Box::pin(async move {
            tokio::time::sleep(Duration::from_millis(10)).await;
            if self.stops {
                panic!("an upkeep handler stopped unexpectedly");
            }
            return Verdict::Done;
        });
    }

    fn review(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn trash(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }
}

/// What:
///  A look whose own work stopped unexpectedly settles nothing falsely,
///  keeps its records on their lease,
///  and asks the lane to look again after the pause.
/// Why:
///   The lane is the only thing that would look at those records again,
/// so a look that stopped without asking would leave them claimed until another wake happened to name this repository.
/// Nothing of a look that stopped is settled,
/// because nothing of it is known to have run.
#[test]
fn a_look_whose_own_work_stopped_is_looked_at_again_and_settles_nothing() {
    let world: World = world(
        "slow-lane-a-stopping-look",
        &[
            (WorkKind::Maintenance, THE_STOPPING_UPKEEP),
            (WorkKind::Trash, THE_TRASH_THAT_LOOK_NEVER_REACHED),
        ],
    );
    let answered: Option<Duration> = crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(
        a_look_that_may_panic(drain_the_slow_work_awaiting(
            world.common.as_path(),
            &StoppingUpkeep {
                stops: true,
            },
            HOUSEKEEPING_OF_ONE_ROUND,
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE,
            TheHostOfABatch::TheMachinesOwn,
        )),
    );
    assert_eq!(
        answered,
        Some(crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::LOOK_AGAIN_AFTER_DEFERRING),
        "a look that stopped asks to be looked at again after the pause"
    );
    assert!(
        names_in(&world, DONE).is_empty() && names_in(&world, FAILED).is_empty(),
        "nothing of a look that stopped is settled"
    );
    assert_eq!(
        names_in(&world, CLAIMED).len(),
        2,
        "the records the look held keep their lease, so the look after it finds them"
    );
    remove(world.root.as_path());
}

/// The push a round owns in the first repository of the control below:
/// the claim its look answers with,
/// and the reason the lane waits at all.
const THE_PUSH_A_ROUND_OWNS: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

/// The trash that look runs,
/// so the control knows the look has taken its wake.
const THE_TRASH_THE_FIRST_LOOK_RUNS: &str = "cccccccccccccccccccccccccccccccccccccccc";

/// The upkeep the wake behind that wait names,
/// in a repository of its own.
const THE_UPKEEP_THE_WAKE_NAMES: &str = "dddddddddddddddddddddddddddddddddddddddd";

/// The lease the control's lane gives the claim it answers:
/// five seconds,
/// so a wake that waited for that claim's end cannot be taken for one served while the lane waits.
const A_LEASE_A_WAKE_MUST_NOT_WAIT_OUT: Duration = Duration::from_secs(5);

/// How long the control waits for the repository the second wake names to be run:
/// a lane that serves the wake runs it in a few milliseconds,
/// and the claim's end it would wait for instead is five seconds away.
const THE_BOUND_A_WAKE_IS_SERVED_WITHIN: Duration = Duration::from_secs(1);

/// How often the control asks whether the state it waits for holds.
const ASK_AGAIN: Duration = Duration::from_millis(5);

/// What:
///  Whether `condition` holds within `bound`.
/// Why:
///   The wait is the control's own assertion,
/// not a wait for a run that may be slow:
/// what it decides is whether an event came when the service promised it,
/// and a progress-based wait would answer yes for an event that came at the claim's end instead.
fn holds_within(
    bound: Duration,
    condition: impl Fn() -> bool,
) -> bool {
    let began: std::time::Instant = std::time::Instant::now();
    while began.elapsed() < bound {
        if condition() {
            return true;
        }
        std::thread::sleep(ASK_AGAIN);
    }
    return condition();
}

/// What:
///  A wake that arrives while the lane is waiting to look at a repository again is served at once,
///  and not at the moment the lane asked to be looked at.
/// Why:
///   A look answers the end of the earliest claim of its directory,
/// and a claim lives a whole lease (`CLAIM_LEASE`,
/// 120 seconds in the shipped service).
/// The claim of a push belongs to the round,
/// which settles it in milliseconds,
/// so a lane that waited that moment out with a new wake in its queue left a record it was woken for `pending` until the
///  wait ended:
/// the commit service of a commit whose push failed held a `maintenance-` record pending for that whole time
/// (`binary_fault_remote_tests.rs`,
/// `an_auto_push_to_a_server_that_hangs_up_keeps_the_commit_and_holds_nothing`).
/// The first repository's look answers the claim the round holds,
/// and the second wake names another repository,
/// so nothing of that look can run it:
/// only a lane that reads its queue while it waits serves it early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// claim(push); wake.send(first); await settled(trash); wake.send(second); expect(within(1s, settled(upkeep)))
/// ```
#[test]
fn a_wake_that_arrives_while_the_lane_waits_for_a_claim_is_served_at_once() {
    let round_held: World = world(
        "slow-lane-a-wake-during-a-wait",
        &[
            (WorkKind::Push, THE_PUSH_A_ROUND_OWNS),
            (WorkKind::Trash, THE_TRASH_THE_FIRST_LOOK_RUNS),
        ],
    );
    let taken: bool = claim_next_of(
        round_held.work.as_path(),
        &ClaimTime::read(),
        &[WorkKind::Push],
    )
    .expect("the push of the round is claimed")
    .is_some();
    assert!(
        taken,
        "the round holds its push, so the first look answers the end of a claim it does not hold itself"
    );
    let woken: World = world(
        "slow-lane-a-wake-during-a-wait-second",
        &[(WorkKind::Maintenance, THE_UPKEEP_THE_WAKE_NAMES)],
    );
    let handlers: GitHandlers = GitHandlers::new_for_a_test(git_context());
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let lane: SlowLane = crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(async move {
        return SlowLane::start_with_slice_and_lease(
            &handlers,
            busy,
            HOUSEKEEPING_OF_ONE_ROUND,
            A_LEASE_A_WAKE_MUST_NOT_WAIT_OUT,
        );
    });
    lane.ask((round_held.common.clone(), None));
    // The first look has to have taken its own wake before the second one is sent, or both would be looked at in one batch
    //  and the control would prove nothing: the trash it runs is that reading's evidence.
    let ran_the_trash = |state: &str| -> bool {
        return record_of(
            &round_held,
            state,
            WorkKind::Trash,
            THE_TRASH_THE_FIRST_LOOK_RUNS,
        );
    };
    assert!(
        wait_until(&|| {
            return ran_the_trash(DONE) || ran_the_trash(FAILED);
        }),
        "the first look ran the trash it was woken for"
    );
    lane.ask((woken.common.clone(), None));
    let settled = || -> bool {
        return !record_of(
            &woken,
            PENDING,
            WorkKind::Maintenance,
            THE_UPKEEP_THE_WAKE_NAMES,
        );
    };
    assert!(
        holds_within(THE_BOUND_A_WAKE_IS_SERVED_WITHIN, settled),
        "the upkeep the second wake names is run at once, and not when the claim the first look answered runs out in {A_LEASE_A_WAKE_MUST_NOT_WAIT_OUT:?}"
    );
    drop(lane);
    remove(round_held.root.as_path());
    remove(woken.root.as_path());
}

/// What:
///  A filling that arrives while a trash stands in the queue settles while the trash is still held.
/// Why:
///   A filling is work the first build in the new worktree waits for,
/// and a trash or another slow kind standing ahead of it in the slow lane must not keep it from starting.
///   The filling's record here names no valid payload,
/// so its handler fails at once without running Cargo,
/// which is enough to show the lane took it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// hold(trash); enqueue(prewarm); lane.ask(dir); expect(settled(prewarm)).toBe(true); release(trash)
/// ```
#[test]
fn a_filling_starts_while_other_work_stands_in_the_queue() {
    let staged: Stage = stage("slow-lane-filling-before-other-work");
    let git_dir: PathBuf = staged.repo.join(".git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let trash: WorkItem = a_trash_record(&staged, "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb");
    enqueue(work.as_path(), &trash).expect("the trash is written");
    let held: HeldTrash = hold_inside_a_trash(&trash);
    let busy: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let handlers: GitHandlers = GitHandlers::new_for_a_test(git_context());
    let lane: SlowLane = crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(async move {
        return SlowLane::start_with_slice_and_lease(
            &handlers,
            busy,
            HOUSEKEEPING_OF_ONE_ROUND,
            crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE,
        );
    });
    lane.ask((git_dir.clone(), None));
    assert!(
        wait_until(&|| {
            return held.arrived.load(Ordering::SeqCst);
        }),
        "the slow lane is inside the trash"
    );
    let filling: WorkItem = WorkItem {
        kind: WorkKind::Prewarm,
        repository: staged.root.join("new-worktree"),
        git_dir: git_dir.clone(),
        branch_ref: String::from("refs/monochromatic/cargo-prewarm"),
        oid: String::from("cccccccccccccccccccccccccccccccccccccccc"),
        parent: String::from("not a payload"),
        created: String::from("2026-11-10T18:20:53.000Z"),
        tries: 0,
        transport: false,
    };
    enqueue(work.as_path(), &filling).expect("the filling is written");
    lane.ask((git_dir, None));
    let settled = || -> bool {
        return names_in_at(work.as_path(), DONE)
            .into_iter()
            .chain(names_in_at(work.as_path(), FAILED))
            .any(|name| {
                return name.starts_with("prewarm-cccccccccccccccccccccccccccccccccccccccc");
            });
    };
    assert!(
        wait_until(&|| {
            return settled();
        }),
        "the filling settles while the trash still stands ahead of it in the queue"
    );
    let _let_go = held.let_go.send(());
    drop(lane);
    remove(staged.root.as_path());
}

fn a_relink_record(staged: &Stage) -> WorkItem {
    return WorkItem {
        kind: WorkKind::Relink,
        repository: staged.repo.clone(),
        git_dir: staged.repo.join(".git"),
        branch_ref: String::from("refs/heads/main"),
        oid: String::from("7777777777777777777777777777777777777777"),
        parent: String::new(),
        created: String::from("2026-11-10T18:20:53.000Z"),
        tries: 0,
        transport: false,
    };
}

fn a_filling_record(staged: &Stage) -> WorkItem {
    return WorkItem {
        kind: WorkKind::Prewarm,
        repository: staged.repo.clone(),
        git_dir: staged.repo.join(".git"),
        branch_ref: String::from("refs/monochromatic/cargo-prewarm"),
        oid: String::from("cccccccccccccccccccccccccccccccccccccccc"),
        parent: String::from("not a payload"),
        created: String::from("2026-11-10T18:20:53.000Z"),
        tries: 0,
        transport: false,
    };
}

fn age_pending(
    work: &Path,
    prefix: &str,
    seconds: u64,
) {
    let pending: PathBuf = state_directory(work, PENDING);
    for entry in std::fs::read_dir(pending).expect("pending").flatten() {
        if entry.file_name().to_string_lossy().starts_with(prefix) {
            let file = std::fs::File::open(entry.path()).expect("the record");
            file.set_modified(std::time::SystemTime::now() - Duration::from_secs(seconds))
                .expect("age the record");
        }
    }
}

async fn drain_slow_kinds(
    git_dir: &Path,
    handlers: Arc<Counted>,
    kinds: &'static [WorkKind],
) -> Option<Duration> {
    return drain_the_slow_work_of_kinds_awaiting(
        git_dir,
        handlers.as_ref(),
        HOUSEKEEPING_OF_ONE_ROUND,
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::CLAIM_LEASE,
        TheHostOfABatch::Stated(LARGE_HOST),
        kinds,
    )
    .await;
}

#[test]
fn a_filling_older_than_a_pending_relink_waits_then_runs_after_the_relink() {
    let staged: Stage = stage("slow-lane-filling-after-pending-relink");
    let git_dir: PathBuf = staged.repo.join(".git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let relink: WorkItem = a_relink_record(&staged);
    let filling: WorkItem = a_filling_record(&staged);
    enqueue(work.as_path(), &relink).expect("relink written");
    enqueue(work.as_path(), &filling).expect("filling written");
    age_pending(work.as_path(), "prewarm-", 60);
    let counted: Arc<Counted> = Arc::new(Counted::default());
    let waited: Option<Duration> = crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(drain_slow_kinds(
        git_dir.as_path(),
        Arc::clone(&counted),
        PREWARM_KINDS,
    ));
    assert!(waited.is_some(), "the filling left a later look");
    assert_eq!(
        counted.prewarms.load(Ordering::SeqCst),
        0,
        "the filling did not start"
    );
    assert!(
        names_in_at(work.as_path(), PENDING)
            .iter()
            .any(|name| return name.starts_with("prewarm-")),
        "the filling stayed pending without spending a try"
    );
    assert!(names_in_at(work.as_path(), CLAIMED).is_empty());
    let _ = crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(drain_slow_kinds(
        git_dir.as_path(),
        Arc::clone(&counted),
        RELINK_KINDS,
    ));
    assert_eq!(
        counted.relinks.load(Ordering::SeqCst),
        1,
        "the relink ran first"
    );
    let _ = crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(drain_slow_kinds(
        git_dir.as_path(),
        Arc::clone(&counted),
        PREWARM_KINDS,
    ));
    assert_eq!(
        counted.prewarms.load(Ordering::SeqCst),
        1,
        "the filling ran after the relink"
    );
    remove(staged.root.as_path());
}

#[test]
fn a_filling_waits_while_another_living_process_holds_the_relink_claim() {
    let staged: Stage = stage("slow-lane-filling-after-held-relink");
    let git_dir: PathBuf = staged.repo.join(".git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let relink: WorkItem = a_relink_record(&staged);
    let filling: WorkItem = a_filling_record(&staged);
    enqueue(work.as_path(), &relink).expect("relink written");
    enqueue(work.as_path(), &filling).expect("filling written");
    age_pending(work.as_path(), "relink-", 60);
    let claimed = claim_next(work.as_path(), &ClaimTime::read())
        .expect("claim")
        .expect("the relink");
    assert!(claimed.name.starts_with("relink-"));
    let counted: Arc<Counted> = Arc::new(Counted::default());
    let waited: Option<Duration> = crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(drain_slow_kinds(
        git_dir.as_path(),
        Arc::clone(&counted),
        PREWARM_KINDS,
    ));
    assert!(waited.is_some(), "the filling left a later look");
    assert_eq!(
        counted.prewarms.load(Ordering::SeqCst),
        0,
        "the filling did not start"
    );
    assert!(
        names_in_at(work.as_path(), PENDING)
            .iter()
            .any(|name| return name.starts_with("prewarm-"))
    );
    remove(staged.root.as_path());
}

/// The name of the one filling that is pending.
fn the_pending_filling(work: &Path) -> String {
    for name in names_in_at(work, PENDING) {
        if name.starts_with("prewarm-") {
            return name;
        }
    }
    panic!("a filling is pending");
}

#[test]
fn the_temporary_file_of_a_cut_off_recovery_holds_no_filling_back() {
    let staged: Stage = stage("slow-lane-filling-beside-a-recovery-leftover");
    let work: PathBuf = work_directory(staged.repo.join(".git").as_path());
    enqueue(work.as_path(), &a_relink_record(&staged)).expect("relink written");
    enqueue(work.as_path(), &a_filling_record(&staged)).expect("filling written");
    let claimed = claim_next(work.as_path(), &ClaimTime::read())
        .expect("claim")
        .expect("the relink");
    let filling: String = the_pending_filling(work.as_path());
    assert!(
        filling_waits_for_relink(filling.as_str(), work.as_path()),
        "the filling waits while the relink is claimed"
    );
    let recovering: PathBuf = state_directory(work.as_path(), RECOVERING);
    std::fs::create_dir_all(recovering.as_path()).expect("the recovering folder");
    std::fs::rename(
        state_directory(work.as_path(), CLAIMED).join(claimed.name.as_str()),
        recovering.join(format!("{}{TEMPORARY_SUFFIX}", claimed.name)),
    )
    .expect("what a killed recovery leaves");
    assert!(
        !filling_waits_for_relink(filling.as_str(), work.as_path()),
        "a leftover is no relink"
    );
    remove(staged.root.as_path());
}

#[test]
fn a_dead_holders_relink_waits_out_its_lease_and_the_filling_waits_with_it() {
    let staged: Stage = stage("slow-lane-filling-after-dead-relink");
    let git_dir: PathBuf = staged.repo.join(".git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let relink: WorkItem = a_relink_record(&staged);
    enqueue(work.as_path(), &relink).expect("relink written");
    let taken: ClaimTime = ClaimTime::read();
    let claimed = claim_next(work.as_path(), &taken)
        .expect("claim")
        .expect("the relink");
    let (generation, _stamp) = parse_claim_name(claimed.name.as_str()).expect("a claim's name");
    let record: PathBuf = work.join(CLAIMANTS).join(&generation[..TAG_LENGTH]);
    let mut command: Command = Command::new("sleep");
    command.arg("60");
    let mut child: Child = spawn_owned(&mut command).expect("a process");
    let owner: CopyOwner = copy_owner_of_process(child.id()).expect("its name");
    child.kill().expect("kill");
    let _status = wait_within(child, Duration::from_secs(5)).expect("reaped");
    std::fs::write(record.join("process"), owner.token()).expect("the dead claimant");
    let filling: WorkItem = a_filling_record(&staged);
    enqueue(work.as_path(), &filling).expect("filling written");
    let moved: usize = requeue_expired(
        work.as_path(),
        &taken.advanced(Duration::from_millis(1)),
        CLAIM_LEASE,
        5,
    );
    assert_eq!(
        moved, 0,
        "the holder's install may still run, so its claim stays"
    );
    assert!(
        filling_waits_for_relink(the_pending_filling(work.as_path()).as_str(), work.as_path()),
        "the filling waits with it"
    );
    let moved_after_the_lease: usize = requeue_expired(
        work.as_path(),
        &taken.advanced(CLAIM_LEASE + Duration::from_millis(1)),
        CLAIM_LEASE,
        5,
    );
    assert_eq!(
        moved_after_the_lease, 1,
        "the lease ended, so the relink runs again"
    );
    assert!(
        names_in_at(work.as_path(), PENDING)
            .iter()
            .any(|name| return name.starts_with("relink-"))
    );
    assert!(names_in_at(work.as_path(), RECOVERING).is_empty());
    let counted: Arc<Counted> = Arc::new(Counted::default());
    let _ = crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(drain_slow_kinds(
        git_dir.as_path(),
        Arc::clone(&counted),
        RELINK_KINDS,
    ));
    assert_eq!(counted.relinks.load(Ordering::SeqCst), 1);
    let _ = crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(drain_slow_kinds(
        git_dir.as_path(),
        Arc::clone(&counted),
        PREWARM_KINDS,
    ));
    assert_eq!(
        counted.prewarms.load(Ordering::SeqCst),
        1,
        "the filling ran once the dead relink was cleared"
    );
    remove(staged.root.as_path());
}

/// How long a relink handed over in these controls has to be claimed.
const RELINK_CLAIM_BOUND: Duration = Duration::from_millis(500);

/// A host one housekeeping item at a time runs on.
const ONE_ITEM_HOST: HostResources = HostResources {
    parallelism: 1,
    memory_available: None,
};

/// Hold whichever item reaches `point` in its handler.
fn hold_inside_point(point: String) -> HeldTrash {
    let (reached, reached_wait) = tokio::sync::oneshot::channel::<()>();
    let (let_go, held) = tokio::sync::oneshot::channel::<()>();
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::hold_awaiting_on_any_thread(
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::how_a_control_ends_or_holds_the_background_commit_helper::service_fault::hooks::HoldAwaitingOnAnyThread {
            point,
            reached,
            let_go: held,
        },
    );
    let arrived: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let told: Arc<AtomicBool> = Arc::clone(&arrived);
    let _watching = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime(async move {
        let _said = reached_wait.await;
        told.store(true, Ordering::SeqCst);
    })
    .expect("the runtime says the point was reached");
    return HeldTrash {
        arrived,
        let_go,
    };
}

/// A trash record of `oid` for the worktree directory `worktree` of `staged`.
fn a_trash_for(
    staged: &Stage,
    worktree: &str,
    oid: &str,
) -> WorkItem {
    let directory: PathBuf = staged.root.join(worktree);
    std::fs::create_dir_all(directory.as_path()).expect("the worktree directory");
    let mut record: WorkItem = a_trash_record(staged, oid);
    record.repository = directory;
    return record;
}

/// A relink record of `oid` for the worktree directory `worktree` of `staged`.
fn a_relink_for(
    staged: &Stage,
    worktree: &str,
    oid: &str,
) -> WorkItem {
    let directory: PathBuf = staged.root.join(worktree);
    std::fs::create_dir_all(directory.as_path()).expect("the worktree directory");
    let mut record: WorkItem = a_relink_record(staged);
    record.repository = directory;
    record.oid = String::from(oid);
    return record;
}

/// Whether `id` left `pending` of `work` within `bound`.
fn claimed_within(
    work: &Path,
    id: &str,
    bound: Duration,
) -> bool {
    let began: std::time::Instant = std::time::Instant::now();
    while began.elapsed() < bound {
        if !names_in_at(work, PENDING)
            .iter()
            .any(|name| return name == id)
        {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    return !names_in_at(work, PENDING)
        .iter()
        .any(|name| return name == id);
}

fn lane_with_host(
    handlers: &GitHandlers,
    busy: Arc<AtomicUsize>,
    host: TheHostOfABatch,
) -> SlowLane {
    return crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(async move {
        return SlowLane::start_with_slice_lease_and_host(
            handlers,
            busy,
            HOUSEKEEPING_OF_ONE_ROUND,
            CLAIM_LEASE,
            host,
        );
    });
}

/// What:
///  A relink handed over while one housekeeping item runs is claimed within the bound.
/// Why:
///  This is the state of the service journal of 2026-12-28:
///  a housekeeping item ran for minutes and every relink that arrived during it stayed pending until the add did it itself.
#[test]
fn a_relink_handed_over_while_one_item_runs_is_claimed_within_the_bound() {
    let staged: Stage = stage("slow-lane-relink-during-an-item");
    let git_dir: PathBuf = staged.repo.join(".git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let trash: WorkItem = a_trash_for(
        &staged,
        "old-worktree",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
    );
    enqueue(work.as_path(), &trash).expect("the trash is written");
    let held: HeldTrash = hold_inside_a_trash(&trash);
    let handlers: GitHandlers = GitHandlers::new_for_a_test(git_context());
    let lane: SlowLane = lane_with_host(
        &handlers,
        Arc::new(AtomicUsize::new(0)),
        TheHostOfABatch::Stated(LARGE_HOST),
    );
    lane.ask((git_dir.clone(), None));
    assert!(
        wait_until(&|| return held.arrived.load(Ordering::SeqCst)),
        "the service is inside the housekeeping item"
    );
    let relink: WorkItem = a_relink_for(
        &staged,
        "new-worktree",
        "7777777777777777777777777777777777777777",
    );
    let id: String = relink.id();
    enqueue(work.as_path(), &relink).expect("the relink is written");
    lane.ask((git_dir, None));
    assert!(
        claimed_within(work.as_path(), id.as_str(), RELINK_CLAIM_BOUND),
        "the relink was claimed within {RELINK_CLAIM_BOUND:?} while the housekeeping item ran"
    );
    let _let_go = held.let_go.send(());
    drop(lane);
    remove(staged.root.as_path());
}

/// What:
///  A relink is claimed within the bound while every housekeeping worker is taken.
/// Why:
///  Housekeeping leaves one worker free,
///  and the relink belongs to a lane housekeeping never takes.
#[test]
fn a_relink_is_claimed_while_every_housekeeping_worker_is_taken() {
    let staged: Stage = stage("slow-lane-relink-all-housekeeping-taken");
    let git_dir: PathBuf = staged.repo.join(".git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let mut held: Vec<HeldTrash> = Vec::new();
    for at in 0..crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_items_side_by_side::HOUSEKEEPING_ITEMS_CEILING {
        let trash: WorkItem = a_trash_for(
            &staged,
            format!("housekeeping-{at}").as_str(),
            format!("{:040x}", at + 1).as_str(),
        );
        enqueue(work.as_path(), &trash).expect("a trash is written");
        held.push(hold_inside_a_trash(&trash));
    }
    let handlers: GitHandlers = GitHandlers::new_for_a_test(git_context());
    let lane: SlowLane = lane_with_host(
        &handlers,
        Arc::new(AtomicUsize::new(0)),
        TheHostOfABatch::Stated(LARGE_HOST),
    );
    lane.ask((git_dir.clone(), None));
    for one in &held {
        assert!(
            wait_until(&|| return one.arrived.load(Ordering::SeqCst)),
            "a housekeeping item took its worker"
        );
    }
    let relink: WorkItem = a_relink_for(
        &staged,
        "new-worktree",
        "8888888888888888888888888888888888888888",
    );
    let id: String = relink.id();
    enqueue(work.as_path(), &relink).expect("the relink is written");
    lane.ask((git_dir, None));
    assert!(
        claimed_within(work.as_path(), id.as_str(), RELINK_CLAIM_BOUND),
        "the relink was claimed within {RELINK_CLAIM_BOUND:?} while every housekeeping worker was taken"
    );
    for one in held {
        let _let_go = one.let_go.send(());
    }
    drop(lane);
    remove(staged.root.as_path());
}

/// What:
///  Two relinks at once are both claimed,
///  the second while the first still runs.
/// Why:
///  A long relink is an item of the waited lane itself,
///  and it must not hold the claim of the next add's relink.
#[test]
fn two_relinks_at_once_are_both_claimed() {
    let staged: Stage = stage("slow-lane-two-relinks");
    let git_dir: PathBuf = staged.repo.join(".git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let first: WorkItem = a_relink_for(
        &staged,
        "new-worktree-one",
        "9999999999999999999999999999999999999991",
    );
    let second: WorkItem = a_relink_for(
        &staged,
        "new-worktree-two",
        "9999999999999999999999999999999999999992",
    );
    let first_id: String = first.id();
    let second_id: String = second.id();
    enqueue(work.as_path(), &first).expect("the first relink is written");
    let held: HeldTrash = hold_inside_point(
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_job::inside_a_relink_step_point(&first),
    );
    let handlers: GitHandlers = GitHandlers::new_for_a_test(git_context());
    let lane: SlowLane = lane_with_host(
        &handlers,
        Arc::new(AtomicUsize::new(0)),
        TheHostOfABatch::Stated(LARGE_HOST),
    );
    lane.ask((git_dir.clone(), None));
    assert!(
        wait_until(&|| return held.arrived.load(Ordering::SeqCst)),
        "the first relink runs"
    );
    enqueue(work.as_path(), &second).expect("the second relink is written");
    lane.ask((git_dir.clone(), None));
    assert!(
        claimed_within(work.as_path(), second_id.as_str(), RELINK_CLAIM_BOUND),
        "the second relink was claimed within {RELINK_CLAIM_BOUND:?} while the first ran"
    );
    assert!(
        !names_in_at(work.as_path(), PENDING).contains(&first_id),
        "the first relink stays claimed, not done twice"
    );
    let _let_go = held.let_go.send(());
    assert!(
        wait_until(&|| {
            let settled: usize =
                names_in_at(work.as_path(), FAILED).len() + names_in_at(work.as_path(), DONE).len();
            return settled == 2 && names_in_at(work.as_path(), CLAIMED).is_empty();
        }),
        "both relinks settle once"
    );
    drop(lane);
    remove(staged.root.as_path());
}

/// What:
///  After a held housekeeping item ends the housekeeping goes on and nothing is done twice.
/// Why:
///  Splitting the relink lane must leave every housekeeping item to the lane that owned it and claim each record once.
#[test]
fn after_the_item_housekeeping_goes_on_and_nothing_is_done_twice() {
    let staged: Stage = stage("slow-lane-housekeeping-continues");
    let git_dir: PathBuf = staged.repo.join(".git");
    let work: PathBuf = work_directory(git_dir.as_path());
    let first: WorkItem = a_trash_for(
        &staged,
        "old-worktree-one",
        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
    );
    let second: WorkItem = a_trash_for(
        &staged,
        "old-worktree-two",
        "cccccccccccccccccccccccccccccccccccccccc",
    );
    enqueue(work.as_path(), &first).expect("the first trash is written");
    enqueue(work.as_path(), &second).expect("the second trash is written");
    let held: HeldTrash = hold_inside_a_trash(&first);
    let handlers: GitHandlers = GitHandlers::new_for_a_test(git_context());
    let lane: SlowLane = lane_with_host(
        &handlers,
        Arc::new(AtomicUsize::new(0)),
        TheHostOfABatch::Stated(ONE_ITEM_HOST),
    );
    lane.ask((git_dir.clone(), None));
    assert!(
        wait_until(&|| return held.arrived.load(Ordering::SeqCst)),
        "the first housekeeping item runs"
    );
    let relink: WorkItem = a_relink_for(
        &staged,
        "new-worktree",
        "dddddddddddddddddddddddddddddddddddddddd",
    );
    let relink_id: String = relink.id();
    enqueue(work.as_path(), &relink).expect("the relink is written");
    lane.ask((git_dir.clone(), None));
    assert!(
        claimed_within(work.as_path(), relink_id.as_str(), RELINK_CLAIM_BOUND),
        "the relink was claimed while the housekeeping item ran"
    );
    let _let_go = held.let_go.send(());
    assert!(
        wait_until(&|| {
            let settled: usize =
                names_in_at(work.as_path(), DONE).len() + names_in_at(work.as_path(), FAILED).len();
            return settled == 3
                && names_in_at(work.as_path(), PENDING).is_empty()
                && names_in_at(work.as_path(), CLAIMED).is_empty();
        }),
        "both housekeeping items finished and the relink settled once"
    );
    drop(lane);
    remove(staged.root.as_path());
}

/// The shipped service's bound on blocking jobs,
/// which this control states for its child process.
const THE_SERVICES_PLACES: usize = crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_main::SERVICE_WORKER_CAP;

/// How many of those places slow work may take,
/// which leaves the reserve for the work a person waits for.
const THE_SLOW_PLACES: usize = THE_SERVICES_PLACES
    - monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::SLOW_WORK_RESERVE;

/// How long a push this control enqueues may take to land while the slow items hold their places.
/// Why:
///   A push of one commit to a local bare remote answers in milliseconds once its steps have a place,
///   and a push that instead queued behind a place slow work held answers only after the holds ended.
const A_PUSH_HELD_PLACES_ALLOW: Duration = Duration::from_secs(10);

/// One slow item's hold of a blocking place,
/// shared by every held item of this control.
#[derive(Clone)]
struct TheHeldSlowWork {
    /// Whether the control has let every held step go.
    released: Arc<(std::sync::Mutex<bool>, std::sync::Condvar)>,
    /// How many held steps are inside their blocking job now.
    inside: Arc<AtomicUsize>,
}

impl TheHeldSlowWork {
    /// A hold that nothing has entered and nothing has released.
    fn new() -> TheHeldSlowWork {
        return TheHeldSlowWork {
            released: Arc::new((std::sync::Mutex::new(false), std::sync::Condvar::new())),
            inside: Arc::new(AtomicUsize::new(0)),
        };
    }

    /// What:
    ///  Let every job held here answer and end.
    /// Why:
    ///   The push must answer while the holds stand,
    ///   so the control releases only after it has read the push's answer.
    fn release_every_step(&self) {
        let (lock, changed) = &*self.released;
        let mut released = lock.lock().expect("the release lock");
        *released = true;
        changed.notify_all();
    }
}

/// What:
///  Be inside one slow step's blocking job until the control releases every held step.
/// Why:
///  This job is what takes the blocking place slow work must not take from the reserve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// state.inside++; await released; state.inside--;
/// ```
fn hold_a_place_for_slow_work(state: TheHeldSlowWork) {
    state.inside.fetch_add(1, Ordering::SeqCst);
    let (lock, changed) = &*state.released;
    let released = lock.lock().expect("the release lock");
    let still_held = changed
        .wait_timeout_while(released, CLAIM_LEASE, |is_released: &mut bool| {
            return !*is_released;
        })
        .expect("the release wait");
    drop(still_held);
    state.inside.fetch_sub(1, Ordering::SeqCst);
}

/// What:
///  A handler future that tells the control when its first poll happened.
/// Why:
///  The control must know that the last filling item has asked for its place:
///  before the fix that ask took the reserved place and held it,
///  and after the fix it waits for a slow place while the reserved place stays free for the push.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TellAfterFirstPoll<F> { poll(cx) { const r = this.work.poll(cx); if (this.told) { this.count++; this.told = false; } return r; } }
/// ```
struct TellAfterFirstPoll<F> {
    /// The handler future whose first poll is told.
    work: std::pin::Pin<Box<F>>,
    /// The count told once,
    /// or nothing once told.
    first_polls: Option<Arc<AtomicUsize>>,
}

impl<F: std::future::Future> std::future::Future for TellAfterFirstPoll<F> {
    type Output = F::Output;

    fn poll(
        self: std::pin::Pin<&mut Self>,
        context: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        let this: &mut TellAfterFirstPoll<F> = self.get_mut();
        let outcome: std::task::Poll<F::Output> = this.work.as_mut().poll(context);
        if let Some(count) = this.first_polls.take() {
            count.fetch_add(1, Ordering::SeqCst);
        }
        return outcome;
    }
}

/// Slow handlers that hold a blocking place in every slow kind until the control releases them,
/// and the real push that runs beside them.
struct HeldSlowHandlers {
    /// The real handlers,
    /// which run the push.
    real: GitHandlers,
    /// The holds every slow kind shares.
    hold: TheHeldSlowWork,
    /// How many filling items have first asked for their place.
    prewarm_first_polls: Arc<AtomicUsize>,
}

impl HeldSlowHandlers {
    /// The real push and slow kinds that hold blocking places until released.
    fn new() -> HeldSlowHandlers {
        return HeldSlowHandlers {
            real: GitHandlers::new_for_a_test(git_context()),
            hold: TheHeldSlowWork::new(),
            prewarm_first_polls: Arc::new(AtomicUsize::new(0)),
        };
    }

    /// What:
    ///  One slow item's handler that holds a blocking place until the control releases it.
    /// Why:
    ///  Every slow kind of this control holds the same kind of place,
    ///  so the ways to ask one differ only in whether the control watches its first poll.
    fn held_awaiting(
        &self
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + '_>> {
        let state: TheHeldSlowWork = self.hold.clone();
        return Box::pin(async move {
            let _outcome = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_job_or_in_turn(
                state,
                hold_a_place_for_slow_work,
            )
            .await;
            return Verdict::Done;
        });
    }
}

impl WorkHandlers for HeldSlowHandlers {
    fn push(
        &self,
        items: &[WorkItem],
    ) -> Verdict {
        return self.real.push(items);
    }

    fn push_awaiting<'a>(
        &'a self,
        items: &'a [WorkItem],
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
        return self.real.push_awaiting(items);
    }

    fn maintenance(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn maintenance_awaiting<'a>(
        &'a self,
        _item: &'a WorkItem,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
        return self.held_awaiting();
    }

    fn review(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn review_awaiting<'a>(
        &'a self,
        _item: &'a WorkItem,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
        return self.held_awaiting();
    }

    fn trash(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn trash_awaiting<'a>(
        &'a self,
        _item: &'a WorkItem,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
        return self.held_awaiting();
    }

    fn prewarm(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn prewarm_awaiting<'a>(
        &'a self,
        _item: &'a WorkItem,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
        let state: TheHeldSlowWork = self.hold.clone();
        let waiting = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::run_a_job_or_in_turn(
            state,
            hold_a_place_for_slow_work,
        );
        let work = async move {
            let _outcome = waiting.await;
            return Verdict::Done;
        };
        return Box::pin(TellAfterFirstPoll {
            work: Box::pin(work),
            first_polls: Some(Arc::clone(&self.prewarm_first_polls)),
        });
    }

    fn relink(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn relink_awaiting<'a>(
        &'a self,
        _item: &'a WorkItem,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
        return self.held_awaiting();
    }

    fn landed_sweep(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn landed_sweep_awaiting<'a>(
        &'a self,
        _item: &'a WorkItem,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
        return self.held_awaiting();
    }

    fn subvolume_delete(
        &self,
        _item: &WorkItem,
    ) -> Verdict {
        return Verdict::Done;
    }

    fn subvolume_delete_awaiting<'a>(
        &'a self,
        _item: &'a WorkItem,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = Verdict> + Send + 'a>> {
        return self.held_awaiting();
    }
}

/// A slow record of `kind` for a worktree of `staged`,
/// with `oid` as its object name.
fn a_slow_lane_record(
    staged: &Stage,
    kind: WorkKind,
    worktree: &str,
    oid: &str,
) -> WorkItem {
    let repository: PathBuf = staged.root.join(worktree);
    std::fs::create_dir_all(repository.as_path()).expect("the worktree directory");
    let branch_ref: &str = match kind {
        WorkKind::Relink => BRANCH,
        WorkKind::Prewarm => "refs/monochromatic/cargo-prewarm",
        _ => "refs/cli-git/slow",
    };
    return WorkItem {
        kind,
        repository,
        git_dir: staged.repo.join(".git"),
        branch_ref: String::from(branch_ref),
        oid: String::from(oid),
        parent: String::new(),
        created: String::from("2026-12-31T18:00:00.000Z"),
        tries: 0,
        transport: false,
    };
}

/// Start one slow look of the kinds `kinds` names for the repository,
/// as a task of the process's runtime.
fn spawn_one_slow_look(
    git_dir: PathBuf,
    handlers: Arc<HeldSlowHandlers>,
    kinds: &'static [WorkKind],
) -> tokio::task::JoinHandle<Option<Duration>> {
    return monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime(async move {
        return drain_the_slow_work_of_kinds_awaiting(
            git_dir.as_path(),
            handlers.as_ref(),
            HOUSEKEEPING_OF_ONE_ROUND,
            CLAIM_LEASE,
            TheHostOfABatch::Stated(LARGE_HOST),
            kinds,
        )
        .await;
    })
    .expect("the runtime starts a slow look");
}

/// What:
///  A push written while every slow kind is busy goes out while the slow items still hold their places,
///  within a bound that does not depend on how much upkeep waits.
/// Why:
///   `SPEC.md` promises that a push's own steps never queue behind slow work
///   and that a wave of prewarm clones never stands between a person's push and the read its steps need.
///   On `2026-12-31` the service broke that promise for twelve minutes:
///   `main` moved at 17:31 and 17:33,
///   and nothing pushed until a hand-typed push at 17:43 took ten seconds,
///   while 1,351 looks for pending records and 266 looks for a claim's end and 209 takings-back of claims
///   went unanswered for lack of a place,
///   and `plan_ms` had grown to 72,304.
///   Four worker threads never paused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// holdEveryPlaceWithSlowItems(); enqueue(push); runPushRound(); expect(remoteTip()).toBe(landed); expect(slowItemsInside()).toBe(THE_SLOW_PLACES);
/// ```
#[test]
fn a_push_goes_out_while_every_slow_kind_is_busy() {
    monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_in_a_child_of_its_own(
        module_path!(),
        "a_push_goes_out_while_every_slow_kind_is_busy",
        || {
            monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::hold_the_blocking_jobs_to(
                THE_SERVICES_PLACES,
            );
            let staged: Stage = stage("slow-lane-push-while-every-slow-kind-is-busy");
            let git_dir: PathBuf = staged.repo.join(".git");
            let work: PathBuf = work_directory(git_dir.as_path());
            let handlers: Arc<HeldSlowHandlers> = Arc::new(HeldSlowHandlers::new());
            let mut slow_looks: Vec<tokio::task::JoinHandle<Option<Duration>>> = Vec::new();
            enqueue(
                work.as_path(),
                &a_slow_lane_record(
                    &staged,
                    WorkKind::Relink,
                    "relink-worktree",
                    "1111111111111111111111111111111111111111",
                ),
            )
            .expect("the relink record is written");
            slow_looks.push(spawn_one_slow_look(
                git_dir.clone(),
                Arc::clone(&handlers),
                RELINK_KINDS,
            ));
            assert!(
                wait_until(&|| {
                    return handlers.hold.inside.load(Ordering::SeqCst) >= 1;
                }),
                "the relink holds a place"
            );
            for index in 0..THE_SLOW_PLACES {
                let oid: String = format!("{:040x}", index + 2);
                let worktree: String = format!("prewarm-worktree-{index}");
                enqueue(
                    work.as_path(),
                    &a_slow_lane_record(
                        &staged,
                        WorkKind::Prewarm,
                        worktree.as_str(),
                        oid.as_str(),
                    ),
                )
                .expect("a prewarm record is written");
            }
            slow_looks.push(spawn_one_slow_look(
                git_dir.clone(),
                Arc::clone(&handlers),
                PREWARM_KINDS,
            ));
            assert!(
                wait_until(&|| {
                    return handlers.prewarm_first_polls.load(Ordering::SeqCst) >= THE_SLOW_PLACES;
                }),
                "every filling item asked for its place"
            );
            for (index, kind) in OTHER_SLOW_KINDS.iter().enumerate() {
                let oid: String = format!("{:040x}", index + 2 + THE_SLOW_PLACES);
                let worktree: String = format!("other-worktree-{index}");
                enqueue(
                    work.as_path(),
                    &a_slow_lane_record(&staged, *kind, worktree.as_str(), oid.as_str()),
                )
                .expect("a slow record of another kind is written");
            }
            for _index in 0..THE_SERVICES_PLACES {
                slow_looks.push(spawn_one_slow_look(
                    git_dir.clone(),
                    Arc::clone(&handlers),
                    OTHER_SLOW_KINDS,
                ));
            }
            enqueue(work.as_path(), &a_push_record(&staged)).expect("the push is written");
            let push_done: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
            let push_handlers: Arc<GitHandlers> =
                Arc::new(GitHandlers::new_for_a_test(git_context()));
            let push_git_dir: PathBuf = git_dir.clone();
            let push_finished: Arc<AtomicBool> = Arc::clone(&push_done);
            let push_task: tokio::task::JoinHandle<()> =
                monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::spawn_on_runtime(async move {
                    let assignments: Vec<Assignment> = vec![Assignment::plain(push_git_dir)];
                    let now: ClaimTime = ClaimTime::read();
                    let _answered = crate::the_background_commit_helper::after_commit_work_of_the_service::service_round::drain_directories_awaiting(
                        &RoundDrain {
                            directories: assignments.as_slice(),
                            handlers: push_handlers,
                            now: &now,
                            host: TheHostOfABatch::Stated(LARGE_HOST),
                        },
                    )
                    .await;
                    push_finished.store(true, Ordering::SeqCst);
                })
                .expect("the runtime starts the push's round");
            let landed = || -> bool {
                return remote_tip(&staged) == staged.landed;
            };
            let a_job_waits = || -> bool {
                return monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::blocking_jobs_within_the_budget::jobs_waiting_for_a_place::wait_until_a_job_waits(Duration::ZERO);
            };
            assert!(
                wait_until(&|| return landed() || a_job_waits()),
                "the push lands, or a job waits for a place behind the held slow work"
            );
            let went_out: bool = landed();
            let slow_items_inside: usize = handlers.hold.inside.load(Ordering::SeqCst);
            handlers.hold.release_every_step();
            assert!(
                wait_until(&|| return push_task.is_finished() && landed()),
                "the push lands once the slow work is released"
            );
            assert!(
                wait_until(&|| return slow_looks.iter().all(|look| return look.is_finished())),
                "every slow look ends once the slow work is released"
            );
            let leftovers: Option<Duration> =
                crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(
                    drain_the_slow_work_of_kinds_awaiting(
                        git_dir.as_path(),
                        handlers.as_ref(),
                        HOUSEKEEPING_OF_ONE_ROUND,
                        CLAIM_LEASE,
                        TheHostOfABatch::Stated(LARGE_HOST),
                        SLOW_KINDS,
                    ),
                );
            let _left: Option<Duration> = leftovers;
            let push_prefix: String = format!("{}-", WorkKind::Push.name());
            let settled_names: Vec<String> = names_in_at(work.as_path(), DONE)
                .into_iter()
                .chain(names_in_at(work.as_path(), FAILED))
                .collect();
            let settled_slow: usize = settled_names
                .iter()
                .filter(|name| return !name.starts_with(push_prefix.as_str()))
                .count();
            assert_eq!(
                settled_slow,
                1 + THE_SLOW_PLACES + OTHER_SLOW_KINDS.len(),
                "every slow kind ends once the push has its answer"
            );
            assert!(
                names_in_at(work.as_path(), PENDING).is_empty()
                    && names_in_at(work.as_path(), CLAIMED).is_empty(),
                "no slow record is left waiting"
            );
            assert!(
                went_out,
                "the push went out within {A_PUSH_HELD_PLACES_ALLOW:?} while every slow kind was busy"
            );
            assert_eq!(
                slow_items_inside, THE_SLOW_PLACES,
                "the push went out while every slow place was held by a slow item"
            );
            remove(staged.root.as_path());
        },
    );
}
