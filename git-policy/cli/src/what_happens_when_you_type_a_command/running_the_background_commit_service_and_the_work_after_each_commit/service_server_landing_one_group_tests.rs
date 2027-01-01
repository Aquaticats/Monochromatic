//! What:
//!  The journal line a landing group writes for a request it could not admit:
//!  that it names the request,
//!  the file the record's write was refused at,
//!  and the operating system's own answer to that write.
//! Why:
//!  The record settles one race:
//!  a request its client withdrew while the landing thread was stuck in a write is not landed,
//!  so a request whose record cannot be written is answered with a failure and not landed,
//!  and until this control that answer's line said only that,
//!  with no cause.
//!  On 2026-11-12 the disk under the wrapper's state folder was full
//!  while the file system the repository lives on had 559 GiB free,
//!  and the person had to work the cause out from the source and from `df`.
//!  A full file system,
//!  a permission,
//!  a read-only mount,
//!  a quota and a missing folder are five different repairs,
//!  and the operating system's own answer is what tells them apart.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = entriesOf(() => landTheGroup(group)).find((entry) => entry.priority === 'err')?.message;
//! // line names THE_REQUEST, the decision file's path, and the error's own kind and text
//! ```

use super::{
    TheGroupLanding,
    land_the_group,
};
use crate::waits_logs_names_and_checksums_used_everywhere::what_a_commondir_file_says_and_a_ref_name_as_git_printed_it::ref_name::RefName;
use crate::the_background_commit_helper::landing_commits::service_captures::CaptureMemory;
use crate::the_background_commit_helper::landing_commits::service_land_context::LandContext;
use crate::waits_logs_names_and_checksums_used_everywhere::sending_log_entries_to_the_system_journal::journald_native_the_words_of_one_entry::Priority;
use crate::the_background_commit_helper::landing_commits::service_busy::LandingBoard;
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::{
    CommitRequest,
    FailureCode,
    ServiceMessage,
};
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_reply::Reply;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_queue_types_and_send::Queued;
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_shadow_draw::DrawnShadows;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::Arrival;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::collections::HashMap;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{
    Duration,
    Instant,
};

/// The identity the control's one request carries:
/// the name its decision file has,
/// so the line's own sentence can be checked whole.
const THE_REQUEST: &str = "a-request-whose-record-cannot-be-written";

/// What:
///  The mode of a folder that takes no new file,
///  which is what a full file system,
///  a permission and a read-only mount each leave the record's folder as.
/// Why:
///  The control makes the record's own folder refuse the write instead of filling a disk,
///  so the write fails for the reason the issue names and the machine is never touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_NEW_FILES = 0o500; // the owner reads and enters, nobody writes
/// ```
const NO_NEW_FILES: u32 = 0o500;

/// What:
///  The mode the control puts the folder back to,
///  so the fixture can be removed.
/// Why:
///  A folder nothing may write in cannot be emptied,
///  and the fixture's removal would fail with the records still there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OWNER_WRITES_AGAIN = 0o700;
/// ```
const OWNER_WRITES_AGAIN: u32 = 0o700;

/// What:
///  A request whose own paths name no tree of the wrapper's,
///  and no Git directory that exists.
/// Why:
///  The control asks what the admission of a group writes,
///  so nothing of the landing itself may run:
///  a request that names no scratch tree of this worktree removes nothing,
///  and an empty group lands nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aRequest = (): CommitRequest => ({ id: THE_REQUEST, repository: '/nonexistent', ... });
/// ```
fn a_request() -> CommitRequest {
    // What: `PathBuf::from` makes an owning path out of text (the sibling is `&Path`, a borrowed view that a struct
    //       field cannot hold without a lifetime).
    // Why:  every path field of a request owns its value, and these two name a place this control never reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nowhere = '/nonexistent/monochromatic-git-policy-cli-control';
    // ```
    let nowhere: PathBuf = PathBuf::from("/nonexistent/monochromatic-git-policy-cli-control");
    return CommitRequest {
        // What: `String::from` makes an owning text (its sibling is `&str`, a borrowed view).
        // Why:  the field owns the identity the line is checked against.
        id: String::from(THE_REQUEST),
        repository: nowhere.clone(),
        common_dir: nowhere.clone(),
        git_dir: nowhere.clone(),
        // What: `RefName::from_text` wraps a branch name in the type that proves it is one.
        // Why:  a group is keyed by its branch, and a request carries the branch it lands on.
        reference: RefName::from_text("refs/heads/main"),
        // What: `"0".repeat(40)` builds the all-zero commit a request is prepared against (Git's own zero object name).
        // Why:  nothing of this request lands, so the base it names is read by no landing.
        base: "0".repeat(40),
        changes: Vec::new(),
        // What: `String::new()` is an empty owning text.
        // Why:  the message of a request that never lands is read by nothing.
        message: String::new(),
        author: None,
        committer: String::new(),
        amend: false,
        tree: None,
        commit: None,
        cleanup: None,
        index: nowhere.clone(),
        // What: this path is the request's scratch tree, and the service only removes one it made inside the
        //       worktree's own scratch folder.
        // Why:  a path outside that folder names no tree of the wrapper's, so the control's land removes nothing.
        scratch: nowhere.clone(),
        shadow: None,
        captured: 0,
        holder: String::new(),
        programs: None,
        staging: None,
        named_paths: Vec::new(),
    };
}

