//! Applying one look at the opened folder.

/// Import the public look shapes.
use super::types::{
    FolderLook,
    LookReport,
};
/// Import the library facts holder.
use super::library::LibraryFacts;

/// What:
///     `pub(super) fn apply_look(...) -> LookReport`
///     applies one folder look to the facts.
/// Why:
///     The public `LibraryFacts::apply_look` delegates here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyLook(facts: LibraryFacts, look: FolderLook, day: number): LookReport { throw new Error("unimplemented"); }
/// ```
pub(super) fn apply_look(
    _library: &mut LibraryFacts,
    _look: &FolderLook,
    _day: u32,
) -> LookReport {
    unimplemented!()
}
