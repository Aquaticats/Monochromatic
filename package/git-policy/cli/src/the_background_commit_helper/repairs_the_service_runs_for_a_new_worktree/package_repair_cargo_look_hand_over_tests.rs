//! What:
//!  Controls for handing a Cargo look record to the commit service
//!  while a relink of the same worktree is claimed,
//!  absent or ended.
//! Why:
//!   A look record of the prewarm kind waits behind a relink record of its worktree,
//!  so the hand-over must tell that wait apart from a service that took nothing,
//!  and must never promise a look that the add then makes itself.
//!  The controls run their bodies in a child of their own
//!  because the route to a service is read from the test-only session switches,
//!  which belong to the whole process.

/// Import the disposable fixture and its removal.
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
/// Import the runner that enters the process's runtime.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
/// Import the child-process environment helper.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::process_wide_state_child_test_support::run_the_body_with_an_environment_of_its_own;
/// Import the test-only runtime-directory switch.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::session_runtime_directory_and_bus_address::RUNTIME_DIRECTORY_SWITCH;
/// Import a short runtime directory and the binder of a service address.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_instance_fixture_test_support::{
    a_short_runtime_directory,
    bind_the_address,
};
/// Import the socket address the wrapper computes for one worktree's service.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_address_of_a_worktree::socket_address_of;
/// Import the instance name of a worktree's Git directory.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of;
/// Import the queue records and the helpers that write and move them.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::{
    claim_next_of,
    find_claim,
};
/// Import the recovery that returns a claim whose lease ran out.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_recovery::requeue_expired;
/// Import the queue's state names and its claim time.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::{
    CLAIM_LEASE,
    ClaimTime,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    DONE,
    FAILED,
    PENDING,
    state_directory,
};
/// Import the work kinds and their verdicts.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::{
    Verdict,
    WorkKind,
};
/// Import the hand-over under test.
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_cargo_look_hand_over::hand_the_look_over;
/// Import the real program's own part of a repair.
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_hand_over::the_repair_served_by_this_program;
/// Import the service's slow-lane drain and its handler trait.
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_slow_lane_waited::drain_the_slow_work_of_kinds_awaiting;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_handlers_and_verdicts::WorkHandlers;
/// Import the housekeeping slice and the two slow lanes' kinds.
use crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::HOUSEKEEPING_OF_ONE_ROUND;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::{
    PREWARM_KINDS,
    RELINK_KINDS,
};
/// Import the host a drain is sized by.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::{
    HostResources,
    TheHostOfABatch,
};
/// Import the repair's request and its environment and program trait.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair::repair_copied_folder;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::{
    CommonDirectoryAskedAtMostOnce,
    RepairEnvironment,
    RepairRequest,
    RepairSwitch,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::{
    TakingBackTheRecord,
    TheProgramsOwnPartOfARepair,
    WhatTheCargoLookCameTo,
};
/// Import the finding renderer.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::render;
/// Import the executable writer for fixture programs.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable;
/// Import the fixture remover.
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
/// Import the service protocol's greeting values.
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    PROTOCOL_VERSION,
    RELEASE,
    ServiceMessage,
};
/// Import the service message encoder.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service;
/// Import the owned and borrowed paths and the threads and clocks.
use std::ffi::OsStr;
use std::os::unix::net::UnixListener;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::atomic::{
    AtomicBool,
    AtomicUsize,
    Ordering,
};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{
    Duration,
    Instant,
};

/// The bound after which a control stops waiting for the stand-in service thread.
const SERVICE_THREAD_BOUND: Duration = Duration::from_secs(5);

/// The pause of a control's wait for the service thread.
const THREAD_POLL_PAUSE: Duration = Duration::from_millis(5);

/// The install and notice bounds these controls state for their tools.
const NO_NOTICE_INSIDE_A_CONTROL: Duration = Duration::from_secs(3600);

