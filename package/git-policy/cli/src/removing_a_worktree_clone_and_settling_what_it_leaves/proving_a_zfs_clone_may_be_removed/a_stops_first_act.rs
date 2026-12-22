//! What:
//!  The words a stop prints about what force did before it happened,
//!  and the sentence that carries them.
//! Why:
//!  The report a finished removal writes is the only other place those acts are said,
//!  and a stop is what the person gets instead,
//!  so each act is named ahead of the stop's own sentence.
//!  They sit beside the sentences rather than inside one arm of them,
//!  because a stop that follows an act is not a refusal of its own.
//!  The acts a stop carries are the acts that happened before it and no others:
//!  the step that made one hands its own list up,
//!  so a stop at a read that came before the entry deleted a person's lock says nothing about that lock
//!  (the alpha.56 read's L2).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = theWordsOfWhatForceDid(stop); // undefined for a stop that follows nothing
//! const carried = theStopNamingWhatForceDid(stop, acts);
//! ```

use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_forced_acts::ForcedActs;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;

/// What:
///  One stop of a removal that made an act of force before it,
///  with every line the report would have printed carried inside it.
/// Why:
///  The report is written only by a removal that finishes,
///  so a run that deleted a person's lock,
///  or destroyed a clone without a proof,
///  and then stopped would lose the line the project's answers call the person's only record of it.
///  A run that made no act keeps its own stop,
///  so a sentence never promises an act this removal did not make.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = theStopNamingWhatForceDid(stop, acts);
/// ```
pub(crate) fn the_stop_naming_what_force_did(
    stop: RemovalStop,
    acts_a_force_made: &ForcedActs,
) -> RemovalStop {
    return the_stop_carrying_the_lines(stop, acts_a_force_made.lines.as_slice());
}

/// What:
///  One result whose stop is wrapped with the acts of force before it.
pub(super) fn a_stop_naming_what_force_did_for<T>(
    result: Result<T, RemovalStop>,
    acts_a_force_made: &ForcedActs,
) -> Result<T, RemovalStop> {
    return match result {
        Ok(value) => Ok(value),
        Err(stop) => Err(the_stop_naming_what_force_did(stop, acts_a_force_made)),
    };
}

/// What:
///  One result whose stop names the clone has left its slot.
pub(super) fn a_stop_after_the_unmount_for<T>(
    result: Result<T, RemovalStop>,
    slot: &str,
) -> Result<T, RemovalStop> {
    return match result {
        Ok(value) => Ok(value),
        Err(stop) => Err(stop.after_the_unmount(slot)),
    };
}

/// What:
///  One stop that carries the lines of what force did before it,
///  and the stop itself when there are none.
/// Why:
///  Two callers hold the lines and not the whole record:
///  the step that made them,
///  and the cancellation that replaces the sentence of a rollback the step stopped on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stop = theStopCarryingTheLines(stop, lines);
/// ```
pub(super) fn the_stop_carrying_the_lines(
    stop: RemovalStop,
    lines: &[String],
) -> RemovalStop {
    if lines.is_empty() {
        return stop;
    }
    return RemovalStop::TheActsOfForceBeforeTheStop {
        lines: lines.to_vec(),
        then: Box::new(stop),
    };
}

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
        RemovalStop::TheActsOfForceBeforeTheStop {
            lines,
            then,
        } => {
            if let RemovalStop::TheOriginCleanupsRecordCouldNotGoAfterTheDestroy {
                path,
                said,
            } = then.as_ref()
            {
                return Some(format!(
                    "the origin cleanup reported this before the removal stopped:\n  {}\nthen this removal stopped: the origin cleanup record at {} could not be updated after that attempt ({said}), and the clone was already destroyed when that attempt ran: this run destroyed the clone's own snapshots and its head, so nothing of the clone stands. The plan keeps every line this run wrote, and the record stands as it stood. Ways forward: fix what refused the record update and run the removal again, which adopts the plan and finishes the cleanup without destroying anything twice; the plan's own lines are the record of what this run destroyed.",
                    lines.join("\n  "),
                    path.display()
                ));
            }
            Some(format!(
                "what force did before this removal stopped, in the order it did it:\n  {}\nthen this removal stopped:\n{}",
                lines.join("\n  "),
                then.message()
            ))
        }
        _ => None,
    };
}
