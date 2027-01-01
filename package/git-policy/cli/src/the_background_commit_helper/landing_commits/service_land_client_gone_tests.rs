//! Controls for a commit whose client is gone before it lands:
//! the commit is not made,
//! and the rest of the batch still lands.
//! Why:
//!  The person's own words for a commit that is not made are "nothing lands later by itself",
//!  and native Git makes none when its command was ended,
//!  so a request nobody is waiting for answers nothing and makes nothing
//!  (`SPEC.md`,
//! "The commit protocol").

use super::tests::{
    World,
    plant_lock,
    request,
    world,
};
use super::*;
use crate::the_background_commit_helper::landing_commits::service_land_outcomes::Outcome;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::{
    Announce,
    Announcer,
};
use monochromatic_starting_and_watching_programs::holding_a_child_waiting_for_it_and_reading_an_open_file_through_it::child_waited_for_within_a_ceiling::wait_within;
use crate::the_background_commit_helper::landing_commits::service_journal_file_names::OPEN_EXTENSION;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::remove;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::query_bounds::FIXTURE_GIT_BOUND;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::git_text;
use std::path::Path;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// How long the holder this control started is waited for once it has been told to let go.
/// Why:
///  `FIXTURE_GIT_BOUND`,
///  the bound the crate gives one child a control waits on,
///  and the measurement that sizes it is the same one:
///  the longest disk stall one `fsync` of a trivial command showed on this host is 4.74 s
///  (`doc/troubleshooting/native-binary-tests-hit-the-shared-bound-under-host-load.md`),
///  so sixty seconds is more than ten times it.
///  The holder is a shell script that lets go the moment its release file appears,
///  so only a hang reaches this bound.
const A_CHILD_ENDS_WITHIN: std::time::Duration = FIXTURE_GIT_BOUND;

/// What:
///  An announcer whose client is gone from the first ask on.
/// Why:
///  It is the state a killed command leaves:
/// the service's channel to it is closed,
///  so nothing reads an answer.
struct Gone;

impl Announcer for Gone {
    fn announce(
        &self,
        _note: Announce,
    ) {
    }

    fn client_is_gone(
        &self,
        _place: usize,
    ) -> bool {
        return true;
    }
}

/// What:
///  An announcer whose first request is gone and whose other requests are there.
/// Why:
///  It is the batch whose first client was killed and whose second one still waits.
struct GoneFirst;

impl Announcer for GoneFirst {
    fn announce(
        &self,
        _note: Announce,
    ) {
    }

    fn client_is_gone(
        &self,
        place: usize,
    ) -> bool {
        return place == 0;
    }
}

/// What:
///  An announcer whose client goes away once the landing has started,
///  which is the person's interrupt while a commit waits,
///  and that lets another program's index lock go when the landing says what it waits for.
/// Why:
///  The interrupt lands in the wait for the lock,
///  which is the stretch the landing has to ask again in:
///  the first ask happens before the objects are written and answers that the client is there,
///  and every ask after it answers that it is gone.
///  The lock is let go at the notice,
///  so the control ends by itself and waits for no sleep.
struct GoingAwayAfterTheFirstAsk {
    /// How many times the landing asked whether the client is there.
    asked: AtomicUsize,
    /// The file whose appearance tells the holder of the lock to let go.
    release: PathBuf,
}

impl Announcer for GoingAwayAfterTheFirstAsk {
    fn announce(
        &self,
        note: Announce,
    ) {
        if matches!(note, Announce::Waiting(_)) {
            let _told = std::fs::write(self.release.as_path(), b"let go\n");
        }
    }

    fn client_is_gone(
        &self,
        _place: usize,
    ) -> bool {
        return self.asked.fetch_add(1, Ordering::SeqCst) > 0;
    }
}

