//! Constructors for the parts-backed Search index.
//!
//! What:
//! `SearchIndexParts::new` makes an empty shared index whose appends merge trailing small parts at the chosen set size,
//! and `new_with_merge_set_size` makes an empty index with a test-chosen set size or no merging.
//! Why:
//! the owner's tail-merging rule is on for every production index,
//! while the tests and measurement choose small or measured set sizes and a never-merge control;
//! the constructor module keeps the parts type file under the code-line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const index = SearchIndexParts.new(1);
//! const control = SearchIndexParts.newWithMergeSetSize(1, undefined);
//! ```

/// Imports the atomic snapshot pointer that every new index starts with.
use arc_swap::ArcSwap;

/// Imports the snapshot and parts index types that the constructors build.
use crate::search_index_parts::{
    IndexSnapshot,
    SearchIndexParts,
};
/// Imports the set size every production index uses for tail merging.
use crate::search_index_parts_merging::MERGE_SET_SIZE;

/// Methods of `SearchIndexParts` that create an empty library.
impl SearchIndexParts {
    /// What:
    /// `new` makes an empty shared index for library `generation` whose appends merge trailing small parts
    /// once they add up to `MERGE_SET_SIZE` names.
    /// Why:
    /// an empty library has no parts and no tracks,
    /// and the owner's chosen rule is on for every index the apps make.
    #[must_use]
    pub fn new(generation: u64) -> SearchIndexParts {
        // Wrap the empty snapshot in one atomic pointer and turn the measured merge rule on.
        return SearchIndexParts {
            snapshot: ArcSwap::from_pointee(IndexSnapshot::empty(generation)),
            merge_set_size: Some(MERGE_SET_SIZE),
        };
    }

    /// What:
    /// `new_with_merge_set_size` makes an empty shared index for library `generation`
    /// whose appends merge trailing small parts at `merge_set_size` names,
    /// or never merge when it is `None`.
    /// Why:
    /// the merging tests and measurement choose small or measured set sizes and a never-merge control
    /// without changing the rule every production index uses.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn new_with_merge_set_size(
        generation: u64,
        merge_set_size: Option<usize>,
    ) -> SearchIndexParts {
        // Wrap the empty snapshot in one atomic pointer and keep the supplied merge rule.
        return SearchIndexParts {
            snapshot: ArcSwap::from_pointee(IndexSnapshot::empty(generation)),
            merge_set_size,
        };
    }
}
