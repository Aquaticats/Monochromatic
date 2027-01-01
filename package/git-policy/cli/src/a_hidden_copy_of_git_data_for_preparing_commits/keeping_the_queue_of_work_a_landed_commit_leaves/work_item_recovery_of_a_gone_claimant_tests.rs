//! Controls of the recovery of a push or a landed sweep whose claimant is gone:
//! it is taken back before its lease only when the process and its push are proven gone,
//! never while its push runs,
//! and anything that cannot be judged keeps the lease.

use super::*;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::claim_expiry_and_temporary_names::next_claim_expiry;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    CLAIMED,
    PENDING,
    RECOVERING,
    parse_claim_name,
    state_directory,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::{
    CopyOwner,
    copy_owner_of_process,
    current_copy_owner,
};
use crate::waits_logs_names_and_checksums_used_everywhere::who_claimed_a_queued_push_and_whether_it_still_runs::claimant_record_and_its_push_programs::{
    CLAIMANTS,
    TAG_LENGTH,
    push_program_starting,
};
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use std::process::{
    Child,
    Command,
};

const LEASE: Duration = Duration::from_secs(120);

const TRIES: u32 = 5;

/// A queue holding one claimed push,
/// with the record folder of its claimant.
struct ClaimedPush {
    work: PathBuf,
    record: PathBuf,
    taken: ClaimTime,
}

fn claimed_push(name: &str) -> ClaimedPush {
    let work: PathBuf = fixture(name).join("work");
    enqueue(
        work.as_path(),
        &WorkItem {
            kind: WorkKind::Push,
            repository: PathBuf::from("/repo"),
            git_dir: PathBuf::from("/repo/.git"),
            branch_ref: String::from("refs/heads/main"),
            oid: "a".repeat(40),
            parent: String::new(),
            created: String::from("2026-12-24T00:00:00.000Z"),
            tries: 0,
            transport: false,
        },
    )
    .expect("enqueue");
    let taken: ClaimTime = ClaimTime::read();
    let claim = claim_next(work.as_path(), &taken)
        .expect("claim")
        .expect("the push");
    let (generation, _stamp) = parse_claim_name(claim.name.as_str()).expect("a claim's name");
    let record: PathBuf = work.join(CLAIMANTS).join(&generation[..TAG_LENGTH]);
    return ClaimedPush {
        work,
        record,
        taken,
    };
}

/// A process to judge,
/// ended when the test says.
fn a_process() -> (Child, CopyOwner) {
    let mut command: Command = Command::new("sleep");
    command.arg("60");
    let child: Child = spawn_owned(&mut command).expect("a process");
    let owner: CopyOwner = copy_owner_of_process(child.id()).expect("its name");
    return (child, owner);
}

fn end(mut child: Child) {
    child.kill().expect("kill");
    let _status = wait_within(child, LEASE).expect("the killed process is reaped");
}

/// The name of a process that has ended.
fn an_ended_process() -> CopyOwner {
    let (child, owner) = a_process();
    end(child);
    return owner;
}

fn name_the_claimant(
    record: &Path,
    owner: &CopyOwner,
) {
    std::fs::write(record.join("process"), owner.token()).expect("the claimant's name");
}

/// A queue holding one claimed landed sweep,
/// its record folder and its tries as claimed.
struct ClaimedSweep {
    work: PathBuf,
    record: PathBuf,
    name: String,
    id: String,
    item: WorkItem,
    taken: ClaimTime,
}

fn claimed_landed_sweep(
    name: &str,
    tries: u32,
) -> ClaimedSweep {
    let work: PathBuf = fixture(name).join("work");
    enqueue(
        work.as_path(),
        &WorkItem {
            kind: WorkKind::LandedSweep,
            repository: PathBuf::from("/repo"),
            git_dir: PathBuf::from("/repo/.git"),
            branch_ref: String::from("refs/heads/main"),
            oid: "b".repeat(40),
            parent: String::new(),
            created: String::from("2026-12-24T00:00:00.000Z"),
            tries,
            transport: false,
        },
    )
    .expect("enqueue");
    let taken: ClaimTime = ClaimTime::read();
    let claim = claim_next(work.as_path(), &taken)
        .expect("claim")
        .expect("the sweep");
    let (generation, _stamp) = parse_claim_name(claim.name.as_str()).expect("a claim's name");
    let record: PathBuf = work.join(CLAIMANTS).join(&generation[..TAG_LENGTH]);
    return ClaimedSweep {
        work,
        record,
        name: claim.name,
        id: claim.id,
        item: claim.item,
        taken,
    };
}

