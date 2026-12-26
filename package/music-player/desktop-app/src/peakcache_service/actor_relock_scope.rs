//! Which tracks a renewal of the locks covers,
//! and whether one is due.

/// Import the actor this module extends.
use super::actor::ActorState;
/// Import the owned path type.
use std::path::PathBuf;
/// Import the catalog row's listing.
use truepeak_core::PrivacyCacheListed;

/// What:
///     `const CHANGES_A_RENEWAL_WAITS_FOR: usize = 16` is the share of a listing,
///     one in this many tracks,
///     that must have changed before its locks are written again within one listing.
/// Why:
///     A lock tries ten files and opens with two of them changed.
///     With one track in sixteen changed,
///     about one lock in fifty has three or more changed among its ten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHANGES_A_RENEWAL_WAITS_FOR = 16;
/// ```
const CHANGES_A_RENEWAL_WAITS_FOR: usize = 16;

/// What:
///     `fn path_of_row((path, _listed): (PathBuf, PrivacyCacheListed)) -> PathBuf` takes a catalog row apart
///     and keeps its path.
/// Why:
///     A named function serves as the `map` step over every catalog row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const pathOfRow = ([path]: [string, PrivacyCacheListed]): string => path;
/// ```
fn path_of_row((path, _listed): (PathBuf, PrivacyCacheListed)) -> PathBuf {
    return path;
}

/// Which tracks,
/// and when.
impl ActorState {
    /// What:
    ///     `fn unit_paths(&self, asked: Vec<PathBuf>) -> Vec<PathBuf>` answers every listed path in catalog order,
    ///     followed by the asked paths the catalog does not hold.
    ///     `&self` only reads the actor,
    ///     and `asked` is taken over by this function.
    /// Why:
    ///     The catalog holds the whole folder,
    ///     which the locks are made from.
    ///     A file a watcher found after the listing is only among the asked paths.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unitPaths(asked: string[]): string[] {
    ///   return [...this.pages.allRows().map(([path]) => path), ...asked.filter((p) => !this.pages.rowOfPath(p))];
    /// }
    /// ```
    pub(super) fn unit_paths(
        &self,
        asked: Vec<PathBuf>,
    ) -> Vec<PathBuf> {
        // What:     Collect the path of every catalog row. `into_iter().map(..).collect()` is an array `map`.
        // Why:      Only the paths are kept; the gather phase reads each listing again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unit = this.pages.allRows().map(([path]) => path);
        // ```
        let mut unit: Vec<PathBuf> = self.pages.all_rows().into_iter().map(path_of_row).collect();
        // Add the asked paths without a catalog row. `is_none` is "not found".
        for path in asked {
            if self.pages.row_of_path(&path).is_none() {
                unit.push(path);
            }
        }
        // The last statement hands the list back.
        return unit;
    }

    /// What:
    ///     `fn locks_still_hold(&self) -> bool` tells whether this listing's locks were written
    ///     and fewer than one track in `CHANGES_A_RENEWAL_WAITS_FOR` changed since.
    /// Why:
    ///     A lock of eight files still opens with two of them changed,
    ///     so changes spread over a small share of a folder leave nearly every lock opening it.
    ///     In a folder of fewer tracks than the constant every change renews.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// locksStillHold(): boolean { return this.relockedRows.size > 0 && this.relockChanged.size * SHARE < this.pages.rowCount(); }
    /// ```
    pub(super) fn locks_still_hold(&self) -> bool {
        // `saturating_mul` stops at the largest number instead of wrapping around.
        return !self.relocked_rows.is_empty()
            && self
                .relock_changed
                .len()
                .saturating_mul(CHANGES_A_RENEWAL_WAITS_FOR)
                < self.pages.row_count();
    }
}
