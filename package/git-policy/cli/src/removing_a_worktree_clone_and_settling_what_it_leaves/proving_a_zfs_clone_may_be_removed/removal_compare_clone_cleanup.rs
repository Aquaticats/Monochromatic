//! What:
//!  The seam one whole removal asks to clear the comparison clone a proof left behind,
//!  after the read-only proof and before the removal's first unmount or destroy.
//! Why:
//!  A comparison clone is a clone of the same origin snapshot the removal must destroy,
//!  so a removal that cannot clear it stops with every record still standing,
//!  and a host control answers the seam without a ZFS pool.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface CompareCloneCleanup { cleanUp(commonDir: string, slot: string): Result<void, string> }
//! ```

use std::path::Path;

/// What:
///  Clears the comparison clone of one slot,
///  if one stands,
///  and answers the reason it could not.
/// Why:
///  The removal calls this under the slot's claim after its read-only proof and before its first unmount or destroy,
///  so a backup clone of the origin snapshot never outlives the binding that finds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CompareCloneCleanup = { cleanUp(commonDir: string, slot: string): Result<void, string> };
/// ```
pub(crate) trait CompareCloneCleanup {
    /// Clear the comparison clone this slot's compare-clone record names.
    ///
    /// # Throws
    /// The record cannot be read,
    /// the clone cannot be unmounted or destroyed,
    /// or a record of the comparison cannot be removed.
    fn clean_up(
        &self,
        common_dir: &Path,
        slot: &str,
    ) -> Result<(), String>;
}

/// What:
///  A cleanup that answers nothing stands,
///  for controls of removals that are about another step.
/// Why:
///  The removal's seams carry one cleanup always,
///  and a control whose fixture has no comparison clone states that here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noCompareCloneCleanup: CompareCloneCleanup = { cleanUp: () => ok() };
/// ```
pub(crate) struct NoCompareCloneCleanup;

impl CompareCloneCleanup for NoCompareCloneCleanup {
    fn clean_up(
        &self,
        _common_dir: &Path,
        _slot: &str,
    ) -> Result<(), String> {
        // What: `Ok(())` is the success variant of `Result`; this control has no comparison clone to clear.
        // Why: the fixture leaves no compare-clone record behind, so there is nothing the removal owes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }
}

/// What:
///  A cleanup over a function the caller hands in,
///  which a public entry point takes without naming the trait in its own signature.
/// Why:
///  A caller outside this folder chooses whether the comparison clone is cleared at all,
///  and a control states the cleanup as a plain function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CleanupByFunction implements CompareCloneCleanup { cleanUp = this.fn; }
/// ```
pub(crate) struct CleanupByFunction<'a> {
    /// The call this cleanup makes for one slot.
    pub(crate) call: &'a dyn Fn(&Path, &str) -> Result<(), String>,
}

impl CompareCloneCleanup for CleanupByFunction<'_> {
    fn clean_up(
        &self,
        common_dir: &Path,
        slot: &str,
    ) -> Result<(), String> {
        return (self.call)(common_dir, slot);
    }
}

/// What:
///  A function-shaped cleanup that answers nothing stands,
///  for a removal path that has no comparison clone of its own to clear.
/// Why:
///  A caller handing in a function pointer needs one value,
///  and a path whose fixture never compared a tree states that here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noCompareCloneCleanup(): void {}
/// ```
pub(crate) fn no_compare_clone_cleanup(
    _common_dir: &Path,
    _slot: &str,
) -> Result<(), String> {
    return Ok(());
}
