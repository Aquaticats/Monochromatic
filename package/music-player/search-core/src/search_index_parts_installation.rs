//! Installing a Search library built on the side as the live parts snapshot.
//!
//! What:
//! `replace_library_from_parts` publishes another `SearchIndexParts` library under a new generation
//! in one compare-and-swap,
//! sharing every immutable part the built library already holds.
//! Why:
//! the desktop service builds a replaced library in batches beside the old one,
//! then needs to put that finished library in place without rebuilding its parts;
//! publishing against the snapshot it read refuses a writer that lost a race rather than overwriting it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const replaceLibraryFromParts = (index: SearchIndexParts, generation: number, built: SearchIndexParts) =>
//!   index.publishSnapshot(index.snapshot.load(), { ...built.snapshot.load(), generation });
//! ```

/// Imports the shared reference that holds the snapshot read for the compare-and-swap.
use std::sync::Arc;

/// Imports the snapshot and parts index types that the installation reads and publishes.
use crate::search_index_parts::{
    IndexSnapshot,
    SearchIndexParts,
};

/// Methods of `SearchIndexParts` that install a library built on the side.
impl SearchIndexParts {
    /// What:
    /// `replace_library_from_parts` publishes `built`'s tracks under `generation`,
    /// or refuses when another writer published since this call read its snapshot.
    /// Why:
    /// a feed on the side prepares and appends every batch without touching the live library,
    /// and this call swaps that finished library in with one snapshot publication;
    /// the parts and best-track lists are shared through their atomic references and the built answers are carried over,
    /// so the swap copies only the short part list,
    /// folder table and answer map without recomputing answers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const installed = live.replaceLibraryFromParts(newGeneration, built); // false when another writer published first
    /// ```
    pub fn replace_library_from_parts(
        &self,
        generation: u64,
        built: &SearchIndexParts,
    ) -> bool {
        // Read one snapshot of this index so the publication compares with it.
        let read: Arc<IndexSnapshot> = Arc::clone(&*self.snapshot.load());
        // Read one snapshot of the built library and share its existing immutable parts.
        let built_snapshot: Arc<IndexSnapshot> = Arc::clone(&*built.snapshot.load());
        // Build the new snapshot under the generation the caller names,
        // sharing the built parts and carrying its answers over without recomputing them.
        let next: IndexSnapshot = built_snapshot.with_generation_keeping_answers(generation);
        // Publish only if the pointer still names the snapshot read.
        return self.publish_snapshot(&read, next);
    }
}

/// Tests for installing a side-built library in `search_index_parts_installation_tests.rs`,
/// pulled in at this point.
#[cfg(test)]
#[path = "search_index_parts_installation_tests.rs"]
mod tests;
