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
    place_sources.sort_by(|left, right| {
        return left
            .body_checksum
            .cmp(&right.body_checksum)
            .then_with(|| return left.path.cmp(right.path))
            .then_with(|| return left.first_line.cmp(&right.first_line));
    });
    place_sources.dedup_by(|left, right| {
        return left.body_checksum == right.body_checksum
            && left.path == right.path
            && left.first_line == right.first_line;
    });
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
