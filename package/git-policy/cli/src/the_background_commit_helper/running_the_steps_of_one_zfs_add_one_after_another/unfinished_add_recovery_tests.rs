//! What:
//!  Host controls of the scan that settles an unfinished ZFS add:
//!  the recovery line names the ending that happened,
//!  a path inside a slot resolves to that slot's real repository,
//!  and a command with no unfinished record changes nothing.
//! Why:
//!  The real clone,
//!  mount and pool are the guest arms' subject;
//!  these controls prove the words a person reads and the path discovery without opening a pool.

use super::super::unfinished_add_recovery_slots::{
    Meeting,
    a_typed_add_or_removal_names_this_slot,
    meetings_for,
    slot_inside,
};
use super::super::unfinished_add_attempts::{
    settle_the_unfinished_adds_no_command_waits_for,
    settle_the_unfinished_adds_with_nudge,
};
use super::super::unfinished_add_notices::what_a_command_elsewhere_says;
use super::super::unfinished_add_recovery_result::RecoveryEnd;
use super::super::unfinished_add_settling_one_slot::settle_one;
use super::recover_unfinished_adds_before_a_command;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::FolderIdentity;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::fixture_zfs_binding_record::{
    CLONE_DATASET,
    NONCE,
    common_directory_in,
    publish_under,
    record_naming,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::record_publication::{
    read_binding,
    write_binding,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::given_up_clone_records::{
    given_up_folder,
    given_up_key,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    home_folder,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::work_directory;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::claim_every_pending_record_for_controls::claim_all_of;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::claiming_a_batch_of_pending_records::pause_before_the_next_look;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_settling::settle;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::DONE;
use crate::the_background_commit_helper::landing_commits::housekeeping_of_one_round::LOOK_AGAIN_AFTER_DEFERRING;
use crate::converting_the_main_checkout::single_owner_claim::{
    ClaimOutcome,
    take_claim,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::claim_prefix;
use std::time::Instant;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_attempt_record::{
    Attempt,
    AttemptState,
    ask_to_give_way,
    read_attempt,
    what_the_records_say,
    write_attempt,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::a_control_states_that_a_clone_is_mounted;
use super::super::add_proof_kept_path::{
    KeptPathFact,
    publish_kept_path,
};
use super::super::add_proof_origin_tree_walk::entry_of_path;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_doctor_report::the_command_that_removes;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    fixture,
    remove,
};
use std::os::unix::fs::PermissionsExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// The one line each ending prints names the slot and which ending it was.
#[test]
fn each_ending_says_which_and_names_the_slot() {
    let finished: String = RecoveryEnd::FinishedTheExchange.line("topic");
    assert!(finished.contains("finished the exchange"), "{finished}");
    assert!(finished.contains("`topic`"), "{finished}");
    let rolled: String = RecoveryEnd::RolledBack.line("topic");
    assert!(rolled.contains("rolled back"), "{rolled}");
    assert!(rolled.contains("`topic`"), "{rolled}");
    assert!(rolled.contains("no worktree stands there"), "{rolled}");
}

/// How many records stand in the queue's pending,
/// claimed and recovering state directories.
fn standing_records(common: &Path) -> usize {
    let work: PathBuf = work_directory(common);
    let mut total: usize = 0;
    for state in ["pending", "claimed", "recovering"] {
        if let Ok(listing) = std::fs::read_dir(work.join(state)) {
            total += listing.count();
        }
    }
    return total;
}

/// A live slot claim leaves the one unfinished-add upkeep record pending for the drain to look at again
/// after its wait,
/// without running maintenance or writing another record.
/// It counts the looks,
/// the maintenance runs and the standing records over two look intervals.
#[test]
fn a_work_drain_leaves_one_unfinished_add_record_waiting_while_its_slot_claim_lives() {
    let (root, common, _slot) =
        a_repository_beside_an_add_that_cannot_finish("unfinished-add-waits-for-slot-claim");
    let _said: String = what_a_command_says(root.as_path(), true);
    let work: PathBuf = work_directory(common.as_path());
    let home: PathBuf = home_folder(common.as_path());
    let mut claim = match take_claim(home.as_path(), claim_prefix("topic").as_os_str()) {
        Ok(ClaimOutcome::Held(claim)) => claim,
        _ => panic!("the test takes the slot claim"),
    };
    let started: Instant = Instant::now();
    let deadline: Instant = started + LOOK_AGAIN_AFTER_DEFERRING * 2;
    let mut looks: usize = 0;
    let mut maintenance_runs: usize = 0;
    let mut most_standing: usize = 0;
    while Instant::now() < deadline {
        let claims = claim_all_of(work.as_path(), &[WorkKind::Maintenance])
            .expect("the look lists the queue");
        looks += 1;
        most_standing = most_standing.max(standing_records(common.as_path()));
        if claims.claimed.is_empty() {
            assert_eq!(
                claims.waiting_for_slot.len(),
                1,
                "one record waits for the live slot claim"
            );
            let left = deadline.saturating_duration_since(Instant::now());
            std::thread::sleep(left.min(LOOK_AGAIN_AFTER_DEFERRING));
            continue;
        }
        for item in &claims.claimed {
            maintenance_runs += 1;
            let _lines = settle_the_unfinished_adds_no_command_waits_for(
                common.as_path(),
                Path::new("/nonexistent-real-git"),
            );
            let _settled = settle(work.as_path(), item, DONE);
            if maintenance_runs > 20 {
                panic!(
                    "the live slot claim circled: {maintenance_runs} maintenance runs in {looks} looks and {most_standing} records standing"
                );
            }
        }
    }
    claim.release().expect("the test gives the slot claim back");
    assert_eq!(
        maintenance_runs, 0,
        "no maintenance while the slot claim lives"
    );
    assert!(
        looks >= 2,
        "the drain looked again after its wait: {looks} looks"
    );
    assert!(looks <= 4, "one look per wait at most: {looks} looks");
    assert_eq!(most_standing, 1, "one record stood throughout");
    assert_eq!(
        waiting_records(common.as_path()),
        1,
        "one record is written"
    );
    let after = claim_all_of(work.as_path(), &[WorkKind::Maintenance])
        .expect("the look lists the queue after release");
    assert_eq!(
        after.claimed.len(),
        1,
        "the pending record is claimed once the claim ends"
    );
    let _settled = settle(work.as_path(), &after.claimed[0], DONE);
    remove(root.as_path());
}

/// A look that meets a live slot claim queues one pending record for the owed try,
/// queues no second one when it meets the same claim again,
/// and the queue leaves that record pending while the claim lives.
#[test]
fn a_look_that_meets_a_live_slot_claim_queues_the_owed_try_again() {
    let (root, common, _slot) =
        a_repository_beside_an_add_that_cannot_finish("unfinished-add-look-queues-again");
    let home: PathBuf = home_folder(common.as_path());
    let work: PathBuf = work_directory(common.as_path());
    let mut claim = match take_claim(home.as_path(), claim_prefix("topic").as_os_str()) {
        Ok(ClaimOutcome::Held(claim)) => claim,
        _ => panic!("the test takes the slot claim"),
    };
    let mut nudges: Vec<String> = Vec::new();
    let _lines: Vec<String> = settle_the_unfinished_adds_with_nudge(
        common.as_path(),
        Path::new("/nonexistent-real-git"),
        &mut |clone: &str| {
            nudges.push(String::from(clone));
            return Ok(());
        },
    );
    assert!(nudges.is_empty(), "the live add is not nudged: {nudges:?}");
    assert_eq!(
        waiting_records(common.as_path()),
        1,
        "a skipped try queues one pending record"
    );
    let _again: Vec<String> = settle_the_unfinished_adds_with_nudge(
        common.as_path(),
        Path::new("/nonexistent-real-git"),
        &mut |clone: &str| {
            nudges.push(String::from(clone));
            return Ok(());
        },
    );
    assert_eq!(
        waiting_records(common.as_path()),
        1,
        "the same slot keeps one pending record"
    );
    let after =
        claim_all_of(work.as_path(), &[WorkKind::Maintenance]).expect("the look lists the queue");
    assert!(
        after.claimed.is_empty(),
        "the record waits while the claim lives"
    );
    assert_eq!(
        after.waiting_for_slot.len(),
        1,
        "one record waits for the live slot claim"
    );
    claim.release().expect("the test gives the slot claim back");
    remove(root.as_path());
}

/// A give-way word whose number was given again is no live ask,
/// while a fresh word of this process holds the record until it is withdrawn.
#[test]
fn a_waiting_record_rests_no_longer_than_it_has_waited() {
    let first = crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LOOK_AGAIN_AFTER;
    let bound = crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::WITHDRAW_CEILING;
    let mut waited: std::time::Duration = first;
    while waited < bound {
        assert_eq!(
            pause_before_the_next_look(waited),
            waited,
            "a record that waited {waited:?} rests as long again"
        );
        waited = waited.saturating_mul(2);
    }
    assert_eq!(
        pause_before_the_next_look(waited),
        bound,
        "a long wait rests at most the bound"
    );
    assert_eq!(
        pause_before_the_next_look(std::time::Duration::ZERO),
        first,
        "a new record is not looked at without a pause"
    );
}

#[test]
fn a_give_way_word_of_a_reused_number_does_not_hold_the_record() {
    let (root, common, _slot) =
        a_repository_beside_an_add_that_cannot_finish("unfinished-add-give-way-reused");
    let home: PathBuf = home_folder(common.as_path());
    let work: PathBuf = work_directory(common.as_path());
    let _said: String = what_a_command_says(root.as_path(), true);
    ask_to_give_way(home.as_path(), "topic").expect("the fresh word writes");
    let held = claim_all_of(work.as_path(), &[WorkKind::Maintenance])
        .expect("the look lists the queue with a fresh word");
    assert!(held.claimed.is_empty(), "the fresh word holds the record");
    assert_eq!(held.waiting_for_slot.len(), 1);
    let word: PathBuf = home.join("topic.give-way");
    std::fs::write(word.as_path(), format!("pid={}\n", std::process::id()))
        .expect("the old word is written");
    let old = std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    let file = std::fs::OpenOptions::new()
        .write(true)
        .open(word.as_path())
        .expect("the word opens");
    file.set_modified(old)
        .expect("the word is older than the process");
    drop(file);
    let after = claim_all_of(work.as_path(), &[WorkKind::Maintenance])
        .expect("the look lists the queue after the reused number");
    assert_eq!(
        after.claimed.len(),
        1,
        "a number given again does not hold the record"
    );
    assert!(after.waiting_for_slot.is_empty());
    remove(root.as_path());
}

/// What:
///  A running record whose process number now names a process that started after the record was written
///  does not keep the service's try from being made,
///  while a running record whose owner still runs keeps its try.
/// Why:
///  A process number is given again after its owner ended,
///  and a record of a dead try naming a stranger's number must not hold the try off for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantOldRecord(home, 'topic', 'running', process.pid, hourAgo);
/// settleTheUnfinishedAdds(common);
/// expect(nudges.length).toBeGreaterThan(0);
/// ```
#[test]
fn a_running_record_of_a_reused_process_number_does_not_stop_the_try() {
    let (root, common, _slot) =
        a_repository_beside_an_add_that_cannot_finish("unfinished-add-running-reused-number");
    let home: PathBuf = home_folder(common.as_path());
    let record: PathBuf = home.join("topic.attempt");
    // The record an earlier release wrote, with no birth line: `pid` names this process, which started
    // an hour after the record's write time, so the number was given again.
    std::fs::write(
        record.as_path(),
        format!(
            "nonce={NONCE}\nstate=running\npid={}\nseen=\nsaid=\ntries=0\n",
            std::process::id()
        ),
    )
    .expect("the old record writes");
    let old: std::time::SystemTime =
        std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    let file: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .open(record.as_path())
        .expect("the old record opens");
    file.set_modified(old)
        .expect("the record's write time is before this process started");
    drop(file);
    let mut nudges: Vec<String> = Vec::new();
    let lines: Vec<String> = settle_the_unfinished_adds_with_nudge(
        common.as_path(),
        Path::new("/nonexistent-real-git"),
        &mut |clone: &str| {
            nudges.push(String::from(clone));
            return Ok(());
        },
    );
    assert!(
        !nudges.is_empty(),
        "the reused number does not keep the try from running: {lines:?}"
    );
    let after: Attempt =
        read_attempt(home.as_path(), "topic", Some(NONCE)).expect("the try's record");
    assert_ne!(
        after.state,
        AttemptState::Running,
        "the try wrote its ending over the reused owner: {after:?}"
    );
    remove(root.as_path());
}

/// A running record written by this process,
/// whose birth identity still matches,
/// keeps its try.
#[test]
fn a_running_record_of_a_living_owner_keeps_its_try() {
    let (root, common, _slot) =
        a_repository_beside_an_add_that_cannot_finish("unfinished-add-running-live-owner");
    let home: PathBuf = home_folder(common.as_path());
    let running: Attempt = Attempt {
        state: AttemptState::Running,
        pid: std::process::id(),
        seen: String::new(),
        said: String::new(),
        tries: 0,
    };
    write_attempt(home.as_path(), "topic", NONCE, &running).expect("the live record writes");
    let mut nudges: Vec<String> = Vec::new();
    let _lines: Vec<String> = settle_the_unfinished_adds_with_nudge(
        common.as_path(),
        Path::new("/nonexistent-real-git"),
        &mut |clone: &str| {
            nudges.push(String::from(clone));
            return Ok(());
        },
    );
    assert!(
        nudges.is_empty(),
        "a living owner keeps its try: {nudges:?}"
    );
    assert_eq!(
        read_attempt(home.as_path(), "topic", Some(NONCE)),
        Some(running),
        "the living owner's record stays whole"
    );
    remove(root.as_path());
}

/// What:
///  An asked record whose asking process number was given again lets the next command ask again.
/// Why:
///  The asking command ended,
///  and only its own identity says whether that number still asks for the try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantOldRecord(home, 'topic', 'asked', process.pid, hourAgo);
/// expect(whatACommandElsewhereSays(meeting)).not.toBeUndefined();
/// expect(waitingRecords(common)).toBe(1);
/// ```
#[test]
fn an_asked_record_of_a_reused_process_number_is_asked_again() {
    let (root, common, _slot) =
        a_repository_beside_an_add_that_cannot_finish("unfinished-add-asked-reused-number");
    let home: PathBuf = home_folder(common.as_path());
    let record: PathBuf = home.join("topic.attempt");
    std::fs::write(
        record.as_path(),
        format!(
            "nonce={NONCE}\nstate=asked\npid={}\nseen=\nsaid=\ntries=0\n",
            std::process::id()
        ),
    )
    .expect("the old ask writes");
    let old: std::time::SystemTime =
        std::time::SystemTime::now() - std::time::Duration::from_secs(3600);
    let file: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .open(record.as_path())
        .expect("the old ask opens");
    file.set_modified(old)
        .expect("the ask's write time is before this process started");
    drop(file);
    let said: String = what_a_command_says(root.as_path(), true);
    assert!(
        !said.is_empty(),
        "the next command asks again rather than trusting the reused number"
    );
    assert_eq!(
        waiting_records(common.as_path()),
        1,
        "one upkeep record asks for the try"
    );
    let after: Attempt =
        read_attempt(home.as_path(), "topic", Some(NONCE)).expect("the new ask's record");
    assert_eq!(after.state, AttemptState::Asked);
    assert_eq!(
        after.pid,
        std::process::id(),
        "the new ask names the asking process"
    );
    remove(root.as_path());
}

/// A repository beside an unfinished add that needs no pool to refuse:
/// its exchange is prepared as far as the published index says,
/// and the slot's copied administration has no trash to finish it with.
fn a_repository_beside_an_add_that_cannot_finish(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let common: PathBuf = common_directory_in(root.as_path());
    let slot: PathBuf = root.join(".claude").join("worktrees").join("topic");
    std::fs::create_dir_all(slot.join(".git").as_path()).expect("the copied administration");
    let registration: PathBuf = common.join("worktrees").join("topic");
    std::fs::create_dir_all(registration.as_path()).expect("the registration");
    std::fs::write(registration.join("index"), b"DIRC").expect("the published index");
    let record: BindingRecord = record_naming(
        Phase::Mounted,
        slot.as_path(),
        registration.as_path(),
        Some(b"gitdir: /fixture/.git/worktrees/topic\n".to_vec()),
    );
    publish_under(common.as_path(), &record, "topic");
    return (root, common, slot);
}

/// The lines one command that starts in `start` gets:
/// a `git worktree` command where `a_worktree_command`,
/// and any other command where not.
fn what_a_command_says(
    start: &Path,
    a_worktree_command: bool,
) -> String {
    return recover_unfinished_adds_before_a_command(
        Path::new("/nonexistent-real-git"),
        &[],
        Some(start),
        Some(start),
        &[],
        None,
        None,
        a_worktree_command,
        false,
    )
    .expect("a command in another worktree is not stopped")
    .lines
    .concat();
}

/// How many claim files the record folder holds.
fn claims_taken(home: &Path) -> usize {
    return std::fs::read_dir(home)
        .expect("the record folder")
        .flatten()
        .filter(is_a_claim)
        .count();
}

/// Whether one entry of the record folder is a claim.
fn is_a_claim(entry: &std::fs::DirEntry) -> bool {
    return entry.file_name().to_string_lossy().contains(".claim");
}

/// How many queue records wait for the service.
fn waiting_records(common: &Path) -> usize {
    return match std::fs::read_dir(work_directory(common).join("pending")) {
        Ok(listing) => listing.count(),
        Err(_none) => 0,
    };
}

/// What:
///  A command elsewhere asks the service again once the one path that kept the tree no longer differs,
///  though no record in the record folder changed since the earlier answer said the add stays.
/// Why:
///  A person who removes the draft gets the add settled by the next command,
///  and the record times alone cannot tell that the draft went.
#[test]
fn a_command_elsewhere_asks_again_once_the_kept_path_no_longer_differs() {
    let (root, common, slot) =
        a_repository_beside_an_add_that_cannot_finish("unfinished-add-kept-gone");
    let home: PathBuf = home_folder(common.as_path());
    let record: BindingRecord =
        read_binding(home.as_path(), "topic").expect("the add's binding record");
    let draft: PathBuf = slot.join("draft-before-restore");
    std::fs::write(draft.as_path(), b"work in progress\n").expect("the draft writes");
    let facts: Vec<u8> = entry_of_path(slot.as_path(), b"draft-before-restore")
        .expect("the draft reads")
        .expect("the draft stands")
        .facts;
    publish_kept_path(
        home.as_path(),
        "topic",
        &record.nonce,
        &KeptPathFact {
            path: b"draft-before-restore".to_vec(),
            facts: Some(facts),
        },
    )
    .expect("the kept path record writes");
    let stays: Attempt = Attempt {
        state: AttemptState::Stays,
        pid: 0,
        seen: what_the_records_say(home.as_path(), "topic", &record),
        said: String::from("the tree is kept at once because draft-before-restore still differs"),
        tries: 0,
    };
    write_attempt(home.as_path(), "topic", NONCE, &stays).expect("the earlier answer's record");
    let _mounted = a_control_states_that_a_clone_is_mounted(true);
    let still: String = what_a_command_says(root.as_path(), true);
    assert!(
        still.contains("the unfinished ZFS add at `topic` stays"),
        "while the draft stands the add stays: {still}"
    );
    assert_eq!(
        waiting_records(common.as_path()),
        0,
        "no try is asked while the draft stands"
    );
    std::fs::remove_file(draft.as_path()).expect("the person removes the draft");
    let next: String = what_a_command_says(root.as_path(), true);
    assert!(
        !next.contains("stays"),
        "the undone draft asks the service instead: {next}"
    );
    assert_eq!(
        waiting_records(common.as_path()),
        1,
        "the next command queues one try"
    );
    assert_eq!(
        read_attempt(home.as_path(), "topic", Some(NONCE))
            .expect("the ask's record")
            .state,
        AttemptState::Asked,
        "the next command asks for a try"
    );
    remove(root.as_path());
}

/// A command elsewhere that is no `git worktree` command reads no unfinished add and asks nothing;
/// a `git worktree` command elsewhere takes no claim,
/// asks the service once and says so;
/// nothing is asked twice.
#[test]
fn an_ordinary_command_elsewhere_asks_nothing_and_a_worktree_command_asks_once() {
    let (root, common, _slot) =
        a_repository_beside_an_add_that_cannot_finish("unfinished-add-asks-once");
    let home: PathBuf = home_folder(common.as_path());
    assert_eq!(what_a_command_says(root.as_path(), false), "");
    assert_eq!(claims_taken(home.as_path()), 0, "no claim is taken");
    assert_eq!(
        waiting_records(common.as_path()),
        0,
        "an ordinary command elsewhere asks nothing"
    );
    let said: String = what_a_command_says(root.as_path(), true);
    assert_eq!(said.lines().count(), 1, "{said}");
    assert!(said.contains("the unfinished ZFS add at `topic`"), "{said}");
    assert_eq!(claims_taken(home.as_path()), 0, "no claim is taken");
    assert_eq!(waiting_records(common.as_path()), 1, "one record waits");
    assert_eq!(what_a_command_says(root.as_path(), false), "");
    assert_eq!(what_a_command_says(root.as_path(), true), "");
    assert_eq!(
        waiting_records(common.as_path()),
        1,
        "nothing is asked twice"
    );
    remove(root.as_path());
}

/// A worktree command beside a slot whose claim a live process holds says nothing,
/// writes no attempt and queues no record;
/// once the claim is gone it asks as before.
#[test]
fn a_live_slot_claim_keeps_a_worktree_command_from_asking() {
    let (root, common, _slot) =
        a_repository_beside_an_add_that_cannot_finish("unfinished-add-live-slot-claim");
    let home: PathBuf = home_folder(common.as_path());
    let mut claim = match take_claim(home.as_path(), claim_prefix("topic").as_os_str()) {
        Ok(ClaimOutcome::Held(claim)) => claim,
        _ => panic!("the test takes the slot claim"),
    };
    assert_eq!(
        what_a_command_says(root.as_path(), true),
        "",
        "a live slot claim is not asked about"
    );
    assert_eq!(
        waiting_records(common.as_path()),
        0,
        "no record is queued while the claim lives"
    );
    let attempt: PathBuf = home.join("topic.attempt");
    assert!(
        !attempt.exists(),
        "no attempt is written while the claim lives"
    );
    claim.release().expect("the test gives the slot claim back");
    let said: String = what_a_command_says(root.as_path(), true);
    assert_eq!(said.lines().count(), 1, "{said}");
    assert!(said.contains("the unfinished ZFS add at `topic`"), "{said}");
    assert_eq!(
        waiting_records(common.as_path()),
        1,
        "the ask queues a record"
    );
    assert!(attempt.exists(), "the ask writes an attempt");
    remove(root.as_path());
}

/// The service's try that cannot succeed is made once.
/// A `git worktree` command elsewhere then gets one short line,
/// made of the slot,
/// the command that removes it and the command that names the reason,
/// every other command elsewhere gets nothing,
/// and no try is made until something about the add changes.
#[test]
fn a_try_that_cannot_succeed_is_made_once_until_something_changes() {
    let (root, common, slot) =
        a_repository_beside_an_add_that_cannot_finish("unfinished-add-tries-once");
    let tried: Vec<String> = settle_the_unfinished_adds_no_command_waits_for(
        common.as_path(),
        Path::new("/nonexistent-real-git"),
    );
    assert_eq!(tried.len(), 1, "{tried:?}");
    assert!(tried[0].contains("cannot be settled"), "{tried:?}");
    let again: Vec<String> = settle_the_unfinished_adds_no_command_waits_for(
        common.as_path(),
        Path::new("/nonexistent-real-git"),
    );
    assert!(again.is_empty(), "no second try: {again:?}");
    let removal: String = the_command_that_removes(common.as_path(), slot.as_path());
    let doctor: &str = "git monochromatic-git-policy-cli doctor";
    let parts: usize = "topic".len() + removal.len() + doctor.len();
    // A reason as long as all the parts of the line, so a line that carried it would break the bound.
    let home: PathBuf = home_folder(common.as_path());
    let mut attempt: Attempt =
        read_attempt(home.as_path(), "topic", Some(NONCE)).expect("the try's record");
    attempt.said = "why ".repeat(parts);
    write_attempt(home.as_path(), "topic", NONCE, &attempt).expect("the record writes");
    assert_eq!(what_a_command_says(root.as_path(), false), "");
    let said: String = what_a_command_says(root.as_path(), true);
    assert_eq!(said.lines().count(), 1, "{said}");
    assert!(said.contains("`topic`"), "{said}");
    assert!(said.contains(removal.as_str()), "{said}");
    assert!(said.contains(doctor), "{said}");
    assert!(
        !said.contains("why "),
        "the reason is left to doctor: {said}"
    );
    assert!(
        said.len() - parts < parts,
        "the words around the line's parts are shorter than the parts: {said}"
    );
    assert_eq!(waiting_records(common.as_path()), 0, "nothing is asked");
    // The binding is written again: the add changed, so it is tried again.
    let changed: BindingRecord = record_naming(
        Phase::Mounted,
        slot.as_path(),
        common.join("worktrees").join("topic").as_path(),
        Some(b"gitdir: /fixture/.git/worktrees/topic-changed\n".to_vec()),
    );
    publish_under(common.as_path(), &changed, "topic");
    let third: Vec<String> = settle_the_unfinished_adds_no_command_waits_for(
        common.as_path(),
        Path::new("/nonexistent-real-git"),
    );
    assert_eq!(third.len(), 1, "a change is tried again: {third:?}");
    // A command inside the worktree is told the whole reason.
    let inside: String = recover_unfinished_adds_before_a_command(
        Path::new("/nonexistent-real-git"),
        &[],
        Some(slot.as_path()),
        Some(slot.as_path()),
        &[],
        None,
        None,
        false,
        false,
    )
    .expect_err("an add that cannot be settled stops a command inside its worktree");
    assert!(inside.contains("cannot be settled ("), "{inside}");
    remove(root.as_path());
}

/// What:
///  Asking about an add that ended between the list and the ask leaves no attempt record.
/// Why:
///  A command that read the binding before a rollback or removal took it must not write an ask note
///  that would stand with no add behind it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const meeting = meetingsFor([common])[0];
/// unlink(join(home, bindingName(meeting.slot)));
/// const said = whatACommandElsewhereSays(meeting, ...);
/// expect(said).toBeUndefined();
/// expect(exists(join(home, attemptName(meeting.slot)))).toBe(false);
/// ```
#[test]
fn an_ask_read_before_the_add_ended_leaves_no_attempt_record() {
    let (root, common, _slot) =
        a_repository_beside_an_add_that_cannot_finish("unfinished-add-stale-ask");
    let home: PathBuf = home_folder(common.as_path());
    let found = meetings_for(std::slice::from_ref(&common), &[], &mut Vec::new(), None)
        .expect("the unfinished add is listed");
    let (meeting_common, meeting_slot, meeting_record) = &found[0];
    let meeting: Meeting<'_> = Meeting {
        common_dir: meeting_common.as_path(),
        slot: meeting_slot.as_str(),
        record: meeting_record,
    };
    // The add ends between the listing and this ask.
    std::fs::remove_file(home.join(binding_name(meeting_slot.as_str()))).expect("the binding goes");
    let said: Option<String> =
        what_a_command_elsewhere_says(&meeting, Path::new("/nonexistent-real-git"), &[]);
    assert_eq!(said, None, "an add that ended is not asked about");
    assert!(
        !home.join(format!("{meeting_slot}.attempt")).exists(),
        "no ask record stands for an add that ended"
    );
    remove(root.as_path());
}

/// A line the service left once an add was settled is said once:
/// by a `git worktree` command,
/// or by a command that stands in that worktree,
/// and by no other.
#[test]
fn a_settled_line_is_said_once_and_only_to_a_command_about_it() {
    let root: PathBuf = fixture("unfinished-add-said-once");
    let common: PathBuf = common_directory_in(root.as_path());
    let home: PathBuf = home_folder(common.as_path());
    std::fs::create_dir_all(home.as_path()).expect("the record folder");
    let slot: PathBuf = root.join(".claude").join("worktrees").join("topic");
    let beside: PathBuf = root.join(".claude").join("worktrees").join("beside");
    std::fs::create_dir_all(slot.as_path()).expect("the slot folder");
    std::fs::create_dir_all(beside.as_path()).expect("another worktree's folder");
    let mut done: Attempt = Attempt {
        state: AttemptState::Done,
        pid: 1,
        seen: String::new(),
        said: String::from("rolled back the add\n"),
        tries: 0,
    };
    write_attempt(home.as_path(), "topic", "any", &done).expect("the record writes");
    assert_eq!(what_a_command_says(root.as_path(), false), "");
    assert_eq!(what_a_command_says(beside.as_path(), false), "");
    assert_eq!(
        what_a_command_says(root.as_path(), true),
        "rolled back the add\n"
    );
    assert_eq!(what_a_command_says(root.as_path(), true), "");
    done.said = String::from("finished the add\n");
    write_attempt(home.as_path(), "topic", "any", &done).expect("the record writes");
    assert_eq!(
        what_a_command_says(slot.as_path(), false),
        "finished the add\n"
    );
    remove(root.as_path());
}

/// A set-aside copy the service keeps is named like an add that stays:
/// by a `git worktree` command,
/// or by a command that stands in the worktree whose add set it aside,
/// and by no other.
#[test]
fn a_kept_set_aside_copy_is_named_only_to_a_command_about_it() {
    let root: PathBuf = fixture("set-aside-copy-named");
    let common: PathBuf = common_directory_in(root.as_path());
    std::fs::create_dir_all(home_folder(common.as_path()).as_path()).expect("the record folder");
    let slot: PathBuf = root.join(".claude").join("worktrees").join("topic");
    let beside: PathBuf = root.join(".claude").join("worktrees").join("beside");
    std::fs::create_dir_all(slot.as_path()).expect("the slot folder");
    std::fs::create_dir_all(beside.as_path()).expect("another worktree's folder");
    let record: BindingRecord = record_naming(
        Phase::Settling,
        slot.as_path(),
        common.join("worktrees").join("topic").as_path(),
        Some(b"gitdir: /fixture/.git/worktrees/topic\n".to_vec()),
    );
    let key: String = given_up_key(
        record
            .clone_guid
            .expect("a settling record names its clone"),
    );
    let folder: PathBuf = given_up_folder(common.as_path()).join(key.as_str());
    std::fs::create_dir_all(folder.as_path()).expect("the copy's record folder");
    let held: std::fs::File = std::fs::File::open(folder.as_path()).expect("the folder opens");
    write_binding(&held, key.as_str(), &record).expect("the binding writes");
    let kept: Attempt = Attempt {
        state: AttemptState::Stays,
        pid: 1,
        seen: String::new(),
        said: String::from("person-note.txt is not in the fresh copy"),
        tries: 0,
    };
    write_attempt(folder.as_path(), key.as_str(), NONCE, &kept).expect("the note writes");
    assert_eq!(what_a_command_says(root.as_path(), false), "");
    assert_eq!(what_a_command_says(beside.as_path(), false), "");
    for said in [
        what_a_command_says(root.as_path(), true),
        what_a_command_says(slot.as_path(), false),
    ] {
        assert!(said.contains(record.clone_dataset.as_str()), "{said}");
        assert!(said.contains("set aside"), "{said}");
        assert!(said.contains("doctor"), "{said}");
        assert!(
            !said.contains("person-note.txt"),
            "the reason is left to doctor: {said}"
        );
    }
    remove(root.as_path());
}

/// The one question both the folder refusal and the settling ask:
/// a typed add or removal either names this record's slot or it does not,
/// in both path spellings and for a record whose slot is not readable.
#[test]
fn a_typed_add_or_removal_names_this_slot_answers_for_each_destination() {
    let root: PathBuf = fixture("unfinished-add-typed-route");
    let common: PathBuf = common_directory_in(root.as_path());
    let slot: PathBuf = root.join(".claude").join("worktrees").join("topic");
    let registration: PathBuf = common.join("worktrees").join("topic");
    std::fs::create_dir_all(slot.as_path()).expect("the slot folder");
    let record: BindingRecord = record_naming(
        Phase::Registered,
        slot.as_path(),
        registration.as_path(),
        Some(b"gitdir: /fixture/.git/worktrees/topic\n".to_vec()),
    );
    assert!(a_typed_add_or_removal_names_this_slot(
        &record,
        [Some(slot.as_path()), None]
    ));
    assert!(a_typed_add_or_removal_names_this_slot(
        &record,
        [None, Some(slot.as_path())]
    ));
    assert!(a_typed_add_or_removal_names_this_slot(
        &record,
        [None, Some(slot.join("sub").join("..").as_path())]
    ));
    assert!(!a_typed_add_or_removal_names_this_slot(
        &record,
        [None, None]
    ));
    assert!(!a_typed_add_or_removal_names_this_slot(
        &record,
        [
            Some(root.join("elsewhere").as_path()),
            Some(root.join("other").as_path()),
        ]
    ));
    let mut no_slot: BindingRecord = record.clone();
    no_slot.slot = Vec::new();
    assert!(!a_typed_add_or_removal_names_this_slot(
        &no_slot,
        [Some(slot.as_path()), None]
    ));
    remove(root.as_path());
}

/// A path inside a managed slot resolves to the checkout whose worktrees folder holds it.
#[test]
fn a_path_inside_a_slot_names_the_real_repository() {
    let root: PathBuf = fixture("unfinished-add-recovery-slot");
    let slot: PathBuf = root.join(".claude").join("worktrees").join("topic");
    std::fs::create_dir_all(slot.join("subdir").as_path()).expect("the slot folder");
    std::fs::create_dir_all(root.join(".git").as_path()).expect("the repository folder");
    let found: Option<(PathBuf, PathBuf)> = slot_inside(slot.join("subdir").as_path());
    let (found_root, found_slot): (PathBuf, PathBuf) =
        found.expect("a path inside the slot names its checkout");
    assert_eq!(found_root, root);
    assert_eq!(found_slot, slot);
    remove(root.as_path());
    assert!(
        slot_inside(Path::new("/")).is_none(),
        "the filesystem root is in no slot"
    );
}

/// A completed add between the scan and the claim leaves its filled record alone.
#[test]
fn a_completed_add_between_scan_and_claim_is_left_alone() {
    let root: PathBuf = fixture("unfinished-add-recovery-completed");
    let common: PathBuf = common_directory_in(root.as_path());
    let slot_name: &str = "topic";
    let slot: PathBuf = root.join(".claude").join("worktrees").join(slot_name);
    std::fs::create_dir_all(slot.as_path()).expect("the slot folder");
    let registration: PathBuf = common.join("worktrees").join(slot_name);
    let pointer: Vec<u8> = b"gitdir: /fixture/.git/worktrees/topic\n".to_vec();
    let old: BindingRecord = record_naming(
        Phase::Mounted,
        slot.as_path(),
        registration.as_path(),
        Some(pointer.clone()),
    );
    publish_under(common.as_path(), &old, slot_name);
    let scanned: Vec<(PathBuf, String, BindingRecord)> =
        meetings_for(std::slice::from_ref(&common), &[], &mut Vec::new(), None)
            .expect("the scan reads the mounted record");
    assert_eq!(scanned.len(), 1, "the scan meets the unfinished add");
    let meeting: Meeting<'_> = Meeting {
        common_dir: common.as_path(),
        slot: slot_name,
        record: &old,
    };
    let finished: BindingRecord = record_naming(
        Phase::Filled,
        slot.as_path(),
        registration.as_path(),
        Some(pointer),
    );
    publish_under(common.as_path(), &finished, slot_name);
    let line: Option<String> = settle_one(
        &meeting,
        None,
        None,
        None,
        Path::new("/nonexistent-real-git"),
        &[],
    )
    .expect("the completed add is not settled again");
    assert!(
        line.is_none(),
        "no ending line is printed for a completed add"
    );
    let after: BindingRecord = read_binding(home_folder(common.as_path()).as_path(), slot_name)
        .expect("the finished record reads");
    assert_eq!(
        after.phase,
        Phase::Filled,
        "the finished record still names the filled worktree"
    );
    remove(root.as_path());
}

/// A typed removal whose settle fails says the failure line and leaves Git to remove the slot.
///
/// The record is `snapshotted` with no clone GUID,
/// and its registration identity names another folder,
/// so the rollback stops before any pool call and the command still goes on as it did before recovery.
#[test]
fn a_failed_rollback_says_its_line_and_lets_a_typed_removal_go_on() {
    let root: PathBuf = fixture("unfinished-add-failed-rollback");
    let common: PathBuf = common_directory_in(root.as_path());
    let slot: PathBuf = root.join(".claude").join("worktrees").join("topic");
    std::fs::create_dir_all(slot.as_path()).expect("the slot folder");
    let registration: PathBuf = common.join("worktrees").join("topic");
    std::fs::create_dir_all(registration.as_path()).expect("the registration folder");
    let mut record: BindingRecord = record_naming(
        Phase::Snapshotted,
        slot.as_path(),
        registration.as_path(),
        Some(b"gitdir: /fixture/.git/worktrees/topic\n".to_vec()),
    );
    record.registration_identity =
        Some(FolderIdentity::decode("1:1:1").expect("the other folder identity reads"));
    publish_under(common.as_path(), &record, "topic");
    let report = recover_unfinished_adds_before_a_command(
        Path::new("/nonexistent-real-git"),
        &[],
        Some(root.as_path()),
        Some(root.as_path()),
        &[],
        None,
        Some(slot.as_path()),
        true,
        false,
    )
    .expect("a failed rollback does not stop the typed removal");
    assert!(!report.typed_removal_removed_the_slot);
    let said: String = report.lines.concat();
    assert!(said.contains("cannot be settled"), "{said}");
    assert!(said.contains("another folder"), "{said}");
    assert!(
        std::fs::symlink_metadata(registration.as_path()).is_ok(),
        "the registration stands"
    );
    assert!(
        std::fs::symlink_metadata(slot.as_path()).is_ok(),
        "the slot stands"
    );
    remove(root.as_path());
}

/// A command that selects a registration under another name than its slot's
/// still refuses the unfinished add whose record names that registration.
/// Why:
///  Git names a registration `foo1` when `foo` is already taken,
/// so the record filed under `foo` names
///  `.git/worktrees/foo1`.
/// Reading only the record named like the registration would miss it and let the command
///  delete the registration recovery removes.
#[test]
fn a_selected_registration_under_another_name_still_refuses_its_slots_add() {
    let root: PathBuf = fixture("unfinished-add-selected-other-name");
    let common: PathBuf = common_directory_in(root.as_path());
    let slot: PathBuf = root.join(".claude").join("worktrees").join("foo");
    let registration: PathBuf = common.join("worktrees").join("foo1");
    std::fs::create_dir_all(slot.as_path()).expect("the slot folder");
    std::fs::create_dir_all(registration.as_path()).expect("the registration folder");
    let record: BindingRecord = record_naming(
        Phase::Mounted,
        slot.as_path(),
        registration.as_path(),
        Some(b"gitdir: /fixture/.claude/worktrees/foo\n".to_vec()),
    );
    publish_under(common.as_path(), &record, "foo");
    let refusal: String = recover_unfinished_adds_before_a_command(
        Path::new("/nonexistent-real-git"),
        &[],
        Some(registration.as_path()),
        Some(registration.as_path()),
        &[],
        None,
        None,
        false,
        false,
    )
    .expect_err("the selected registration of an unfinished add is refused");
    assert!(
        refusal.contains("unfinished worktree `foo`"),
        "the refusal names the slot whose registration was selected: {refusal}"
    );
    remove(root.as_path());
}

/// A command inside a copied slot refuses when its binding is missing or unreadable.
#[test]
fn a_command_inside_a_copied_slot_without_a_readable_record_is_refused() {
    let root: PathBuf = fixture("unfinished-add-recovery-copied");
    let common: PathBuf = root.join(".git");
    std::fs::create_dir_all(common.as_path()).expect("the repository folder");
    let slot: PathBuf = root.join(".claude").join("worktrees").join("topic");
    std::fs::create_dir_all(slot.join(".git").as_path()).expect("the copied administration");
    let real_git: &Path = Path::new("/nonexistent-real-git");
    let missing: String = recover_unfinished_adds_before_a_command(
        real_git,
        &[],
        Some(slot.as_path()),
        Some(slot.as_path()),
        &[],
        None,
        None,
        false,
        false,
    )
    .expect_err("a missing binding cannot settle a copied slot");
    assert!(missing.contains("copied Git administration"), "{missing}");
    let home: PathBuf = home_folder(common.as_path());
    std::fs::create_dir_all(home.as_path()).expect("the record home");
    let binding: PathBuf = home.join(binding_name("topic"));
    std::fs::write(binding.as_path(), b"not a binding\n").expect("a damaged binding");
    std::fs::set_permissions(binding.as_path(), std::fs::Permissions::from_mode(0o600))
        .expect("the record mode");
    let unreadable: String = recover_unfinished_adds_before_a_command(
        real_git,
        &[],
        Some(slot.as_path()),
        Some(slot.as_path()),
        &[],
        None,
        None,
        false,
        false,
    )
    .expect_err("an unreadable binding cannot settle a copied slot");
    assert!(
        unreadable.contains("copied Git administration"),
        "{unreadable}"
    );
    remove(root.as_path());
}
/// A cut-off add whose process is gone nudges a sweep,
/// and an add whose live claim is held does not.
#[test]
fn a_cut_off_add_nudges_a_sweep_and_a_live_add_does_not() {
    let (root, common, slot) =
        a_repository_beside_an_add_that_cannot_finish("unfinished-add-nudge");
    let home: PathBuf = home_folder(common.as_path());
    let mut nudged: Vec<String> = Vec::new();
    let _lines: Vec<String> = settle_the_unfinished_adds_with_nudge(
        common.as_path(),
        Path::new("/nonexistent-real-git"),
        &mut |clone: &str| {
            nudged.push(String::from(clone));
            return Ok(());
        },
    );
    assert_eq!(
        nudged.len(),
        1,
        "one sweep nudge for the cut-off add: {nudged:?}"
    );
    assert_eq!(
        nudged[0], CLONE_DATASET,
        "the nudge names the clone dataset"
    );
    let _removed: std::io::Result<()> = std::fs::remove_file(
        home.join(
            crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::unfinished_add_record_names::attempt_name("topic"),
        ),
    );
    let _kept: crate::converting_the_main_checkout::single_owner_claim::OwnerClaim =
        match crate::converting_the_main_checkout::single_owner_claim::take_claim(
            home.as_path(),
            crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::claim_prefix("topic").as_os_str(),
        ) {
            Ok(crate::converting_the_main_checkout::single_owner_claim::ClaimOutcome::Held(claim)) => claim,
            _other => panic!("the live claim is taken"),
        };
    let mut second: Vec<String> = Vec::new();
    let _live_lines: Vec<String> = settle_the_unfinished_adds_with_nudge(
        common.as_path(),
        Path::new("/nonexistent-real-git"),
        &mut |clone: &str| {
            second.push(String::from(clone));
            return Ok(());
        },
    );
    assert!(second.is_empty(), "a live add is not nudged: {second:?}");
    let _slot: &str = slot.to_str().unwrap_or("topic");
    remove(root.as_path());
}

/// While an add holds the slot's claim no try starts and a record an earlier try left is whole.
#[test]
fn a_try_waits_while_an_add_holds_the_claim_and_leaves_its_record_alone() {
    let (root, common, _slot) =
        a_repository_beside_an_add_that_cannot_finish("try-waits-while-add-holds");
    let home: PathBuf = home_folder(common.as_path());
    let mut add_claim = super::super::add_route_claim::take_the_claim(home.as_path(), "topic")
        .expect("the add takes the claim");
    let done = Attempt {
        state: AttemptState::Done,
        pid: 1,
        seen: String::new(),
        said: String::from("finished\n"),
        tries: 0,
    };
    write_attempt(home.as_path(), "topic", NONCE, &done).expect("an earlier try's line is written");
    let mut nudges: Vec<String> = Vec::new();
    let lines: Vec<String> = settle_the_unfinished_adds_with_nudge(
        common.as_path(),
        Path::new("/nonexistent-real-git"),
        &mut |clone: &str| {
            nudges.push(String::from(clone));
            return Ok(());
        },
    );
    assert_eq!(lines, Vec::<String>::new(), "no try runs beside the add");
    assert!(
        nudges.is_empty(),
        "the add's live claim is not nudged: {nudges:?}"
    );
    assert_eq!(
        read_attempt(home.as_path(), "topic", Some(NONCE)),
        Some(done),
        "the running add left the earlier line whole"
    );
    add_claim.release().expect("the add finishes");
    remove(root.as_path());
}

/// A try that was asked to let go stops and leaves no record and no failure line.
#[test]
fn a_try_that_let_go_leaves_no_record_and_stops() {
    let (root, common, _slot) =
        a_repository_beside_an_add_that_cannot_finish("try-let-go-forgotten");
    let home: PathBuf = home_folder(common.as_path());
    let running = Attempt {
        state: AttemptState::Running,
        pid: std::process::id(),
        seen: String::new(),
        said: String::new(),
        tries: 0,
    };
    write_attempt(home.as_path(), "topic", NONCE, &running).expect("the try's record writes");
    let mut lines: Vec<String> = Vec::new();
    let stopped: bool = super::super::unfinished_add_attempts::a_try_that_let_go_is_forgotten(
        home.as_path(),
        "topic",
        true,
        &mut lines,
    );
    assert!(stopped, "a try that let go stops there");
    assert_eq!(
        read_attempt(home.as_path(), "topic", Some(NONCE)),
        None,
        "the record of the try that let go is forgotten"
    );
    assert_eq!(
        lines,
        Vec::<String>::new(),
        "no failure line is kept for a try that let go"
    );
    remove(root.as_path());
}
