//! Reading one snapshot's library number,
//! track count and display paths.
//!
//! What:
//! `generation_and_track_count` reads a library number and track count from one snapshot;
//! `matching_paths_generation` compares every display path with a caller's list in one snapshot
//! and returns that snapshot's generation when they match.
//! Why:
//! a writer names the generation and track count it expects from the same snapshot,
//! and the desktop service adopts a finished scan only when every streamed path equals the final list;
//! both reads must not mix two snapshots.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const [generation, tracks] = index.generationAndTrackCount();
//! const generation = index.matchingPathsGeneration(names); // number | undefined
//! ```

/// Imports the parts index type whose snapshot this module reads.
use crate::search_index_parts::SearchIndexParts;

/// Methods of `SearchIndexParts` that read one snapshot's library facts.
impl SearchIndexParts {
    /// What:
    /// `generation_and_track_count` returns the generation and track count of one loaded snapshot.
    /// Why:
    /// a writer that reads the two separately could see a new generation beside an old track count
    /// and build a batch against a library state that never existed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const { generation, trackCount } = index.snapshot.load();
    /// ```
    #[must_use]
    pub fn generation_and_track_count(&self) -> (u64, usize) {
        // Load one snapshot so the generation and track count belong together.
        let snapshot = self.snapshot.load();
        // Return both facts from that snapshot.
        return (snapshot.generation, snapshot.track_count);
    }

    /// What:
    /// `matching_paths_generation` returns the generation of the loaded snapshot when its display paths
    /// equal `names` in order and count,
    /// or `None` when any path differs.
    /// Why:
    /// the desktop service checks whether a streamed library equals the final scan list;
    /// comparing every path in one snapshot keeps the generation it adopts from belonging to another library.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const generation = parts.matchingPathsGeneration(names); // Some(generation) when every path equals names
    /// ```
    #[must_use]
    pub fn matching_paths_generation<S: AsRef<str>>(
        &self,
        names: &[S],
    ) -> Option<u64> {
        // Load one snapshot so the compared paths and the returned generation belong to the same library.
        let snapshot = self.snapshot.load();
        // A different track count cannot match the list.
        if snapshot.track_count != names.len() {
            // `None` is the absent variant of `Option`.
            return None;
        }
        // Walk each part's paths at their library positions in part order.
        for part in &snapshot.parts {
            // Read how many tracks this part holds.
            let count: usize = part.storage.track_count();
            for local in 0..count {
                // Find the caller's name at this track's library position.
                let position: usize = part.start + local;
                // A missing name refuses the match instead of comparing an earlier track twice.
                let Some(name) = names.get(position) else {
                    // Return the absent variant when the parts do not line up with the list.
                    return None;
                };
                // Compare the borrowed path text with the borrowed caller name.
                if part.storage.path(local) != name.as_ref() {
                    // The first different path refuses the whole match.
                    return None;
                }
            }
        }
        // Every path matched, so the snapshot's generation is the library the list describes.
        return Some(snapshot.generation);
    }
}

/// Tests for reading snapshot facts in `search_index_parts_snapshot_reads_tests.rs`,
/// pulled in at this point.
#[cfg(test)]
#[path = "search_index_parts_snapshot_reads_tests.rs"]
mod tests;
