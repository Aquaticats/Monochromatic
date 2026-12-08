//! What:
//!  Controls for the field a push record of a moved branch carries while its programs are on their way,
//!  for the rule that keeps a look from claiming such a record,
//!  and for the sentence a command says about one.
//! Why:
//!  The window the field exists for is the one a merge,
//! a cherry-pick,
//! a revert,
//! an applied patch or a pull leaves between writing its push record and waking the service with the programs its push
//!  must run with:
//!  a round that claimed the record in between ran the push with the service's own list,
//!  or stopped a push whose transport was chosen (issue 6332).
//!  Both answers of the rule are controlled here,
//!  because the no a record gets when its command is gone is the one that keeps a killed command's push running.
//!  The two readers of the queue are kept apart here too:
//!  the service's look may ask whether it already holds the values,
//!  and a command's reading may not,
//!  because a command's memory holds none of them (issue 6805).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(programsFromIn(withProgramsFrom(text, thisProcess()))).toBe(thisProcess()); expect(claimAllOf(work, ['push']).claimed).toEqual([])
//! ```

use super::{
    Reading,
    programs_from_in,
    the_look_left_them_waiting,
    this_process,
    waiting_lines,
    waiting_push_line,
    waiting_records,
    with_programs_from,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_holder_and_verdict::proven_gone;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_claim_taking::{
    ClaimsOfALook,
    claim_all_of,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_enqueue::enqueue_waiting_for_its_programs;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_record::{
    Claimed,
    WorkItem,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_state_directories_and_claim_names::{
    PENDING,
    state_directory,
};
use crate::the_background_commit_helper::the_service_program::service_push_programs_held_in_memory::{
    PushPrograms,
    forget,
    held,
    remember,
};
use crate::testing::disposable_test_folders::{
    fixture,
    remove,
};
use crate::testing::test_process_owner::spawn_owned;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// A push record of `git_dir` for one commit of `refs/heads/main`.
fn item(
    git_dir: &Path,
    oid: &str,
) -> WorkItem {
    return WorkItem {
        kind: WorkKind::Push,
        repository: git_dir
            .parent()
            .expect("a Git directory has a parent")
            .to_path_buf(),
        git_dir: git_dir.to_path_buf(),
        branch_ref: String::from("refs/heads/main"),
        oid: String::from(oid),
        parent: String::new(),
        created: String::from("2026-11-01T00:00:00.000Z"),
        tries: 0,
        transport: true,
    };
}

/// A Git directory of this thread's own under a fixture folder.
fn git_directory(label: &str) -> (PathBuf, PathBuf) {
    let root: PathBuf = fixture(label);
    let git_dir: PathBuf = root.join("repo/.git");
    std::fs::create_dir_all(git_dir.as_path()).expect("the Git directory");
    return (root, git_dir);
}

/// What:
///  A record written with the command that owes it programs reads that command back,
///  and one written without a command is the line the queue wrote before this field existed.
/// Why:
///  The rule proves a command gone through the identity the field holds,
///  so a field that does not read back as it was written would either release a live command's record or hold a dead
///  one's for ever.
#[test]
fn a_record_written_with_a_command_reads_that_command_back() {
    let text: String = item(Path::new("/repo/.git"), "0123456789abcdef").encode();
    let command: String = String::from("0123456789abcdef0123456789abcdef/4242/linux:99");
    let named: String = with_programs_from(text.as_str(), command.as_str());
    assert_eq!(programs_from_in(named.as_str()), Some(command.clone()));
    // The item the queue wrote is still the item the record states.
    assert_eq!(
        WorkItem::decode(named.as_str()),
        WorkItem::decode(text.as_str()),
        "the field is added beside the item and never in its place"
    );
    assert_eq!(
        with_programs_from(text.as_str(), ""),
        text,
        "no command writes the line as it was"
    );
    assert_eq!(
        with_programs_from("not a record", command.as_str()),
        "not a record",
        "a text that is not one JSON object gains nothing"
    );
}

/// What:
///  A field that does not name a process is no command,
///  and one naming a process of another boot is a command that is gone.
/// Why:
///  `proven_gone` proves nothing about a text it cannot read,
///  so a record whose field were taken as a command would wait for ever;
///  and the boot part is what keeps a record of a restart from waiting for a process that cannot run.
#[test]
fn a_field_that_names_no_process_is_no_command() {
    let text: String = item(Path::new("/repo/.git"), "abc").encode();
    for field in [
        "",
        "0123456789abcdef",
        "/4242/linux:99",
        "0123456789abcdef/0/linux:99",
        "0123456789abcdef/not-a-number/linux:99",
        "0123456789abcdef/4242/",
    ] {
        let named: String = with_programs_from(text.as_str(), field);
        assert_eq!(
            programs_from_in(named.as_str()),
            None,
            "{field:?} names no command"
        );
    }
    let elsewhere: String = with_programs_from(text.as_str(), "an-earlier-boot/4242/linux:99");
    let command: String =
        programs_from_in(elsewhere.as_str()).expect("a command of an earlier boot reads");
    assert!(
        proven_gone(command.as_str()),
        "a process of an earlier boot cannot run"
    );
}

/// What:
///  The look leaves a push record whose command still lives,
///  and takes it once that command has handed its programs over.
/// Why:
///   This is the window itself:
///  a running service looks while the command that wrote the record is still on its way to the wake,
///  and the same look takes the record when the values are in the service's memory
///  (`push_record_waiting_for_its_programs`).
#[test]
fn the_look_leaves_a_record_that_waits_and_takes_it_once_the_programs_arrive() {
    let (root, git_dir) = git_directory("push-record-waits-for-programs");
    let work: PathBuf = crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_acceptable_records_and_claims::work_directory(
        git_dir.as_path(),
    );
    let item: WorkItem = item(
        git_dir.as_path(),
        "0123456789abcdef0123456789abcdef01234567",
    );
    let id: String = item.id();
    assert_eq!(
        enqueue_waiting_for_its_programs(work.as_path(), &item, this_process().as_str()),
        Ok(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_enqueue::Enqueued::Added)
    );
    // Before the values: the record is left where it is, and the look says which command owes them.
    let before: ClaimsOfALook =
        claim_all_of(work.as_path(), &[WorkKind::Push]).expect("the look lists the queue");
    assert_eq!(
        before.claimed,
        Vec::new(),
        "no round claims a record whose command may still send its programs"
    );
    assert_eq!(before.waiting_for_programs.len(), 1, "one record waits");
    assert_eq!(before.waiting_for_programs[0].item.id(), id);
    assert_eq!(before.waiting_for_programs[0].command, this_process());
    assert!(
        state_directory(work.as_path(), PENDING)
            .join(id.as_str())
            .exists(),
        "the record is still where the queue put it"
    );
    // With the values in the service's memory the same look takes it.
    remember(
        git_dir.as_path(),
        id.as_str(),
        PushPrograms {
            variables: vec![(String::from("PATH"), String::from("/usr/bin"))],
            not_text: Vec::new(),
            transport: true,
        },
    );
    let after: ClaimsOfALook =
        claim_all_of(work.as_path(), &[WorkKind::Push]).expect("the look lists the queue");
    let claimed: &Claimed = after.claimed.first().expect("the record is claimed");
    assert_eq!(claimed.id, id);
    assert!(
        after.waiting_for_programs.is_empty(),
        "nothing waits once the programs are here"
    );
    forget(git_dir.as_path(), id.as_str());
    remove(root.as_path());
}

/// What:
///  A record whose command is gone is claimed as it always was,
///  so a command killed between its record and its wake loses the push nothing.
/// Why:
///  That is the state the record exists for:
///  the record outlives the command,
///  and the push it holds must run even though no programs will ever come with it
///  (`push_record_of_a_moved_branch.rs`).
#[test]
fn a_record_whose_command_ended_is_claimed() {
    let (root, git_dir) = git_directory("push-record-command-gone");
    let work: PathBuf = crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_acceptable_records_and_claims::work_directory(
        git_dir.as_path(),
    );
    // Only a child that outlives the read of its identity has one: a child that has already ended answers "gone".
    let mut child: std::process::Child =
        spawn_owned(std::process::Command::new("sleep").arg("30")).expect("a child starts");
    let birth: String =
        crate::starting_and_watching_programs::which_programs_are_running_and_since_when::telling_one_process_from_a_reused_number::process_birth_identity(i64::from(child.id()))
            .expect("the table is readable")
            .expect("the child runs");
    let _ended = child.kill();
    let _reaped = child.wait();
    let gone: String = format!(
        "{}/{}/{birth}",
        crate::starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::current_boot_id(),
        child.id()
    );
    let item: WorkItem = item(
        git_dir.as_path(),
        "fedcba9876543210fedcba9876543210fedcba98",
    );
    assert_eq!(
        enqueue_waiting_for_its_programs(work.as_path(), &item, gone.as_str()),
        Ok(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_enqueue::Enqueued::Added)
    );
    let look: ClaimsOfALook =
        claim_all_of(work.as_path(), &[WorkKind::Push]).expect("the look lists the queue");
    assert_eq!(
        look.waiting_for_programs,
        Vec::new(),
        "the command is gone, so nothing is owed"
    );
    assert_eq!(
        look.claimed.first().map(|one| return one.id.clone()),
        Some(item.id()),
        "the push runs as it does today"
    );
    assert!(
        held(git_dir.as_path(), item.id().as_str()).is_none(),
        "the service held no programs for it, and still ran it"
    );
    remove(root.as_path());
}

/// What:
///  A record an earlier release wrote names no command and is claimed,
///  and so is one whose command was written without an identity this release can prove.
/// Why:
///  The queue outlives the program that writes to it,
///  so every record that names nothing must keep running as it did;
///  a rule that left those waiting would stop every push of an upgraded repository.
#[test]
fn a_record_that_names_no_command_is_claimed() {
    let (root, git_dir) = git_directory("push-record-no-command");
    let work: PathBuf = crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_acceptable_records_and_claims::work_directory(
        git_dir.as_path(),
    );
    let item: WorkItem = item(
        git_dir.as_path(),
        "00112233445566778899aabbccddeeff00112233",
    );
    crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_enqueue::enqueue(work.as_path(), &item)
        .expect("the record is written as an earlier release wrote it");
    assert_eq!(
        waiting_records(work.as_path()),
        Vec::new(),
        "a record with no command waits for nothing"
    );
    let look: ClaimsOfALook =
        claim_all_of(work.as_path(), &[WorkKind::Push]).expect("the look lists the queue");
    assert_eq!(
        look.claimed.first().map(|one| return one.id.clone()),
        Some(item.id())
    );
    remove(root.as_path());
}

/// What:
///  A look that claims a push record of another kind asks nothing of this rule,
///  and a look whose kinds hold no push leaves a winning push alone.
/// Why:
///   The slow lane claims the kinds that can take minutes,
///  and the rule exists for the pushes alone:
///  a look that answered a wait for a kind it does not claim would keep the service awake for nothing.
#[test]
fn a_look_of_other_kinds_leaves_the_rule_alone() {
    let (root, git_dir) = git_directory("push-record-other-kinds");
    let work: PathBuf = crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_acceptable_records_and_claims::work_directory(
        git_dir.as_path(),
    );
    let item: WorkItem = item(
        git_dir.as_path(),
        "aabbccddeeff00112233445566778899aabbccdd",
    );
    enqueue_waiting_for_its_programs(work.as_path(), &item, this_process().as_str())
        .expect("the record is written");
    let slow: ClaimsOfALook =
        claim_all_of(work.as_path(), &[WorkKind::Review]).expect("the look lists the queue");
    assert_eq!(slow.claimed, Vec::new());
    assert_eq!(
        slow.waiting_for_programs,
        Vec::new(),
        "a look that claims no push answers no wait for one"
    );
    assert!(
        state_directory(work.as_path(), PENDING)
            .join(item.id().as_str())
            .exists(),
        "and the record is still queued for the lane that claims it"
    );
    remove(root.as_path());
}

/// What:
///  The sentence names the push,
///  the process that owes its programs,
///  and what the push does when that command ends,
///  and it counts the records that wait the same way.
/// Why:
///  A push that is not made yet must never be silent,
///  and what a person does next depends on which process owes the programs and on the transport it chose.
#[test]
fn the_sentence_names_the_push_the_process_and_what_happens_when_it_ends() {
    let reading: Reading = Reading {
        item: item(
            Path::new("/repo/.git"),
            "0123456789abcdef0123456789abcdef01234567",
        ),
        command: String::from("0123456789abcdef0123456789abcdef/4242/linux:99"),
        waits: true,
    };
    let said: String = waiting_push_line(&reading);
    assert!(
        said.contains("0123456789abcdef0123456789abcdef01234567"),
        "the sentence names the commit: {said}"
    );
    assert!(said.contains("refs/heads/main"), "and the branch: {said}");
    assert!(
        said.contains("process 4242"),
        "and the process whose programs it waits for: {said}"
    );
    assert!(
        said.contains("GIT_SSH"),
        "and what the stop says when the settings of a chosen transport are gone: {said}"
    );
    assert!(
        !said.contains("no service"),
        "it never claims no service looked, because a look is what left the record: {said}"
    );
    let more: Vec<String> = waiting_lines(&[reading.clone(), reading.clone()]);
    assert_eq!(more.len(), 2, "one push is named and the rest counted");
    assert!(
        more[1].contains("1 more push"),
        "the count names how many wait the same way: {:?}",
        more[1]
    );
    assert_eq!(waiting_lines(&[]), Vec::<String>::new(), "nothing to say");
}

/// What:
///  The journal line names the records a look left and says when it looks again.
/// Why:
///   The look's own answer is the only place a reader of the journal learns why a push nobody ran is not a push nobody
///   saw,
///   and a control of the order reads it there.
#[test]
fn the_journal_line_names_the_record_and_the_next_look() {
    let reading: Reading = Reading {
        item: item(
            Path::new("/repo/.git"),
            "0123456789abcdef0123456789abcdef01234567",
        ),
        command: String::from("0123456789abcdef0123456789abcdef/4242/linux:99"),
        waits: true,
    };
    let said: String =
        the_look_left_them_waiting(std::slice::from_ref(&reading), Duration::from_secs(5));
    assert!(
        said.contains(reading.item.id().as_str()),
        "the line names the record: {said}"
    );
    assert!(said.contains("process 4242"), "and its command: {said}");
    assert!(
        said.contains("5 seconds"),
        "and the look it asks for: {said}"
    );
    assert!(
        said.contains("1 push record"),
        "and how many it left: {said}"
    );
}
/// What:
///  A command's reading of a push record answers only what a command can prove,
///  beside the service's own look at the same record,
///  which claims it because the values are in the memory that look reads.
/// Why:
///   The values a push runs with are the memory of the service process that will run it,
///  and the list a command reads is that of whatever process calls it,
///  which holds nothing for its whole life
///  (`service_push_programs_held_in_memory`).
///  So the service's claim below is this control's positive arm:
///  it proves the values were in the memory a look reads,
///  and the command's reading of the same record still waits,
///  because a command that answered otherwise would be answering a question it cannot ask (issue 6805).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// remember(gitDir, id, programs); expect(waitingRecords(work).map(r => r.item.id())).toEqual([id]); expect(claimAllOf(work, ['push']).claimed[0].id).toBe(id);
/// ```
#[test]
fn a_command_reads_a_record_as_the_command_that_owes_it_and_never_as_the_services_memory() {
    let (root, git_dir) = git_directory("push-record-a-command-cannot-see-the-values");
    let work: PathBuf = crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_acceptable_records_and_claims::work_directory(
        git_dir.as_path(),
    );
    let item: WorkItem = item(
        git_dir.as_path(),
        "5f5f5f5f5f5f5f5f5f5f5f5f5f5f5f5f5f5f5f5f",
    );
    let id: String = item.id();
    assert_eq!(
        enqueue_waiting_for_its_programs(work.as_path(), &item, this_process().as_str()),
        Ok(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_enqueue::Enqueued::Added)
    );
    // This process stands in for the service: the values are in the memory a service's look reads.
    remember(
        git_dir.as_path(),
        id.as_str(),
        PushPrograms {
            variables: vec![(String::from("PATH"), String::from("/usr/bin"))],
            not_text: Vec::new(),
            transport: true,
        },
    );
    // What a command reads: the record waits, because no command can see that memory.
    let by_a_command: Vec<String> = waiting_records(work.as_path())
        .iter()
        .map(|reading| {
            return reading.item.id();
        })
        .collect();
    assert_eq!(
        by_a_command,
        vec![id.clone()],
        "a command reads the record as waiting while the command that owes it the programs lives"
    );
    // What the service reads of the same memory: the record is claimed like any other.
    let by_the_service: ClaimsOfALook =
        claim_all_of(work.as_path(), &[WorkKind::Push]).expect("the look lists the queue");
    assert_eq!(
        by_the_service.claimed.first().map(|one| {
            return one.id.clone();
        }),
        Some(id.clone()),
        "the service holds the values, so this look claims the record, and the command's answer above never moved"
    );
    forget(git_dir.as_path(), id.as_str());
    remove(root.as_path());
}

/// What:
///  The line a command prints says when the push runs,
///  and never that the commit service has not been handed the programs.
/// Why:
///   A person reads this line while the service may already hold those values and be one look away from running the push,
///  and a command cannot see them,
///  so a sentence saying they had not been handed over would be false in exactly that state;
///  what holds in every state is that the push runs once the values arrive or once the command that owes them ends (issue 6805).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = waitingLines(waitingRecords(work))[0]; expect(said).not.toContain('has not handed them over yet'); expect(said).toContain('once that command ends');
/// ```
#[test]
fn the_line_a_command_says_claims_nothing_about_what_the_service_holds() {
    let (root, git_dir) = git_directory("push-record-line-claims-nothing");
    let work: PathBuf = crate::the_background_commit_helper::after_commit_work_of_the_service::service_work_acceptable_records_and_claims::work_directory(
        git_dir.as_path(),
    );
    let item: WorkItem = item(
        git_dir.as_path(),
        "6a6a6a6a6a6a6a6a6a6a6a6a6a6a6a6a6a6a6a6a",
    );
    assert_eq!(
        enqueue_waiting_for_its_programs(work.as_path(), &item, this_process().as_str()),
        Ok(crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::work_left_for_the_service_to_finish_later::work_item_enqueue::Enqueued::Added)
    );
    // The values are in the memory this process stands in for the service with, which no line of a command may speak about.
    remember(
        git_dir.as_path(),
        item.id().as_str(),
        PushPrograms {
            variables: vec![(String::from("PATH"), String::from("/usr/bin"))],
            not_text: Vec::new(),
            transport: true,
        },
    );
    let said: Vec<String> = waiting_lines(waiting_records(work.as_path()).as_slice());
    assert_eq!(said.len(), 1, "the record is named once: {said:?}");
    assert!(
        !said[0].contains("has not handed them over yet"),
        "a command never says what the service's memory holds, because it cannot read it: {}",
        said[0]
    );
    assert!(
        said[0]
            .contains("runs once those programs have been handed over or once that command ends"),
        "it says when the push runs, which is the rule in every state: {}",
        said[0]
    );
    forget(git_dir.as_path(), item.id().as_str());
    remove(root.as_path());
}