fn move_to_recovering(sweep: &ClaimedSweep) {
    let recovering: PathBuf = state_directory(sweep.work.as_path(), RECOVERING);
    std::fs::create_dir_all(recovering.as_path()).expect("the recovering folder");
    std::fs::rename(
        state_directory(sweep.work.as_path(), CLAIMED).join(sweep.name.as_str()),
        recovering.join(sweep.name.as_str()),
    )
    .expect("the claim moved to recovering");
}

fn name_a_dead_claimant(record: &Path) {
    std::fs::create_dir_all(record).expect("the record folder");
    name_the_claimant(record, &an_ended_process());
}

fn start_landed_sweeps(
    sweep: &ClaimedSweep,
    now: &ClaimTime,
) -> usize {
    let prefix: String = format!("{}-", WorkKind::LandedSweep.name());
    return requeue_claims_matching_at_start(sweep.work.as_path(), now, TRIES, prefix.as_str());
}

fn assert_claim_stays(
    sweep: &ClaimedSweep,
    state: &str,
) {
    let held: PathBuf = state_directory(sweep.work.as_path(), state).join(sweep.name.as_str());
    assert!(held.exists(), "the claim stays in {state}");
    assert!(
        !state_directory(sweep.work.as_path(), PENDING)
            .join(sweep.id.as_str())
            .exists()
    );
    let text: String = std::fs::read_to_string(held.as_path()).expect("the claim record");
    let item: WorkItem = WorkItem::decode(text.as_str()).expect("the record decodes");
    assert_eq!(item.tries, sweep.item.tries, "the tries are as they were");
}

fn assert_taken_at_once(
    sweep: &ClaimedSweep,
    state: &str,
) {
    assert_eq!(start_landed_sweeps(sweep, &sweep.taken), 1);
    let pending: PathBuf = state_directory(sweep.work.as_path(), PENDING).join(sweep.id.as_str());
    assert!(pending.exists(), "the sweep is pending");
    assert!(
        !state_directory(sweep.work.as_path(), state)
            .join(sweep.name.as_str())
            .exists()
    );
    let text: String = std::fs::read_to_string(pending.as_path()).expect("the record");
    let item: WorkItem = WorkItem::decode(text.as_str()).expect("the record decodes");
    assert_eq!(item.tries, sweep.item.tries + 1);
}

fn moved_at_once(push: &ClaimedPush) -> usize {
    return requeue_expired(push.work.as_path(), &push.taken, LEASE, TRIES);
}

#[test]
fn the_claimant_of_a_push_is_written_down_and_a_running_one_keeps_it() {
    let push: ClaimedPush = claimed_push("claimant-runs");
    assert_eq!(
        std::fs::read_to_string(push.record.join("process")).expect("the record"),
        current_copy_owner().expect("this process").token()
    );
    assert_eq!(moved_at_once(&push), 0);
    assert!(
        next_claim_expiry(push.work.as_path(), &push.taken, LEASE)
            .is_some_and(|left| return left > Duration::ZERO)
    );
}

#[test]
fn a_gone_claimants_push_is_taken_back_without_waiting_for_its_lease() {
    let push: ClaimedPush = claimed_push("claimant-gone");
    name_the_claimant(push.record.as_path(), &an_ended_process());
    assert_eq!(
        next_claim_expiry(push.work.as_path(), &push.taken, LEASE),
        Some(Duration::ZERO)
    );
    assert_eq!(moved_at_once(&push), 1);
}

#[test]
fn a_gone_claimants_push_that_still_runs_keeps_the_claim_for_its_lease_and_no_longer() {
    let push: ClaimedPush = claimed_push("claimant-push-runs");
    let (program, owner) = a_process();
    name_the_claimant(push.record.as_path(), &an_ended_process());
    std::fs::write(push.record.join("push-0"), owner.token()).expect("the program's record");
    let within: ClaimTime = push.taken.advanced(LEASE / 2);
    assert_eq!(
        requeue_expired(push.work.as_path(), &within, LEASE, TRIES),
        0
    );
    // It is looked at again after a pause, not after a lease.
    assert_eq!(
        next_claim_expiry(push.work.as_path(), &push.taken, LEASE),
        Some(Duration::ZERO)
    );
    // One that hangs is not waited for: the next service pushes the commit itself.
    let after: ClaimTime = push.taken.advanced(LEASE * 2);
    assert_eq!(
        requeue_expired(push.work.as_path(), &after, LEASE, TRIES),
        1
    );
    end(program);
}

#[test]
fn a_program_that_had_no_number_yet_keeps_the_lease() {
    let push: ClaimedPush = claimed_push("claimant-starting");
    name_the_claimant(push.record.as_path(), &an_ended_process());
    std::fs::write(push.record.join("push-0"), "starting").expect("the program's record");
    assert_eq!(moved_at_once(&push), 0);
}