/// What:
///  The journal line of the one entry a group's admission wrote.
/// Why:
///  The control is about that line and nothing else,
///  so an entry of another priority or a second entry is a finding rather than an input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theLinesOf = (entries: Captured[]): string[] => entries.filter((e) => e.priority === 'err').map((e) => e.message);
/// ```
/// What:
///  The one entry of the err priority a group's admission wrote,
///  as the words a person reads in the journal.
/// Why:
///  The control is about that line and nothing else,
///  so an entry of another priority is not an input here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const errorLines = (entries: Captured[]): string[] => entries.filter((e) => e.priority === 'err').map((e) => e.message);
/// ```
fn error_lines(
    entries: &[crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::Captured]
) -> Vec<String> {
    return entries
        .iter()
        .filter(|entry| return entry.priority == Priority::Error)
        .map(|entry| return entry.message.clone())
        .collect();
}

/// What:
///  A message without the moment every entry carries at its end (`at_ms=<milliseconds>`).
/// Why:
///  The moment is the clock's and says nothing about what the line reports,
///  so the control checks the sentence whole and the moment not at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const withoutTheMoment = (message: string) => message.slice(0, message.lastIndexOf(' at_ms='));
/// ```
fn without_the_moment(message: &str) -> &str {
    return match message.rfind(" at_ms=") {
        Some(at) => &message[..at],
        None => message,
    };
}

