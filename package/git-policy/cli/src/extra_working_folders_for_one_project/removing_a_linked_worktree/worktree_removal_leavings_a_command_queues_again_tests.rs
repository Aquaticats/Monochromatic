//! Controls of the look every command makes at the subvolumes its removals renamed aside:
//! the leaving a killed removal left is queued again,
//! the one a command may still be working on is left alone,
//! a directory that is not the subvolume the record names is never queued for a delete,
//! and a delete the kernel keeps refusing ends in words a person acts on.

use super::*;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaving_queueing::Leavings;
use crate::pushing_after_a_commit_and_pushing_by_hand::the_claim_watch_note_that_names_one_repository_and_the_kinds_each_wake_names::service_work_kinds_and_a_wake::MAX_TRIES;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_worktree_upkeep::delete_subvolume_of;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next_of;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    Claimed,
    WorkItem,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_settling::settle;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    DONE,
    FAILED,
    PENDING,
    state_directory,
};
use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::{
    snapshot_destroy_in,
    subvolume_create_at,
    subvolume_id,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_btrfs_fixture_root_a_run_states::btrfs_fixture;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaves_a_subvolume_for_the_service::removal_item;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_leaving_that_outlives_its_record::{
    LEAVINGS_FOLDER,
    leaving_records,
    record_a_leaving,
    record_a_leaving_with_owner,
};

/// What:
///  A subvolume a removal renamed aside,
///  and the records a killed command leaves around it:
///  the leaving written before the rename,
///  and the delete's queue record,
///  which the control settles or leaves as the state it builds needs.
/// Why:
///  The rename is the one step that cannot be undone,
///  so a control of the orders a kill can leave starts from exactly the place the killed command left.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const killed = aRemovalKilledAfterItsRename('leaving-killed'); // { root, common, hidden, item }
/// ```
struct Killed {
    /// The fixture root the control removes when it ends.
    root: PathBuf,
    /// The common Git directory,
    /// which is where the queue and the leaving records are.
    common: PathBuf,
    /// The directory the rename made,
    /// which is where the person's files stand.
    hidden: PathBuf,
    /// The record of the delete.
    item: WorkItem,
}

/// The fixture of one removal killed between its rename and everything after it,
/// or nothing when this run acknowledged that it has no btrfs root.
fn a_removal_killed_after_its_rename(name: &str) -> Option<Killed> {
    let root: PathBuf = btrfs_fixture(name)?;
    let made: PathBuf = root.join("worktree");
    subvolume_create_at(made.as_path()).expect("the subvolume of a worktree");
    let held: File = File::open(made.as_path()).expect("the subvolume");
    let id: u64 = subvolume_id(&held, made.as_path()).expect("its own id");
    let common: PathBuf = root.join("common");
    std::fs::create_dir(common.as_path()).expect("common");
    let item: WorkItem = removal_item(common.as_path(), root.as_path(), id);
    let hidden: PathBuf = PathBuf::from(item.parent.as_str());
    std::fs::rename(made.as_path(), hidden.as_path()).expect("the rename a killed removal made");
    std::fs::write(
        hidden.join("kept.txt").as_path(),
        b"what the worktree held\n",
    )
    .expect("a file of the worktree");
    return Some(Killed {
        root,
        common,
        hidden,
        item,
    });
}

/// The queue of one fixture's repository.
fn work_of(killed: &Killed) -> PathBuf {
    return work_directory(killed.common.as_path());
}

/// The pending record of the fixture's delete,
/// when a round would find one.
fn pending_of(killed: &Killed) -> PathBuf {
    return state_directory(work_of(killed).as_path(), PENDING).join(killed.item.id());
}

/// What:
///  A removal killed after its rename leaves a directory its queue record no longer names,
///  and the next command of the repository queues that delete again and the subvolume goes.
/// Why:
///  The record is written before the rename,
///  so a round of the commit service can claim it,
///  look while the directory still stands at its old name,
///  and settle the delete as done
///  (`worktree_remove_hand_over.rs`,
/// `a_record_is_queued`).
///  The command's own repair is the next thing that runs,
///  and a command killed there leaves the state this control builds:
///  the directory stands,
///  and nothing in the queue owes its delete.
///  The leaving record written before the rename is what the next command finds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const killed = aRemovalKilledAfterItsRename('leaving-killed');
/// settleTheQueuedDelete(killed, DONE);
/// expect(exists(pendingOf(killed))).toBe(false);
/// const answer = queueTheLeavingsARecordNoLongerNames(killed.common);
/// expect(answer.queued).toBe(true); expect(exists(pendingOf(killed))).toBe(true);
/// expect(deleteSubvolumeOf(killed.item)).toBe('done'); expect(exists(killed.hidden)).toBe(false);
/// expect(queueTheLeavingsARecordNoLongerNames(killed.common)).toEqual({ queued: false, said: [] });
/// ```
#[test]
fn a_leaving_a_killed_removal_left_is_queued_again_by_the_next_command() {
    let Some(killed): Option<Killed> = a_removal_killed_after_its_rename("leaving-killed") else {
        return;
    };
    record_a_leaving_with_owner(killed.common.as_path(), &killed.item, Some("1:ended"))
        .expect("the record the killed command wrote before its rename");
    enqueue(work_of(&killed).as_path(), &killed.item)
        .expect("the delete the killed command queued");
    let claimed: Claimed = claim_next_of(
        work_of(&killed).as_path(),
        &ClaimTime::read(),
        &[WorkKind::SubvolumeDelete],
    )
    .expect("a claim")
    .expect("the record is claimable");
    settle(work_of(&killed).as_path(), &claimed, DONE)
        .expect("a round looked before the rename and settled a delete it found nothing for");
    assert!(
        !pending_of(&killed).is_file(),
        "no round owes this delete, which is the state that leaves the directory unnamed"
    );
    assert!(
        killed.hidden.is_dir(),
        "the person's files stand where the rename put them"
    );
    let answer: Leavings = queue_the_leavings_a_record_no_longer_names(killed.common.as_path());
    assert!(
        answer.queued,
        "the next command queues the delete again: {:?}",
        answer.said
    );
    assert!(
        answer.said.is_empty(),
        "and says nothing, because it could do what was owed: {:?}",
        answer.said
    );
    assert!(
        pending_of(&killed).is_file(),
        "a round finds the delete: {}",
        pending_of(&killed).display()
    );
    let removed: WorkItem = WorkItem::decode(
        std::fs::read_to_string(pending_of(&killed).as_path())
            .expect("the queued record")
            .as_str(),
    )
    .expect("a record a round reads");
    assert_eq!(
        removed, killed.item,
        "and it names the place the rename made and the subvolume it holds"
    );
    assert_eq!(
        delete_subvolume_of(&removed),
        Verdict::Done,
        "the round's own delete takes the subvolume"
    );
    assert!(
        !killed.hidden.exists(),
        "the person's files are gone with it"
    );
    let again: Leavings = queue_the_leavings_a_record_no_longer_names(killed.common.as_path());
    assert!(
        !again.queued,
        "nothing is queued for a directory that is gone"
    );
    assert!(
        again.said.is_empty(),
        "and nothing is said: {:?}",
        again.said
    );
    assert!(
        leaving_records(killed.common.as_path()).is_empty(),
        "the leaving goes with the directory it named"
    );
    remove(killed.root.as_path());
}

/// What:
///  A leaving whose command may still be running is left alone,
///  because that command has yet to say whether its rename happened.
/// Why:
///  The leaving is written before the rename,
///  so a command that decided in that window would drop the only record of a directory about to appear.
///  This is the control of the window's other side:
///  the same state with the command still there is no leaving to act on yet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const killed = aRemovalKilledAfterItsRename('leaving-live-owner');
/// await recordALeaving(common, item);            // this command, which is running
/// rm(killed.hidden);                              // the rename has not happened yet
/// expect(queueTheLeavingsARecordNoLongerNames(common)).toEqual({ queued: false, said: [] });
/// expect(leavingRecords(common).length).toBe(1);  // its record is kept for it
/// ```
#[test]
fn a_leaving_whose_command_may_still_be_running_is_left_alone() {
    let Some(killed): Option<Killed> = a_removal_killed_after_its_rename("leaving-live-owner")
    else {
        return;
    };
    record_a_leaving(killed.common.as_path(), &killed.item)
        .expect("the record this command writes before its rename");
    // The rename has not happened yet, which is the moment the record's owner is in.
    snapshot_destroy_in(
        &File::open(killed.root.as_path()).expect("the fixture root"),
        killed.hidden.file_name().expect("a name"),
        killed.hidden.as_path(),
    )
    .expect("the directory a control removes to stand before a rename");
    let answer: Leavings = queue_the_leavings_a_record_no_longer_names(killed.common.as_path());
    assert!(
        !answer.queued,
        "a command that may still rename something queues nothing"
    );
    assert!(
        answer.said.is_empty(),
        "and says nothing: {:?}",
        answer.said
    );
    assert_eq!(
        leaving_records(killed.common.as_path()).len(),
        1,
        "its own record is kept for it"
    );
    remove(killed.root.as_path());
}

/// What:
///  A directory that is not the subvolume the record names is never queued for a delete,
///  and the person reads that it was left exactly as it is.
/// Why:
///  The id names one subvolume for good,
///  and a name names whatever stands there when the call runs,
///  so a directory another command put at that name is that command's and never this removal's to delete
///  (`doc/planning/git-policy-cli-btrfs-transaction-waits.md`,
/// "Step 1").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const killed = aRemovalKilledAfterItsRename('leaving-a-replacement');
/// await recordALeavingWithOwner(common, item, '1:ended');
/// moveAside(killed.hidden); subvolumeCreate(killed.hidden); write(killed.hidden + '/mine.txt');
/// const answer = queueTheLeavingsARecordNoLongerNames(common);
/// expect(answer.queued).toBe(false); expect(answer.said.length).toBe(1);
/// expect(readFile(killed.hidden + '/mine.txt')).toBe('another command's bytes\n'); expect(leavingRecords(common)).toEqual([]);
/// ```
#[test]
fn a_directory_that_is_not_the_subvolume_the_record_names_is_left_as_it_is_and_named() {
    let Some(killed): Option<Killed> = a_removal_killed_after_its_rename("leaving-a-replacement")
    else {
        return;
    };
    record_a_leaving_with_owner(killed.common.as_path(), &killed.item, Some("1:ended"))
        .expect("the record of the removal");
    // Another command put a subvolume of its own at the name the removal's was renamed to.
    let elsewhere: PathBuf = killed.root.join("the-original");
    std::fs::rename(killed.hidden.as_path(), elsewhere.as_path())
        .expect("the subvolume of the removal is moved away");
    subvolume_create_at(killed.hidden.as_path())
        .expect("another command's subvolume takes the name");
    let mine: PathBuf = killed.hidden.join("mine.txt");
    std::fs::write(mine.as_path(), b"another command's bytes\n")
        .expect("a file of the other command's");
    let answer: Leavings = queue_the_leavings_a_record_no_longer_names(killed.common.as_path());
    assert!(
        !answer.queued,
        "a directory that is not the record's subvolume is never queued for a delete"
    );
    assert_eq!(
        answer.said.len(),
        1,
        "the person reads one line about it: {:?}",
        answer.said
    );
    assert!(
        answer.said[0].contains(killed.hidden.display().to_string().as_str()),
        "the line names the directory: {}",
        answer.said[0]
    );
    assert!(
        answer.said[0].contains("btrfs subvolume delete"),
        "and the action that removes one: {}",
        answer.said[0]
    );
    assert_eq!(
        std::fs::read(mine.as_path()).expect("the other command's file is still there"),
        b"another command's bytes\n"
    );
    assert!(
        leaving_records(killed.common.as_path()).is_empty(),
        "the record goes, because the leaving it named is no longer there"
    );
    remove(killed.root.as_path());
}

/// What:
///  A leaving whose delete the kernel keeps refusing ends in one line naming the directory,
///  the journal that says why,
///  and the command that removes it,
///  and no more queueing than the attempts a record may cost.
/// Why:
///  A directory the kernel refuses every time must be the person's to remove rather than an attempt on every command,
///  and the words must be on the command they run rather than only in the service's journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const killed = aRemovalKilledAfterItsRename('leaving-attempts-spent');
/// await recordALeavingWithOwner(common, item, '1:ended');
/// for (const round of range(MAX_TRIES)) { expect(queueTheLeavings(common).queued).toBe(true); settleTheQueuedDelete(killed, FAILED); }
/// const spent = queueTheLeavings(common);
/// expect(spent.queued).toBe(false); expect(spent.said.length).toBe(1); expect(exists(pendingOf(killed))).toBe(false);
/// expect(exists(killed.hidden)).toBe(true);
/// ```
#[test]
fn a_leaving_whose_attempts_ran_out_names_the_directory_and_the_commands_that_end_it() {
    let Some(killed): Option<Killed> = a_removal_killed_after_its_rename("leaving-attempts-spent")
    else {
        return;
    };
    record_a_leaving_with_owner(killed.common.as_path(), &killed.item, Some("1:ended"))
        .expect("the record of the removal");
    for _round in 0..MAX_TRIES {
        let queued: Leavings = queue_the_leavings_a_record_no_longer_names(killed.common.as_path());
        assert!(
            queued.queued,
            "a leaving whose attempts are not spent is queued again: {:?}",
            queued.said
        );
        let claimed: Claimed = claim_next_of(
            work_of(&killed).as_path(),
            &ClaimTime::read(),
            &[WorkKind::SubvolumeDelete],
        )
        .expect("a claim")
        .expect("the queued delete is claimable");
        settle(work_of(&killed).as_path(), &claimed, FAILED)
            .expect("a round the kernel refuses gives up on it");
    }
    let spent: Leavings = queue_the_leavings_a_record_no_longer_names(killed.common.as_path());
    assert!(
        !spent.queued,
        "a leaving whose attempts are spent is not queued again"
    );
    assert_eq!(
        spent.said.len(),
        1,
        "the person reads one line about it: {:?}",
        spent.said
    );
    let words: &str = spent.said[0].as_str();
    assert!(
        words.contains(killed.hidden.display().to_string().as_str()),
        "the line names the directory: {words}"
    );
    assert!(
        words.contains("journalctl --identifier=monochromatic-git-policy-cli"),
        "and where the service's reason is: {words}"
    );
    assert!(
        words.contains(
            format!(
                "`btrfs subvolume delete -- {}`",
                monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(
                    killed.hidden.as_os_str().as_encoded_bytes()
                )
            )
            .as_str(),
        ),
        "and the command that removes it: {words}"
    );
    assert!(
        !pending_of(&killed).is_file(),
        "nothing is queued for it any more"
    );
    assert!(
        killed.hidden.is_dir(),
        "the directory the words name is still there"
    );
    remove(killed.root.as_path());
}

/// How many commands this file's concurrency control starts at once.
/// Why:
///   Issue 6428's finding 15 was measured with eight commands of one repository alive together,
///  which is what this machine runs all day,
///  so the control states that same count rather than a number of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMANDS_AT_ONCE = 8;
/// ```
const COMMANDS_AT_ONCE: usize = 8;

/// What:
///  The answers of this file's concurrency control,
///  in the order the commands answered,
///  as the one line its failure prints.
/// Why:
///  The count of attempt-bearing queueings ended at one fewer than the budget allowed,
///  with exactly one command saying it queued,
///  and a reader of that red needs the two facts no earlier message carried:
///  which command answered what,
///  and in which order the commands ended.
///  Every path in it is one this control's own fixture made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = answersInAnsweringOrder([{ order: 1, command: 3, queued: true, said: [] }]);
/// ```
fn answers_in_answering_order(answers: &[(usize, usize, Leavings)]) -> String {
    // The answer lines this walks, one per command, in the answering order the caller sorted them into.
    let mut lines: Vec<String> = Vec::new();
    for (position, (_answered, command, answer)) in answers.iter().enumerate() {
        // The words of one command's answer: the place it answered in, the command, and both halves of its answer.
        lines.push(format!(
            "the {} command to answer was command {command}, whose answer was queued={}, said={:?}",
            ordinal_of(position + 1),
            answer.queued,
            answer.said,
        ));
    }
    return lines.join("; ");
}

/// What:
///  The word a count of answers takes in a sentence a person reads.
/// Why:
///  The line above numbers the answers,
///  and a number spelled as its own word reads without a reader counting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const word = ordinalOf(1); // 'first'
/// ```
fn ordinal_of(position: usize) -> &'static str {
    return match position {
        1 => "first",
        2 => "second",
        3 => "third",
        4 => "fourth",
        5 => "fifth",
        6 => "sixth",
        7 => "seventh",
        8 => "eighth",
        _ => "later",
    };
}

