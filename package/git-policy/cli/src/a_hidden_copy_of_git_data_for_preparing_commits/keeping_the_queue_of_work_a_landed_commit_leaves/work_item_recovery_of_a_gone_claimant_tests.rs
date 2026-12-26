//! Controls of the recovery of a push whose claimant is gone:
//! it is taken back before its lease only when the process and its push are proven gone,
//! never while its push runs,
//! and anything that cannot be judged keeps the lease.

use super::*;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::claim_expiry_and_temporary_names::next_claim_expiry;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::parse_claim_name;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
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
    push: &ClaimedPush,
    owner: &CopyOwner,
) {
    std::fs::write(push.record.join("process"), owner.token()).expect("the claimant's name");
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
    name_the_claimant(&push, &an_ended_process());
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
    name_the_claimant(&push, &an_ended_process());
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
    name_the_claimant(&push, &an_ended_process());
    std::fs::write(push.record.join("push-0"), "starting").expect("the program's record");
    assert_eq!(moved_at_once(&push), 0);
}

#[test]
fn a_claimant_of_another_namespace_keeps_the_lease() {
    let push: ClaimedPush = claimed_push("claimant-elsewhere");
    let mut owner: CopyOwner = an_ended_process();
    owner.pid_namespace = Some(String::from("pid:[1]"));
    name_the_claimant(&push, &owner);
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
    name_the_claimant(&push, &an_ended_process());
    assert_eq!(moved_at_once(&push), 1);
    assert!(!push.record.exists());
}