/// What:
///  The control:
///  a group of one request whose decision record cannot be written.
/// Why:
///  The record's folder takes no new file,
///  and the write fails as it does on a full or refused file system,
///  so the line the group writes must name the request,
///  the file,
///  and the operating system's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the line names the operating system answer', () => { /* chmod, landTheGroup, read entries, compare the line */ });
/// ```
#[test]
fn the_line_for_a_request_whose_record_cannot_be_written_names_the_operating_systems_answer() {
    // What: `fixture` makes a folder of this thread's own (its name carries the process number and a counter), so
    //       two controls never share one folder.
    // Why:  the journal and the records of one group are the control's own, and a second control's would collide.
    let root: PathBuf =
        monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture("landing-one-group-admission-refused");
    let journal: PathBuf = root.join("journal");
    // What: `&journal` lends the path to the call, which reads it and keeps nothing.
    // Why:  the folder has to exist before the board makes its `busy` folder inside it.
    std::fs::create_dir_all(&journal).expect("the journal folder");
    // What: `LandingBoard::new` is the landing thread's record, and it makes the `busy` folder inside the journal.
    // Why:  the write the control refuses is the board's own decision file.
    let board: Arc<LandingBoard> = LandingBoard::new(journal.clone(), Duration::ZERO);
    // What: `Reply::new` answers a channel and the end a writer task reads.
    // Why:  the group's answer to its client is part of what the control checks, and the channel holds it.
    let (reply, mut answers): (Reply, _) = Reply::new();
    // What: `Box::new` puts the request on the heap behind an owning pointer (its siblings are `Rc` and `Arc`, which
    //       share it; this one is moved into the group and nothing else reads it).
    // Why:  a queued request is a boxed request, so the group owns it.
    let request: Box<CommitRequest> = Box::new(a_request());
    // What: the arrival is when the connection was accepted and how long its line took to arrive.
    // Why:  a queued request carries it, and no landing here reads it.
    let arrival: Arrival = Arrival {
        accepted: Instant::now(),
        read: Duration::ZERO,
    };
    // What: `vec![...]` makes a growable list (its siblings are `&[T]`, a borrowed view, and `[T; N]`, a fixed one).
    // Why:  a group is a list of queued requests, and this one holds the request whose record is refused.
    let group: Vec<Queued> = vec![(request, reply, arrival)];
    // What: `GitContext` names the Git a landing runs and the place it records what that Git answered.
    // Why:  an empty group lands nothing, so this context is never used, but a landing group is handed one.
    let git: GitContext = crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context();
    // What: `LandContext` is what a landing runs with: its Git, its journal and the ceiling of its lock.
    // Why:  the group's admission is decided in the journal the context names.
    let context: LandContext = LandContext {
        git,
        journal: journal.clone(),
        on_objects_written: None,
        lock_ceiling: crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_LOCK_CEILING,
    };
    // What: `DrawnShadows::none_yet` is the stock of a service that has drawn no shadow tree.
    // Why:  an empty group draws and hands out nothing.
    let drawn: Arc<DrawnShadows> = DrawnShadows::none_yet();
    // What: `CaptureMemory::default()` is the empty memory of landed captures.
    // Why:  an empty group records no landed commit.
    let mut captures: CaptureMemory = CaptureMemory::default();
    // What: `HashMap::new()` is an empty hash table (its sibling is `BTreeMap`, which keeps its keys sorted).
    // Why:  a landed request is remembered by identity, and no key order is ever read.
    let mut landed: HashMap<String, String> = HashMap::new();
    let mut seq: u64 = 0;
    // What: `Permissions::from_mode` makes the permission bits of a folder from the Unix mode number.
    // Why:  the record's folder has to refuse a new file, which is what a full disk or a refused write leaves it as.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await chmod(board.directory, NO_NEW_FILES);
    // ```
    std::fs::set_permissions(
        board.directory.as_path(),
        std::fs::Permissions::from_mode(NO_NEW_FILES),
    )
    .expect("make the record's folder take no new file");
    // What: the decision file the board writes, and the same refusal the board's own write meets, made by the control
    //       first.
    // Why:  the words the line must carry are the operating system's, so the control takes them from the system and
    //       never types them: a folder that did not refuse the write fails here, before the line is read.
    let record: PathBuf = board.decision_path(THE_REQUEST);
    let met: std::io::Error =
        std::fs::File::create(record.as_path()).expect_err("the folder takes no new file");
    // What: `entries_of` runs the code and gives the entries it wrote on this thread, which go nowhere else.
    // Why:  the line is what the control reads, and the service's own log would be the journal of a whole unit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = entriesOf(() => landTheGroup(context, group));
    // ```
    let entries = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::capture::entries_of(|| {
        // What: `&context` and `&drawn` lend what the landing only reads, and `&mut` lends what it changes.
        // Why:  the landing keeps its own copy of nothing it is handed.
        let ended: TheGroupLanding = land_the_group(
            &context,
            None,
            None,
            &mut seq,
            group,
            &mut landed,
            &mut captures,
            Duration::ZERO,
            Duration::ZERO,
            &drawn,
            &board,
        );
        assert!(
            matches!(ended, TheGroupLanding::Landed),
            "a group whose only request cannot be admitted lands nothing and goes on"
        );
    });
    std::fs::set_permissions(
        board.directory.as_path(),
        std::fs::Permissions::from_mode(OWNER_WRITES_AGAIN),
    )
    .expect("let the fixture be emptied again");
    let lines: Vec<String> = error_lines(entries.as_slice());
    println!("the lines: {lines:?}");
    assert_eq!(
        lines.len(),
        1,
        "the admission of this one request writes one line: {lines:?}"
    );
    let line: &str = lines[0].as_str();
    // What: the sentence the line must be, built from the request, the record's path and the operating system's own
    //       answer.
    // Why:  the control checks the whole line a person reads and not a word of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = `the request ${THE_REQUEST} could not be admitted to its group (the record of the landing thread cannot be written at ${record}: ${met}, whose kind is ${met.kind()}), so it is answered with a failure and not landed`;
    // ```
    let expected: String = format!(
        "the request {THE_REQUEST} could not be admitted to its group (the record of the landing thread cannot be written at {path}: {met}, whose kind is {kind:?}), so it is answered with a failure and not landed",
        path = record.display(),
        kind = met.kind(),
    );
    println!("the line: {line}");
    assert_eq!(without_the_moment(line), expected, "{line}");
    // The client is told the failure the line says it is told, and nothing of its request landed.
    let answer: ServiceMessage = answers.try_recv().expect("the client is answered");
    assert!(
        matches!(
            answer,
            ServiceMessage::Failed {
                ref id,
                code: FailureCode::Unavailable,
                ..
            } if id == THE_REQUEST
        ),
        "{answer:?}"
    );
    // What: the cause the client prints, built by the service from the folder and the answer the control took from
    //       the system.
    // Why:  the answer is what a person reads, and the folder and the system's own words have to reach it (issue 6289).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(answer.cause).toBe(theRecordThatCouldNotBeWritten(board.directory, met));
    // ```
    let cause: Option<String> = match &answer {
        ServiceMessage::Failed {
            cause,
            ..
        } => cause.clone(),
        other => panic!("the answer is a failure: {other:?}"),
    };
    assert_eq!(
        cause,
        Some(
            crate::the_background_commit_helper::landing_commits::service_busy::the_record_that_could_not_be_written(
                board.directory.as_path(),
                &met
            )
        ),
        "the client is told the folder and the answer the write met: {answer:?}"
    );
    assert!(
        landed.is_empty(),
        "nothing landed: a request whose admission could not be established is not landed"
    );
    // What: `remove` takes the fixture's folder away however the control ends, waiting for a writer that is still
    //       finishing inside it.
    // Why:  a folder left under the build directory is one no later run can tell from its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // remove(root);
    // ```
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove(root.as_path());
}
