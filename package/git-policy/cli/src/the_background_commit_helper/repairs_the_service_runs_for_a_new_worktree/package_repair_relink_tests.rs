//! Controls of the relink record:
//! what it carries,
//! what it refuses,
//! and what a hand-over leaves behind when no service can be reached.

use super::{
    NotTaken,
    Reach,
    WrittenRecord,
    hand_over_for_a_merge_with,
    hand_over_install_with,
    hand_over_with,
};
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::Route;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::{
    claim_next_of,
    find_claim,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::{
    Enqueued,
    enqueue,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    Claimed,
    WorkItem,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_settling::settle;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    DONE,
    PENDING,
    state_directory,
};
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_hand_over::handed_over;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_relink_here::RelinkTool;
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_record::{
    RELINK_REFERENCE,
    RelinkEntry,
    RelinkProof,
    SearchPathOfTheAdd,
    decode,
    encode,
};
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_work_item::{
    item_of,
    object_name_of,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::{
    Finding,
    Outcome,
    Tool,
    render,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::TakingBackTheRecord;
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::ServiceHost;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use std::cell::RefCell;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    Instant,
};

/// Give a record back from a control outside the runtime,
/// waiting for the runtime to stop its renewal and settle the claim.
fn give_the_record_back(queued: Box<dyn TakingBackTheRecord>) {
    run_on_runtime(queued.take_back(None)).expect("the runtime starts to give the record back");
}

/// One worktree that needs both tools,
/// so the payload holds more than one name.
fn entry(root: &Path) -> RelinkEntry {
    return RelinkEntry {
        root: root.to_path_buf(),
        search_path: SearchPathOfTheAdd::NotRecorded,
        tools: vec![RelinkTool::Pnpm, RelinkTool::Toolchain],
        proof: RelinkProof::LinkedWorktree,
        same_allowance_as: None,
    };
}

/// A route finder that names no service,
/// as a session with no unit for this repository does.
fn no_service(
    _git: &Path,
    _git_dir: &Path,
) -> Option<Route> {
    return None;
}

/// A starter that starts nothing.
fn nothing_to_set_up(
    _host: &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::ServiceHost
) -> Result<(), crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure>{
    return Ok(());
}

/// The reach of a control:
/// a route finder that finds nothing and a starter that starts nothing,
/// so no service and no session bus is reached.
fn no_reach() -> Reach<'static> {
    return Reach {
        router: &no_service,
        starter: &nothing_to_set_up,
        start_wait: std::time::Duration::from_millis(200),
    };
}

/// What:
///  A worktree that needs both tools round-trips through the payload,
/// with the order the report has always named them in,
/// and with each of the three answers the add's search path can be.
/// Why:
///   The record is the only thing the service reads,
/// so what it carries must survive being written and read back;
/// the three answers are three spellings of one field,
/// and a writer that lost one would have the service search its own path for an add that held none,
/// or search the person's for a record written before this release.
#[test]
fn both_tools_round_trip_through_the_payload() {
    use std::ffi::OsString;
    let answers: [SearchPathOfTheAdd; 3] = [
        SearchPathOfTheAdd::NotRecorded,
        SearchPathOfTheAdd::Unset,
        SearchPathOfTheAdd::Set(OsString::from("bin:/usr/bin:/bin")),
    ];
    let checkout =
        crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId::decode(
            "131074:1763750400:1:2",
        )
        .expect("the checkout identity");
    let repository =
        crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_identity::ObjectId::decode(
            "131074:1763750401:1:3",
        )
        .expect("the repository identity");
    let proofs: [RelinkProof; 2] = [
        RelinkProof::LinkedWorktree,
        RelinkProof::MainCheckout {
            checkout,
            repository,
        },
    ];
    for proof in proofs {
        for search_path in answers.clone() {
            let written: RelinkEntry = RelinkEntry {
                root: PathBuf::from("/w/topic"),
                search_path: search_path.clone(),
                tools: vec![RelinkTool::Pnpm, RelinkTool::Toolchain],
                proof,
                same_allowance_as: None,
            };
            let text: String = encode(&written).expect("the payload");
            assert_eq!(
                decode(text.as_str()).expect("the entry"),
                written,
                "{text} did not come back as it went"
            );
        }
    }
    let installed: RelinkEntry = decode("{\"root\":\"/w\",\"tools\":[\"pnpm\"]}")
        .expect("a record written by the installed release decodes");
    assert_eq!(installed.proof, RelinkProof::LinkedWorktree);
}

/// What:
///  A payload of no tool,
/// of a tool this release does not know,
/// or of text that is not the object,
/// is refused.
/// Why:
///   A record a person or another release wrote must be reported rather than acted on,
/// and a record of no tool would make the service start nothing.
#[test]
fn a_payload_that_names_no_known_tool_is_refused() {
    for text in [
        "{\"root\":\"/w\",\"tools\":[]}",
        "{\"root\":\"/w\",\"tools\":[\"npm\"]}",
        "{\"root\":\"/w\",\"tools\":[7]}",
        "{\"tools\":[\"pnpm\"]}",
        "{\"root\":\"/w\"}",
        "{\"root\":\"/w\",\"tools\":[\"pnpm\"],\"proof\":\"somewhere\"}",
        "{\"root\":\"/w\",\"tools\":[\"pnpm\"],\"proof\":7}",
        "{\"root\":\"/w\",\"tools\":[\"pnpm\"],\"proof\":\"main-checkout\"}",
        "{\"root\":\"/w\",\"tools\":[\"pnpm\"],\"proof\":\"main-checkout\",\"checkoutIdentity\":\"broken\",\"repositoryIdentity\":\"1:2:3:4\"}",
        "[]",
        "{}",
        "not json",
    ] {
        let refused: Result<RelinkEntry, String> = decode(text);
        assert!(refused.is_err(), "{text} was accepted as {refused:?}");
    }
    assert!(
        encode(&RelinkEntry {
            root: PathBuf::from("/w"),
            search_path: SearchPathOfTheAdd::NotRecorded,
            tools: Vec::new(),
            proof: RelinkProof::LinkedWorktree,
            same_allowance_as: None,
        })
        .is_err(),
        "a relink of no tool is no work"
    );
}

/// What:
///  Two worktrees of the same commit are told apart by their object names.
/// Why:
///   A record's id is its idempotency key,
/// so a shared object name would drop the second worktree's relink as already known,
/// and a work item's object name must be forty hexadecimal digits to be acted on.
#[test]
fn two_worktrees_get_their_own_object_name() {
    let moment: &str = "2026-11-11T00:00:00.000Z";
    let first: String = object_name_of(
        Path::new("/var/mnt/encrypted/repository/Monochromatic/.claude/worktrees/one"),
        moment,
    );
    let second: String = object_name_of(
        Path::new("/var/mnt/encrypted/repository/Monochromatic/.claude/worktrees/two"),
        moment,
    );
    let later: String = object_name_of(
        Path::new("/var/mnt/encrypted/repository/Monochromatic/.claude/worktrees/one"),
        "2026-11-11T00:00:00.001Z",
    );
    assert_ne!(first, later, "two hand-overs of one path are two records");
    assert_eq!(first.len(), 40, "{first}");
    assert!(
        first.as_bytes().iter().all(u8::is_ascii_hexdigit),
        "{first}"
    );
    assert_ne!(first, second);
}

/// What:
///  The record names the worktree it relinks,
/// the common directory whose service drains it,
/// and the tools the add decided on.
/// Why:
///   `is_acceptable` refuses a record whose Git directory is not the one it was read from,
/// and the service finds the work to do from these fields alone.
#[test]
fn the_record_names_the_worktree_the_common_directory_and_the_tools() {
    let root: PathBuf = fixture("relink-item");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    let written: RelinkEntry = entry(destination.as_path());
    let item: WorkItem = item_of(
        common.as_path(),
        destination.as_path(),
        &written,
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    )
    .expect("the record");
    assert_eq!(item.kind, WorkKind::Relink);
    assert_eq!(item.repository, destination);
    assert_eq!(item.git_dir, common);
    assert_eq!(item.branch_ref, RELINK_REFERENCE);
    assert_eq!(
        item.oid,
        object_name_of(destination.as_path(), item.created.as_str())
    );
    assert_eq!(decode(item.parent.as_str()).expect("the entry"), written);
    remove(root.as_path());
}

/// The names of the records queued in a work directory,
/// sorted,
/// so a control can say what a hand-over left there.
fn pending_names(pending: &Path) -> Vec<String> {
    let Ok(listing) = std::fs::read_dir(pending) else {
        return Vec::new();
    };
    let mut names: Vec<String> = listing
        .flatten()
        .map(|item| return item.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    return names;
}

/// What:
///  Wait,
/// bounded,
///  for the clock to show another millisecond.
/// Why:
///   A record's object name carries the moment the add asked for the relink,
/// so a control that stands for two adds at one path needs two moments,
/// and a clock that does not move would make the control prove nothing.
fn after_the_clock_moves(moment: &str) {
    let deadline: Instant = Instant::now() + Duration::from_secs(30);
    while now_iso() == moment {
        assert!(
            Instant::now() < deadline,
            "the clock did not move past {moment}"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// What:
///  A worktree added again at a path whose earlier relink settled gets a record of its own.
/// Why:
///   A record's id is its idempotency key,
/// and the queue answers an id it already knows as known in every state.
/// An id made of the path alone would therefore answer the second add with the first add's settled record:
/// no pending relink would exist,
/// and the add would report a repair that can never arrive.
#[test]
fn a_second_worktree_at_a_settled_path_gets_its_own_record() {
    let root: PathBuf = fixture("relink-reused-path");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    let work: PathBuf = work_directory(common.as_path());
    let first: WorkItem = item_of(
        common.as_path(),
        destination.as_path(),
        &entry(destination.as_path()),
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    )
    .expect("the first record");
    assert_eq!(enqueue(work.as_path(), &first), Ok(Enqueued::Added));
    let claimed: Claimed = claim_next_of(work.as_path(), &ClaimTime::read(), &[WorkKind::Relink])
        .expect("the claim")
        .expect("a relink record to claim");
    settle(work.as_path(), &claimed, DONE).expect("the first relink settles");
    after_the_clock_moves(first.created.as_str());
    let second: WorkItem = item_of(
        common.as_path(),
        destination.as_path(),
        &entry(destination.as_path()),
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    )
    .expect("the second record");
    assert_ne!(
        first.created, second.created,
        "the two adds are two moments"
    );
    assert_ne!(
        first.id(),
        second.id(),
        "the second add is other work than the settled one"
    );
    assert_eq!(
        enqueue(work.as_path(), &second),
        Ok(Enqueued::Added),
        "a settled record answered the second add as known"
    );
    assert_eq!(
        pending_names(state_directory(work.as_path(), PENDING).as_path()),
        vec![second.id()],
        "the second add has no pending relink"
    );
    remove(root.as_path());
}

/// What:
///  A relink hand-over starts this worktree's service itself before it wakes it,
///  with no service manager and with no unit file written.
/// Why:
///   The record is written before the service is told and the start is the command's own
///  (`service_server_start_by_the_wrapper.rs`),
///  so a machine with no service manager relinks the new worktree instead of leaving the record for a service
///  that nothing ever starts.
///  What this control reads is that the hand-over asked for that start once and asked no manager.
#[test]
fn a_hand_over_starts_the_service_itself_when_nothing_listens() {
    let root: PathBuf = fixture("relink-starts");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    let runtime: PathBuf = root.join("runtime");
    std::fs::create_dir_all(runtime.as_path()).expect("a runtime directory of this control's own");
    let program: PathBuf = root.join("programs/monochromatic-git-policy-cli");
    std::fs::create_dir_all(program.parent().expect("the program's folder"))
        .expect("the program's folder");
    std::fs::write(program.as_path(), b"program").expect("the wrapper's own executable");
    let host: ServiceHost = ServiceHost {
        runtime_dir: runtime.clone(),
        state_dir: root.join("state"),
        service_binary: program.clone(),
        git: PathBuf::from("/usr/bin/git"),
        instance: String::from("9876543210fedcba9876543210fedcba"),
        git_dir: common.clone(),
        named_runtime_dir: Some(runtime.clone()),
        bus_address: None,
    };
    let route: Route = Route {
        address: Bind::Abstract(format!("relink-starts-{}", std::process::id())),
        host: Some(host),
    };
    let router = |_git: &Path, _directory: &Path| return Some(route.clone());
    let asked: RefCell<Vec<PathBuf>> = RefCell::new(Vec::new());
    let recording = |asked_host: &ServiceHost| -> Result<
        (),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure,
    > {
        asked.borrow_mut().push(asked_host.service_binary.clone());
        return Ok(());
    };
    let written: RelinkEntry = entry(destination.as_path());
    let _not_taken: NotTaken = hand_over_with(
        git_context().real_git.as_path(),
        common.as_path(),
        destination.as_path(),
        &written,
        &reach(&router, &recording),
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    )
    .expect_err("nothing listens at this address, so the wake says the relink is the add's own");
    assert_eq!(
        asked.borrow().clone(),
        vec![program],
        "the hand-over asks for this worktree's own start, once"
    );
    assert!(
        !runtime.join("systemd").exists(),
        "no unit file is written under the runtime directory"
    );
    remove(root.as_path());
}

/// What:
///  A hand-over a service answers leaves its record queued and the relinking is that service's work.
/// Why:
///   The add never waits for the relink,
/// so the line it prints promises a repair that only a queued record and a woken service can keep.
#[test]
fn a_hand_over_a_service_answers_keeps_its_record_queued() {
    let root: PathBuf = fixture("relink-taken-by-a-service");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    let address: String = format!("relink-hand-over-{}", std::process::id());
    let service: FixtureService = serve_this_release(address.as_str());
    let route: Route = Route {
        address: Bind::Abstract(address),
        host: None,
    };
    let router = |_git: &Path, _directory: &Path| return Some(route.clone());
    let written: RelinkEntry = entry(destination.as_path());
    hand_over_with(
        git_context().real_git.as_path(),
        common.as_path(),
        destination.as_path(),
        &written,
        &reach(&router, &nothing_to_set_up),
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    )
    .expect("a service took the record");
    let heard: Vec<String> = service.finish();
    let work: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_client_messages::encode_client(
        &crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ClientMessage::Work {
            git_dir: common.clone(),
            review_key: None,
            push_programs: Vec::new(),
        },
    );
    assert!(
        heard.contains(&work),
        "the service was woken for the repository's common directory: {heard:?}"
    );
    let queued: Vec<String> = pending_names(
        state_directory(work_directory(common.as_path()).as_path(), PENDING).as_path(),
    );
    assert_eq!(
        queued,
        Vec::<String>::new(),
        "the record the service claims leaves pending: {queued:?}"
    );
    let claimed: Vec<String> = pending_names(
        state_directory(work_directory(common.as_path()).as_path(), CLAIMED).as_path(),
    );
    assert_eq!(
        claimed.len(),
        1,
        "the service drains the record: {claimed:?}"
    );
    remove(root.as_path());
}

/// What:
///  A service that reads the wake line and never claims the record leaves the relink to the add,
///  which claims the record itself before running the tools.
/// Why:
///   The same fault for the person as a wake nothing read:
///  the add returned with links naming the source and a record no service will run.
#[test]
fn a_service_that_reads_the_wake_and_never_claims_leaves_the_relink_to_the_add() {
    let root: PathBuf = fixture("relink-service-never-claims");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    let address: String = format!("relink-never-claims-{}", std::process::id());
    let service: FixtureService = serve_this_release_without_claiming(address.as_str());
    let route: Route = Route {
        address: Bind::Abstract(address),
        host: None,
    };
    let router = |_git: &Path, _directory: &Path| return Some(route.clone());
    let written: RelinkEntry = entry(destination.as_path());
    let not_taken: NotTaken = hand_over_with(
        git_context().real_git.as_path(),
        common.as_path(),
        destination.as_path(),
        &written,
        &reach(&router, &nothing_to_set_up),
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    )
    .expect_err("a service that did not claim the record took nothing");
    let _heard: Vec<String> = service.finish();
    assert!(
        not_taken.reason.contains("did not claim"),
        "the reason says the service claimed nothing: {}",
        not_taken.reason
    );
    let work: PathBuf = work_directory(common.as_path());
    assert_eq!(
        pending_names(state_directory(work.as_path(), PENDING).as_path()),
        Vec::<String>::new(),
        "the add claims the record before it relinks"
    );
    assert_eq!(
        pending_names(state_directory(work.as_path(), CLAIMED).as_path()).len(),
        1,
        "the record is the add's claim"
    );
    give_the_record_back(not_taken.queued.expect("the claim the add holds"));
    assert_eq!(
        pending_names(state_directory(work.as_path(), CLAIMED).as_path()),
        Vec::<String>::new(),
        "the claim is settled when the add's run ends"
    );
    remove(root.as_path());
}

/// What:
///  A service that reads the wake and claims nothing is waited for a shorter bound than the greeting bound,
///  so an add whose service is busy with a long round does not spend two seconds before relinking the worktree itself.
/// Why:
///  The record is the add's own when the service does not claim it,
///  and the greeting bound is sized for starting a cold service,
///  not for a service that already answered and is busy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const began = performance.now(); const notTaken = handOverWith({ ..., reach: { ...reach, start_wait: ONE_SECOND } });
/// expect(performance.now() - began).toBeLessThan(HALF_A_SECOND);
/// ```
#[test]
fn a_service_that_reads_the_wake_and_never_claims_is_not_waited_for_the_whole_greeting_bound() {
    const ONE_SECOND_GREETING_BOUND: Duration = Duration::from_millis(1_000);
    const A_BOUND_UNDER_THE_ONE_SECOND_WAIT: Duration = Duration::from_millis(500);
    let root: PathBuf = fixture("relink-shorter-claim-wait");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    let address: String = format!("relink-shorter-claim-wait-{}", std::process::id());
    let service: FixtureService = serve_this_release_without_claiming(address.as_str());
    let route: Route = Route {
        address: Bind::Abstract(address),
        host: None,
    };
    let router = |_git: &Path, _directory: &Path| return Some(route.clone());
    let written: RelinkEntry = entry(destination.as_path());
    let mut long_reach: Reach<'_> = reach(&router, &nothing_to_set_up);
    long_reach.start_wait = ONE_SECOND_GREETING_BOUND;
    let began: Instant = Instant::now();
    let not_taken: NotTaken = hand_over_with(
        git_context().real_git.as_path(),
        common.as_path(),
        destination.as_path(),
        &written,
        &long_reach,
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    )
    .expect_err("a service that did not claim the record took nothing");
    let elapsed: Duration = began.elapsed();
    let _heard: Vec<String> = service.finish();
    assert!(
        not_taken.reason.contains("did not claim"),
        "the reason says the service claimed nothing: {}",
        not_taken.reason
    );
    assert!(
        elapsed < A_BOUND_UNDER_THE_ONE_SECOND_WAIT,
        "the claim wait took {elapsed:?}, as long as the greeting bound"
    );
    remove(root.as_path());
}

/// What:
///  A merge whose service reads the wake and stays busy keeps the record queued and answers with its record.
/// Why:
///   Issue 7050:
///   the merge reported the manual install while the record stayed queued for the service,
///   asking the person for a second install beside the service's;
///   a merge keeps the record pending for the service rather than claiming it for work the merge does not do.
#[test]
fn a_merge_whose_service_reads_the_wake_and_stays_busy_leaves_the_record_queued_for_the_service() {
    let root: PathBuf = fixture("relink-merge-service-busy");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    let address: String = format!("relink-merge-busy-{}", std::process::id());
    let service: FixtureService = serve_this_release_without_claiming(address.as_str());
    let route: Route = Route {
        address: Bind::Abstract(address),
        host: None,
    };
    let router = |_git: &Path, _directory: &Path| return Some(route.clone());
    let written: RelinkEntry = entry(destination.as_path());
    let held: WrittenRecord = hand_over_for_a_merge_with(
        git_context().real_git.as_path(),
        common.as_path(),
        destination.as_path(),
        &written,
        &reach(&router, &nothing_to_set_up),
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    )
    .expect("the service read the wake, so the record remains the service's to drain");
    let _heard: Vec<String> = service.finish();
    let work: PathBuf = work_directory(common.as_path());
    assert_eq!(
        pending_names(state_directory(work.as_path(), PENDING).as_path()),
        vec![held.id.clone()],
        "the merge leaves the record queued for the service"
    );
    assert!(
        pending_names(state_directory(work.as_path(), CLAIMED).as_path()).is_empty(),
        "the merge does not claim a record it will not run"
    );
    remove(root.as_path());
}

/// What:
///  A merge no service can take answers the manual failure and withdraws its record.
/// Why:
///   The manual command is reported only where no service can take the record,
///   and a record left queued would let a later service run a second install beside the person's.
#[test]
fn a_merge_that_reaches_no_service_withdraws_the_record_and_reports_not_taken() {
    let root: PathBuf = fixture("relink-merge-no-service");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    let written: RelinkEntry = entry(destination.as_path());
    let not_taken: NotTaken = hand_over_for_a_merge_with(
        git_context().real_git.as_path(),
        common.as_path(),
        destination.as_path(),
        &written,
        &no_reach(),
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    )
    .expect_err("a session with no service is reported for the manual command");
    assert!(
        not_taken
            .reason
            .contains("no commit service can be started"),
        "the reason says why no service can take the record: {}",
        not_taken.reason
    );
    let work: PathBuf = work_directory(common.as_path());
    assert!(
        pending_names(state_directory(work.as_path(), PENDING).as_path()).is_empty(),
        "nothing waits for a later service beside the manual install"
    );
    assert!(
        pending_names(state_directory(work.as_path(), CLAIMED).as_path()).is_empty(),
        "the merge withdraws the record it held"
    );
    remove(root.as_path());
}

/// What:
///  The detail the add words for a relink it handed over names the record it wrote,
///  and the queue whose states say what became of it.
/// Why:
///   The add does not wait for the relinking,
/// so a person who reads its line has nothing else until the service runs the record:
/// a line naming neither the record nor the queue leaves them unable to tell whether the relink has finished.
#[test]
fn a_handed_over_relinks_line_names_the_queue_and_the_record() {
    let destination: PathBuf = PathBuf::from("/w/topic");
    let common: PathBuf = PathBuf::from("/w/repository/.git");
    // The record the hand-over writes, as the queue files it: the id the producer builds, and the directory its states sit in.
    let held: WrittenRecord = WrittenRecord {
        work_dir: work_directory(common.as_path()),
        id: object_name_of(destination.as_path(), "2026-12-04T00:00:00.000Z"),
    };
    // The directory the record's four states live in.
    let queue: String = format!(
        "{}/{{pending,claimed,done,failed}}",
        held.work_dir.display()
    );
    let finding: Finding = handed_over(RelinkTool::Pnpm, 2_100, destination.as_path(), &held);
    let Outcome::Queued {
        detail,
        ..
    } = &finding.outcome
    else {
        panic!("a handed-over relink is the service's work: {finding:?}")
    };
    assert!(
        detail.contains(held.id.as_str()),
        "the line names no record, so nothing tells a person what became of it: {detail}"
    );
    assert!(
        detail.contains(queue.as_str()),
        "the line names no place the record's states are read: {detail}"
    );
    let printed: String = render(destination.as_path(), &[finding], false);
    assert!(
        printed.contains(held.id.as_str()) && printed.contains(queue.as_str()),
        "the line the person reads names neither the record nor the queue: {printed}"
    );
}

/// What:
///  The record the line of a handed-over relink names is the one the queue holds.
/// Why:
///   A line naming an id the queue never held sends a person looking for a record that is not there,
/// and the id must be the one the hand-over wrote rather than one spelled again where the line is built.
#[test]
fn the_record_the_handed_over_line_names_is_the_one_the_queue_holds() {
    let root: PathBuf = fixture("relink-line-names-the-queued-record");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    let address: String = format!("relink-line-names-the-queue-{}", std::process::id());
    let service: FixtureService = serve_this_release(address.as_str());
    let route: Route = Route {
        address: Bind::Abstract(address),
        host: None,
    };
    let router = |_git: &Path, _directory: &Path| return Some(route.clone());
    let written: RelinkEntry = entry(destination.as_path());
    let held: WrittenRecord = hand_over_with(
        git_context().real_git.as_path(),
        common.as_path(),
        destination.as_path(),
        &written,
        &reach(&router, &nothing_to_set_up),
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    )
    .expect("a service took the record");
    let _heard: Vec<String> = service.finish();
    let pending: PathBuf = state_directory(held.work_dir.as_path(), PENDING);
    let queued: Vec<String> = pending_names(pending.as_path());
    assert_eq!(
        queued,
        Vec::<String>::new(),
        "the queue's pending folder holds nothing of the record the service claimed: {queued:?}"
    );
    assert!(
        find_claim(held.work_dir.as_path(), held.id.as_str()).is_some(),
        "the queue holds this add's own record in claimed"
    );
    let finding: Finding = handed_over(RelinkTool::Pnpm, 2_100, destination.as_path(), &held);
    let Outcome::Queued {
        detail,
        ..
    } = &finding.outcome
    else {
        panic!("a handed-over relink is the service's work: {finding:?}")
    };
    assert!(
        detail.contains(held.id.as_str()),
        "the line names a record the queue does not hold: {detail}"
    );
    let queue: String = format!(
        "{}/{{pending,claimed,done,failed}}",
        held.work_dir.display()
    );
    assert!(
        detail.contains(queue.as_str()),
        "the line does not name the queue the record sits in: {detail}"
    );
    assert_eq!(finding.tool, Tool::Pnpm);
    remove(root.as_path());
}

/// What:
///  A hand-over whose record another party took still reports the failure,
///  so the add relinks the worktree itself,
///  and nothing is left queued.
/// Why:
///   The record is taken back only after the add's own run,
/// so a service that claims it meanwhile runs the same install beside that run,
/// which is right either way:
/// a record removed first would leave nothing for that service to recover a killed add's repair from.
#[test]
fn a_hand_over_whose_record_was_taken_elsewhere_leaves_the_add_its_own_run() {
    let root: PathBuf = fixture("relink-taken-elsewhere");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    let pending: PathBuf = state_directory(work_directory(common.as_path()).as_path(), PENDING);
    let route: Route = Route {
        address: Bind::Abstract(format!("relink-never-bound-{}", std::process::id())),
        host: Some(unreachable_host()),
    };
    let router = |_git: &Path, _directory: &Path| return Some(route.clone());
    // The claim a service makes: the record leaves `pending` while this hand-over is still waking nobody.
    let claimed_from: PathBuf = pending.clone();
    let claiming_pending =
        move |_host: &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::ServiceHost| {
            let work: PathBuf = claimed_from
                .parent()
                .expect("the work directory")
                .to_path_buf();
            let _service_claim: Claimed = claim_next_of(
                work.as_path(),
                &ClaimTime::read(),
                &[WorkKind::Relink],
            )
            .expect("the queue is readable")
            .expect("the service claims the record");
            return Ok(());
        };
    let written: RelinkEntry = entry(destination.as_path());
    let held: WrittenRecord = hand_over_with(
        git_context().real_git.as_path(),
        common.as_path(),
        destination.as_path(),
        &written,
        &reach(&router, &claiming_pending),
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    )
    .expect("the record belongs to the service that claimed it");
    assert!(!held.id.is_empty());
    assert_eq!(
        pending_names(pending.as_path()),
        Vec::<String>::new(),
        "nothing is left queued"
    );
    let claimed: Vec<String> = pending_names(
        state_directory(work_directory(common.as_path()).as_path(), CLAIMED).as_path(),
    );
    assert_eq!(
        claimed.len(),
        1,
        "the record the service claimed is still the service's"
    );
    remove(root.as_path());
}

/// What:
///  A record this command claimed is settled by the command when its run ends,
///  and a claim that cannot be settled stays claimed,
///  where its lease requeues it and a service runs it again.
/// Why:
///   A claim left behind is work repeated and never work lost,
/// so a directory that refuses the settle costs a second install and never the repair.
#[test]
fn a_record_that_cannot_be_taken_back_stays_queued() {
    let root: PathBuf = fixture("relink-record-stays");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    let claimed: PathBuf = state_directory(work_directory(common.as_path()).as_path(), CLAIMED);
    std::fs::create_dir_all(claimed.as_path()).expect("the claimed directory");
    let written: RelinkEntry = entry(destination.as_path());
    let not_taken: NotTaken = hand_over_with(
        git_context().real_git.as_path(),
        common.as_path(),
        destination.as_path(),
        &written,
        &no_reach(),
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    )
    .expect_err("a session with no service is reported");
    // A directory that refuses the settle, as one whose permissions somebody changed does.
    std::fs::set_permissions(claimed.as_path(), std::fs::Permissions::from_mode(0o500))
        .expect("a directory that refuses writes");
    give_the_record_back(not_taken.queued.expect("the claim the add holds"));
    std::fs::set_permissions(claimed.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the fixture is removable again");
    assert_eq!(
        pending_names(claimed.as_path()).len(),
        1,
        "the claim stays, so its lease requeues the record and a service relinks the worktree"
    );
    remove(root.as_path());
}

/// A reach of a control whose starter starts nothing but records what it saw.
fn reach<'a>(
    router: crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_hand_over::Router<'a>,
    starter: crate::extra_working_folders_for_one_project::the_trash_a_worktree_removal_sets_aside::worktree_trash_hand_over::Starter<'a>,
) -> Reach<'a> {
    return Reach {
        router,
        starter,
        start_wait: std::time::Duration::from_millis(400),
    };
}

/// A host nothing listens at,
/// so a route that names one still fails its start.
fn unreachable_host() -> crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::ServiceHost{
    return crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::ServiceHost {
        runtime_dir: PathBuf::from("/nonexistent-runtime"),
        state_dir: PathBuf::from("/nonexistent-state"),
        service_binary: PathBuf::from("/nonexistent-service"),
        git: PathBuf::from("/nonexistent-git"),
        instance: String::from("fixture-instance"),
        git_dir: PathBuf::new(),
        named_runtime_dir: None,
        bus_address: None,
    };
}

/// What a fixture service read:
/// every line,
/// in order.
struct FixtureService {
    /// Raised to end the accept loop.
    finished: std::sync::Arc<std::sync::atomic::AtomicBool>,
    /// The loop,
    /// answering the lines it read.
    thread: std::thread::JoinHandle<Vec<String>>,
}

impl FixtureService {
    /// Stop the loop and answer the lines it read.
    fn finish(self) -> Vec<String> {
        self.finished
            .store(true, std::sync::atomic::Ordering::SeqCst);
        return self.thread.join().expect("the service thread");
    }
}

fn serve_this_release(name: &str) -> FixtureService {
    return serve_this_release_claiming(name, true);
}

/// A service of this release that reads lines and claims no record it is told about.
fn serve_this_release_without_claiming(name: &str) -> FixtureService {
    return serve_this_release_claiming(name, false);
}

/// What:
///  Serve `name` as a service of this release on an abstract socket,
///  which greets and then reads one line per connection,
///  claiming the relink record the line names when `claims` is true.
/// Why:
///   The wake speaks the service's own protocol,
/// and a control must hear the line the wrapper sent without a real unit and a real service;
///  a service that takes the record claims it from `pending`,
///  and one that only reads the line leaves it there.
fn serve_this_release_claiming(
    name: &str,
    claims: bool,
) -> FixtureService {
    use std::io::BufRead;
    use std::os::linux::net::SocketAddrExt;
    let socket =
        std::os::unix::net::SocketAddr::from_abstract_name(name.as_bytes()).expect("a name");
    let listener: std::os::unix::net::UnixListener =
        std::os::unix::net::UnixListener::bind_addr(&socket).expect("bind");
    listener.set_nonblocking(true).expect("non-blocking");
    let finished: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let stop: std::sync::Arc<std::sync::atomic::AtomicBool> = std::sync::Arc::clone(&finished);
    let thread = std::thread::spawn(move || {
        let mut heard: Vec<String> = Vec::new();
        while !stop.load(std::sync::atomic::Ordering::SeqCst) {
            let Ok((stream, _)) = listener.accept() else {
                std::thread::sleep(std::time::Duration::from_millis(5));
                continue;
            };
            stream.set_nonblocking(false).expect("blocking");
            let mut greeting: String = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service(
                &crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ServiceMessage::Welcome {
                    version: crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::PROTOCOL_VERSION,
                    release: Some(String::from(crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::RELEASE)),
                },
            );
            greeting.push('\n');
            let _sent = std::io::Write::write_all(&mut &stream, greeting.as_bytes());
            let mut raw: String = String::new();
            let _read = std::io::BufReader::new(&stream).read_line(&mut raw);
            let line: String = raw.trim_end().to_string();
            if !line.is_empty() {
                if claims
                    && let Ok(parsed) = serde_json::from_str::<serde_json::Value>(line.as_str())
                    && let Some(git_dir) = parsed.get("gitDir").and_then(serde_json::Value::as_str)
                {
                    let work: PathBuf = work_directory(Path::new(git_dir));
                    let _claimed =
                        claim_next_of(work.as_path(), &ClaimTime::read(), &[WorkKind::Relink]);
                }
                heard.push(line);
            }
        }
        return heard;
    });
    return FixtureService {
        finished,
        thread,
    };
}

/// What:
///  A hand-over that finds no service takes its own record,
///  so the service cannot claim the work the add is about to do.
/// Why:
///   The add relinks the worktree itself when no service answered,
/// and a record left in `pending` is a record a live service claims within its own look,
/// so two installers would run in one `node_modules`.
/// The claim is the queue's own rename,
/// and the add settles it when its run ends.
#[test]
fn a_hand_over_with_no_service_leaves_its_record_queued() {
    let root: PathBuf = fixture("relink-no-service-record-stays");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    let written: RelinkEntry = entry(destination.as_path());
    let told: Result<WrittenRecord, NotTaken> = hand_over_with(
        git_context().real_git.as_path(),
        common.as_path(),
        destination.as_path(),
        &written,
        &no_reach(),
        &Ok(std::path::PathBuf::from(std::path::Path::new("/"))),
    );
    let not_taken: NotTaken = told.expect_err("a session with no service is reported");
    let work: PathBuf = work_directory(common.as_path());
    let pending: PathBuf = state_directory(work.as_path(), PENDING);
    assert_eq!(
        pending_names(pending.as_path()),
        Vec::<String>::new(),
        "nothing waits in pending for a service to claim"
    );
    let claimed: PathBuf = state_directory(work.as_path(), CLAIMED);
    assert_eq!(
        pending_names(claimed.as_path()).len(),
        1,
        "this command holds the record"
    );
    // The add's own run is what makes the claim superfluous; only then is it settled.
    give_the_record_back(
        not_taken
            .queued
            .expect("the claim the add settles after its own run"),
    );
    assert_eq!(
        pending_names(claimed.as_path()),
        Vec::<String>::new(),
        "the claim is given back when the run ends"
    );
    remove(root.as_path());
}

/// What:
///  A search path this process cannot spell back as one search path names no record.
/// Why:
///   A colon separates the entries of a search path and cannot be escaped in one,
/// so an entry of the add's own directory whose absolute name holds a colon names no search path a record can carry.
/// The add then relinks the worktree itself,
/// which costs it the time and leaves the links right;
/// a record that kept the relative text would hand the service an entry it reads from its own directory,
/// where the program the add resolved is not,
/// and the worktree would keep the copied links while the add reported a hand-over.
#[test]
fn a_search_path_that_cannot_be_written_names_no_record() {
    use std::ffi::OsString;
    let root: PathBuf = fixture("relink-search-path-a-colon:in-its-directory");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    let written: RelinkEntry = RelinkEntry {
        root: destination.clone(),
        search_path: SearchPathOfTheAdd::Set(OsString::from("bin")),
        tools: vec![RelinkTool::Pnpm],
        proof: RelinkProof::LinkedWorktree,
        same_allowance_as: None,
    };
    let start: Result<std::path::PathBuf, String> = Ok(root.clone());
    let recorded: Result<WorkItem, String> =
        item_of(common.as_path(), destination.as_path(), &written, &start);
    let Err(reason) = recorded else {
        panic!("a record carries a search path no entry of which could be written: {recorded:?}")
    };
    assert!(
        reason.contains("search path") && reason.contains("cannot be recorded"),
        "{reason}"
    );
    remove(root.as_path());
}

/// What:
///  A relative search path is recorded against the add's directory.
/// Why:
///   `PATH=bin` names the add's own `bin`,
/// and the service that runs the record is a resident process of another session,
/// started from another directory:
/// a record carrying the text `bin` makes the service search its own `bin`,
/// so the program the add resolved may never start and the worktree is left unrelinked.
/// The control compares the record with the directory it runs in,
/// which is the one the add's relative entry named,
/// so a record that named the worktree's own `bin` instead would fail it too.
#[test]
fn a_relative_search_path_is_recorded_against_the_adds_directory() {
    use std::ffi::OsString;
    let root: PathBuf = fixture("relink-relative-search-path");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    let written: RelinkEntry = RelinkEntry {
        root: destination.clone(),
        search_path: SearchPathOfTheAdd::Set(OsString::from("bin")),
        tools: vec![RelinkTool::Pnpm],
        proof: RelinkProof::LinkedWorktree,
        same_allowance_as: None,
    };
    let start: Result<std::path::PathBuf, String> = Ok(root.clone());
    let item: WorkItem =
        item_of(common.as_path(), destination.as_path(), &written, &start).expect("the record");
    let recorded: SearchPathOfTheAdd = decode(item.parent.as_str()).expect("the entry").search_path;
    let SearchPathOfTheAdd::Set(recorded_path) = recorded else {
        panic!("the record carries a search path: {recorded:?}")
    };
    let named: PathBuf = PathBuf::from(recorded_path);
    assert!(
        named.is_absolute(),
        "the record names a search path that means nothing outside the add's directory: {}",
        named.display()
    );
    assert_eq!(
        named,
        root.join("bin"),
        "the record names a directory other than the one the add resolved the entry in"
    );
    remove(root.as_path());
}

/// What:
///  A new worktree's install record carries the tool names the previous release's service reads,
///  and the source folder this release's service hands to chromapm.
/// Why:
///   A record written by this release is claimed by a service of either release while both run:
///   the previous release decodes it and runs its tools,
///   and this release treats its source folder as the install's one ask.
///  A record of no tool would be refused by the previous release before anything ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const held = handOverInstallWith({ destination, source, reach: noReach });
/// const written = decode(readPending(held));
/// assert(written.tools === ['pnpm', 'toolchain']);
/// assert(written.sameAllowanceAs === source);
/// assert(decode(written.parent) === written);
/// ```
#[test]
fn a_new_worktrees_install_record_carries_both_releases_tools_and_the_source() {
    let root: PathBuf = fixture("relink-install-record");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    let source: PathBuf = root.join("source-checkout");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    std::fs::create_dir_all(&source).expect("the source folder");
    let refused: Result<WrittenRecord, String> = hand_over_install_with(
        git_context().real_git.as_path(),
        common.as_path(),
        destination.as_path(),
        source.as_path(),
        SearchPathOfTheAdd::NotRecorded,
        &no_reach(),
        &Ok(PathBuf::from(Path::new("/"))),
    );
    assert!(
        refused.is_err(),
        "nothing listens on the injected reach: {refused:?}"
    );
    let pending_dir: PathBuf = state_directory(work_directory(common.as_path()).as_path(), PENDING);
    let queued: Vec<String> = pending_names(pending_dir.as_path());
    assert_eq!(queued.len(), 1, "the record stays pending: {queued:?}");
    let pending: PathBuf = pending_dir.join(queued[0].as_str());
    let text: String = std::fs::read_to_string(pending.as_path()).expect("the pending record");
    let item: WorkItem = WorkItem::decode(text.as_str()).expect("the queued item");
    let written: RelinkEntry = decode(item.parent.as_str()).expect("the queued entry");
    assert_eq!(
        written.tools,
        vec![RelinkTool::Pnpm, RelinkTool::Toolchain],
        "the previous release's service reads its two tools: {}",
        item.parent
    );
    assert_eq!(written.same_allowance_as.as_deref(), Some(source.as_path()));
    assert_eq!(written.root, destination);
    remove(root.as_path());
}

/// What:
///  A new worktree's install hand-over asks for its service's one start when nothing listens.
/// Why:
///   The record is written before the service is asked to exist,
///   so a machine with no service manager still gets the install through the service that drains it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asked = []; handOverInstallWith({ destination, source, reach: reachWith(recordingStarter) });
/// assert(asked === [serviceBinary]);
/// ```
#[test]
fn a_new_worktrees_install_starts_the_service_itself_when_nothing_listens() {
    let root: PathBuf = fixture("relink-install-starts");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    let source: PathBuf = root.join("source-checkout");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    std::fs::create_dir_all(&source).expect("the source folder");
    let runtime: PathBuf = root.join("runtime");
    std::fs::create_dir_all(runtime.as_path()).expect("a runtime directory of this control's own");
    let program: PathBuf = root.join("programs/monochromatic-git-policy-cli");
    std::fs::create_dir_all(program.parent().expect("the program's folder"))
        .expect("the program's folder");
    std::fs::write(program.as_path(), b"program").expect("the wrapper's own executable");
    let host: ServiceHost = ServiceHost {
        runtime_dir: runtime.clone(),
        state_dir: root.join("state"),
        service_binary: program.clone(),
        git: PathBuf::from("/usr/bin/git"),
        instance: String::from("1234567890fedcba9876543210fedcba"),
        git_dir: common.clone(),
        named_runtime_dir: Some(runtime.clone()),
        bus_address: None,
    };
    let route: Route = Route {
        address: Bind::Abstract(format!("relink-install-starts-{}", std::process::id())),
        host: Some(host),
    };
    let router = |_git: &Path, _directory: &Path| return Some(route.clone());
    let asked: RefCell<Vec<PathBuf>> = RefCell::new(Vec::new());
    let recording = |asked_host: &ServiceHost| -> Result<
        (),
        crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_messages_the_failures_a_person_can_meet::ClientFailure,
    > {
        asked.borrow_mut().push(asked_host.service_binary.clone());
        return Ok(());
    };
    let reason: Result<WrittenRecord, String> = hand_over_install_with(
        git_context().real_git.as_path(),
        common.as_path(),
        destination.as_path(),
        source.as_path(),
        SearchPathOfTheAdd::NotRecorded,
        &reach(&router, &recording),
        &Ok(PathBuf::from(Path::new("/"))),
    );
    assert!(
        reason.is_err(),
        "nothing listens at this address, so the wake fails: {reason:?}"
    );
    assert_eq!(
        asked.borrow().clone(),
        vec![program],
        "the install hand-over asks for this worktree's own start, once"
    );
    remove(root.as_path());
}