/// What:
///  A program of this test that takes the worktree's index lock and keeps it,
///  with the lock and the program that holds it.
/// Why:
///   A lock nothing holds is removed by the landing's own rule,
/// so only a lock a live program holds makes the wait last.
///  The caller waits for the program,
///  because a child nothing waits for is a process this test left behind.
fn hold_the_index(
    world: &World,
    release: &Path,
) -> (PathBuf, std::process::Child) {
    let lock: PathBuf = world.repo.join(".git/index.lock");
    let script: PathBuf = world.root.join("hold-the-index.sh");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::fixture_executable::executable(
        script.as_path(),
        b"#!/bin/sh\nexec 9>\"$1\"\nwhile [ ! -e \"$2\" ]; do /usr/bin/sleep 0.02; done\nrm -f \"$1\"\n".as_slice(),
    );
    let holder: std::process::Child = monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::test_process_owner::spawn_owned(
        std::process::Command::new(script.as_path())
            .arg(lock.as_path())
            .arg(release),
    )
    .expect("the holder of the index runs");
    let began: std::time::Instant = std::time::Instant::now();
    while !lock.exists() {
        assert!(
            began.elapsed() < std::time::Duration::from_secs(60),
            "the holder did not take {}",
            lock.display()
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    return (lock, holder);
}

/// A commit whose client is gone before anything is written is not made:
/// the worktree,
/// the index and the branch are as they were,
/// and no record of the batch is left for the next command to read.
#[test]
fn a_commit_whose_client_is_gone_is_not_made() {
    let world: World = world("land-client-gone");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let asked: CommitRequest = request(&world, "gone", "gone.txt", "gone\n");
    let outcomes = land_batch_announcing(&world.context, 1, std::slice::from_ref(&asked), &Gone)
        .expect("nothing fails: nothing lands");
    assert_eq!(
        outcomes,
        vec![Outcome::ClientGone],
        "the request makes no commit"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        base,
        "the branch did not move"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--short"]),
        "?? gone.txt",
        "the worktree is as it was"
    );
    assert!(
        !crate::the_background_commit_helper::landing_commits::service_journal_file_names::batch_path(
            world.context.journal.as_path(),
            1,
            OPEN_EXTENSION
        )
        .exists(),
        "no batch is left open"
    );
    assert!(
        !crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::path_of(
            world.repo.join(".git").as_path(),
            1
        )
        .exists(),
        "a batch that did not land owes nothing"
    );
    remove(world.root.as_path());
}

/// The person interrupts a commit that waits for another program's index lock:
/// the commit is not made,
/// so nothing lands after the interrupt,
/// and every record the attempt took is given back.
#[test]
fn a_commit_whose_client_goes_away_while_the_index_lock_is_waited_for_is_not_made() {
    let world: World = world("land-client-gone-while-waiting");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let asked: CommitRequest = request(&world, "interrupted", "interrupted.txt", "interrupted\n");
    let release: PathBuf = world.root.join("release-the-index");
    let (_lock, holder): (PathBuf, std::process::Child) = hold_the_index(&world, release.as_path());
    let announce: GoingAwayAfterTheFirstAsk = GoingAwayAfterTheFirstAsk {
        asked: AtomicUsize::new(0),
        release,
    };
    let outcomes =
        land_batch_announcing(&world.context, 1, std::slice::from_ref(&asked), &announce)
            .expect("nothing fails: nothing lands");
    assert_eq!(
        outcomes,
        vec![Outcome::ClientGone],
        "the wait ended with the client gone, and no commit was made"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        base,
        "the branch did not move"
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["status", "--short"]),
        "?? interrupted.txt",
        "the worktree is as it was"
    );
    assert!(
        !crate::the_background_commit_helper::landing_commits::service_journal_file_names::batch_path(
            world.context.journal.as_path(),
            1,
            OPEN_EXTENSION
        )
        .exists(),
        "the batch the wait took is given back"
    );
    assert!(
        !crate::what_a_landed_commit_owes_the_index::the_record_of_an_owed_index_update::path_of(
            world.repo.join(".git").as_path(),
            1
        )
        .exists(),
        "a batch that did not land owes nothing"
    );
    let _waited = wait_within(holder, A_CHILD_ENDS_WITHIN);
    remove(world.root.as_path());
}

/// What:
///  The rest of a batch lands when one of its clients is gone.
/// Why:
///  One person's interrupt must not cost another person's commit:
///  the batch is built again from the requests whose clients are still there.
///  The commit written for a gone client would also be published by the next push of the branch,
///  so no branch may name it.
#[test]
fn the_rest_of_a_batch_lands_when_one_of_its_clients_is_gone() {
    let world: World = world("land-client-gone-among-others");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let first: CommitRequest = request(&world, "first", "first.txt", "first\n");
    let second: CommitRequest = request(&world, "second", "second.txt", "second\n");
    let outcomes = land_batch_announcing(&world.context, 1, &[first, second], &GoneFirst)
        .expect("the second lands");
    assert_eq!(
        outcomes[0],
        Outcome::ClientGone,
        "the commit of the client that is gone is not made"
    );
    let Outcome::Landed {
        commit,
    } = &outcomes[1]
    else {
        panic!("{:?}", outcomes[1])
    };
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["log", "--format=%s", format!("{base}..HEAD").as_str()]
        ),
        "message of second",
        "the rest of the batch is one commit"
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["ls-tree", "--name-only", commit.as_str()]
        ),
        "second.txt",
        "the gone client's file is in no commit"
    );
    remove(world.root.as_path());
}