/// The longest a tool's start is given in these controls.
const A_START_NO_CONTROL_REACHES: Duration = Duration::from_secs(60);

/// The longest a notice write is given in these controls.
const A_NOTICE_WRITE_NO_CONTROL_REACHES: Duration = Duration::from_millis(250);

/// A host large enough that neither CPU nor memory bounds a drain of one repository.
const LARGE_HOST: HostResources = HostResources {
    parallelism: 8,
    memory_available: None,
};

/// A stand-in service thread listening at one worktree's address.
struct StandIn {
    /// Raised to stop the accept loop.
    stop: Arc<AtomicBool>,
    /// The accept loop and the lines it read.
    thread: JoinHandle<Vec<String>>,
}

impl StandIn {
    /// Stop the loop and answer the lines it read.
    fn finish(self) -> Vec<String> {
        self.stop.store(true, Ordering::SeqCst);
        let until: Instant = Instant::now() + SERVICE_THREAD_BOUND;
        while !self.thread.is_finished() && Instant::now() < until {
            std::thread::sleep(THREAD_POLL_PAUSE);
        }
        assert!(
            self.thread.is_finished(),
            "the stand-in service did not end within its bound"
        );
        return self.thread.join().expect("the service thread");
    }
}

/// What one wake does in the stand-in service.
struct StandInBehaviour {
    /// Claim a pending relink record of the worktree when a wake arrives.
    claims_relink: bool,
    /// Claim a pending prewarm record of the worktree when a wake arrives.
    claims_look: bool,
}

/// Start a stand-in service that greets and reads one wake line per connection,
/// claims what its behaviour asks for,
/// and closes the connection after it claimed.
fn start_service(
    runtime: &Path,
    common: &Path,
    work: &Path,
    behaviour: StandInBehaviour,
) -> StandIn {
    let instance: String = instance_of(common);
    let address: crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind =
        socket_address_of(runtime, instance.as_str());
    let listener: UnixListener = bind_the_address(&address);
    listener.set_nonblocking(true).expect("non-blocking");
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let flag: Arc<AtomicBool> = Arc::clone(&stop);
    let work_dir: PathBuf = work.to_path_buf();
    let thread: JoinHandle<Vec<String>> = std::thread::spawn(move || {
        let mut heard: Vec<String> = Vec::new();
        while !flag.load(Ordering::SeqCst) {
            let Ok((stream, _)) = listener.accept() else {
                std::thread::sleep(Duration::from_millis(5));
                continue;
            };
            stream.set_nonblocking(false).expect("blocking");
            let mut greeting: String = encode_service(&ServiceMessage::Welcome {
                version: PROTOCOL_VERSION,
                release: Some(String::from(RELEASE)),
            });
            greeting.push('\n');
            let _sent = std::io::Write::write_all(&mut &stream, greeting.as_bytes());
            let mut raw: String = String::new();
            let _read =
                std::io::BufRead::read_line(&mut std::io::BufReader::new(&stream), &mut raw);
            let line: String = raw.trim_end().to_string();
            if !line.is_empty() {
                if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(line.as_str())
                    && parsed
                        .get("gitDir")
                        .and_then(serde_json::Value::as_str)
                        .is_some()
                {
                    if behaviour.claims_relink {
                        let _claimed = claim_next_of(
                            work_dir.as_path(),
                            &ClaimTime::read(),
                            &[WorkKind::Relink],
                        );
                    }
                    if behaviour.claims_look {
                        let _claimed = claim_next_of(
                            work_dir.as_path(),
                            &ClaimTime::read(),
                            &[WorkKind::Prewarm],
                        );
                    }
                }
                heard.push(line);
            }
        }
        return heard;
    });
    return StandIn {
        stop,
        thread,
    };
}

