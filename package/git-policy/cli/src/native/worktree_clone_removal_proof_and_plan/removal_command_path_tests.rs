//! What:
//!  The controls of the removal's command path:
//!  the one moment it hands the origin cleanup record,
//!  taken through the very function the command calls,
//!  and the placement of a two-force act the arm answers before the plan,
//!  read from the arm and taken to the status and the line a person meets.
//! Why:
//!  The record's reader accepts one spelling of a moment and refuses every other,
//!  and the command path is the writer no host control reached before this one:
//!  every other control plants `now` itself,
//!  so each of them agreed with the reader whatever the command's own clock
//!  wrote.
//!  A later change of that clock is caught here,
//!  because this control reads the moment through the command's own function and
//!  never restates the spelling.
//!  The placement of the act is the arm's sentence,
//!  so the control reads it off an arm that gives one,
//!  rather than off text this folder wrote.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const now = theMomentTheRecordsCarry();
//! folder.publish(OriginCleanupRecord.owed({ ...tuples, startedAt: now }));
//! expect(anExistingCleanupRecord(common, ownName).startedAt).toBe(now);
//! expect(anArmThatSaysNothing().thePlaceOfTheActBeforeThePlan(question)).toBeUndefined();
//! expect(theAnswerOfAStop({ kind: 'the-act-went-to-a-child-of-its-own-session', said: line })).toEqual({ lines: line, code: 1 });
//! ```

use super::{
    REMOVED_EXIT_CODE,
    the_answer_of_a_stop,
    the_moment_the_records_carry,
};
use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHolderItCannotEnd,
    TheActToMake,
    TheBoundsOnTheDestroysReAsk,
    TheEndingsItMade,
    TheHoldersAForceAsksAbout,
    TheHoldersAForceEnds,
    WhereTheActWasMade,
};
use crate::subvolume_command::REFUSED_EXIT_CODE;
use crate::worktree_clone_origin_cleanup::origin_cleanup_publication::CleanupFolder;
use crate::worktree_clone_origin_cleanup::origin_cleanup_reading::an_existing_cleanup_record;
use crate::worktree_clone_origin_cleanup::origin_cleanup_record::{
    CleanupBlock,
    OriginCleanupRecord,
};
use crate::worktree_clone_origin_cleanup::origin_cleanup_words::BlockReason;
use crate::worktree_clone_removal_proof_and_plan::removal_command_path::TheRemovalAnswer;
use crate::worktree_clone_removal_proof_and_plan::removal_completion_fixtures::{
    ORIGIN_OWN_NAME,
    a_fixture,
};
use crate::worktree_clone_removal_proof_and_plan::removal_fixtures::{
    CLONE,
    CLONE_GUID,
    ORIGIN_CREATETXG,
    ORIGIN_DATASET,
    ORIGIN_DATASET_GUID,
    ORIGIN_SNAPSHOT_GUID,
    RemovalFixture,
    guid,
};
use crate::worktree_clone_removal_proof_and_plan::removal_stop::RemovalStop;
use crate::worktree_clone_removal_proof_and_plan::started_moment::is_seconds_with_offset;
use std::path::Path;

/// The slot's path,
/// which every record of this control names.
const SLOT_PATH: &str = "/home/an-account/a-checkout/.claude/worktrees/fix-flaky-test";

/// What:
///  One record of the fixture's own tuple,
///  whose two moments are the command's moment.
/// Why:
///  The removal writes the state lines twice:
///  an `owed` record before its first destroy and a `blocked` one when an attempt
///  could not finish,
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
///  An arm a control states:
///  it makes no refusal,
///  ends nothing,
///  and answers the placement of the act before the plan with whatever the control gave it.
/// Why:
///  The placement of the act is the arm's answer and not a sentence this folder writes,
///  so the only way to read it back is an arm that gives one,
///  and an arm that gives none is the shape every arm of this build already has.
///  The two other answers are the ones this trait has always required,
///  spelled as the answers that change nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class APlacementAControlStates implements TheHoldersAForceEnds {
///   constructor(private readonly line: string | undefined) {}
///   beforeTheCloneLeavesItsSlot() {}
///   thePlaceOfTheActBeforeThePlan() { return this.line; }
///   beforeTheRemovalActs() { return { kind: 'in-this-command', lines: [] }; }
/// }
/// ```
struct APlacementAControlStates {
    /// The line the arm answers with,
    /// or nothing where it keeps the act in the command.
    line: Option<String>,
}

impl TheHoldersAForceEnds for APlacementAControlStates {
    fn before_the_clone_leaves_its_slot(
        &self,
        _over: &TheHoldersAForceAsksAbout<'_>,
    ) -> Result<(), AHolderItCannotEnd> {
        // What: no refusal at all, which is what a read that proved nothing answers.
        // Why:  this control is about the placement alone, so the refusals stay out of its way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    fn the_place_of_the_act_before_the_plan(
        &self,
        _over: &TheHoldersAForceAsksAbout<'_>,
    ) -> Option<String> {
        // What: the line this control gave the arm, or nothing when it gave none.
        // Why:  the answer must reach the caller as the arm spelled it, and nothing more.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.line;
        // ```
        return self.line.clone();
    }