/// What:
///  A batch whose only request belongs to a client that is gone makes no commit,
///  answers nothing,
///  and leaves that request's tree to the sweep.
/// Why:
///   The group drops such a request before it numbers a batch (`land_group`),
///  so a client that went away costs no landing at all;
///  the tree stays because a client that reconnects sends the same request again and reads it,
///  and the sweep takes it by age otherwise.
#[test]
fn a_batch_whose_client_is_gone_makes_no_commit() {
    use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_reply::Reply;
    use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_land_group::land_group;
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::Arrival;
    use crate::the_background_commit_helper::landing_commits::service_captures::CaptureMemory;
    let world: World = world("land-group-client-gone");
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let asked: CommitRequest = request(&world, "gone", "gone.txt", "gone\n");
    let (reply, messages) = Reply::new();
    // The client is gone: the task that writes its connection ended, so nothing reads what the landing would answer.
    drop(messages);
    let group: Vec<crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_server_queue_types_and_send::Queued> = vec![(
        Box::new(asked),
        reply,
        Arrival {
            accepted: std::time::Instant::now(),
            read: std::time::Duration::ZERO,
        },
    )];
    let mut seq: u64 = 0;
    let mut landed: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut captures: CaptureMemory = CaptureMemory::default();
    let mut handed_back: std::collections::HashSet<String> = std::collections::HashSet::new();
    land_group(
        &world.context,
        None,
        None,
        &mut seq,
        group,
        &mut landed,
        &mut captures,
        crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::WAITING_NOTICE_AFTER,
        crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_WATCH_NOTE_CEILING,
        &mut handed_back,
        &crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_shadow_draw::DrawnShadows::none_yet(),
    );
    assert_eq!(
        git_text(world.repo.as_path(), &["rev-parse", "HEAD"]),
        base,
        "the branch did not move"
    );
    assert_eq!(
        seq, 0,
        "no batch number is taken for a request nobody waits for"
    );
    assert!(
        landed.is_empty(),
        "no commit of a client that is gone is remembered as landed: {landed:?}"
    );
    assert!(
        handed_back.contains("gone"),
        "the tree stays for a client that reconnects: {handed_back:?}"
    );
    remove(world.root.as_path());
}

/// What:
///  A held request sent again while its lock stands is answered with the held record's commit
///  and lands once.
/// Why:
///  A lost answer makes the command send the same identity again;
///  holding it a second time makes a second commit whose change the tip already holds,
///  which lands as an empty commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const first = landGroup(req); expect(first).toBe('held'); const second = landGroup(req); expect(second.commit).toBe(first.commit); removeLock(); settle(); expect(commits()).toBe(1)
/// ```
#[test]
fn a_held_request_sent_again_is_answered_held_and_lands_once() {
    use crate::the_background_commit_helper::landing_commits::service_captures::CaptureMemory;
    use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_reply::Reply;
    use crate::what_happens_when_you_type_a_command::running_the_background_commit_service_and_the_work_after_each_commit::service_server_land_group::land_group;
    use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_records::Arrival;
    use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ServiceMessage;
    let world: World = world("land-group-held-again");
    let lock = world.repo.join(".git/refs/heads/main.lock");
    plant_lock(lock.as_path());
    let base: String = git_text(world.repo.as_path(), &["rev-parse", "HEAD"]);
    let first: CommitRequest = request(&world, "same", "same.txt", "same\n");
    let mut second: CommitRequest = first.clone();
    second.committer = String::from("T <t@example.invalid> 1793535999 +0000");
    let mut seq: u64 = 0;
    let mut landed: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut captures: CaptureMemory = CaptureMemory::default();
    let mut handed_back: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut run = |request: CommitRequest| -> Vec<ServiceMessage> {
        let (reply, mut messages) = Reply::new();
        let group = vec![(
            Box::new(request),
            reply,
            Arrival {
                accepted: std::time::Instant::now(),
                read: std::time::Duration::ZERO,
            },
        )];
        land_group(
            &world.context,
            None,
            None,
            &mut seq,
            group,
            &mut landed,
            &mut captures,
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::WAITING_NOTICE_AFTER,
            crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::LANDING_WATCH_NOTE_CEILING,
            &mut handed_back,
            &crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_shadow_draw::DrawnShadows::none_yet(),
        );
        let mut out: Vec<ServiceMessage> = Vec::new();
        while let Ok(message) = messages.try_recv() {
            out.push(message);
        }
        return out;
    };
    let first_answer: Vec<ServiceMessage> = run(first);
    let first_commit: String = first_answer
        .iter()
        .find_map(|message| {
            return match message {
                ServiceMessage::Held {
                    commit,
                    ..
                } => Some(commit.clone()),
                _ => None,
            };
        })
        .expect("the first request is held");
    let second_answer: Vec<ServiceMessage> = run(second);
    let second_commit: String = second_answer
        .iter()
        .find_map(|message| {
            return match message {
                ServiceMessage::Held {
                    commit,
                    ..
                } => Some(commit.clone()),
                _ => None,
            };
        })
        .expect("the request sent again is answered held");
    assert_eq!(
        second_commit, first_commit,
        "the request sent again is answered with the held record's commit"
    );
    let records: usize = crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_note_of_the_held_commit_and_the_scratch_an_open_batch_keeps::held_commit_record::list(world.repo.join(".git").as_path()).0.len();
    assert_eq!(records, 1, "the request is held once");
    std::fs::remove_file(lock.as_path()).expect("lock goes");
    let _settled = crate::the_background_commit_helper::the_decisions_that_finish_one_landing_and_the_answer_each_landed_commit_gives::held_commit_settle::all(
        &world.context.git,
        world.repo.join(".git").as_path(),
        crate::whether_a_settlement_may_clear_a_reference_lock::clearing::Clearing::Proved,
    );
    assert_eq!(
        git_text(
            world.repo.as_path(),
            &["log", "--format=%s", format!("{base}..HEAD").as_str()]
        ),
        "message of same",
        "the held request lands once in the history"
    );
    remove(world.root.as_path());
}