/// The common directory and the destination and the source of one fixture.
struct LookScene {
    /// The fixture root which is removed at the end.
    root: PathBuf,
    /// The repository's common Git directory.
    common: PathBuf,
    /// The new worktree.
    destination: PathBuf,
    /// The source checkout.
    source: PathBuf,
    /// The queue work directory.
    work: PathBuf,
}

/// Make one fixture with a common directory and a destination and a source.
fn scene(name: &str) -> LookScene {
    let root: PathBuf = fixture(name);
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("destination");
    let source: PathBuf = root.join("source");
    for directory in [&common, &destination, &source] {
        std::fs::create_dir_all(directory.as_path()).expect("a fixture directory");
    }
    let work: PathBuf = work_directory(common.as_path());
    return LookScene {
        root,
        common,
        destination,
        source,
        work,
    };
}

/// The one pending look record in the queue when one is there.
fn pending_look_id(work: &Path) -> Option<String> {
    let pending: PathBuf = state_directory(work, PENDING);
    let mut names: Vec<String> = std::fs::read_dir(pending)
        .ok()?
        .flatten()
        .map(|entry| {
            return entry.file_name().to_string_lossy().into_owned();
        })
        .filter(|name| return name.starts_with("prewarm-"))
        .collect();
    names.sort();
    return names.first().cloned();
}

/// Whether a record of `prefix` stands in `state`.
fn record_in(
    work: &Path,
    state: &str,
    prefix: &str,
) -> bool {
    let Ok(listing) = std::fs::read_dir(state_directory(work, state)) else {
        return false;
    };
    return listing.flatten().any(|entry| {
        return entry.file_name().to_string_lossy().starts_with(prefix);
    });
}

/// A relink record pending for the worktree.
fn relink_item(
    common: &Path,
    destination: &Path,
) -> WorkItem {
    return WorkItem {
        kind: WorkKind::Relink,
        repository: destination.to_path_buf(),
        git_dir: common.to_path_buf(),
        branch_ref: String::from("refs/monochromatic/relink"),
        oid: String::from("7777777777777777777777777777777777777777"),
        parent: String::new(),
        created: String::from("2026-12-29T00:00:00.000Z"),
        tries: 0,
        transport: false,
    };
}

/// The environment of these controls.
fn environment(
    root: &Path,
    bin: &Path,
) -> RepairEnvironment {
    return RepairEnvironment {
        search_path: Some(bin.as_os_str().to_os_string()),
        quiet_window: A_START_NO_CONTROL_REACHES,
        connected_window: Duration::from_millis(150_000),
        ceiling: A_START_NO_CONTROL_REACHES,
        notice_after: NO_NOTICE_INSIDE_A_CONTROL,
        start_ceiling: A_START_NO_CONTROL_REACHES,
        notice_write_ceiling: A_NOTICE_WRITE_NO_CONTROL_REACHES,
        workers: 2,
        cargo_build_environment_is_set: false,
        start_directory: Ok(root.to_path_buf()),
    };
}

/// An ask for the repository's common directory that answers the fixture's path.
fn common_directory(path: &Path) -> CommonDirectoryAskedAtMostOnce {
    let directory: PathBuf = path.to_path_buf();
    return CommonDirectoryAskedAtMostOnce::of(Box::new(move || {
        let directory: PathBuf = directory.clone();
        return Box::pin(async move {
            return Ok(directory);
        });
    }));
}

/// The manifest directories one hand-over names.
fn manifests(directory: &Path) -> Vec<PathBuf> {
    return vec![directory.to_path_buf()];
}