/// What:
///  Eight commands of one repository at once,
///  with one attempt left on the record,
///  queue its delete once and spend one attempt.
/// Why:
///  The count of attempts is what ends a delete the kernel keeps refusing,
///  and it is read and written as two steps:
///  two commands that read the same count both queue the delete and both write the same next count,
///  so one attempt is spent two to five times over and the service runs destroys the budget said it
///  would not (issue 6428's finding 15,
///  measured on 300 rounds of eight commands).
///  This control is the eight commands.
///  They are threads of this control,
///  which starts each one and waits for all of them,
///  and every one is handed the same record,
///  so the answer rests on what the records hold when they end and on no clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const killed = aRemovalKilledAfterItsRename('leaving-eight-at-once');
/// await recordALeavingWithOwner(common, item, '1:ended', MAX_TRIES - 1);
/// const answers = await Promise.all(range(8).map(() => queueTheLeavings(common)));
/// expect(answers.filter((a) => a.queued).length).toBe(1);
/// expect(triesOf(common, item)).toBe(MAX_TRIES);
/// ```
#[test]
fn eight_commands_at_once_with_one_attempt_left_queue_the_delete_once() {
    let Some(killed): Option<Killed> = a_removal_killed_after_its_rename("leaving-eight-at-once")
    else {
        return;
    };
    record_a_leaving_with_owner(killed.common.as_path(), &killed.item, Some("1:ended"))
        .expect("the record of the removal");
    for _spent in 0..MAX_TRIES - 1 {
        let queued: Leavings = queue_the_leavings_a_record_no_longer_names(killed.common.as_path());
        assert!(
            queued.queued,
            "a leaving whose attempts are not spent is queued again: {:?}",
            queued.said
        );
        let claimed: Claimed = claim_next_of(
            work_of(&killed).as_path(),
            &ClaimTime::read(),
            &[WorkKind::SubvolumeDelete],
        )
        .expect("a claim")
        .expect("the queued delete is claimable");
        settle(work_of(&killed).as_path(), &claimed, FAILED)
            .expect("a round the kernel refuses gives up on it");
    }
    // The eight commands, each started by this control and all of them waited for.
    // Every one is held at its own channel until this control says go, and the eight words are sent together,
    //  so the commands start in one another's company and none of them waits on a clock.
    let common: PathBuf = killed.common.clone();
    let mut start: Vec<std::sync::mpsc::Sender<()>> = Vec::new();
    let mut started: Vec<std::thread::JoinHandle<(usize, usize, Leavings)>> = Vec::new();
    // What: a counter shared by the eight threads, which numbers them in the order they answer.
    // Why:  a command's answer is printed with the place it answered in, and that place is only known when it ends;
    //       the threads are then sorted on this number rather than on the order this control started them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let answered = 0; const next = () => answered++;
    // ```
    let answered: std::sync::Arc<std::sync::atomic::AtomicUsize> =
        std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    for command in 0..COMMANDS_AT_ONCE {
        let (word, held): (std::sync::mpsc::Sender<()>, std::sync::mpsc::Receiver<()>) =
            std::sync::mpsc::channel();
        start.push(word);
        let common_dir: PathBuf = common.clone();
        // A second handle on the shared counter, lent to the thread this loop starts.
        let counter: std::sync::Arc<std::sync::atomic::AtomicUsize> = answered.clone();
        started.push(std::thread::spawn(move || {
            let _let_go: Result<(), std::sync::mpsc::RecvError> = held.recv();
            // The answer itself, and then the place it answered in, which is the moment the answer is known.
            let answer: Leavings =
                queue_the_leavings_a_record_no_longer_names(common_dir.as_path());
            let answered_at: usize = counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            return (answered_at, command, answer);
        }));
    }
    for word in start {
        let _said: Result<(), std::sync::mpsc::SendError<()>> = word.send(());
    }
    let mut answers: Vec<(usize, usize, Leavings)> = Vec::new();
    for command in started {
        answers.push(command.join().expect("a command of this control ended"));
    }
    // The answers in the order the commands answered, which is the order the shared counter numbered them in.
    answers.sort_by_key(|(_answered_at, _command, _answer)| return *_answered_at);
    let mut queued: usize = 0;
    for (_answered_at, _command, answer) in &answers {
        if answer.queued {
            queued += 1;
        }
    }
    // What: one line naming every command's answer and the place it answered in.
    // Why:  the two assertions below are the reds this control was met with, and both need the answers beside the count.
    let said: String = answers_in_answering_order(answers.as_slice());
    assert_eq!(
        queued, 1,
        "one of the {COMMANDS_AT_ONCE} commands queues the delete and no more; the answers were: {said}"
    );
    let records: Vec<(String, PathBuf)> = leaving_records(killed.common.as_path());
    let written: String = std::fs::read_to_string(records[0].1.as_path())
        .expect("the record of the leaving is still there");
    assert!(
        written.contains(format!("tries={MAX_TRIES}").as_str()),
        "the count of attempts is the one the budget allows ({MAX_TRIES}), and the record of the leaving holds: {written}; the answers were: {said}"
    );
    remove(killed.root.as_path());
}

/// What:
///  A leaving whose directory is gone is forgotten,
///  and a repository in which no removal left anything costs one look that finds no folder.
/// Why:
///  Every command of the repository runs this,
///  so the state of an ordinary repository must be the cheapest one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(queueTheLeavingsARecordNoLongerNames(common)).toEqual({ queued: false, said: [] });
/// expect(exists(join(common, LEAVINGS_FOLDER))).toBe(false);
/// ```
#[test]
fn a_repository_in_which_no_removal_left_anything_says_nothing() {
    let root: PathBuf = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture("leaving-none");
    let common: PathBuf = root.join("common");
    std::fs::create_dir(common.as_path()).expect("common");
    let answer: Leavings = queue_the_leavings_a_record_no_longer_names(common.as_path());
    assert!(!answer.queued, "nothing is queued");
    assert!(
        answer.said.is_empty(),
        "and nothing is said: {:?}",
        answer.said
    );
    assert!(
        !common.join(LEAVINGS_FOLDER).exists(),
        "no folder was made either"
    );
    remove(root.as_path());
}
