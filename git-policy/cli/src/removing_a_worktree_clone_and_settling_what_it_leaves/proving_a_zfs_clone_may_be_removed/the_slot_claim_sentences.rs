//! What:
//!  The two sentences a removal prints about who holds a slot's claim:
//!  another command's own removal,
//!  and a forced act that is still in flight.
//! Why:
//!  The two waits are different:
//!  the command that forked the child has gone,
//!  so a person sent to wait for a command would find none,
//!  and the moment the claim was taken is what says how long the act has run.
//!  Both are built from values rather than from the stop,
//!  so they sit here and the file that walks every stop keeps to its own subject.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const said = theSlotClaimSentence(slot, pid, path, forcedActSince);
//! ```

/// Import the borrowed path a sentence names the claim file by.
use crate::converting_the_main_checkout::single_owner_claim_record::ClaimPurpose;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use std::path::Path;
use std::time::Duration;

/// How long a wait lasted in the refusal's words.
fn waited_words(waited: Duration) -> String {
    if waited.as_secs() > 0 && waited.subsec_millis() == 0 {
        return format!("{} s", waited.as_secs());
    }
    if waited.as_secs() > 0 {
        return format!("{:.1} s", waited.as_secs_f64());
    }
    return format!("{} ms", waited.as_millis());
}

/// What:
///  The sentence of a slot another command holds,
///  or one a forced removal's detached child took over,
///  which the moment it did decides.
/// Why:
///  A second command that meets a forced act is told that the act is in flight and since when,
///  and a command's own removal is told to wait for the command,
///  so neither is sent looking for a process the other one is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theSlotClaimSentence(slot, pid, path, forcedActSince): string
/// ```
pub(super) fn the_slot_claim_sentence(
    slot: &str,
    pid: i64,
    path: &Path,
    forced_act_since: Option<&str>,
    waited: Option<Duration>,
) -> String {
    let sentence: String = match forced_act_since {
        // What: the sentence a second command reads while a forced removal's detached child still acts.
        // Why:  the wait is a forced act's and not another command's own removal, and a person who reads only the
        //  words about a command would go looking for a command that has already gone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return forcedActInFlight(slot, pid, path, since);
        // ```
        Some(since) => format!(
            "a forced act is in flight on the slot `{slot}` (process {pid}, claim file {}, since {since}), so this command took no claim, read no record and destroyed nothing. Nothing was destroyed by this run. Ways forward: wait for that act to finish, and read the receipt it files for how it came out; the next command that reads this slot says that receipt's line once the act has answered, and a claim whose process has gone is taken over by the next command under the claim's own rule.",
            path.display()
        ),
        None => {
            let held_clause: &str = match waited {
                Some(_duration) => {
                    "the removal waited for that removal of the same slot to end and gave up at its bound"
                }
                None => "a held slot is refused rather than queued",
            };
            format!(
                "another command holds the claim on the slot `{slot}` (process {pid}, claim file {}), so this removal took no claim, read no record and destroyed nothing. Nothing was destroyed by this run. Ways forward: wait for that command to end, or run the removal again once it has; {held_clause}, and a removal that was killed leaves a claim the next command takes over under the claim's own rule.",
                path.display()
            )
        }
    };
    return match waited {
        Some(duration) => format!(
            "{sentence} It waited {} before refusing.",
            waited_words(duration)
        ),
        None => sentence,
    };
}

/// What:
///  The one line a removal answers when a removal holder had just taken the worktree and its registration.
/// Why:
///  The person asked for the worktree to be gone and it is;
///  the command says in one line that the removal just took it and which removal did it.
pub(super) fn the_slot_was_just_removed_sentence(
    slot: &str,
    by: ClaimPurpose,
) -> String {
    return format!(
        "the worktree of the slot `{slot}` had just been removed by {}, and its registration ended, so this removal took no claim, read no record and destroyed nothing.",
        by.removed_by_words()
    );
}

/// What:
///  The sentence of either stop about who held the slot's claim,
///  and nothing for another stop.
/// Why:
///  The two arms stay in this file so the file that walks every stop keeps under its code-line limit.
pub(super) fn the_slot_claim_stop_sentence(stop: &RemovalStop) -> Option<String> {
    return match stop {
        RemovalStop::TheSlotIsClaimed {
            slot,
            pid,
            path,
            forced_act_since,
            waited,
        } => Some(the_slot_claim_sentence(
            slot.as_str(),
            *pid,
            path.as_path(),
            forced_act_since.as_deref(),
            *waited,
        )),
        RemovalStop::TheSlotWasJustRemoved {
            slot,
            by,
        } => Some(the_slot_was_just_removed_sentence(slot.as_str(), *by)),
        _other => None,
    };
}
