//! What:
//!     Building the canonical bytes of an index from files and their functions.
//! Why:
//!     The same final state must produce the same bytes whether built from nothing or brought forward,
//!     so paths are written once and places are sorted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index-build.ts
//! // buildIndex(files, commit) and serializer.
//! ```

/// What:
///     The found-function record type stored in an index.
/// Why:
///     Each place carries the function's body checksum and first line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Function as FunctionRecord } from './function-found.ts';
/// ```
use crate::function_found::Function;
/// What:
///     The fixed error answer for a damaged existing index.
/// Why:
///     An update reads old places and refuses damaged ones instead of copying them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IndexUnreadable } from './index-error.ts';
/// ```
use crate::index_error::IndexUnreadable;
/// What:
///     The fixed header layout and checksum helpers.
/// Why:
///     The writer emits the same bytes the reader validates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as format from './index-format.ts';
/// ```
use crate::index_format::{
    HEADER_SIZE,
    Header,
    PLACE_RECORD_SIZE,
    PlaceRecord,
    hash_commit,
    hash_path_record_prefix,
    seal_place,
};
/// What:
///     The open index type whose places an update reads.
/// Why:
///     Bringing forward starts from an open index and its reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Index } from './index-open.ts';
/// ```
use crate::index_open::Index;
/// What:
///     The caller's byte reader bound the open index carries.
/// Why:
///     The update reads every old place through the caller's reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { IndexBytes } from './index-reader.ts';
/// ```
use crate::index_reader::IndexBytes;
/// What:
///     The three-way ordering type returned by place comparisons.
/// Why:
///     Sorting places uses one named comparison instead of an inline closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Ordering = -1 | 0 | 1;
/// ```
use std::cmp::Ordering;
/// What:
///     The ordered map that keeps paths and their entries canonical.
/// Why:
///     Sorting paths and places makes the output independent of input order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BTreeMap } from './sorted-map.ts';
/// ```
use std::collections::BTreeMap;

/// What:
///     One file handed to the index with its found functions.
///     `Vec<u8>` owns the path's bytes because a path need not be text,
///     and `Vec<Function>` owns the functions found in that file.
/// Why:
///     A file handed in replaces everything the index knew of its path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IndexedFile = { path: Uint8Array; functions: FunctionRecord[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IndexedFile {
    /// The file path as raw bytes,
    /// with no zero byte.
    pub path: Vec<u8>,
    /// The functions found in the file at that path.
    pub functions: Vec<Function>,
}

/// What:
///     The sortable inputs of one place record before serialization.
///     `&[u8]` borrows the path bytes from the map that owns them.
/// Why:
///     Places are sorted by checksum then path bytes then first line,
///     and identical places are dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlaceSource = { bodyChecksum: bigint; firstLine: bigint; path: Uint8Array; pathOffset: bigint };
/// ```
struct PlaceSource<'path> {
    /// The body checksum of the function.
    body_checksum: u64,
    /// The one-based declaration line of the function.
    first_line: u64,
    /// The path bytes this place points to.
    path: &'path [u8],
    /// The absolute offset of the path record in the written index.
    path_offset: u64,
}

/// What:
///     Orders two place sources by checksum,
///     then path bytes,
///     then first line.
/// Why:
///     One named comparison keeps the canonical order and avoids an inline closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function comparePlaceSources(left: PlaceSource, right: PlaceSource): number
/// ```
fn compare_place_sources(
    left: &PlaceSource<'_>,
    right: &PlaceSource<'_>,
) -> Ordering {
    let checksum_order = left.body_checksum.cmp(&right.body_checksum);
    if checksum_order != Ordering::Equal {
        return checksum_order;
    }
    let path_order = left.path.cmp(right.path);
    if path_order != Ordering::Equal {
        return path_order;
    }
    return left.first_line.cmp(&right.first_line);
}

/// What:
///     Reports whether two sorted place sources name the same place.
/// Why:
///     Identical places are dropped while writing so equal final states give equal bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function samePlaceSource(left: PlaceSource, right: PlaceSource): boolean
/// ```
fn same_place_source(
    left: &mut PlaceSource<'_>,
    right: &mut PlaceSource<'_>,
) -> bool {
    return left.body_checksum == right.body_checksum
        && left.path == right.path
        && left.first_line == right.first_line;
}

/// What:
///     Builds an index from nothing for the given files and commit bytes.
/// Why:
///     A caller with no old index calls this and writes the returned bytes to disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildIndex(files: IndexedFile[], commit: Uint8Array): Uint8Array
/// ```
pub fn build_index(
    files: &[IndexedFile],
    commit: &[u8],
) -> Vec<u8> {
    let mut by_path: BTreeMap<Vec<u8>, Vec<(u64, u64)>> = BTreeMap::new();
    for file in files {
        let mut entries: Vec<(u64, u64)> = Vec::new();
        for function in &file.functions {
            entries.push((function.body_checksum, function.first_line as u64));
        }
        by_path.insert(file.path.clone(), entries);
    }
    return serialize_index(&by_path, commit);
}

