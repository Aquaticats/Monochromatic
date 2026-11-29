//! What:
//!  The controls of the one door a two-force removal reaches this folder by:
//!  the table is asked for every kind the arm can name,
//!  the sentence names the kind and what it owes,
//!  a holder whose kind no read proves refuses,
//!  a holder whose task has gone owes nothing,
//!  and no holder ends nothing.
//! Why:
//!  This build makes no ending,
//!  so what a control can hold is the answer the door gives:
//!  the sentence a person reads,
//!  the table's own word inside it,
//!  and that a request naming no holder changes nothing.
//!  The holder's task every control hands in is one it started itself
//!  (`sleep`,
//!  owned by the test thread's fixtures),
//!  so no control reads a process it did not start and none signals one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const arm = new TheForcedArmThisBuildHas();
//! const refusal = arm.endTheHolders({ slot, dataset, holders });
//! expect(refusal.said).toContain('end-the-blockers-and-then-unmount');
//! ```

use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHolderItCannotEnd,
    AHolderTheScanNamed,
    TheEndingsItMade,
    TheHoldersAForceAsksAbout,
    TheHoldersAForceEnds,
};
use crate::test_support::spawn_owned;
use crate::worktree_clone_forced_removal::the_holders_a_force_ends::TheForcedArmThisBuildHas;
use std::path::PathBuf;
use std::process::Child;

/// The slot and dataset every control's sentence names.
const SLOT: &str = "fix-flaky-test";
const DATASET: &str = "tank/wt/fix-flaky-test";

/// One holder's task a control started,
/// alive until the control's thread's fixtures end.
fn a_holder_of_this_control() -> (Child, PathBuf) {
    let mut command: std::process::Command = std::process::Command::new("sleep");
    command.arg("120");
    command.stdin(std::process::Stdio::null());
    command.stdout(std::process::Stdio::null());
    command.stderr(std::process::Stdio::null());
    let child: Child = spawn_owned(&mut command).expect("a holder of the control's own");
    let task: PathBuf = PathBuf::from("/proc").join(child.id().to_string());
    return (child, task);
}

/// What:
///  A holder of this account's task makes the arm answer with no ending,
///  and the sentence names the holder,
///  the kind,
///  the ending the table gives that kind and what the ending still owes.
/// Why:
///  This is the one answer this build gives two forces,
///  and its words are what a person reads,
///  so each part of it is asserted rather than the whole text.
#[test]
fn the_table_is_asked_and_the_sentence_names_the_kind_and_what_it_owes() {
    let (mut holder, task) = a_holder_of_this_control();
    let holders: Vec<AHolderTheScanNamed> = vec![AHolderTheScanNamed {
        at: String::from("namespace mnt:[4026532011] holds it at /srv/holder"),
        task,
    }];
    let answer: Result<TheEndingsItMade, AHolderItCannotEnd> = TheForcedArmThisBuildHas
        .end_the_holders(&TheHoldersAForceAsksAbout {
            slot: SLOT,
            dataset: DATASET,
            holders: holders.as_slice(),
        });
    let refusal: AHolderItCannotEnd = answer.expect_err("this build makes no ending");
    for said in [
        "the removal of 'fix-flaky-test' carried two forces",
        "asked the forced arm to end the holders a fresh all-namespace scan saw",
        "namespace mnt:[4026532011] holds it at /srv/holder",
        "a holder of kind session-task",
        "whose ending this build's table gives as end-the-blockers-and-then-unmount",
        "Nothing was ended and nothing was destroyed",
        "'tank/wt/fix-flaky-test'",
    ] {
        assert!(
            refusal.said.contains(said),
            "the sentence says {said}: {}",
            refusal.said
        );
    }
    assert!(
        holder.try_wait().expect("the holder answers").is_none(),
        "nothing signalled the holder"
    );
}

/// What:
///  A request naming no holder answers with nothing ended,
///  so the removal goes on exactly as it does without the arm.
/// Why:
///  The removal hands over what it saw,
///  and a scan that saw nothing must not turn into a stop,
///  or every removal at two forces with no holder would stop.
#[test]
fn no_holder_ends_nothing() {
    let made: TheEndingsItMade = TheForcedArmThisBuildHas
        .end_the_holders(&TheHoldersAForceAsksAbout {
            slot: SLOT,
            dataset: DATASET,
            holders: &[],
        })
        .expect("no holder is no stop");
    assert!(made.lines.is_empty(), "nothing is reported as ended");
}

/// What:
///  A holder whose task went between the scan and the arm owes nothing,
///  and one whose record cannot be read refuses.
/// Why:
///  The design keeps a blind read among its refusals,
///  and a task that ended holds nothing,
///  so the two answers must stay apart:
///  a number no task has is the middle one and a name that is no number is the first,
///  which is the read this control can make without writing to `/proc`.
#[test]
fn a_task_that_has_gone_owes_nothing_and_a_task_that_cannot_be_read_refuses() {
    let gone: TheEndingsItMade = TheForcedArmThisBuildHas
        .end_the_holders(&TheHoldersAForceAsksAbout {
            slot: SLOT,
            dataset: DATASET,
            holders: &[AHolderTheScanNamed {
                at: String::from("namespace mnt:[4026532011] holds it at /srv/holder"),
                task: PathBuf::from("/proc/2147483646"),
            }],
        })
        .expect("a task that has gone holds nothing");
    assert!(gone.lines.is_empty(), "nothing is reported as ended");
    let refused: AHolderItCannotEnd = TheForcedArmThisBuildHas
        .end_the_holders(&TheHoldersAForceAsksAbout {
            slot: SLOT,
            dataset: DATASET,
            holders: &[AHolderTheScanNamed {
                at: String::from("namespace mnt:[4026532011] holds it at /srv/holder"),
                task: PathBuf::from("/proc/not-a-number"),
            }],
        })
        .expect_err("a task whose number cannot be read is a blind read");
    assert!(
        refused.said.contains("cannot read a number"),
        "the sentence says what could not be read: {}",
        refused.said
    );
}