#[test]
fn a_claimant_of_another_namespace_keeps_the_lease() {
    let push: ClaimedPush = claimed_push("claimant-elsewhere");
    let mut owner: CopyOwner = an_ended_process();
    owner.pid_namespace = Some(String::from("pid:[1]"));
    name_the_claimant(push.record.as_path(), &owner);
    assert_eq!(moved_at_once(&push), 0);
    let after: ClaimTime = push.taken.advanced(LEASE * 2);
    assert_eq!(
        requeue_expired(push.work.as_path(), &after, LEASE, TRIES),
        1
    );
}

#[test]
fn a_claimant_whose_record_cannot_be_read_keeps_the_lease() {
    let push: ClaimedPush = claimed_push("claimant-unread");
    std::fs::remove_file(push.record.join("process")).expect("no record");
    assert_eq!(moved_at_once(&push), 0);
}

#[test]
fn the_record_of_a_program_is_there_while_it_runs_and_gone_after() {
    let push: ClaimedPush = claimed_push("claimant-program");
    let records = || {
        return std::fs::read_dir(push.record.as_path())
            .expect("the folder")
            .flatten()
            .filter(|entry| return entry.file_name().to_string_lossy().starts_with("push-"))
            .map(|entry| return std::fs::read_to_string(entry.path()).expect("its text"))
            .collect::<Vec<String>>();
    };
    let program = push_program_starting();
    assert_eq!(records(), vec![String::from("starting")]);
    let (child, owner) = a_process();
    program.started(child.id());
    assert_eq!(records(), vec![owner.token()]);
    end(child);
    drop(program);
    assert_eq!(records(), Vec::<String>::new());
}

#[test]
fn the_record_of_a_gone_claimant_that_no_claim_names_is_removed() {
    let push: ClaimedPush = claimed_push("claimant-forgotten");
    name_the_claimant(push.record.as_path(), &an_ended_process());
    assert_eq!(moved_at_once(&push), 1);
    assert!(!push.record.exists());
}

#[test]
fn a_start_requeue_beside_a_live_holder_leaves_a_claimed_landed_sweep_and_its_tries() {
    let sweep: ClaimedSweep = claimed_landed_sweep("sweep-live-claimed", 2);
    assert_eq!(
        std::fs::read_to_string(sweep.record.join("process")).expect("the record"),
        current_copy_owner().expect("this process").token()
    );
    assert_eq!(start_landed_sweeps(&sweep, &sweep.taken), 0);
    assert_claim_stays(&sweep, CLAIMED);
}

#[test]
fn a_start_requeue_after_a_killed_holder_takes_a_claimed_landed_sweep_at_once() {
    let sweep: ClaimedSweep = claimed_landed_sweep("sweep-killed-claimed", 2);
    name_a_dead_claimant(sweep.record.as_path());
    assert_taken_at_once(&sweep, CLAIMED);
}

#[test]
fn a_start_requeue_beside_a_live_holder_leaves_a_recovering_landed_sweep_and_its_tries() {
    let sweep: ClaimedSweep = claimed_landed_sweep("sweep-live-recovering", 2);
    move_to_recovering(&sweep);
    assert_eq!(
        std::fs::read_to_string(sweep.record.join("process")).expect("the record"),
        current_copy_owner().expect("this process").token()
    );
    assert_eq!(start_landed_sweeps(&sweep, &sweep.taken), 0);
    assert_claim_stays(&sweep, RECOVERING);
}

#[test]
fn a_start_requeue_after_a_killed_holder_takes_a_recovering_landed_sweep_at_once() {
    let sweep: ClaimedSweep = claimed_landed_sweep("sweep-killed-recovering", 2);
    move_to_recovering(&sweep);
    name_a_dead_claimant(sweep.record.as_path());
    assert_taken_at_once(&sweep, RECOVERING);
}

#[test]
fn a_start_requeue_waits_for_the_lease_of_a_landed_sweep_whose_holder_cannot_be_judged() {
    let sweep: ClaimedSweep = claimed_landed_sweep("sweep-unjudged-claimed", 2);
    std::fs::create_dir_all(sweep.record.as_path()).expect("the record folder");
    std::fs::write(sweep.record.join("process"), "not a process name").expect("the unread record");
    assert_eq!(start_landed_sweeps(&sweep, &sweep.taken), 0);
    assert_claim_stays(&sweep, CLAIMED);
    let after: ClaimTime = sweep.taken.advanced(LEASE * 2);
    assert_eq!(start_landed_sweeps(&sweep, &after), 1);
}