/// What:
///     Bringing an existing open index forward over changed and removed paths.
/// Why:
///     A file handed in replaces everything the index knew of that path,
///     removed paths disappear,
///     and every other place stays as it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Index<R>
/// ```
impl<R: IndexBytes> Index<R> {
    /// What:
    ///     Produces the bytes of a new index from this one,
    ///     the handed-in files,
    ///     the removed paths and the new opaque commit bytes.
    /// Why:
    ///     The caller writes the returned bytes down,
    ///     and equal final states give the same bytes as a fresh build.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bringForward(files: IndexedFile[], removedPaths: Uint8Array[], commit: Uint8Array): Uint8Array
    /// ```
    pub fn bring_forward(
        &mut self,
        files: &[IndexedFile],
        removed_paths: &[Vec<u8>],
        commit: &[u8],
    ) -> Result<Vec<u8>, IndexUnreadable> {
        let existing = self.all_places()?;
        let mut by_path: BTreeMap<Vec<u8>, Vec<(u64, u64)>> = BTreeMap::new();
        for place in existing {
            by_path
                .entry(place.path)
                .or_default()
                .push((place.body_checksum, place.first_line as u64));
        }
        for removed_path in removed_paths {
            by_path.remove(removed_path.as_slice());
        }
        for file in files {
            let mut entries: Vec<(u64, u64)> = Vec::new();
            for function in &file.functions {
                entries.push((function.body_checksum, function.first_line as u64));
            }
            by_path.insert(file.path.clone(), entries);
        }
        return Ok(serialize_index(&by_path, commit));
    }
}

/// What:
///     Serializes paths and their function places into canonical index bytes.
/// Why:
///     Building and bringing forward share this serializer,
///     so equal final states give equal bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serializeIndex(byPath: BTreeMap<Uint8Array, [bigint, bigint][]>, commit: Uint8Array): Uint8Array
/// ```
fn serialize_index(
    by_path: &BTreeMap<Vec<u8>, Vec<(u64, u64)>>,
    commit: &[u8],
) -> Vec<u8> {
    let commit_length = commit.len() as u64;
    let paths_offset = (HEADER_SIZE as u64)
        .checked_add(commit_length)
        .expect("index length fits in u64");
    let mut path_records: Vec<u8> = Vec::new();
    let mut path_cursor = paths_offset;
    let mut place_sources: Vec<PlaceSource<'_>> = Vec::new();
    for (path, entries) in by_path {
        if entries.is_empty() {
            continue;
        }
        let length_bytes = (path.len() as u64).to_le_bytes();
        path_records.extend_from_slice(&length_bytes);
        path_records.extend_from_slice(path.as_slice());
        let path_checksum = hash_path_record_prefix(&length_bytes, path.as_slice());
        path_records.extend_from_slice(&path_checksum.to_le_bytes());
        for (body_checksum, first_line) in entries {
            place_sources.push(PlaceSource {
                body_checksum: *body_checksum,
                first_line: *first_line,
                path: path.as_slice(),
                path_offset: path_cursor,
            });
        }
        let record_length = (8 + path.len() + 8) as u64;
        path_cursor = path_cursor
            .checked_add(record_length)
            .expect("index length fits in u64");
    }
    place_sources.sort_by(compare_place_sources);
    place_sources.dedup_by(same_place_source);
    let mut place_records: Vec<u8> = Vec::with_capacity(place_sources.len() * PLACE_RECORD_SIZE);
    for source in &place_sources {
        let record = seal_place(PlaceRecord {
            body_checksum: source.body_checksum,
            first_line: source.first_line,
            path_offset: source.path_offset,
        });
        place_records.extend_from_slice(&record);
    }
    let place_count = place_sources.len() as u64;
    let places_offset = path_cursor;
    let places_length = place_records.len() as u64;
    let total_length = places_offset
        .checked_add(places_length)
        .expect("index length fits in u64");
    let header = Header {
        total_length,
        commit_offset: HEADER_SIZE as u64,
        commit_length,
        commit_checksum: hash_commit(commit),
        place_count,
        places_offset,
        paths_offset,
        paths_length: path_records.len() as u64,
    };
    let total_length_usize =
        usize::try_from(total_length).expect("an index built in memory fits in usize");
    let mut bytes: Vec<u8> = Vec::with_capacity(total_length_usize);
    bytes.extend_from_slice(&header.encode());
    bytes.extend_from_slice(commit);
    bytes.extend_from_slice(&path_records);
    bytes.extend_from_slice(&place_records);
    return bytes;
}
