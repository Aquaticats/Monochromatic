//! What a search reads from a whole index,
//! one part or a snapshot of parts.
//!
//! What:
//! `TrackView` gives the track text,
//! lengths and buckets that matching reads;
//! `ResultView` gives the paths,
//! folders and root rule that selection and row building read.
//! Why:
//! the whole index,
//! one immutable part and a snapshot of parts all hold the same searchable fields in different containers,
//! so one matching and ranking implementation works for each of them through these traits.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! interface TrackView { trackCount(): number; norm(pos: number): string; /* ... */ }
//! interface ResultView { path(pos: number): string; folder(slot: number): FolderRecord | undefined; /* ... */ }
//! ```

/// Imports the whole index type and the listed-folder iterator that implements both views.
use crate::search_index::{
    ListedFolders,
    SearchIndex,
};
/// Imports the ranked candidate and the cached one-character answer that the whole index keeps.
use crate::search_index_rank::Ranked;
/// Imports the folder record that result lookups return.
use crate::search_index_records::FolderRecord;
/// Imports the single-character answer the whole index caches.
use crate::search_index_top::single_character_tracks;

/// What:
/// `pub(crate) trait TrackView` is the track fields that choosing a bucket and tiering its members read.
/// Why:
/// matching a query needs only normalized titles,
/// their lengths and the two bucket maps;
/// a part and a whole index both expose those without copying them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TrackView {
///   trackCount(): number;
///   norm(position: number): string;
///   nlen(position: number): number;
///   bucketFirst(character: string): number[];
///   bucketPair(pair: [string, string]): number[];
///   singleCharacterMatches(character: string): [Ranked[], number];
/// }
/// ```
pub(crate) trait TrackView {
    /// Number of tracks this view holds.
    fn track_count(&self) -> usize;
    /// Trimmed normalized title of track `position`.
    fn norm(
        &self,
        position: usize,
    ) -> &str;
    /// UTF-16 length of track `position`'s normalized title.
    fn nlen(
        &self,
        position: usize,
    ) -> u32;
    /// Track positions whose word starts with `character`.
    fn bucket_first(
        &self,
        character: char,
    ) -> &[u32];
    /// Track positions whose word starts with the character pair.
    fn bucket_pair(
        &self,
        pair: (char, char),
    ) -> &[u32];
    /// Ranked matches and their count for a one-character query.
    fn single_character_matches(
        &self,
        character: char,
    ) -> (Vec<Ranked>, usize);
}

/// What:
/// `pub(crate) trait ResultView` is the display fields that ordering and row building read.
/// Why:
/// selecting the best five hundred and turning them into rows needs a track's path and a folder's record;
/// a whole index and a snapshot of parts both answer those questions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ResultView {
///   path(position: number): string;
///   folder(slot: number): FolderRecord | undefined;
///   listedFolders(): Iterator<number>;
///   rootGroupListed(): boolean;
/// }
/// ```
pub(crate) trait ResultView {
    /// Display path of the track at `position`,
    /// or an empty string past the end.
    fn path(
        &self,
        position: usize,
    ) -> &str;
    /// Folder record of `slot`,
    /// or `None` when the slot is not a folder table entry.
    fn folder(
        &self,
        slot: usize,
    ) -> Option<&FolderRecord>;
    /// Slots of the folders that Search offers as results.
    fn listed_folders(&self) -> ListedFolders<'_>;
    /// Whether the root-level group is offered as a folder result.
    fn root_group_listed(&self) -> bool;
}

/// What:
/// `impl TrackView for SearchIndex` reads the whole index's existing storage fields.
/// Why:
/// the whole index keeps its cached one-character answer,
/// while the generic matching code asks for the same track fields a part would provide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // SearchIndex already has these methods; the interface only names them.
/// ```
impl TrackView for SearchIndex {
    /// Delegates to the whole index's track count.
    fn track_count(&self) -> usize {
        return SearchIndex::track_count(self);
    }

    /// Delegates to the whole index's normalized title lookup.
    fn norm(
        &self,
        position: usize,
    ) -> &str {
        return SearchIndex::norm(self, position);
    }

    /// Delegates to the whole index's title-length lookup.
    fn nlen(
        &self,
        position: usize,
    ) -> u32 {
        return SearchIndex::nlen(self, position);
    }

    /// Delegates to the whole index's first-character bucket map.
    fn bucket_first(
        &self,
        character: char,
    ) -> &[u32] {
        return SearchIndex::bucket_first(self, character);
    }

    /// Delegates to the whole index's two-character bucket map.
    fn bucket_pair(
        &self,
        pair: (char, char),
    ) -> &[u32] {
        return SearchIndex::bucket_pair(self, pair);
    }

    /// Reads the whole index's cached single-character answer.
    fn single_character_matches(
        &self,
        character: char,
    ) -> (Vec<Ranked>, usize) {
        return single_character_tracks(self, character);
    }
}

/// What:
/// `impl ResultView for SearchIndex` reads the whole index's paths and folder table.
/// Why:
/// ranking and row building use one generic implementation for a whole index and a snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // SearchIndex already exposes path, folder, folders and root_group_listed.
/// ```
impl ResultView for SearchIndex {
    /// Delegates to the whole index's path lookup.
    fn path(
        &self,
        position: usize,
    ) -> &str {
        return SearchIndex::path(self, position);
    }

    /// Delegates to the whole index's folder lookup.
    fn folder(
        &self,
        slot: usize,
    ) -> Option<&FolderRecord> {
        return SearchIndex::folder(self, slot);
    }

    /// Delegates to the whole index's listed-folder iterator.
    fn listed_folders(&self) -> ListedFolders<'_> {
        return SearchIndex::listed_folders(self);
    }

    /// Delegates to the whole index's root-level group rule.
    fn root_group_listed(&self) -> bool {
        return SearchIndex::root_group_listed(self);
    }
}
