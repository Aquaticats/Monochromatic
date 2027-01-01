//! Controls of what a command says about a queued push while a service is,
//! or is not,
//! at work on its repository.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! claimAnEarlierPush(); expect(said()).toContain('waits behind the push of'); killTheClaimant(); expect(said()).not.toContain('waits behind');
//! ```

use super::{
    PUSH_QUEUED_AFTER,
    SaidBefore,
    doctor_queued_push_lines,
    queued_push_notices,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::service_handoff_push_notices::held_push_notices_naming_released;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::claim_next_of;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_enqueue::enqueue;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
use crate::asking_the_commit_service_to_save_a_commit::sending_a_commit_request_to_the_service_and_starting_it::held_push_release_wakes_the_service::{
    WakeAnswer,
    WakeTheService,
};
use crate::pushing_after_a_commit_and_pushing_by_hand::pushing_what_the_commit_service_saved::held_push_commit_on_the_remote::{
    OnTheRemote,
    RemoteRecord,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::{
    CopyOwner,
    copy_owner_of_process,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::WorkKind;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_state_directories_and_claim_names::{
    PENDING,
    state_directory,
};
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned;
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use std::cell::Cell;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Child,
    Command,
    Stdio,
};
use std::time::{
    Duration,
    SystemTime,
};

/// The commit whose push a service takes first.
const EARLIER: &str = "0123456789abcdef0123456789abcdef01234567";
/// The commit whose push waits.
const LATER: &str = "89abcdef0123456789abcdef0123456789abcdef";

/// A service that answers the wake as it is told to,
/// and counts the wakes.
struct Answers {
    answer: WakeAnswer,
    asked: Cell<usize>,
}

impl WakeTheService for Answers {
    fn wake(
        &self,
        _git_dir: &Path,
    ) -> WakeAnswer {
        self.asked.set(self.asked.get() + 1);
        return self.answer.clone();
    }

    fn forget_programs(
        &self,
        _git_dir: &Path,
        _records: &[String],
    ) {
    }
}

fn answering(answer: WakeAnswer) -> Answers {
    return Answers {
        answer,
        asked: Cell::new(0),
    };
}

fn no_service() -> Answers {
    return answering(WakeAnswer::NoService {
        why: String::from("the service did not start"),
    });
}

/// A remote that holds nothing.
struct RemoteHoldsNothing;

impl RemoteRecord for RemoteHoldsNothing {
    fn on_the_remote(
        &self,
        _reference: &str,
        _commit: &str,
    ) -> OnTheRemote {
        return OnTheRemote::NotThere;
    }
}

/// A remote look during which a service claims the waiting record.
struct ClaimedDuringTheLook<'a>(&'a Path);

impl RemoteRecord for ClaimedDuringTheLook<'_> {
    fn on_the_remote(
        &self,
        _reference: &str,
        _commit: &str,
    ) -> OnTheRemote {
        claim_the_oldest(self.0);
        return OnTheRemote::NotThere;
    }
}

/// A repository directory with a queue in it.
struct Queue {
    root: PathBuf,
    git_dir: PathBuf,
    work: PathBuf,
}

fn queue(name: &str) -> Queue {
    let root: PathBuf = fixture(name);
    let git_dir: PathBuf = root.join("git-dir");
    std::fs::create_dir_all(git_dir.as_path()).expect("a git directory");
    let work: PathBuf = work_directory(git_dir.as_path());
    return Queue {
        root,
        git_dir,
        work,
    };
}

/// Queues the push of `commit` and dates it `age` ago.
fn queued(
    queue: &Queue,
    commit: &str,
    age: Duration,
) -> String {
    let item: WorkItem = WorkItem {
        kind: WorkKind::Push,
        oid: commit.to_string(),
        repository: queue.root.clone(),
        git_dir: queue.git_dir.clone(),
        branch_ref: String::from("refs/heads/main"),
        parent: String::new(),
        created: String::new(),
        tries: 0,
        transport: false,
    };
    enqueue(queue.work.as_path(), &item).expect("the push record is queued");
    let path: PathBuf = state_directory(queue.work.as_path(), PENDING).join(item.id());
    std::fs::File::options()
        .write(true)
        .open(path.as_path())
        .expect("the pending record")
        .set_modified(SystemTime::now() - age)
        .expect("the record is aged");
    return item.id();
}

fn claim_the_oldest(work: &Path) {
    claim_next_of(work, &ClaimTime::read(), &[WorkKind::Push])
        .expect("a claim")
        .expect("there is a record to claim");
}

