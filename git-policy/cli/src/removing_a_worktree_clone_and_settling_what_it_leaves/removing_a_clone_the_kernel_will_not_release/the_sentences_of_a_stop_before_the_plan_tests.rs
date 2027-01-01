//! What:
//!  The controls of the sentences a stop before the plan files:
//!  the clause of an ending that did not finish,
//!  which claims no ending of its own.
//! Why:
//!  That sentence prints the lines of the processes it ended above its clause,
//!  so the clause is the one place a false "nothing was ended" could stand,
//!  and both states of a clone still at its slot are read here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(whatTheRemovalHasChangedBesideTheEndings(slot, NothingYet)).not.toContain('nothing was ended');
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::ControlHome;
use super::what_the_removal_has_changed_beside_the_endings;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_refusal_sentences::WhatTheRemovalHasChanged;

/// A slot with a space in it,
/// so the quoting is shown rather than assumed.
const A_SLOT: &ControlHome = &ControlHome::named("user", "work/.claude/worktrees/a slot");

/// What:
///  The clause of the sentence that names the processes it ended claims no ending,
///  in the state before any act of force and in the state after one.
/// Why:
///  That sentence prints "It ended:"
///  and the lines of the processes it ended above this clause,
///  so a clause that said nothing was ended would contradict the same message.
///  A two-force removal that lost no lock stands in the first state and one that deleted a lock in the second,
///  and a removal that ended a holder and then met a holder it could not end is in one of the two,
///  which is why both lose the claim and not the state of force alone.
///  What each state keeps is the claim it can check:
///  the clone,
///  its snapshots and the Git registration for the state where nothing was changed,
///  and the clone and its snapshots with the lines of what force did for the state after an act of force.
#[test]
fn the_clause_beside_the_endings_never_says_nothing_was_ended() {
    for changed in [
        WhatTheRemovalHasChanged::NothingYet,
        WhatTheRemovalHasChanged::TheCloneStandsAtItsSlot {
            an_earlier_runs_plan_stands: false,
        },
        WhatTheRemovalHasChanged::TheCloneStandsAtItsSlot {
            an_earlier_runs_plan_stands: true,
        },
    ] {
        let clause: String = what_the_removal_has_changed_beside_the_endings(A_SLOT, changed);
        assert!(
            !clause.contains("nothing was ended"),
            "the clause claims no ending of its own in {changed:?}: {clause}"
        );
        let unmounted_clause: String =
            format!("this removal has unmounted nothing at '{}'", A_SLOT);
        for part in [
            unmounted_clause.as_str(),
            "read no mount there",
            "look at what is mounted there before you work in the slot",
        ] {
            assert!(clause.contains(part), "the clause says {part}: {clause}");
        }
    }
}

/// What:
///  The clause of the sentence that names the processes it ended never says nothing was changed,
///  in the state before any act of force and in the two states after one.
/// Why:
///  That sentence prints "It ended:"
///  and the lines of the processes it ended above this clause,
///  and an ended process is a change no later command restores,
///  so a clause that said nothing was changed would deny the same message's own ending.
///  A two-force removal that lost no lock stands in the first state,
///  because the state this clause is handed is read before the endings it then makes,
///  so that state is the one a plain two-force removal's stop is in
///  (the merge owner's fourth hold of run 1 of this round).
///  The claim the clause may make is the one it can check:
///  nothing was destroyed.
#[test]
fn the_clause_beside_the_endings_never_says_nothing_was_changed() {
    for changed in [
        WhatTheRemovalHasChanged::NothingYet,
        WhatTheRemovalHasChanged::TheCloneStandsAtItsSlot {
            an_earlier_runs_plan_stands: false,
        },
        WhatTheRemovalHasChanged::TheCloneStandsAtItsSlot {
            an_earlier_runs_plan_stands: true,
        },
    ] {
        let clause: String = what_the_removal_has_changed_beside_the_endings(A_SLOT, changed);
        assert!(
            !clause.contains("Nothing was changed"),
            "the clause does not deny the endings the sentence names in {changed:?}: {clause}"
        );
        assert!(
            clause.starts_with("Nothing was destroyed: "),
            "the clause claims only what it checked, in {changed:?}: {clause}"
        );
    }
}

/// What:
///  The clause of the sentence beside the endings,
///  in the state a resumed removal prints it,
///  claims no mount:
///  it says what this command did and that it read no mount of the slot.
/// Why:
///  A plan an earlier run left stands for two states of the clone,
///  a cancellation that mounted it again and a removal that stopped after its own unmount
///  (`slot_state_classification.rs`,
///  `PendingRemoval`),
///  and neither entry that asks the arm reads the mount table.
///  The clause said "the worktree stands mounted at {slot}",
///  which is false in the second state and is the second-pass read of `0.6.1-alpha.63`'s finding L2.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const clause = whatTheRemovalHasChangedBesideTheEndings(slot, { kind: 'the-clone-stands-at-its-slot', anEarlierRunsPlanStands: true }); expect(clause).not.toContain('stands mounted');
/// ```
#[test]
fn the_clause_of_a_clone_a_plan_stands_over_claims_no_mount_it_never_read() {
    let clause: String = what_the_removal_has_changed_beside_the_endings(
        A_SLOT,
        WhatTheRemovalHasChanged::TheCloneStandsAtItsSlot {
            an_earlier_runs_plan_stands: true,
        },
    );
    assert!(
        !clause.contains("stands mounted"),
        "the clause claims no mount this removal never read: {clause}"
    );
    assert!(
        clause.contains("read no mount there"),
        "the clause says which fact it leaves unread: {clause}"
    );
    assert!(
        clause.contains("an earlier run's unmount may have left the clone unmounted"),
        "the clause names the state a plan over an unmounted clone leaves: {clause}"
    );
    assert!(
        clause.contains("look at what is mounted there before you work in the slot"),
        "the clause tells a person what to read before working in the slot: {clause}"
    );
}