/// Hand one look over with the real program's part and answer its outcome.
fn hand_over(
    scene: &LookScene,
    bin: &Path,
    directories: &[PathBuf],
) -> WhatTheCargoLookCameTo {
    let ask: CommonDirectoryAskedAtMostOnce = common_directory(scene.common.as_path());
    let env: RepairEnvironment = environment(scene.root.as_path(), bin);
    let manifest_directories: Option<Result<&[PathBuf], String>> = Some(Ok(directories));
    let request: RepairRequest<'_> = RepairRequest {
        manifest_directories,
        common_directory: &ask,
        git_program: Path::new("/usr/bin/git"),
        source: scene.source.as_path(),
        destination: scene.destination.as_path(),
        switch: RepairSwitch::default(),
        environment: &env,
        exclusive_write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
        encoded_name_of_a_path: crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
    };
    let steps: StepTimesMeasured = StepTimesMeasured::default();
    let program: Arc<dyn TheProgramsOwnPartOfARepair> = the_repair_served_by_this_program();
    let outcome: WhatTheCargoLookCameTo = run_on_runtime(async {
        return program
            .hand_the_cargo_look_over(&request, directories, &steps)
            .await;
    })
    .expect("the runtime starts");
    return outcome;
}

/// Hand the look over and require a held answer whose printed line names the record.
fn require_held(
    outcome: WhatTheCargoLookCameTo,
    scene: &LookScene,
    work: &Path,
) -> String {
    let printed: String = match outcome {
        WhatTheCargoLookCameTo::Held(finding) => {
            render(scene.destination.as_path(), &[finding], false)
        }
        WhatTheCargoLookCameTo::NotHeld {
            reason,
            ..
        } => panic!(
            "the look record {} was not handed over to the commit service: {reason}",
            pending_look_id(work).unwrap_or_else(|| String::from("(no pending look)"))
        ),
    };
    let id: String = pending_look_id(work).expect("the look record stays pending");
    assert!(
        printed.contains("Cargo handed the look"),
        "the printed line says the look was handed over: {printed}"
    );
    assert!(
        printed.contains(id.as_str()),
        "the printed line names the record {id}: {printed}"
    );
    return id;
}

/// A service that cannot take a claim skips each kind and leaves its record.
struct Counting {
    /// How many prewarm records the handler ran.
    prewarms: AtomicUsize,
    /// How many relink records the handler ran.
    relinks: AtomicUsize,
}