/// The one folder that names the claimant of this queue's claims.
fn claimant_folder(work: &Path) -> PathBuf {
    return std::fs::read_dir(work.join("claimants"))
        .expect("the claimants")
        .flatten()
        .next()
        .expect("one claimant")
        .path();
}

fn a_process() -> (Child, CopyOwner) {
    let child: Child = spawn_owned(Command::new("sleep").arg("30")).expect("a child starts");
    let owner: CopyOwner = copy_owner_of_process(child.id()).expect("its name");
    return (child, owner);
}

fn end(mut child: Child) {
    let _killed = child.kill();
    let _waited = wait_within(child, FIXTURE_GIT_BOUND);
}

/// What a command named `command` says,
/// with nothing released before.
fn said_by(
    queue: &Queue,
    wake: &Answers,
    command: Option<&str>,
) -> Vec<String> {
    let named = || return command.map(str::to_string);
    return queued_push_notices(
        queue.git_dir.as_path(),
        SystemTime::now(),
        &RemoteHoldsNothing,
        wake,
        &SaidBefore {
            released: &[],
            command: &named,
        },
    );
}

/// Longer than the bound the line waits for,
/// and than the look a service takes.
const WAITED: Duration = Duration::from_secs(PUSH_QUEUED_AFTER.as_secs() + 6);

/// The one line said.
fn the_line(said: Vec<String>) -> String {
    assert_eq!(said.len(), 1, "one line: {said:?}");
    return said[0].clone();
}

#[test]
fn a_push_behind_one_a_running_service_holds_is_said_to_wait_behind_it() {
    let queue: Queue = queue("waits-behind");
    queued(&queue, EARLIER, WAITED);
    claim_the_oldest(queue.work.as_path());
    queued(&queue, LATER, WAITED);
    // Even a wake that got no answer says nothing against a claim whose holder runs.
    let line: String = the_line(said_by(&queue, &no_service(), None));
    assert!(line.contains(LATER), "{line}");
    assert!(
        line.contains(format!("waits behind the push of {EARLIER}").as_str()),
        "{line}"
    );
    assert!(line.contains("refs/heads/main"), "{line}");
    assert!(line.contains("its last sign of life: "), "{line}");
    assert!(line.contains("needs no further commit"), "{line}");
    assert!(line.contains("has waited"), "{line}");
    assert!(!line.contains("no service"), "{line}");
    assert!(!line.contains("no commit service"), "{line}");
    remove(queue.root.as_path());
}

#[test]
fn a_push_a_running_service_read_the_wake_for_is_said_so_however_long_it_waited() {
    let queue: Queue = queue("waits-seen");
    queued(&queue, LATER, Duration::from_secs(600));
    let wake: Answers = answering(WakeAnswer::Read);
    let line: String = the_line(said_by(&queue, &wake, None));
    assert!(line.contains("has just read this command's wake"), "{line}");
    assert!(line.contains("has not taken it up yet"), "{line}");
    assert!(!line.contains("waits behind"), "{line}");
    assert!(!line.contains("no service has looked"), "{line}");
    assert_eq!(
        wake.asked.get(),
        1,
        "one wake, the one the command made already"
    );
    remove(queue.root.as_path());
}

#[test]
fn a_push_no_service_took_is_said_with_what_was_met() {
    let queue: Queue = queue("waits-unserved");
    queued(&queue, LATER, WAITED);
    let none: String = the_line(said_by(&queue, &no_service(), None));
    assert!(
        none.contains("no service has looked at this repository since the record was written"),
        "{none}"
    );
    assert!(none.contains("no commit service took it"), "{none}");
    assert!(none.contains("the service did not start"), "{none}");
    assert!(
        none.contains("git monochromatic-git-policy-cli service status"),
        "{none}"
    );
    assert!(
        none.contains("a push you make of refs/heads/main sends it"),
        "{none}"
    );
    let unread: String = the_line(said_by(
        &queue,
        &answering(WakeAnswer::NotRead {
            why: String::from("the wake stands unread"),
        }),
        None,
    ));
    assert!(unread.contains("cannot be told"), "{unread}");
    assert!(unread.contains("the wake stands unread"), "{unread}");
    assert!(unread.contains("has not taken it up yet"), "{unread}");
    assert!(!unread.contains("no service has looked"), "{unread}");
    let unasked: String = the_line(said_by(&queue, &answering(WakeAnswer::NoWayToAsk), None));
    assert!(unasked.contains("cannot be told"), "{unasked}");
    assert!(unasked.contains("no way to reach one"), "{unasked}");
    assert!(!unasked.contains("no service has looked"), "{unasked}");
    remove(queue.root.as_path());
}

