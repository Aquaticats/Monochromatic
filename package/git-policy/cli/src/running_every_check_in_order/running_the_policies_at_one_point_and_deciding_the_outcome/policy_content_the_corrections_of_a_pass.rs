//! What:
//!  The corrections of a fixing lifecycle:
//!  what a policy proposes during a pass,
//!  and the corrected bytes a later pass reads.
//! Why:
//!  `policy_content.rs` keeps this state and stands under the file-size limit,
//!  so the proposals a state holds until its pass ends,
//!  and the map of corrected files,
//!  are read and written here.
//!  A policy proposes,
//!  the fix loop applies after the pass,
//!  and nothing reaches the worktree until the fix installs them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class ContentState { #proposals: Correction[]; #corrected: Map<Uint8Array, InstallChange>; }
//! ```

/// Import the change a converged fix installs,
///  which also records a corrected file.
use crate::reading_what_a_commit_would_save::the_records_a_correction_install_hands_between_its_steps::direct_fix_install_records::InstallChange;
/// Import the state these methods attach to,
///  and the one correction a policy proposes.
use crate::running_every_check_in_order::running_the_policies_at_one_point_and_deciding_the_outcome::content_offered_to_policies::{
    ContentState,
    Correction,
};
/// What:
///  `BTreeMap<K, V>` is a map kept sorted by key;
///  its sibling `HashMap` keeps no order at all.
/// Why:
///   Corrected files are keyed by pathname bytes,
///  and their sorted order is Git's byte order,
///  which is the order a fix summary lists them in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Map<string, Uint8Array>, iterated in sorted key order.
/// ```
use std::collections::BTreeMap;
/// What:
///  `Rc<T>` is a shared handle to one value counted at run time;
///  its siblings `Box<T>` and `Arc<T>` differ in being a sole owner
///  and in being shareable across threads.
/// Why:
///   A corrected file's bytes are shared with the state that recorded them,
///  so a copy of that state copies no bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A reference two owners share; nothing is copied.
/// ```
use std::rc::Rc;

/// What:
///  `impl ContentState { ... }` continued:
///  corrections of a fixing lifecycle.
/// Why:
///   A policy proposes,
///  the fix loop applies after the pass,
///  and later passes read the corrected bytes;
///  nothing reaches the worktree until the fix installs them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ContentState { propose(c) {} takeProposals() {} apply(cs) {} }
/// ```
impl ContentState {
    /// What:
    ///  Record one correction a policy proposes in the current pass.
    /// Why:
    ///   Corrections wait until the pass ends,
    ///  so every policy of the pass reads the same bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// propose(correction: Correction): void;
    /// ```
    pub fn propose(
        &mut self,
        correction: Correction,
    ) {
        self.proposals.push(correction);
    }

    /// What:
    ///  Hand over the current pass's proposals and forget them.
    ///       `std::mem::take` moves the list out and leaves an empty one behind.
    /// Why:
    ///   Each pass starts with no proposals,
    ///  and a proposal is applied at most once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeProposals(): Correction[];
    /// ```
    pub fn take_proposals(&mut self) -> Vec<Correction> {
        return std::mem::take(&mut self.proposals);
    }

    /// What:
    ///  Apply corrections in order.
    ///  A file whose correction restores its original bytes is no longer corrected.
    /// Why:
    ///   The corrected map then equals another state's map exactly when both states hold the same bytes in every file,
    ///  which the fix loop's cycle check needs.
    ///  A file's original is the bytes its first correction replaced;
    ///  a file restored
    ///       and corrected again replaces those same bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// apply(corrections: Correction[]): void;
    /// ```
    pub fn apply(
        &mut self,
        corrections: Vec<Correction>,
    ) {
        for correction in corrections {
            let original: Rc<[u8]> = match self.corrected.get(&correction.path) {
                Some(file) => Rc::clone(&file.original),
                None => correction.before,
            };
            if *original == *correction.after {
                self.corrected.remove(&correction.path);
            } else {
                self.corrected.insert(
                    correction.path.clone(),
                    InstallChange {
                        path: correction.path,
                        mode: correction.mode,
                        original,
                        replacement: correction.after,
                    },
                );
            }
        }
    }

    /// What:
    ///  A copy of every corrected file,
    ///  by pathname.
    ///  Copies share the bytes.
    /// Why:
    ///   The fix loop keeps one per changed state to recognize a repeated state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// correctedState(): Map<string, InstallChange>;
    /// ```
    pub(crate) fn corrected_state(&self) -> BTreeMap<Vec<u8>, InstallChange> {
        return self.corrected.clone();
    }

    /// What:
    ///  The pathnames of every file this invocation corrected,
    ///  in Git's byte order.
    /// Why:
    ///   A later pass of another policy sees a manifest this pass raised,
    ///  so the dependent rule reacts in the same commit instead of missing a path
    ///  that was not among the originally selected candidates.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// correctedPaths(): Uint8Array[];
    /// ```
    pub(crate) fn corrected_paths(&self) -> Vec<Vec<u8>> {
        return self.corrected.keys().cloned().collect();
    }

    /// What:
    ///  Every corrected file,
    ///  in Git's byte order of pathnames.
    /// Why:
    ///   These are the changes a converged fix installs,
    ///  and the order its summary lists them in.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// installChanges(): InstallChange[];
    /// ```
    pub(crate) fn install_changes(&self) -> Vec<InstallChange> {
        // `.values().cloned().collect()` copies each change in key order into a list.
        return self.corrected.values().cloned().collect();
    }

    /// What:
    ///  Whether this pass holds a correction for the candidate at `path`,
    ///  so that candidate's bytes come from the correction and never from its object.
    /// Why:
    ///  A reader that says something about an object must ask this first.
    ///  The object of a corrected file is not the content that was judged,
    ///  and a verdict remembered against it would be a verdict about bytes nothing read.
    ///  `&[u8]` borrows the pathname in Git's own bytes,
    ///  the sibling being `String`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isCorrected(path: Uint8Array): boolean { return this.corrected.has(path); }
    /// ```
    pub(crate) fn is_corrected(
        &self,
        path: &[u8],
    ) -> bool {
        return self.corrected.contains_key(path);
    }
}
