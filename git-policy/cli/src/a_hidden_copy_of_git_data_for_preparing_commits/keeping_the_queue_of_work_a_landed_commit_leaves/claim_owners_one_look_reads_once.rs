//! What:
//!  Whether a live command holds a claim,
//!  asked by one look of the drain about many records,
//!  with each folder of claims listed once for the whole look.
//! Why:
//!  A look asks this about every unfinished add that waits in the queue,
//!  and a listing per question is every waiting record times every name in the folder:
//!  with 137 records and 8,736 names the looks kept all four workers of the service busy for hours,
//!  so the links of new worktrees and the pushes of `main` waited behind them (2026-12-31).
//!  A claim taken after the listing is not seen by this look.
//!  That is the gap any look has between its question and its act:
//!  the run that follows takes the slot's claim itself and steps back from a live owner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const owners = new ClaimOwnersOfOneLook(); // filled as the look asks
//! owners.aLiveCommandHolds(folder, prefix);
//! ```

/// Who holds a claim whose newest generation the caller already read.
use crate::converting_the_main_checkout::single_owner_claim::live_owner_at_generation;
/// The newest generation of every item in one folder.
use crate::converting_the_main_checkout::single_owner_claim_files::newest_generations;
/// The folders this look listed,
///  by path.
use std::collections::BTreeMap;
/// Names of claims.
use std::ffi::{
    OsStr,
    OsString,
};
/// The folders claims are kept in.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The folders of claims one look has listed so far,
///  each with the newest generation of every item in it.
/// Why:
///  One value lives exactly as long as one look,
///  so nothing it read can be mistaken for the state a later look meets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ClaimOwnersOfOneLook { #folders = new Map<string, Map<string, number>>(); }
/// ```
pub(crate) struct ClaimOwnersOfOneLook {
    folders: BTreeMap<PathBuf, BTreeMap<OsString, u64>>,
}

impl ClaimOwnersOfOneLook {
    /// A look that has listed no folder yet.
    pub(crate) fn before_any_question() -> Self {
        return Self {
            folders: BTreeMap::new(),
        };
    }

    /// What:
    ///  Whether a live command holds the claim `prefix` in `folder`.
    /// Why:
    ///  A folder that is missing or cannot be listed names no owner,
    ///  as it does for a question about one claim alone in this drain:
    ///  the record is then tried,
    ///  and its run says what it could not read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// aLiveCommandHolds(folder: string, prefix: string): boolean
    /// ```
    pub(crate) fn a_live_command_holds(
        &mut self,
        folder: &Path,
        prefix: &OsStr,
    ) -> bool {
        if !self.folders.contains_key(folder) {
            self.folders.insert(
                folder.to_path_buf(),
                newest_generations(folder).unwrap_or_default(),
            );
        }
        let Some(generation) = self
            .folders
            .get(folder)
            .and_then(|newest| return newest.get(prefix))
        else {
            return false;
        };
        return matches!(
            live_owner_at_generation(folder, prefix, *generation),
            Ok(Some(_))
        );
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "claim_owners_one_look_reads_once_tests.rs"]
mod tests;
