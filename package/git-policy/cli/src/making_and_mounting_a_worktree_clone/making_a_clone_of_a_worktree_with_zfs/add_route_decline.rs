//! What:
//!  Why the ZFS add route declined an add after its gate,
//!  and the one line a person reads for it.
//! Why:
//!  The route answers an add it does not serve with the ordinary path,
//!  and that answer was one value for a route that was never asked and for one
//!  that declined after its gate,
//!  so a declined add reached Git's own checkout without a word,
//!  and a person took it for a clone (issue 6680).
//!  The line names the check that declined the add,
//!  what it found,
//!  and the route the slot takes instead,
//!  in the register the account companion's refusals already use.
//!  The line is a value here,
//!  and `add_route_run.rs` writes it once,
//!  because a control reads a value,
//!  and no control changes the streams of the process it runs in.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Answered<T> = { kind: 'served'; value: T } | { kind: 'declined'; decline: Decline };
//! ```

/// The route a slot takes once the managed add is given up,
/// which is the words the companion's own refusals name.
use crate::making_and_mounting_a_worktree_clone::the_account_companion_of_the_zfs_add::THE_FALLBACK_ROUTE;

/// What:
///  What one call of the route answered:
///  the add it served,
///  or the decline a person reads.
/// Why:
///  One value answered both before,
///  so a declined add had no line,
///  and no caller could tell it from a route that was never asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answered<T> = { kind: 'served'; value: T } | { kind: 'declined'; decline: Decline };
/// ```
pub(crate) enum Answered<T> {
    /// What:
    ///  The add the call served,
    ///  with what the call answers about it.
    /// Why:
    ///  A served add is the route's own work,
    ///  and the caller reads the lines that work printed.
    Served(T),
    /// What:
    ///  The add the call declined after its gate.
    /// Why:
    ///  The caller says this in one line and lets the ladder serve the add.
    Declined(Decline),
}

/// What:
///  One decline after the gate:
///  the check that declined the add and what it found.
/// Why:
///  A person has to know which check answered to act on it,
///  and the route the slot takes instead has to stand beside them,
///  so no one takes Git's own checkout for a clone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Decline = { check: string; found: string };
/// ```
pub(crate) struct Decline {
    /// What:
    ///  The check that declined the add,
    ///  in the words the records name that check by.
    /// Why:
    ///  A person who looks the check up needs the same words the record uses.
    check: &'static str,
    /// What:
    ///  What the check found,
    ///  in the check's own sentence or sentences.
    /// Why:
    ///  The reason is the part a person acts on,
    ///  so it is the check's own words rather than a summary of them.
    found: String,
}

impl Decline {
    /// What:
    ///  The reason a new folder cannot take a managed clone.
    /// Why:
    ///  The next route can still add an ordinary worktree at an unused name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { check: 'the worktree folder', found };
    /// ```
    pub(crate) fn a_new_folder_the_handler_cannot_record(found: String) -> Decline {
        return Decline {
            check: "cannot use a ZFS clone because",
            found,
        };
    }

    /// What:
    ///  The decline of a source the fill's own restore cannot prove,
    ///  carrying every reason the check found.
    /// Why:
    ///  Such a restore would end after the clone and the origin snapshot were made,
    ///  so the route gives the add up before the claim,
    ///  and the person needs the paths that made it give up.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const decline = aSourceTheRestoreCannotProve(reasons);
    /// ```
    pub(crate) fn a_source_the_restore_cannot_prove(reasons: Vec<String>) -> Decline {
        // What: `reasons.join("; ")` puts the check's sentences in one line, ...
        let found: String = reasons.join("; ");
        // What: `Decline { check, found }` builds the record ...
        return Decline {
            check: "the source the fill's own restore cannot prove:",
            found,
        };
    }

    /// What:
    ///  The decline of a source with an unfinished merge.
    /// Why:
    ///  The clone would carry the open merge's `MERGE_HEAD` and unmerged index,
    ///  which the fill's restore does not prove;
    ///  the ladder settles its own source check and gives the add to Git's own checkout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const decline = aSourceInAnUnfinishedMerge(reason);
    /// ```
    pub(crate) fn a_source_in_an_unfinished_merge(reason: String) -> Decline {
        return Decline {
            check: "the source has an unfinished merge:",
            found: reason,
        };
    }

    /// What:
    ///  The decline of a source whose shapes the fill's proof could not read.
    /// Why:
    ///  A question the proof could not answer proves nothing about the source,
    ///  so the route gives the add up,
    ///  and the person reads why the question went unanswered.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const decline = aSourceTheProofCouldNotRead(reason);
    /// ```
    pub(crate) fn a_source_the_proof_could_not_read(reason: String) -> Decline {
        // What: `format!("({reason})")` holds the check's sentence in brackets ...
        let found: String = format!("({reason})");
        // What: `Decline { check, found }` builds the record ...
        return Decline {
            check: "the source the fill's own restore must prove could not be read",
            found,
        };
    }

    /// What:
    ///  The check and what it found,
    ///  without the route's trailing sentence,
    ///  for the timing record of the ordinary add that follows.
    /// Why:
    ///  The record has to say why no clone was made,
    ///  and the line's wording belongs to the person's stream.
    pub(crate) fn reason(&self) -> String {
        return format!("{check} {found}", check = self.check, found = self.found);
    }

    /// What:
    ///  A decline of a linked worktree that holds ignored entries the main checkout does not,
    ///  whose clone from the main checkout would silently miss them.
    /// Why:
    ///  Today's add copies the invoking worktree's own ignored state;
    ///  the ordinary add keeps that,
    ///  and the record says why the clone was not made.
    pub(crate) fn a_linked_worktree_with_ignored_entries_of_its_own(found: String) -> Decline {
        return Decline {
            check: "the linked worktree holds ignored entries the main checkout does not:",
            found,
        };
    }

    /// What:
    ///  The one line a person reads for this decline,
    ///  ending with the newline the route's other lines end with.
    /// Why:
    ///  One shape holds the line and one writer says it,
    ///  so no call site decides what a person reads,
    ///  and the route the slot took stands in every decline's own words.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const line = `managed add declined: ${check} ${found}; this slot takes ${route}.\n`;
    /// ```
    pub(crate) fn line(&self) -> String {
        // What: `format!` builds the whole line from the three parts ...
        return format!(
            "managed add declined: {check} {found}; this slot takes {THE_FALLBACK_ROUTE}.\n",
            check = self.check,
            found = self.found
        );
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "add_route_decline_tests.rs"]
mod tests;
