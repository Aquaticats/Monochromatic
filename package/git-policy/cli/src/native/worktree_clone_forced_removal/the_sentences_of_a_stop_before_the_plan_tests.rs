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

use super::what_the_removal_has_changed_beside_the_endings;
use crate::worktree_clone_forced_removal::the_refusal_sentences::WhatTheRemovalHasChanged;

/// A slot with a space in it,
/// so the quoting is shown rather than assumed.
const A_SLOT: &str = "/home/user/work/.claude/worktrees/a slot";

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
///  The claim about the clone,
///  its snapshots and the Git registration stays:
///  what a person acts on does not change.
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
        for part in [
            "the clone, its snapshots and the Git registration are as they were",
            "the worktree stands mounted at '/home/user/work/.claude/worktrees/a slot'",
        ] {
            assert!(clause.contains(part), "the clause says {part}: {clause}");
        }
    }
}
