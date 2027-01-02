//! What:
//!  The controls of the removal's command path:
//!  the one moment it hands the origin cleanup record,
//!  taken through the very function the command calls,
//!  and the status a stop ends the command in.
//! Why:
//!  The record's reader accepts one spelling of a moment and refuses every other,
//!  and the command path is the writer no host control reached before this one:
//!  every other control plants `now` itself,
//!  so each of them agreed with the reader whatever the command's own clock wrote.
//!  A later change of that clock is caught here,
//!  because this control reads the moment through the command's own function and never restates the spelling.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const now = theMomentTheRecordsCarry();
//! folder.publish(OriginCleanupRecord.owed({ ...tuples, startedAt: now }));
//! expect(anExistingCleanupRecord(common, ownName).startedAt).toBe(now);
//! const stop = { kind: 'the-act-went-to-a-child-of-its-own-session', said: line };
//! expect(theAnswerOfAStop(stop)).toEqual({ lines: line, code: 1 });
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::ControlHome;
use super::{
    REMOVED_EXIT_CODE,
    the_answer_of_a_stop,
    the_moment_the_records_carry,
};
use crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_publication::CleanupFolder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_reading::an_existing_cleanup_record;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_record::{
    CleanupBlock,
    OriginCleanupRecord,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::reading_and_writing_the_record_of_an_owed_snapshot_cleanup::origin_cleanup_words::BlockReason;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_command_path::TheRemovalAnswer;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_completion_fixtures::{
    ORIGIN_OWN_NAME,
    a_fixture,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_fixtures::{
    CLONE,
    CLONE_GUID,
    ORIGIN_CREATETXG,
    ORIGIN_DATASET,
    ORIGIN_DATASET_GUID,
    ORIGIN_SNAPSHOT_GUID,
    RemovalFixture,
    guid,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::spelling_the_numbers_and_the_start_time_a_removal_plan_writes::started_moment::is_seconds_with_offset;
use std::path::Path;

/// The slot's path,
/// which every record of this control names.
const SLOT_PATH: &ControlHome =
    &ControlHome::named("an-account", "a-checkout/.claude/worktrees/fix-flaky-test");

/// What:
///  One record of the fixture's own tuple,
///  whose two moments are the command's moment.
/// Why:
///  The removal writes the state lines twice:
///  an `owed` record before its first destroy and a `blocked` one when an attempt could not finish,
///  so both spellings of the moment are what the reader must accept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = OriginCleanupRecord.owed({ origin, clone, slotPath, startedAt: now });
/// ```
fn a_record(now: &str) -> OriginCleanupRecord {
    return OriginCleanupRecord::owed(
        ORIGIN_DATASET,
        guid(ORIGIN_DATASET_GUID),
        ORIGIN_OWN_NAME,
        guid(ORIGIN_SNAPSHOT_GUID),
        ORIGIN_CREATETXG,
        CLONE,
        guid(CLONE_GUID),
        Path::new(SLOT_PATH),
        now,
    );
}

/// What:
///  The moment the removal's command path reads is published by the record's own writer,
///  read back by its own reader,
///  and still the same moment.
/// Why:
///  A removal whose record its own reader refuses destroys nothing and never finishes,
///  which is what two releases shipped,
///  so the clock the command reads is held here against the reader that has to accept it.
#[test]
fn the_moment_the_command_reads_survives_the_records_write_and_read_back() {
    let fixture: RemovalFixture = a_fixture("the-moment-the-command-reads");
    let now: String = the_moment_the_records_carry();
    assert!(
        is_seconds_with_offset(now.as_str()),
        "the command's moment is the spelling this release's readers accept: {now}"
    );
    let folder: CleanupFolder =
        CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
    let owed: OriginCleanupRecord = a_record(now.as_str());
    folder
        .publish(&owed)
        .expect("the moment the command reads is one the record's writer publishes");
    let read: OriginCleanupRecord = an_existing_cleanup_record(fixture.common(), ORIGIN_OWN_NAME)
        .expect("the cleanup folder answers")
        .expect("the record it published stands");
    assert_eq!(
        read.started_at, now,
        "the record reads back the very moment the command read"
    );
}

/// What:
///  The same moment is what a blocked attempt writes as `attemptedAt`,
///  and the reader accepts it there too.
/// Why:
///  The removal hands one moment to both fields,
///  so a change of the clock that only one of the two readers tolerates would otherwise
///  stop a removal after its first destroy rather than before it.
#[test]
fn the_same_moment_reads_back_as_the_attempts_own_time() {
    let fixture: RemovalFixture = a_fixture("the-moment-the-attempt-records");
    let now: String = the_moment_the_records_carry();
    let folder: CleanupFolder =
        CleanupFolder::open_or_create(fixture.common()).expect("the cleanup folder opens");
    let blocked: OriginCleanupRecord = a_record(now.as_str()).blocked(
        CleanupBlock {
            reason: BlockReason::Dependency,
            errno: 0,
            clones: 1,
            holds: 1,
        },
        now.as_str(),
    );
    folder
        .publish(&blocked)
        .expect("the attempt's moment is one the record's writer publishes");
    let read: OriginCleanupRecord = an_existing_cleanup_record(fixture.common(), ORIGIN_OWN_NAME)
        .expect("the cleanup folder answers")
        .expect("the record it published stands");
    assert_eq!(
        read.attempted_at.as_deref(),
        Some(now.as_str()),
        "the record reads back the attempt's own moment"
    );
}

/// What:
///  Every stop speaks plainly,
///  names what stands in the way,
///  and keeps every way on.
/// Why:
///  A refusal that a person cannot act on is the page this change removes,
///  so a stop's terminal line carries no word of the wrapper's records
///  while the worktree,
///  process or file it names stays readable.
#[test]
fn a_stop_speaks_plainly_and_names_the_obstacle() {
    let stops: Vec<RemovalStop> = vec![
        RemovalStop::NoBinding {
            slot: String::from("fix-flaky-test"),
            reason: String::from("the record has no owner"),
        },
        RemovalStop::TheSlotIsClaimed {
            slot: String::from("fix-flaky-test"),
            pid: 4242,
            path: std::path::PathBuf::from("/repo/.git/one.claim"),
            forced_act_since: None,
            waited: None,
        },
        RemovalStop::APlanStands {
            slot: String::from("fix-flaky-test"),
            path: std::path::PathBuf::from("/repo/.git/plan-file"),
        },
        RemovalStop::DoesNotAnswer {
            object: String::from("tank/wt/fix-flaky-test"),
            reason: String::from("the storage system answered nothing"),
        },
    ];
    for stop in stops {
        let answer: TheRemovalAnswer = the_answer_of_a_stop(stop);
        for word in [
            "slot",
            "binding",
            "nonce",
            "evidence:",
            "state:",
            "GUID",
            "dataset",
        ] {
            assert!(
                !answer.lines.contains(word),
                "the stop's line carries no record word {word:?}: {}",
                answer.lines
            );
        }
        assert!(
            !answer.lines.contains("holds the claim"),
            "the stop's line carries no record word for its lock: {}",
            answer.lines
        );
        assert!(
            answer.lines.contains("Ways forward:") || answer.lines.contains("again"),
            "the stop keeps its ways on: {}",
            answer.lines
        );
    }
    let missing: TheRemovalAnswer = the_answer_of_a_stop(RemovalStop::NoBinding {
        slot: String::from("fix-flaky-test"),
        reason: String::from("the record has no owner"),
    });
    assert!(
        missing.lines.contains("the record has no owner")
            && missing.lines.contains("fix-flaky-test"),
        "the stop names what is in the way and the worktree: {}",
        missing.lines
    );
    let locked: TheRemovalAnswer = the_answer_of_a_stop(RemovalStop::TheSlotIsClaimed {
        slot: String::from("fix-flaky-test"),
        pid: 4242,
        path: std::path::PathBuf::from("/repo/.git/one.claim"),
        forced_act_since: None,
        waited: None,
    });
    assert!(
        locked.lines.contains("4242") && locked.lines.contains("/repo/.git/one.claim"),
        "the stop names the program and the file in the way: {}",
        locked.lines
    );
}

/// What:
///  A rare stop prints the sentence its source wrote,
///  with no word replaced on the way to the terminal.
/// Why:
///  A word replacer turned rare sentences into wrong ones and hid what the source printed.
#[test]
fn a_rare_stop_prints_the_sentence_its_source_wrote() {
    let stop: RemovalStop = RemovalStop::DoesNotAnswer {
        object: String::from("tank/wt/fix-flaky-test"),
        reason: String::from("the storage system answered nothing"),
    };
    let said: String = stop.message();
    let answer: TheRemovalAnswer = the_answer_of_a_stop(stop);
    assert_eq!(
        answer.lines, said,
        "the terminal prints the sentence its source wrote"
    );
    assert_eq!(answer.report, said, "the log keeps the same sentence");
    assert!(
        said.contains("the pool does not answer"),
        "the source sentence keeps its own words: {said}"
    );
}

/// What:
///  A forced act that went on in a child of the command's own session ends the command with a status that is not the
///  one a clone that is gone answers with,
///  and every other stop ends it as a refusal.
/// Why:
///  A script that read `REMOVED_EXIT_CODE` took the detach's answer for a worktree that is gone,
///  and the child may still fail long after this command returned
///  (the alpha.58 read's finding 5).
#[test]
fn a_detach_does_not_end_the_command_as_a_removal_that_finished() {
    let detached: TheRemovalAnswer =
        the_answer_of_a_stop(RemovalStop::TheActWentToAChildOfItsOwnSession {
            said: String::from("the child ends those holders and files its receipt at a path"),
        });
    assert_ne!(
        detached.code, REMOVED_EXIT_CODE,
        "the command does not answer the status of a removal that finished"
    );
    assert_eq!(
        detached.code, REFUSED_EXIT_CODE,
        "it answers the status every unfinished removal answers with"
    );
    assert!(
        detached.lines.contains("files its receipt"),
        "the child's own line is the one a person reads: {}",
        detached.lines
    );
    let refused: TheRemovalAnswer = the_answer_of_a_stop(RemovalStop::DoesNotAnswer {
        object: String::from("tank/clones/topic"),
        reason: String::from("the pool answered nothing"),
    });
    assert_eq!(refused.code, REFUSED_EXIT_CODE);
    assert!(
        refused.lines.contains("Ways forward:"),
        "an ordinary stop still carries its own sentence: {}",
        refused.lines
    );
}