    fn before_the_removal_acts(
        &self,
        _over: &TheActToMake<'_>,
    ) -> WhereTheActWasMade {
        // What: an act made in this command that ended nothing.
        // Why:  no holder of this control is one the act may weigh, so the answer carries no line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'in-this-command', lines: [] };
        // ```
        return WhereTheActWasMade::InThisCommand {
            lines: TheEndingsItMade::default().lines,
        };
    }

    fn the_bounds_on_the_destroys_re_ask(&self) -> Result<TheBoundsOnTheDestroysReAsk, String> {
        // What: one whole second of re-asking, a pause of one millisecond, and no refusal.
        // Why:  a control's arm leaves no bound unset, and neither number reaches a removal that runs this arm.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { wait: 1000, pause: 1 };
        // ```
        return Ok(TheBoundsOnTheDestroysReAsk {
            wait: std::time::Duration::from_secs(1),
            pause: std::time::Duration::from_millis(1),
        });
    }
}

/// What:
///  An arm that answers the two questions this trait always required and nothing else,
///  which is every arm of this build and every stand-in another round's control states.
/// Why:
///  The placement of the act is a question with a default,
///  and a default that stopped the build for the arms that never answer it
///  would have made this round's seam every other round's edit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AnArmThatAnswersNothingAboutThePlacement implements TheHoldersAForceEnds { /* the two required answers only */ }
/// ```
struct AnArmThatAnswersNothingAboutThePlacement;

impl TheHoldersAForceEnds for AnArmThatAnswersNothingAboutThePlacement {
    fn before_the_clone_leaves_its_slot(
        &self,
        _over: &TheHoldersAForceAsksAbout<'_>,
    ) -> Result<(), AHolderItCannotEnd> {
        // What: no refusal, because this arm answers only about the placement.
        // Why:  a refusal here would be read as this control's subject and is not.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    fn before_the_removal_acts(
        &self,
        _over: &TheActToMake<'_>,
    ) -> WhereTheActWasMade {
        // What: an act made in this command that ended nothing.
        // Why:  this arm is never asked past the placement, so its answer names no ending.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'in-this-command', lines: [] };
        // ```
        return WhereTheActWasMade::InThisCommand {
            lines: Vec::<String>::new(),
        };
    }

    fn the_bounds_on_the_destroys_re_ask(&self) -> Result<TheBoundsOnTheDestroysReAsk, String> {
        // What: the same two whole numbers the control's other arm gives, and no refusal.
        // Why:  an arm that leaves a bound unset refuses, and this control refuses nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { wait: 1000, pause: 1 };
        // ```
        return Ok(TheBoundsOnTheDestroysReAsk {
            wait: std::time::Duration::from_secs(1),
            pause: std::time::Duration::from_millis(1),
        });
    }
}

/// What:
///  The question the pre-plan placement is asked over,
///  with this slot and no holder namespace.
/// Why:
///  The answer must not depend on anything this control did not give,
///  and an arm that answered a line for a slot it was not told about would be answering blind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const question = { slot: 'fix-flaky-test', dataset: 'tank/clones/topic', holders: [], blind: [] };
/// ```
fn the_question() -> TheHoldersAForceAsksAbout<'static> {
    return TheHoldersAForceAsksAbout {
        slot: "fix-flaky-test",
        dataset: CLONE,
        holders: &[],
        blind: &[],
    };
}

/// What:
///  The control of the placement the arm answers before the plan:
///  an arm that answers nothing of it keeps the act in the command,
///  and an arm that answers a line has that very line read by the person with the status of an unfinished removal.
/// Why:
///  The seat is the whole of what this round hands the round that asks the question:
///  the rest of the removal goes to a program of its own before the plan,
///  and a command that ended `REMOVED_EXIT_CODE` would say the worktree is gone while that program still works.
///  The placement is the arm's sentence and not this folder's,
///  so a line this file wrote would pass a control that read its own text back.
///  Red first:
///  a default answer of `Some` in place of `None` fails the first half,
///  and a `the_answer_of_a_stop` that answered `REMOVED_EXIT_CODE` for this stop fails the second.
#[test]
fn the_arm_answers_where_the_act_goes_before_the_plan_and_the_person_reads_its_own_line() {
    let question: TheHoldersAForceAsksAbout<'static> = the_question();
    let quiet: AnArmThatAnswersNothingAboutThePlacement = AnArmThatAnswersNothingAboutThePlacement;
    assert_eq!(
        quiet.the_place_of_the_act_before_the_plan(&question),
        None,
        "an arm that says nothing of the placement leaves the rest of the removal in this command"
    );
    let line: String = String::from(
        "the rest of the removal of the slot `fix-flaky-test` went on in a program of its own",
    );
    let handed: APlacementAControlStates = APlacementAControlStates {
        line: Some(line.clone()),
    };
    let said: Option<String> = handed.the_place_of_the_act_before_the_plan(&question);
    assert_eq!(
        said.as_deref(),
        Some(line.as_str()),
        "the arm's own line is what a caller is handed, and nothing this folder wrote"
    );
    let answer: TheRemovalAnswer =
        the_answer_of_a_stop(RemovalStop::TheActWentToAChildOfItsOwnSession {
            said: line.clone(),
        });
    assert_eq!(
        answer.code, REFUSED_EXIT_CODE,
        "a command that handed the rest on ends with the status of an unfinished removal"
    );
    assert_eq!(
        answer.lines, line,
        "the person reads the arm's own sentence and no copy of it"
    );
}

/// What:
///  The moment the removal's command path reads is published by the record's own
///  writer,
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
