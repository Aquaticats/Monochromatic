//! Controls for the reuse of a role name:
//!  every stop's sentence names what stopped it and a way forward,
//!  and no sentence is empty.

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_refusal::{
    SettlingStop,
    TheAbsenceBesideThePlan,
    ThePlanNobodyCouldRead,
};
use std::path::PathBuf;

/// Every stop a control can build answers with a sentence naming the file or value it stopped on.
#[test]
fn every_stop_builds_a_sentence() {
    let stops: Vec<SettlingStop> = vec![
        SettlingStop::Usage {
            said: String::from("no slot stands"),
        },
        SettlingStop::PlaceholderLeft {
            flag: String::from("--confirm-clone-guid"),
            value: String::from("<digits>"),
        },
        SettlingStop::TheSlotIsNamedTwice {
            asked: String::from("topic"),
            confirmed: String::from("other"),
        },
        SettlingStop::TheSlotIsNotThisRecord {
            asked: String::from("topic"),
            recorded: String::from("other"),
        },
        SettlingStop::TheCloneGuidDiffers {
            typed: String::from("1"),
            wanted: String::from("2"),
        },
        SettlingStop::NoRecord {
            path: PathBuf::from("/repo/.git/records/topic.binding"),
        },
        SettlingStop::RecordUnreadable {
            path: PathBuf::from("/repo/.git/records/topic.binding"),
            said: String::from("it does not exist"),
        },
        SettlingStop::NoCloneRecorded {
            slot: String::from("topic"),
            phase: String::from("registered"),
        },
        SettlingStop::TheRecordIsIncomplete {
            said: String::from("cloneGuid is missing"),
        },
        SettlingStop::TheSlotCouldNotBeRead {
            path: PathBuf::from("/repo/.claude/worktrees/topic"),
            said: String::from("permission denied"),
        },
        SettlingStop::TheClaimIsHeld {
            slot: String::from("topic"),
            pid: 48213,
        },
        SettlingStop::TheClaimCannotBeTaken {
            slot: String::from("topic"),
            said: String::from("the folder is missing"),
        },
        SettlingStop::TheCloneStillStands {
            clone: String::from("tank/clones/topic"),
            guid: String::from("4821193048571903102"),
            plan: None,
        },
        SettlingStop::TheNameHoldsAnother {
            name: String::from("tank/clones/topic"),
            guid: String::from("1"),
            plan: None,
        },
        SettlingStop::TheCloneAnswersElsewhere {
            found: String::from("tank/clones/other"),
            plan: None,
        },
        SettlingStop::AMountAtTheSlot {
            described: String::from("`tank/clones/topic` at the slot"),
        },
        SettlingStop::TheMountTableCouldNotBeRead {
            said: String::from("the table is empty"),
        },
        SettlingStop::ThePointerNamesAnother {
            found: String::from("gitdir: /elsewhere"),
        },
        SettlingStop::TheRegistrationIsAnother {
            recorded: String::from("1:2:3"),
            live: String::from("4:5:6"),
        },
        SettlingStop::TheRegistrationDoesNotAnswer {
            path: PathBuf::from("/repo/.git/worktrees/topic"),
            said: String::from("gone"),
        },
        SettlingStop::TheLockIsNotThisAdds {
            path: PathBuf::from("/repo/.git/worktrees/topic/locked"),
        },
        SettlingStop::TheOriginCleanupDisagrees {
            field: String::from("originSnapshotGuid"),
            recorded: String::from("1"),
            standing: String::from("2"),
        },
        SettlingStop::TheOriginCleanupCouldNotBeRead {
            path: PathBuf::from("/repo/.git/cleanups/origin"),
            said: String::from("it does not read"),
        },
        SettlingStop::ThePlanCouldNotBeRead {
            path: PathBuf::from("/repo/.git/plans/1"),
            said: String::from("it does not read"),
            absence: TheAbsenceBesideThePlan::Unprovable,
        },
        SettlingStop::ThePlanIsTheFinishPasss {
            path: PathBuf::from("/repo/.git/plans/1"),
        },
        SettlingStop::ThePlanDisagrees {
            field: String::from("target"),
            binding: String::from("/a"),
            plan: String::from("/b"),
        },
        SettlingStop::TheRecordCouldNotGo {
            path: PathBuf::from("/repo/.git/records/topic.binding"),
            said: String::from("permission denied"),
        },
        SettlingStop::TheRecipeStopped {
            said: String::from("a name still stands"),
        },
        SettlingStop::TheClaimCannotBeReleased {
            slot: String::from("topic"),
            said: String::from("the file is gone"),
        },
    ];
    for stop in stops {
        let sentence: String = stop.sentence();
        assert!(!sentence.trim().is_empty(), "{stop:?}");
        assert!(sentence.len() > 40, "{stop:?} printed `{sentence}`");
    }
}

