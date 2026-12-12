//! Controls of the prewarm record:
//! what it carries,
//! what it refuses,
//! and what a hand-over leaves behind when no service can be reached.

use super::{
    PREWARM_REFERENCE,
    Reach,
    hand_over_with,
    item_of,
    object_name_of,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::service_route::Route;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    DONE,
    FAILED,
    PENDING,
    state_directory,
};
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_entry::{
    PrewarmEntry,
    decode,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_host_of_a_worktree::ServiceHost;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_binding::Bind;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::fixture_root_taking_any_name_of_unit_tests::in_a_fixture_root_taking_any_name;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use std::cell::RefCell;
use std::path::{
    Path,
    PathBuf,
};

/// One workspace whose build directory is to be filled,
/// with two members so the payload holds more than one name.
fn entry(
    root: &str,
    from: &str,
    to: &str,
) -> PrewarmEntry {
    return PrewarmEntry {
        root: PathBuf::from(root),
        from: Some(PathBuf::from(from)),
        to: PathBuf::from(to),
        members: vec![
            String::from("monochromatic-lint"),
            String::from("monochromatic-lint-closure"),
        ],
        staged_in: None,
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
///  Two worktrees of the same commit,
/// and two hand-overs of one worktree at different moments,
/// are told apart by their object names.
/// Why:
///   A record's id is its idempotency key,
/// so a shared object name would drop a second worktree's filling as already known,
/// and a worktree removed and added again at the same path must not be answered by the record the
///  earlier one settled.
/// A work item's object name must be forty hexadecimal digits to be acted on.
#[test]
fn two_worktrees_get_their_own_object_name() {
    let moment: &str = "2026-11-10T18:00:00.000Z";
    let later: &str = "2026-11-10T18:05:00.000Z";
    let one: &Path = Path::new("/var/mnt/encrypted/repository/Monochromatic/.claude/worktrees/one");
    let two: &Path = Path::new("/var/mnt/encrypted/repository/Monochromatic/.claude/worktrees/two");
    let first: String = object_name_of(one, moment);
    assert_eq!(first.len(), 40, "{first}");
    assert!(
        first.as_bytes().iter().all(u8::is_ascii_hexdigit),
        "{first}"
    );
    assert_ne!(
        first,
        object_name_of(two, moment),
        "two worktrees of one commit are told apart by their paths"
    );
    assert_ne!(
        first,
        object_name_of(one, later),
        "two hand-overs of one path are told apart by when they were asked for"
    );
}

/// What:
///  The record names the worktree it fills,
/// the common directory whose service drains it,
/// and the payload the add read.
/// Why:
///   `is_acceptable` refuses a record whose Git directory is not the one it was read from,
/// and the service finds the work to do from these fields alone.
#[test]
fn the_record_names_the_worktree_the_common_directory_and_the_payload() {
    let root: PathBuf = fixture("prewarm-item");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    let entries: Vec<PrewarmEntry> =
        vec![entry("/w/package/linter/rust", "/cache/old", "/cache/new")];
    let item: WorkItem =
        item_of(common.as_path(), destination.as_path(), entries.as_slice()).expect("the record");
    assert_eq!(item.kind, WorkKind::Prewarm);
    assert_eq!(item.repository, destination);
    assert_eq!(item.git_dir, common);
    assert_eq!(item.branch_ref, PREWARM_REFERENCE);
    assert_eq!(
        item.oid,
        object_name_of(destination.as_path(), item.created.as_str()),
        "the object name is the worktree's path and the moment the record was written"
    );
    assert_eq!(decode(item.parent.as_str()).expect("the entries"), entries);
    remove(root.as_path());
}

/// What:
///  A prewarm hand-over starts this worktree's service itself before it wakes it,
///  with no service manager and with no unit file written.
/// Why:
///   The record is written before the service is told and the start is the command's own
///  (`service_server_start_by_the_wrapper.rs`),
///  so a machine with no service manager fills the new worktree's state instead of leaving the record for a
///  service that nothing ever starts.
///  What this control reads is that the hand-over asked for that start once and asked no manager.
#[test]
fn a_hand_over_starts_the_service_itself_when_nothing_listens() {
    let root: PathBuf = fixture("prewarm-starts");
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
        address: Bind::Abstract(format!("prewarm-starts-{}", std::process::id())),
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
    let entries: Vec<PrewarmEntry> =
        vec![entry("/w/package/linter/rust", "/cache/old", "/cache/new")];
    let reach: Reach<'_> = Reach {
        router: &router,
        starter: &recording,
        start_wait: std::time::Duration::from_millis(200),
    };
    let _reason: String = hand_over_with(
        git_context().real_git.as_path(),
        common.as_path(),
        destination.as_path(),
        entries.as_slice(),
        &reach,
    )
    .expect_err("nothing listens at this address, so the wake says the record stays");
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
///  A queue whose parent is a regular file has no saved work.
/// Why:
///   A refusal to write used to print the same receipt as a failed wake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = tryQueueUnderFile(); assert(answer.kind === 'write');
/// ```
#[test]
fn a_failed_prewarm_write_has_no_receipt() {
    let root: PathBuf = fixture("prewarm-queue-not-a-folder");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir(&destination).expect("the worktree");
    std::fs::write(&common, b"keep").expect("the occupied name");
    let entries: [PrewarmEntry; 1] = [entry("/w/lib", "/cache/old", "/cache/new")];
    let result = super::write_and_wake(
        git_context().real_git.as_path(),
        common.as_path(),
        destination.as_path(),
        &entries,
        &no_reach(),
    );
    let Err(super::PrewarmProblem::NoReceipt(detail)) = result else {
        panic!("the queue path is not usable: {result:?}");
    };
    assert!(detail.contains("could not be written"), "{detail}");
    assert_eq!(std::fs::read(&common).expect("occupied name"), b"keep");
    assert!(!work_directory(common.as_path()).exists());
    remove(root.as_path());
}

/// What:
///  A hand-over that finds no service still leaves the record under the repository's common
/// directory,
/// and says so.
/// Why:
///   The record is the whole difference between a filling that happens later and one nobody knows
/// about,
/// and the add must never fail for it:
/// the worktree is correct without the filling.
#[test]
fn a_hand_over_with_no_service_leaves_the_record_and_says_why() {
    let root: PathBuf = fixture("prewarm-no-service");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    let entries: Vec<PrewarmEntry> =
        vec![entry("/w/package/linter/rust", "/cache/old", "/cache/new")];
    let told = super::write_and_wake(
        git_context().real_git.as_path(),
        common.as_path(),
        destination.as_path(),
        entries.as_slice(),
        &no_reach(),
    );
    let Err(super::PrewarmProblem::Wake(reason)) = told else {
        panic!("a session with a saved record and no service is reported: {told:?}");
    };
    assert!(
        reason.contains("no commit service can be started from this session"),
        "{reason}"
    );
    let queued: Vec<String> = records_in(work_directory(common.as_path()).as_path(), PENDING);
    assert_eq!(queued.len(), 1, "one record is queued: {queued:?}");
    assert!(
        queued[0].starts_with("prewarm-"),
        "the record is a prewarm's: {queued:?}"
    );
    let record: PathBuf =
        state_directory(work_directory(common.as_path()).as_path(), PENDING).join(&queued[0]);
    let text: String =
        std::fs::read_to_string(record.as_path()).expect("the record the hand-over wrote");
    let item: WorkItem = WorkItem::decode(text.as_str()).expect("the record is a work item");
    assert_eq!(item.kind, WorkKind::Prewarm);
    assert_eq!(decode(item.parent.as_str()).expect("the entries"), entries);
    remove(root.as_path());
}

/// What:
///  A hand-over of no workspace writes nothing and says nothing.
/// Why:
///   A worktree whose build directories need no filling must leave no record for the service to pick
/// up.
#[test]
fn a_hand_over_of_nothing_writes_no_record() {
    let root: PathBuf = fixture("prewarm-nothing");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir_all(&common).expect("the common directory");
    std::fs::create_dir_all(&destination).expect("the worktree");
    hand_over_with(
        git_context().real_git.as_path(),
        common.as_path(),
        destination.as_path(),
        &[],
        &no_reach(),
    )
    .expect("nothing to hand over never fails");
    assert!(
        !work_directory(common.as_path()).exists(),
        "no work directory is made for nothing"
    );
    remove(root.as_path());
}

/// What:
///  The common directory of a repository whose directory name is not UTF-8 is the directory Git named.
/// Why:
///   The answer was read as text,
///  so the path the record was keyed by held U+FFFD where the name held a byte,
/// and the record's own acceptability check refused every record of such a repository.
#[test]
fn the_common_directory_of_a_repository_whose_name_is_not_text_is_gits() {
    if !in_a_fixture_root_taking_any_name(
        "the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm::tests::the_common_directory_of_a_repository_whose_name_is_not_text_is_gits",
    ) {
        return;
    }
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    let root: PathBuf = fixture("prewarm-common-not-utf8");
    let repo: PathBuf = root.join(OsString::from_vec(b"rep\xefo".to_vec()));
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    let context = git_context();
    let named: PathBuf = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::the_git_facts_a_package_repair_is_given::common_directory_awaiting(
            &context,
            repo.as_path(),
        ),
    )
    .expect("the runtime builds")
    .expect("Git names the common directory");
    assert_eq!(
        named,
        std::fs::canonicalize(repo.join(".git")).expect("the common directory")
    );
    remove(root.as_path());
}

/// What:
///  The common directory of a repository whose directory name ends in a space is the directory Git named.
/// Why:
///   Every ASCII whitespace byte was taken from the answer,
///  so the space that belongs to the name went with the terminator,
/// and the record was written below a directory that is not the repository's,
///  where the repository's own service never reads it.
#[test]
fn the_common_directory_of_a_repository_whose_name_ends_in_a_space_is_gits() {
    let root: PathBuf = fixture("prewarm-common-trailing-space");
    let repo: PathBuf = root.join("repository");
    let administered: PathBuf = root.join("admin ");
    std::fs::create_dir(repo.as_path()).expect("repository directory");
    git(
        root.as_path(),
        &[
            "init",
            "--quiet",
            "--initial-branch=main",
            "--separate-git-dir",
            administered.to_str().expect("a UTF-8 fixture path"),
            repo.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    git(
        repo.as_path(),
        &["commit", "--quiet", "--allow-empty", "--message=initial"],
    );
    let linked: PathBuf = root.join("linked");
    git(
        repo.as_path(),
        &[
            "worktree",
            "add",
            "--quiet",
            "-b",
            "topic",
            linked.to_str().expect("a UTF-8 fixture path"),
        ],
    );
    let context = git_context();
    let named: PathBuf = monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(
        crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::the_git_facts_a_package_repair_is_given::common_directory_awaiting(
            &context,
            linked.as_path(),
        ),
    )
    .expect("the runtime builds")
    .expect("Git names the common directory");
    assert_eq!(
        named,
        std::fs::canonicalize(administered.as_path()).expect("the directory Git made")
    );
    remove(root.as_path());
}

/// What:
///  The names of the records a state directory holds,
/// in the order they sort,
/// so a control reads what the queue took without knowing an id.
/// Why:
///   A record's name is its id,
/// which the hand-over derives rather than states,
/// so a control asks the directory what is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const recordsIn = (work, state) => readdirSync(join(work, state)).sort();
/// ```
fn records_in(
    work: &Path,
    state: &str,
) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(state_directory(work, state))
        .map(|listing| {
            return listing
                .flatten()
                .filter_map(|entry| return entry.file_name().into_string().ok())
                .collect();
        })
        .unwrap_or_default();
    names.sort();
    return names;
}

/// What:
///  Wait,
/// bounded,
///  for the clock to show another millisecond.
/// Why:
///   A record's object name carries the moment the add asked for the work,
/// so a control that stands for two hand-overs of one path needs two moments;
/// a clock that did not move answers the second one as `Known`,
/// and the control would then prove nothing
/// (the suite run of 2026-11-11 failed this way).
fn after_the_clock_moves(moment: &str) {
    let deadline: std::time::Instant =
        std::time::Instant::now() + std::time::Duration::from_secs(30);
    while crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso() == moment {
        assert!(
            std::time::Instant::now() < deadline,
            "the clock did not move past {moment}"
        );
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

/// What:
///  A worktree removed from a path and added again there gets a filling of its own,
/// whether the record of the earlier worktree finished or failed.
/// Why:
///   A record's id is its idempotency key,
/// and the queue answers an id it already knows as known in every state.
/// With the worktree's path as the whole id,
/// the second worktree's filling would be dropped as already known,
/// and a filling that failed could never be asked for again:
/// the service settles a failure into `failed` and reads no record back.
#[test]
fn a_worktree_added_again_at_the_same_path_gets_its_own_filling() {
    for settled in [DONE, FAILED] {
        let root: PathBuf = fixture(format!("prewarm-added-again-{settled}").as_str());
        let common: PathBuf = root.join("common");
        let destination: PathBuf = root.join("topic");
        let entries: Vec<PrewarmEntry> =
            vec![entry("/w/package/linter/rust", "/cache/old", "/cache/new")];
        let work: PathBuf = work_directory(common.as_path());
        std::fs::create_dir_all(common.as_path()).expect("the common directory");
        std::fs::create_dir_all(destination.as_path()).expect("the first worktree");
        let _told: Result<(), String> = hand_over_with(
            git_context().real_git.as_path(),
            common.as_path(),
            destination.as_path(),
            entries.as_slice(),
            &no_reach(),
        );
        let first: Vec<String> = records_in(work.as_path(), PENDING);
        assert_eq!(
            first.len(),
            1,
            "the first worktree's record is queued: {first:?}"
        );
        let queued: String =
            std::fs::read_to_string(state_directory(work.as_path(), PENDING).join(&first[0]))
                .expect("the first record");
        let first_item: WorkItem =
            WorkItem::decode(queued.as_str()).expect("the first record is a work item");
        // The object name carries the moment the add asked, so the second hand-over needs a moment of its own: within
        //  one millisecond it would be answered as the first record's known id, and this control proved nothing.
        after_the_clock_moves(first_item.created.as_str());
        // The service runs the record and settles it into the state its verdict names.
        let settled_at: PathBuf = state_directory(work.as_path(), settled).join(&first[0]);
        std::fs::rename(
            state_directory(work.as_path(), PENDING).join(&first[0]),
            settled_at.as_path(),
        )
        .expect("the record is settled");
        // The worktree is removed, and another is added at the same path.
        remove(destination.as_path());
        std::fs::create_dir_all(destination.as_path())
            .expect("a worktree added again at the same path");
        let _told_again: Result<(), String> = hand_over_with(
            git_context().real_git.as_path(),
            common.as_path(),
            destination.as_path(),
            entries.as_slice(),
            &no_reach(),
        );
        let second: Vec<String> = records_in(work.as_path(), PENDING);
        assert_eq!(
            second.len(),
            1,
            "the worktree added again is queued for a filling of its own, though its predecessor settled into {settled}: {second:?}"
        );
        assert_ne!(
            second[0], first[0],
            "the second record is not the first one ({settled})"
        );
        let queued_again: String =
            std::fs::read_to_string(state_directory(work.as_path(), PENDING).join(&second[0]))
                .expect("the second record");
        let second_item: WorkItem =
            WorkItem::decode(queued_again.as_str()).expect("the second record is a work item");
        assert_ne!(
            second_item.created, first_item.created,
            "the two hand-overs are two moments ({settled})"
        );
        remove(root.as_path());
    }
}

/// What:
///  Every hand-over of one worktree path gets a record whose object name is its own,
///  however many of them the clock cannot tell apart.
/// Why:
///   The object name is the record's id and the queue's idempotency key,
/// and the queue answers an id it already knows as known in every state.
/// The moment a hand-over writes is a millisecond,
/// so two hand-overs of one path asked for inside one millisecond would otherwise share a name
/// and the second would be dropped:
/// its filling would never run,
/// and a filling that failed could not be asked for again.
/// The control writes `HAND_OVERS` records as fast as it can:
/// a record takes far less than a millisecond to write,
/// so one millisecond holding two of them is certain here,
/// and a name that is the moment alone repeats with them.
#[test]
fn every_hand_over_of_one_path_gets_an_object_name_of_its_own() {
    /// How many hand-overs one control writes;
    /// each takes far less than a millisecond,
    /// so this many cannot all fall in different milliseconds.
    const HAND_OVERS: usize = 1000;
    let root: PathBuf = fixture("prewarm-one-millisecond");
    let common: PathBuf = root.join("common");
    let destination: PathBuf = root.join("topic");
    std::fs::create_dir_all(common.as_path()).expect("the common directory");
    std::fs::create_dir_all(destination.as_path()).expect("the worktree");
    let entries: Vec<PrewarmEntry> =
        vec![entry("/w/package/linter/rust", "/cache/old", "/cache/new")];
    let mut names: Vec<String> = Vec::with_capacity(HAND_OVERS);
    for _ in 0..HAND_OVERS {
        let item: WorkItem = item_of(common.as_path(), destination.as_path(), entries.as_slice())
            .expect("the record");
        names.push(item.oid);
    }
    let mut distinct: Vec<String> = names.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(
        distinct.len(),
        names.len(),
        "each of the {} hand-overs of one path has an object name of its own",
        names.len()
    );
    remove(root.as_path());
}