impl WorkHandlers for Counting {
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

/// Drain one slow lane of `common` with the counting handler.
fn drain_lane(
    common: &Path,
    handler: &Counting,
    kinds: &'static [WorkKind],
) {
    run_on_runtime(drain_the_slow_work_of_kinds_awaiting(
        common,
        handler,
        HOUSEKEEPING_OF_ONE_ROUND,
        CLAIM_LEASE,
        TheHostOfABatch::Stated(LARGE_HOST),
        kinds,
    ))
    .expect("the slow lane answers");
}

/// The runtime directory of this test's child process.
fn runtime_of_this_test() -> PathBuf {
    if let Some(set) = std::env::var_os(RUNTIME_DIRECTORY_SWITCH) {
        return PathBuf::from(set);
    }
    return a_short_runtime_directory();
}

/// Run one body in a child whose runtime-directory switch names a short folder.
fn in_a_child_with_runtime(
    name: &str,
    body: impl FnOnce(&Path),
) {
    let runtime: PathBuf = runtime_of_this_test();
    let environment: [(&str, &OsStr); 1] = [(RUNTIME_DIRECTORY_SWITCH, runtime.as_os_str())];
    run_the_body_with_an_environment_of_its_own(
        module_path!(),
        name,
        environment.as_slice(),
        &[],
        || {
            body(runtime.as_path());
        },
    );
}

/// What:
///  A live service that claims the relink of the same worktree makes the hand-over hold the record.
/// Why:
///   The prewarm record cannot be claimed
///  while a relink record of its worktree is pending,
///  claimed or recovering,
///  so a hand-over that waits for a claim of the look record sees it as taken by nobody.
///  The held answer keeps the record pending and says handed over,
///  and the add makes no look of its own.
#[test]
fn cargo_look_held_while_a_live_service_claims_the_relink() {
    in_a_child_with_runtime(
        "cargo_look_held_while_a_live_service_claims_the_relink",
        |runtime| {
            let scene: LookScene = scene("cargo-look-held-behind-relink");
            let relink: WorkItem = relink_item(scene.common.as_path(), scene.destination.as_path());
            enqueue(scene.work.as_path(), &relink).expect("the relink record is written");
            let service: StandIn = start_service(
                runtime,
                scene.common.as_path(),
                scene.work.as_path(),
                StandInBehaviour {
                    claims_relink: true,
                    claims_look: false,
                },
            );
            let directories: Vec<PathBuf> = manifests(scene.destination.as_path());
            let outcome: WhatTheCargoLookCameTo =
                hand_over(&scene, scene.root.as_path(), directories.as_slice());
            let id: String = require_held(outcome, &scene, scene.work.as_path());
            assert!(
                pending_look_id(scene.work.as_path()).as_deref() == Some(id.as_str()),
                "the look record stays pending for the service to claim after the relink"
            );
            assert!(
                record_in(scene.work.as_path(), CLAIMED, "relink-"),
                "the service holds the relink claim"
            );
            let _heard: Vec<String> = service.finish();
            remove(scene.root.as_path());
        },
    );
}

/// What:
///  Once the relink has ended,
///  whether it succeeded or failed,
///  the service takes the pending look record without another wake.
/// Why:
///  The look record waits only behind a relink record in pending,
///  claimed or recovering;
///  done and failed both let the prewarm lane claim it on its next look.
#[test]
fn cargo_look_runs_after_the_relink_ends_well_or_badly() {
    in_a_child_with_runtime(
        "cargo_look_runs_after_the_relink_ends_well_or_badly",
        |runtime| {
            for ending in [DONE, FAILED] {
                let scene: LookScene = scene(format!("cargo-look-after-relink-{ending}").as_str());
                let relink: WorkItem =
                    relink_item(scene.common.as_path(), scene.destination.as_path());
                let relink_id: String = relink.id();
                enqueue(scene.work.as_path(), &relink).expect("the relink record is written");
                let service: StandIn = start_service(
                    runtime,
                    scene.common.as_path(),
                    scene.work.as_path(),
                    StandInBehaviour {
                        claims_relink: true,
                        claims_look: false,
                    },
                );
                let directories: Vec<PathBuf> = manifests(scene.destination.as_path());
                let outcome: WhatTheCargoLookCameTo =
                    hand_over(&scene, scene.root.as_path(), directories.as_slice());
                let id: String = require_held(outcome, &scene, scene.work.as_path());
                let claimed: PathBuf = find_claim(scene.work.as_path(), relink_id.as_str())
                    .expect("the relink claim the service holds");
                std::fs::rename(
                    claimed.as_path(),
                    state_directory(scene.work.as_path(), ending).join(relink_id.as_str()),
                )
                .expect("the relink ends in its state");
                let counting: Counting = Counting {
                    prewarms: AtomicUsize::new(0),
                    relinks: AtomicUsize::new(0),
                };
                drain_lane(scene.common.as_path(), &counting, PREWARM_KINDS);
                assert_eq!(
                    counting.prewarms.load(Ordering::SeqCst),
                    1,
                    "the service runs the look once the relink ended in {ending}"
                );
                assert!(
                    record_in(scene.work.as_path(), DONE, id.as_str()),
                    "the look record settles done after the relink ended in {ending}"
                );
                let _heard: Vec<String> = service.finish();
                remove(scene.root.as_path());
            }
        },
    );
}

/// What:
///  A service that ends while the relink runs leaves the look record the relink record's fate.
/// Why:
///  Both records stay in the queue for the next service
///  which recovers the relink and then runs the look;
///  the add's line already named the look record,
///  so nothing of it is lost without a word.
#[test]
fn cargo_look_record_stays_queued_when_the_service_ends_during_the_relink() {
    in_a_child_with_runtime(
        "cargo_look_record_stays_queued_when_the_service_ends_during_the_relink",
        |runtime| {
            let scene: LookScene = scene("cargo-look-service-ends-during-relink");
            let relink: WorkItem = relink_item(scene.common.as_path(), scene.destination.as_path());
            enqueue(scene.work.as_path(), &relink).expect("the relink record is written");
            let service: StandIn = start_service(
                runtime,
                scene.common.as_path(),
                scene.work.as_path(),
                StandInBehaviour {
                    claims_relink: true,
                    claims_look: false,
                },
            );
            let directories: Vec<PathBuf> = manifests(scene.destination.as_path());
            let outcome: WhatTheCargoLookCameTo =
                hand_over(&scene, scene.root.as_path(), directories.as_slice());
            let id: String = require_held(outcome, &scene, scene.work.as_path());
            let _heard: Vec<String> = service.finish();
            assert!(
                pending_look_id(scene.work.as_path()).as_deref() == Some(id.as_str()),
                "the look record stays pending when the service ends"
            );
            assert!(
                record_in(scene.work.as_path(), CLAIMED, "relink-"),
                "the relink record stays claimed beside the look record"
            );
            let now: ClaimTime = ClaimTime::read().advanced(CLAIM_LEASE + Duration::from_secs(1));
            let moved: usize = requeue_expired(scene.work.as_path(), &now, CLAIM_LEASE, 5);
            assert_eq!(moved, 1, "the next service recovers the relink record");
            let counting: Counting = Counting {
                prewarms: AtomicUsize::new(0),
                relinks: AtomicUsize::new(0),
            };
            drain_lane(scene.common.as_path(), &counting, RELINK_KINDS);
            assert_eq!(
                counting.relinks.load(Ordering::SeqCst),
                1,
                "the next service runs the relink first"
            );
            drain_lane(scene.common.as_path(), &counting, PREWARM_KINDS);
            assert_eq!(
                counting.prewarms.load(Ordering::SeqCst),
                1,
                "the next service runs the look after the relink"
            );
            assert!(
                record_in(scene.work.as_path(), DONE, id.as_str()),
                "the look record settles done with the relink record"
            );
            remove(scene.root.as_path());
        },
    );
}

/// What:
///  A relink record claimed by a service that has ended,
///  or no service at all,
///  leaves the look to the add,
///  and taking the record back leaves no second look.
/// Why:
///  The rule is about a live service's claim;
///  with none,
///  the add makes the look itself before it answers,
///  as it always did,
///  and the queue holds no record for a service to look at again.
#[test]
fn cargo_look_without_a_live_relink_claim_is_left_to_the_add() {
    in_a_child_with_runtime(
        "cargo_look_without_a_live_relink_claim_is_left_to_the_add",
        |runtime| {
            let scene: LookScene = scene("cargo-look-dead-relink-claim");
            let relink: WorkItem = relink_item(scene.common.as_path(), scene.destination.as_path());
            enqueue(scene.work.as_path(), &relink).expect("the relink record is written");
            let claimed: crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::Claimed =
                claim_next_of(
                    scene.work.as_path(),
                    &ClaimTime::read(),
                    &[WorkKind::Relink],
                )
                .expect("the claim")
                .expect("the relink record");
            assert!(claimed.name.starts_with("relink-"));
            let directories: Vec<PathBuf> = manifests(scene.destination.as_path());
            let outcome: WhatTheCargoLookCameTo =
                hand_over(&scene, scene.root.as_path(), directories.as_slice());
            let queued = match outcome {
                WhatTheCargoLookCameTo::NotHeld {
                    reason,
                    queued,
                } => {
                    assert!(
                        reason.contains("did not claim") || reason.contains("no commit service"),
                        "the hand-over says no live service took the look: {reason}"
                    );
                    queued
                }
                WhatTheCargoLookCameTo::Held(_finding) => panic!(
                    "the look was not handed over while its relink claim has no live service"
                ),
            };
            let queued = queued.expect("the add takes back the record after its own look");
            run_on_runtime(queued.take_back(Some(String::from("the add looked"))))
                .expect("the record is given back");
            assert!(
                pending_look_id(scene.work.as_path()).is_none(),
                "no pending look record is left for a service to look twice"
            );
            let counting: Counting = Counting {
                prewarms: AtomicUsize::new(0),
                relinks: AtomicUsize::new(0),
            };
            drain_lane(scene.common.as_path(), &counting, PREWARM_KINDS);
            assert_eq!(
                counting.prewarms.load(Ordering::SeqCst),
                0,
                "the service finds no look record to run a second time"
            );
            remove(scene.root.as_path());
        },
    );
}

/// What:
///  A worktree with no relink behaves as before:
///  a service that claims the look is its work,
///  and one that does not leaves the look to the add.
/// Why:
///  The change concerns a look waiting behind a claimed relink only;
///  the other path still waits for the look record's own claim.
#[test]
fn cargo_look_without_a_relink_is_handed_over_as_before() {
    in_a_child_with_runtime(
        "cargo_look_without_a_relink_is_handed_over_as_before",
        |runtime| {
            let scene: LookScene = scene("cargo-look-no-relink");
            let service: StandIn = start_service(
                runtime,
                scene.common.as_path(),
                scene.work.as_path(),
                StandInBehaviour {
                    claims_relink: false,
                    claims_look: true,
                },
            );
            let directories: Vec<PathBuf> = manifests(scene.destination.as_path());
            let outcome: WhatTheCargoLookCameTo =
                hand_over(&scene, scene.root.as_path(), directories.as_slice());
            let _id: String = match outcome {
                WhatTheCargoLookCameTo::Held(finding) => {
                    let printed: String = render(scene.destination.as_path(), &[finding], false);
                    assert!(printed.contains("Cargo handed the look"), "{printed}");
                    String::from("held")
                }
                WhatTheCargoLookCameTo::NotHeld {
                    reason,
                    ..
                } => panic!("a service claimed the look record, yet the hand-over said: {reason}"),
            };
            assert!(
                record_in(scene.work.as_path(), CLAIMED, "prewarm-"),
                "the service holds the look record's claim"
            );
            let _heard: Vec<String> = service.finish();
            remove(scene.root.as_path());
        },
    );
}

/// What:
///  The full repair with a live relink claim hands the look over without making the look,
///  so it makes only the one Cargo probe question before it answers.
/// Why:
///  A relink in front of the look is the state measured on 2026-12-29;
///  the add must not spend a second `cargo metadata` start on those workspaces,
///  and its printed line must say handed over and name the record.
#[test]
fn cargo_look_full_repair_hands_over_without_making_the_look_itself() {
    in_a_child_with_runtime(
        "cargo_look_full_repair_hands_over_without_making_the_look_itself",
        |runtime| {
            let scene: LookScene = scene("cargo-look-full-repair");
            let bin: PathBuf = scene.root.join("bin");
            std::fs::create_dir_all(bin.as_path()).expect("the fixture bin");
            let pkg_a: PathBuf = scene.destination.join("pkg-a");
            let pkg_b: PathBuf = scene.destination.join("pkg-b");
            for (destination, name) in [(&pkg_a, "a"), (&pkg_b, "b")] {
                std::fs::create_dir_all(destination.as_path()).expect("a manifest directory");
                std::fs::write(
                    destination.join("Cargo.toml"),
                    format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n"),
                )
                .expect("the manifest");
                let counterpart: PathBuf = scene.source.join(format!("pkg-{name}"));
                std::fs::create_dir_all(counterpart.as_path())
                    .expect("the source manifest directory");
                std::fs::write(
                    counterpart.join("Cargo.toml"),
                    format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\n"),
                )
                .expect("the source manifest");
            }
            std::fs::create_dir_all(scene.destination.join(".cargo").as_path())
                .expect("the Cargo configuration folder");
            let outside: PathBuf = scene.root.join("outside-build");
            std::fs::create_dir_all(outside.as_path()).expect("the outside build directory");
            std::fs::write(
                scene.destination.join(".cargo/config.toml"),
                format!("[build]\nbuild-dir = {:?}\n", outside.display().to_string()),
            )
            .expect("the Cargo configuration");
            std::fs::write(
                scene.destination.join("pnpm-lock.yaml"),
                b"lockfileVersion: '9.0'\n",
            )
            .expect("the lockfile");
            std::fs::create_dir_all(scene.destination.join("node_modules/dep").as_path())
                .expect("node_modules");
            std::fs::write(
                scene.destination.join("node_modules/dep/index.js"),
                b"module.exports = 1;\n",
            )
            .expect("the dependency");
            executable(bin.join("pnpm").as_path(), b"#!/bin/sh\nexit 0\n");
            let calls: PathBuf = scene.root.join("cargo-calls");
            let outside_text: String = outside.display().to_string();
            executable(
                bin.join("cargo").as_path(),
                format!(
                    "#!/bin/sh\nprintf '%s | %s\\n' \"$*\" \"$(pwd -P)\" >> '{}'\ncase \"$1\" in\n  metadata)\n    here=$(pwd -P)\n    printf '{{\"packages\":[{{\"name\":\"tiny\"}}],\"workspace_root\":\"%s\",\"build_directory\":\"{outside}\",\"target_directory\":\"%s/target\"}}\\n' \"$here\" \"$here\"\n    ;;\nesac\nexit 0\n",
                    calls.display(),
                    outside = outside_text,
                )
                .as_bytes(),
            );
            let service: StandIn = start_service(
                runtime,
                scene.common.as_path(),
                scene.work.as_path(),
                StandInBehaviour {
                    claims_relink: true,
                    claims_look: false,
                },
            );
            let ask: CommonDirectoryAskedAtMostOnce = common_directory(scene.common.as_path());
            let env: RepairEnvironment = environment(scene.root.as_path(), bin.as_path());
            let directories: Vec<PathBuf> = vec![pkg_a.clone(), pkg_b.clone()];
            let request: RepairRequest<'_> = RepairRequest {
                manifest_directories: Some(Ok(directories.as_slice())),
                common_directory: &ask,
                git_program: Path::new("/usr/bin/git"),
                source: scene.source.as_path(),
                destination: scene.destination.as_path(),
                switch: RepairSwitch::default(),
                environment: &env,
                exclusive_write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
                encoded_name_of_a_path: crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
            };
            let program: Arc<dyn TheProgramsOwnPartOfARepair> = the_repair_served_by_this_program();
            let mut said: Vec<u8> = Vec::new();
            let _did = repair_copied_folder(&request, &mut said, &program);
            let printed: String = String::from_utf8_lossy(said.as_slice()).into_owned();
            let id: String = pending_look_id(scene.work.as_path())
                .expect("the look record stays pending while the relink is claimed");
            assert!(
                printed.contains("Cargo handed the look"),
                "the add says the look was handed over: {printed}"
            );
            assert!(
                printed.contains(id.as_str()),
                "the add's line names the record {id}: {printed}"
            );
            let recorded: String = std::fs::read_to_string(calls.as_path()).unwrap_or_default();
            let metadata_calls: usize = recorded
                .lines()
                .filter(|line| return line.starts_with("metadata "))
                .count();
            assert_eq!(
                metadata_calls, 1,
                "the add makes only the probe question before it answers and no look of its own: {recorded}"
            );
            assert!(
                record_in(scene.work.as_path(), CLAIMED, "relink-"),
                "the live service holds the relink claim while the look waits"
            );
            let _heard: Vec<String> = service.finish();
            remove(scene.root.as_path());
        },
    );
}
