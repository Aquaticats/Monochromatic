//! What:
//!  The words a stop prints about what force did before it happened:
//!  a person's lock two forces deleted,
//!  and any other act of force the removal made.
//! Why:
//!  The report a finished removal writes is the only other place those acts are
//!  said,
//!  and a stop is what the person gets instead,
//!  so each act is named ahead of the stop's own sentence.
//!  They sit beside the sentences rather than inside one arm of them,
//!  because a stop that follows an act is not a refusal of its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = theWordsOfWhatForceDid(stop); // undefined for a stop that follows nothing
//! ```

use crate::worktree_clone_removal_proof_and_plan::removal_stop::RemovalStop;

/// What:
///  The sentence for a stop that came after an act of force,
///  and nothing for a stop that came after none.
/// Why:
///  `RemovalStop::message` asks this first and prints its own arms otherwise,
///  so the two files divide the stops without a second list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const said = theWordsOfWhatForceDid(stop) ?? theStopsOwnSentence(stop);
/// ```
pub(super) fn the_words_of_what_force_did(stop: &RemovalStop) -> Option<String> {
    return match stop {
        RemovalStop::TheLockWentFirst {
            lock,
            then,
        } => Some(format!(
            "two forces were given, so this removal deleted the lock at {} that this add did not write, and it then stopped:\n{}",
            lock.display(),
            then.message()
        )),
        RemovalStop::TheActsOfForceBeforeTheStop {
            lines,
            then,
        } => Some(format!(
            "what force did before this removal stopped, in the order it did it:\n  {}\nthen this removal stopped:\n{}",
            lines.join("\n  "),
            then.message()
        )),
        _ => None,
    };
}
