//! What:
//!  The two sentences a removal prints when a fresh scan still finds the clone
//!  held:
//!  one for the scan a smaller force count makes,
//!  and one for the scan after a forced act has run.
//! Why:
//!  Both name what stands,
//!  that nothing was destroyed,
//!  and the command that puts the clone back at its slot while the plan records
//!  nothing destroyed,
//!  and each says which of the two states it left.
//!  They live in a file of their own because the stop's own sentences had
//!  reached the crate's line limit,
//!  and the stop asks them from one arm.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! theHoldersSentence(stop);   // the words of whichever of the two it is
//! ```

use crate::worktree_clone_removal_proof_and_plan::removal_stop::RemovalStop;

/// What:
///  The sentence of whichever of the two holder stops this is.
/// Why:
///  The stop's own match reaches one arm for both,
///  so the words each prints are chosen here rather than there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = theHoldersSentence(stop);
/// ```
pub(super) fn the_holders_sentence(stop: &RemovalStop) -> String {
    return match stop {
        RemovalStop::HoldersSeeTheClone {
            ..
        } => the_holders_see_the_clone(stop),
        _ => the_forced_act_ended_the_holders_first(stop),
    };
}

/// What:
///  The sentence this stop prints.
/// Why:
///  It is one of the two stops a removal makes about the holders a fresh scan
///  found,
///  and both say what stands,
///  that nothing was destroyed,
///  and the command that puts the clone back while the plan records nothing
///  destroyed.
///  They live here rather than beside the other sentences because the stop's
///  own file had reached the crate's line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// the_holders_see_the_clone(stop);
/// ```
pub(super) fn the_holders_see_the_clone(stop: &RemovalStop) -> String {
    let RemovalStop::HoldersSeeTheClone {
        slot,
        holders,
        incomplete,
    } = stop
    else {
        panic!("the_holders_see_the_clone is asked only of its own stop");
    };
    return format!(
        "a fresh all-namespace scan still sees this clone held, in {} namespace(s):\n{}\n{incomplete} further read(s) could not be completed. Nothing was destroyed for those holders, the plan keeps every line it had, and the clone stays unmounted. Ways forward: release the holders and run the removal again, which adopts that plan and proves every name in it again before it destroys anything; `git monochromatic-git-policy-cli cancel-worktree-removal {slot}` puts the clone back at its slot while the plan records nothing destroyed, and it restores none of the processes a removal's act ended. A scan that sees no holder never proves there is none, this removal carried fewer than two forces, and two forces are the count that hands the holders to the forced arm.",
        holders.len(),
        holders.join("\n")
    );
}

/// What:
///  The sentence this stop prints.
/// Why:
///  It is one of the two stops a removal makes about the holders a fresh scan
///  found,
///  and both say what stands,
///  that nothing was destroyed,
///  and the command that puts the clone back while the plan records nothing
///  destroyed.
///  They live here rather than beside the other sentences because the stop's
///  own file had reached the crate's line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// the_forced_act_ended_the_holders_first(stop);
/// ```
pub(super) fn the_forced_act_ended_the_holders_first(stop: &RemovalStop) -> String {
    let RemovalStop::TheForcedActEndedTheHoldersFirst {
        slot,
        holders,
        incomplete,
    } = stop
    else {
        panic!("the_forced_act_ended_the_holders_first is asked only of its own stop");
    };
    return format!(
        "a fresh all-namespace scan sees this clone held again, in {} namespace(s), and this removal asked the forced act once, before this scan ran:\n{}\n{incomplete} further read(s) could not be completed. Nothing was destroyed and nothing further was ended: the plan keeps every line it had, and the clone stays unmounted. The scan names a mount namespace that keeps a copy, and it does not say whether the act ended a task there and another took the copy afterwards, or whether the act never named that namespace at all. Ways forward: run `git worktree remove --force --force` again, which asks the holders a fresh scan sees to be ended, and release anything a person holds inside a folder of the clone: no scan of this release names a process that holds the clone through its working directory or an open file in this command's own mount namespace, and no force count ends one; `git monochromatic-git-policy-cli cancel-worktree-removal {slot}` puts the clone back at its slot while the plan records nothing destroyed, and it restores none of the processes a removal's act ended.",
        holders.len(),
        holders.join("\n")
    );
}