#[test]
fn a_claim_left_by_a_killed_service_is_no_push_in_hand() {
    let queue: Queue = queue("waits-killed");
    queued(&queue, EARLIER, WAITED);
    claim_the_oldest(queue.work.as_path());
    queued(&queue, LATER, WAITED);
    let folder: PathBuf = claimant_folder(queue.work.as_path());
    let (service, owner) = a_process();
    end(service);
    std::fs::write(folder.join("process"), owner.token()).expect("an ended claimant");
    let gone: String = the_line(said_by(&queue, &no_service(), None));
    assert!(!gone.contains("waits behind"), "{gone}");
    assert!(
        gone.contains("no service has looked at this repository since the record was written"),
        "{gone}"
    );
    assert!(gone.contains("no commit service took it"), "{gone}");
    assert!(!gone.contains("is being made"), "{gone}");
    // The push program it started may outlive it; that is not a service pushing either.
    let (program, running) = a_process();
    std::fs::write(folder.join("push-0"), running.token()).expect("the program's record");
    let orphan: String = the_line(said_by(&queue, &no_service(), None));
    assert!(!orphan.contains("waits behind"), "{orphan}");
    assert!(!orphan.contains("is being made"), "{orphan}");
    end(program);
    remove(queue.root.as_path());
}

#[test]
fn a_claim_whose_holder_cannot_be_judged_is_said_as_that() {
    let queue: Queue = queue("waits-unjudged");
    queued(&queue, EARLIER, WAITED);
    claim_the_oldest(queue.work.as_path());
    queued(&queue, LATER, WAITED);
    std::fs::remove_file(claimant_folder(queue.work.as_path()).join("process"))
        .expect("the claimant's name goes");
    let line: String = the_line(said_by(&queue, &answering(WakeAnswer::Read), None));
    assert!(!line.contains("waits behind"), "{line}");
    assert!(
        line.contains(
            format!("whether the push of {EARLIER} is being made cannot be told").as_str()
        ),
        "{line}"
    );
    remove(queue.root.as_path());
}

#[test]
fn a_record_a_service_claims_while_it_is_looked_at_is_not_said_to_wait() {
    let queue: Queue = queue("waits-claimed-meanwhile");
    queued(&queue, LATER, WAITED);
    let said: Vec<String> = queued_push_notices(
        queue.git_dir.as_path(),
        SystemTime::now(),
        &ClaimedDuringTheLook(queue.work.as_path()),
        &no_service(),
        &SaidBefore::nothing(),
    );
    assert!(said.is_empty(), "{said:?}");
    remove(queue.root.as_path());
}

/// A service that claims the oldest record as soon as it is woken.
struct ClaimsWhenWoken<'a>(&'a Path);

impl WakeTheService for ClaimsWhenWoken<'_> {
    fn wake(
        &self,
        _git_dir: &Path,
    ) -> WakeAnswer {
        claim_the_oldest(self.0);
        return WakeAnswer::Read;
    }

    fn forget_programs(
        &self,
        _git_dir: &Path,
        _records: &[String],
    ) {
    }
}

#[test]
fn a_claim_the_wake_itself_brings_about_does_not_silence_the_line() {
    let queue: Queue = queue("waits-claimed-by-the-wake");
    queued(&queue, LATER, WAITED);
    let line: String = the_line(queued_push_notices(
        queue.git_dir.as_path(),
        SystemTime::now(),
        &RemoteHoldsNothing,
        &ClaimsWhenWoken(queue.work.as_path()),
        &SaidBefore::nothing(),
    ));
    assert!(line.contains("has just read this command's wake"), "{line}");
    remove(queue.root.as_path());
}

#[test]
fn the_doctor_names_a_living_claims_branch_and_since_when_it_ran() {
    let queue: Queue = queue("waits-doctor-behind");
    queued(&queue, EARLIER, WAITED);
    claim_the_oldest(queue.work.as_path());
    queued(&queue, LATER, WAITED);
    let lines: Vec<String> = doctor_queued_push_lines(queue.git_dir.as_path(), SystemTime::now());
    assert_eq!(lines.len(), 1, "one line: {lines:?}");
    assert!(lines[0].contains(LATER), "{}", lines[0]);
    assert!(
        lines[0].contains(format!("waits behind the push of {EARLIER}").as_str()),
        "{}",
        lines[0]
    );
    assert!(lines[0].contains("refs/heads/main"), "{}", lines[0]);
    assert!(lines[0].contains("its last sign of life: "), "{}", lines[0]);
    remove(queue.root.as_path());
}

