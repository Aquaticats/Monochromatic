//! Putting leading folders back onto every display path of a parts index.
//!
//! What:
//! `prefix_paths` rewrites each track's display path to the given folders,
//! a `/` and the path it had,
//! sharing titles and buckets as a path swap does.
//! Why:
//! a scan feeds paths with the folders cut that every track found so far shares.
//! When a later track does not share them,
//! every earlier path gets them back.
//! The index already holds those paths,
//! so the app does not build a list of all of them to hand across.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const prefixPaths = (index: SearchIndexParts, generation: number, folders: string) =>
//!   index.replacePaths(generation, index.paths().map((path) => `${folders}/${path}`));
//! ```

/// Imports the shared pointer that holds the snapshot read for the compare-and-swap.
use std::sync::Arc;

/// Imports the snapshot and parts index types that the rewrite reads and publishes.
use crate::search_index_parts::{
    IndexSnapshot,
    SearchIndexParts,
};
/// Imports the builder of a snapshot with swapped paths.
use crate::search_index_parts_replacement::prepare_replace_paths;

/// Methods of `SearchIndexParts` that lengthen display paths.
impl SearchIndexParts {
    /// What:
    /// `prefix_paths` puts `folders` and a `/` before every display path of library `expected_generation`,
    /// keeping the generation,
    /// and returns false when the library was replaced or another writer published first.
    /// Why:
    /// track positions and titles stay as they were,
    /// so a feeder goes on appending to the same library.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const lengthened = index.prefixPaths(generation, "Music");
    /// ```
    pub fn prefix_paths(
        &self,
        expected_generation: u64,
        folders: &str,
    ) -> bool {
        // Read one snapshot for the paths, the check and the publication.
        let read: Arc<IndexSnapshot> = Arc::clone(&*self.snapshot.load());
        // Walk the parts in library order, so the new paths are in track order.
        let mut paths: Vec<String> = Vec::with_capacity(read.track_count);
        for part in &read.parts {
            for position in 0..part.storage.track_count() {
                paths.push(format!("{folders}/{}", part.storage.path(position)));
            }
        }
        // A stale generation gives nothing to publish.
        let Some(next) = prepare_replace_paths(&read, expected_generation, &paths) else {
            return false;
        };
        // Publish only if the pointer still names the snapshot read.
        return self.publish_snapshot(&read, next);
    }
}

/// Tests in `search_index_parts_path_prefix_tests.rs`,
/// pulled in at this point.
#[cfg(test)]
#[path = "search_index_parts_path_prefix_tests.rs"]
mod tests;