/// The claim's sentence names the process a person can look for.
#[test]
fn the_live_owner_is_named_by_its_process() {
    let sentence: String = SettlingStop::TheClaimIsHeld {
        slot: String::from("topic"),
        pid: 48213,
    }
    .sentence();
    assert!(sentence.contains("process 48213"), "{sentence}");
}

/// What:
///  A plan nobody can read,
///  named beside a clone that stands,
///  with the one command that goes past it.
/// Why:
///  A refusal about that plan sends a person to this command,
///  so the answer must name the plan's file and the forced removal,
///  not only the clone
///  (issue 6675).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(sentence).toContain('/repo/.git/plans/1');
/// ```
#[test]
fn a_plan_nobody_can_read_is_named_beside_the_clone() {
    // The stop a standing clone is beside an unreadable plan.
    let stop: SettlingStop = SettlingStop::TheCloneStillStands {
        clone: String::from("tank/clones/topic"),
        guid: String::from("4821193048571903102"),
        plan: Some(ThePlanNobodyCouldRead {
            path: PathBuf::from("/repo/.git/plans/1"),
            said: String::from("it does not read"),
            slot: String::from("topic"),
        }),
    };
    // The whole answer a person reads.
    let sentence: String = stop.sentence();
    assert!(sentence.contains("/repo/.git/plans/1"), "{sentence}");
    assert!(
        sentence.contains("`git worktree remove --force topic`"),
        "{sentence}"
    );
    assert!(sentence.contains("nothing was settled"), "{sentence}");
}

/// What:
///  The two absences a plan nobody can read is met beside,
///  which decide whether the sentence may say the release has no route.
/// Why:
///  A removal refuses that plan at every count of force only where the pool
///  answers for no clone of the record,
///  so a listing the pool refused must not claim the same thing
///  (issue 6675).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(gone).toContain('no route through this state');
/// expect(unprovable).not.toContain('no route through this state');
/// ```
#[test]
fn only_a_proved_absence_says_the_release_has_no_route() {
    // The sentence of a plan met with no clone of the record left in the pool.
    let gone: String = SettlingStop::ThePlanCouldNotBeRead {
        path: PathBuf::from("/repo/.git/plans/1"),
        said: String::from("it does not read"),
        absence: TheAbsenceBesideThePlan::Gone,
    }
    .sentence();
    assert!(
        gone.contains("one force and two forces refuse this same plan"),
        "{gone}"
    );
    assert!(gone.contains("no route through this state"), "{gone}");
    assert!(gone.contains("keep the plan's file"), "{gone}");
    // The sentence of a plan met with the pool's listing refused.
    let unprovable: String = SettlingStop::ThePlanCouldNotBeRead {
        path: PathBuf::from("/repo/.git/plans/1"),
        said: String::from("it does not read"),
        absence: TheAbsenceBesideThePlan::Unprovable,
    }
    .sentence();
    assert!(
        unprovable.contains("could not prove the recorded clone's absence either"),
        "{unprovable}"
    );
    assert!(
        !unprovable.contains("no route through this state"),
        "{unprovable}"
    );
    assert!(unprovable.contains("keep the plan's file"), "{unprovable}");
}