#[test]
fn the_doctor_names_a_living_service_and_no_service_alike() {
    let queue: Queue = queue("waits-doctor-service");
    queued(&queue, LATER, WAITED);
    let instance: String =
        crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::instance_of(
            queue.git_dir.as_path(),
        );
    let mut service: Child = spawn_owned(
        Command::new("sh")
            .args([
                "-c",
                "read line",
                "service",
                "run",
                "--instance",
                instance.as_str(),
            ])
            .stdin(Stdio::piped()),
    )
    .expect("a stand-in service starts");
    let living: Vec<String> = doctor_queued_push_lines(queue.git_dir.as_path(), SystemTime::now());
    let _killed = service.kill();
    let _waited = wait_within(service, FIXTURE_GIT_BOUND);
    let alive: String = living.join("\n");
    assert!(alive.contains("has not taken it up yet"), "{alive}");
    assert!(
        alive.contains(format!("has waited {} seconds", WAITED.as_secs()).as_str()),
        "{alive}"
    );
    assert!(!alive.contains("no service has looked"), "{alive}");
    let gone: Vec<String> = doctor_queued_push_lines(queue.git_dir.as_path(), SystemTime::now());
    let none: String = gone.join("\n");
    assert!(
        none.contains("no service has looked at this repository since the record was written"),
        "{none}"
    );
    assert!(
        none.contains("git monochromatic-git-policy-cli service status"),
        "{none}"
    );
    remove(queue.root.as_path());
}

#[test]
fn one_command_is_told_once_and_told_again_when_the_answer_changes() {
    let queue: Queue = queue("waits-told-once");
    queued(&queue, LATER, WAITED);
    let read: Answers = answering(WakeAnswer::Read);
    assert_eq!(said_by(&queue, &read, Some("one")).len(), 1);
    assert_eq!(said_by(&queue, &read, Some("one")), Vec::<String>::new());
    assert_eq!(read.asked.get(), 2, "the service is still woken");
    assert_eq!(
        said_by(&queue, &no_service(), Some("one")).len(),
        1,
        "another answer"
    );
    assert_eq!(
        said_by(&queue, &no_service(), Some("two")).len(),
        1,
        "another command"
    );
    assert_eq!(said_by(&queue, &no_service(), None).len(), 1);
    assert_eq!(
        said_by(&queue, &no_service(), None).len(),
        1,
        "an unnamed command is told"
    );
    remove(queue.root.as_path());
}

#[test]
fn a_push_released_by_this_command_is_not_named_a_second_time() {
    let queue: Queue = queue("waits-released");
    let id: String = queued(&queue, LATER, WAITED);
    let wake: Answers = answering(WakeAnswer::Read);
    let released: Vec<String> = vec![id];
    let said: Vec<String> = queued_push_notices(
        queue.git_dir.as_path(),
        SystemTime::now(),
        &RemoteHoldsNothing,
        &wake,
        &SaidBefore {
            released: released.as_slice(),
            command: &|| return None,
        },
    );
    assert!(said.is_empty(), "{said:?}");
    remove(queue.root.as_path());
}

#[test]
fn a_queue_with_no_waiting_push_asks_nothing() {
    let queue: Queue = queue("waits-nothing");
    queued(&queue, EARLIER, WAITED);
    claim_the_oldest(queue.work.as_path());
    queued(&queue, LATER, Duration::ZERO);
    let wake: Answers = no_service();
    let asked = || -> Option<String> { panic!("no line is about to be said") };
    let said: Vec<String> = queued_push_notices(
        queue.git_dir.as_path(),
        SystemTime::now(),
        &RemoteHoldsNothing,
        &wake,
        &SaidBefore {
            released: &[],
            command: &asked,
        },
    );
    assert!(said.is_empty(), "{said:?}");
    assert_eq!(wake.asked.get(), 0);
    remove(queue.root.as_path());
}

#[test]
fn a_released_hold_names_the_record_it_said_as_queued() {
    let queue: Queue = queue("waits-nothing-held");
    let said = held_push_notices_naming_released(
        queue.git_dir.as_path(),
        &RemoteHoldsNothing,
        &answering(WakeAnswer::Read),
    );
    assert!(said.lines.is_empty() && said.released.is_empty());
    remove(queue.root.as_path());
}
