//! What:
//!     Opening an index from a caller's byte reader and reading its records.
//! Why:
//!     The caller opens the file itself,
//!     and every section read validates its own bytes so damage becomes an unreadable index.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index-open.ts
//! // openIndex(reader) and Index reading helpers.
//! ```

/// What:
///     The error value every damaged or unreadable index returns.
/// Why:
///     The caller rebuilds on this one answer rather than handling reasons.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IndexUnreadable } from './index-error.ts';
/// ```
use crate::index_error::IndexUnreadable;
/// What:
///     The fixed format decoder and checksum helpers.
/// Why:
///     Opening and reading decode the same layout the writer encodes.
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
    layout_is_valid,
    u64_at,
    unseal_place,
};
/// What:
///     The caller's reader trait.
/// Why:
///     The crate opens no file itself and asks for bytes at exact offsets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { IndexBytes } from './index-reader.ts';
/// ```
use crate::index_reader::IndexBytes;
/// What:
///     The ordered map caching each path record read while listing an index.
/// Why:
///     One path can hold many places,
///     so the same path record is read once and reused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BTreeMap } from './sorted-map.ts';
/// ```
use std::collections::BTreeMap;

/// What:
///     Reads one exact range from `reader` after checking it lies inside `total_length`.
/// Why:
///     A short reader or a range outside the header's length is damage and returns the fixed error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readExactFrom(reader: IndexBytes, totalLength: bigint, offset: bigint, destination: Uint8Array): void
/// ```
fn read_exact_from<R: IndexBytes>(
    reader: &mut R,
    total_length: u64,
    offset: u64,
    destination: &mut [u8],
) -> Result<(), IndexUnreadable> {
    let Some(end) = offset.checked_add(destination.len() as u64) else {
        return Err(IndexUnreadable);
    };
    if end > total_length {
        return Err(IndexUnreadable);
    }
    if !reader.read_at(offset, destination) {
        return Err(IndexUnreadable);
    }
    return Ok(());
}

/// What:
///     One open index over the caller's reader.
///     `Index<R>` is generic over `R: IndexBytes` (like a TS class over an interface).
/// Why:
///     Asking reads only the records it needs,
///     and the open value carries the header fields and opaque commit bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Index<R extends IndexBytes> {
///   constructor(reader: R, header: Header, commit: Uint8Array) {}
/// }
/// ```
pub struct Index<R: IndexBytes> {
    /// The caller's reader,
    /// kept so each query can read its places.
    pub(crate) reader: R,
    /// The opaque commit bytes carried unchanged through the header.
    pub(crate) commit: Vec<u8>,
    /// The whole index length the header must match on every read.
    pub(crate) total_length: u64,
    /// The number of sorted place records.
    pub(crate) place_count: u64,
    /// The byte offset where the place records start.
    pub(crate) places_offset: u64,
    /// The byte offset where the path records start.
    pub(crate) paths_offset: u64,
    /// The number of bytes of path records.
    pub(crate) paths_length: u64,
}

/// What:
///     Opens an index from a caller's reader,
///     checking magic,
///     version,
///     layout,
///     length and commit checksum.
/// Why:
///     A damaged header or commit must not become a usable index;
///     body sections are checked as they are read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openIndex<R extends IndexBytes>(reader: R): Index<R>
/// ```
pub fn open_index<R: IndexBytes>(mut reader: R) -> Result<Index<R>, IndexUnreadable> {
    let reader_length = reader.length();
    if reader_length < HEADER_SIZE as u64 {
        return Err(IndexUnreadable);
    }
    let mut header_bytes = [0_u8; HEADER_SIZE];
    if !reader.read_at(0, &mut header_bytes) {
        return Err(IndexUnreadable);
    }
    let Some(header) = Header::decode(&header_bytes) else {
        return Err(IndexUnreadable);
    };
    if !layout_is_valid(&header, reader_length) {
        return Err(IndexUnreadable);
    }
    let Ok(commit_length) = usize::try_from(header.commit_length) else {
        return Err(IndexUnreadable);
    };
    let mut commit = vec![0_u8; commit_length];
    read_exact_from(
        &mut reader,
        header.total_length,
        header.commit_offset,
        &mut commit,
    )?;
    if hash_commit(&commit) != header.commit_checksum {
        return Err(IndexUnreadable);
    }
    return Ok(Index {
        reader,
        commit,
        total_length: header.total_length,
        place_count: header.place_count,
        places_offset: header.places_offset,
        paths_offset: header.paths_offset,
        paths_length: header.paths_length,
    });
}

/// What:
///     The open index operations callers and other modules use.
/// Why:
///     They read the commit,
///     fetch one place record,
///     and fetch one path record with checksum checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Index<R>
/// ```
impl<R: IndexBytes> Index<R> {
    /// What:
    ///     Returns the opaque commit bytes the index was built with.
    /// Why:
    ///     The caller hands in the commit and gets the same bytes back without the crate reading them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// commit(): Uint8Array { return this.commitBytes; }
    /// ```
    pub fn commit(&self) -> &[u8] {
        return self.commit.as_slice();
    }

    /// What:
    ///     Reads one exact range inside the index,
    ///     returning the fixed error when it lies outside or the reader fails.
    /// Why:
    ///     Every record read goes through one bounds check so bad bytes cannot panic.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readExact(offset: bigint, destination: Uint8Array): void
    /// ```
    pub(crate) fn read_exact(
        &mut self,
        offset: u64,
        destination: &mut [u8],
    ) -> Result<(), IndexUnreadable> {
        return read_exact_from(&mut self.reader, self.total_length, offset, destination);
    }

    /// What:
    ///     Reads and checks one place record by its sorted index.
    /// Why:
    ///     Binary search and the match scan trust a record only after its checksum and path offset pass.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readPlace(index: bigint): PlaceRecord
    /// ```
    pub(crate) fn read_place(
        &mut self,
        index: u64,
    ) -> Result<PlaceRecord, IndexUnreadable> {
        if index >= self.place_count {
            return Err(IndexUnreadable);
        }
        let Some(relative) = index.checked_mul(PLACE_RECORD_SIZE as u64) else {
            return Err(IndexUnreadable);
        };
        let Some(offset) = self.places_offset.checked_add(relative) else {
            return Err(IndexUnreadable);
        };
        let mut bytes = [0_u8; PLACE_RECORD_SIZE];
        self.read_exact(offset, &mut bytes)?;
        let Some(record) = unseal_place(&bytes) else {
            return Err(IndexUnreadable);
        };
        let Some(paths_end) = self.paths_offset.checked_add(self.paths_length) else {
            return Err(IndexUnreadable);
        };
        if record.path_offset < self.paths_offset || record.path_offset >= paths_end {
            return Err(IndexUnreadable);
        }
        return Ok(record);
    }

    /// What:
    ///     Reads and checks one path record at its absolute offset.
    /// Why:
    ///     A place points to the one copy of its path,
    ///     and the path checksum refuses a changed length or path byte.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readPath(offset: bigint): Uint8Array
    /// ```
    pub(crate) fn read_path(
        &mut self,
        offset: u64,
    ) -> Result<Vec<u8>, IndexUnreadable> {
        let Some(paths_end) = self.paths_offset.checked_add(self.paths_length) else {
            return Err(IndexUnreadable);
        };
        if offset < self.paths_offset || offset >= paths_end {
            return Err(IndexUnreadable);
        }
        let mut length_bytes = [0_u8; 8];
        self.read_exact(offset, &mut length_bytes)?;
        let length = u64::from_le_bytes(length_bytes);
        let Some(after_length_prefix) = offset.checked_add(8) else {
            return Err(IndexUnreadable);
        };
        let Some(after_path) = after_length_prefix.checked_add(length) else {
            return Err(IndexUnreadable);
        };
        let Some(record_end) = after_path.checked_add(8) else {
            return Err(IndexUnreadable);
        };
        if record_end > paths_end {
            return Err(IndexUnreadable);
        }
        let Ok(path_length) = usize::try_from(length) else {
            return Err(IndexUnreadable);
        };
        let Some(tail_length) = path_length.checked_add(8) else {
            return Err(IndexUnreadable);
        };
        let Some(bytes_offset) = offset.checked_add(8) else {
            return Err(IndexUnreadable);
        };
        let mut tail = vec![0_u8; tail_length];
        self.read_exact(bytes_offset, &mut tail)?;
        let Some(stored_checksum) = u64_at(&tail, path_length) else {
            return Err(IndexUnreadable);
        };
        let computed_checksum = hash_path_record_prefix(&length_bytes, &tail[..path_length]);
        if stored_checksum != computed_checksum {
            return Err(IndexUnreadable);
        }
        return Ok(tail[..path_length].to_vec());
    }

    /// What:
    ///     Reads every place record with its path into a list.
    /// Why:
    ///     Bringing an index forward carries every unchanged place into the new bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// allPlaces(): StoredPlace[]
    /// ```
    pub(crate) fn all_places(&mut self) -> Result<Vec<StoredPlace>, IndexUnreadable> {
        let mut cached_paths: BTreeMap<u64, Vec<u8>> = BTreeMap::new();
        let mut places: Vec<StoredPlace> = Vec::new();
        let mut index: u64 = 0;
        while index < self.place_count {
            let record = self.read_place(index)?;
            let path = match cached_paths.get(&record.path_offset) {
                Some(cached) => cached.clone(),
                None => {
                    let read = self.read_path(record.path_offset)?;
                    cached_paths.insert(record.path_offset, read.clone());
                    read
                }
            };
            let Ok(first_line) = usize::try_from(record.first_line) else {
                return Err(IndexUnreadable);
            };
            places.push(StoredPlace {
                path,
                body_checksum: record.body_checksum,
                first_line,
            });
            index += 1;
        }
        return Ok(places);
    }
}

/// What:
///     One place read from an open index with its path bytes.
/// Why:
///     An update carries old places and replaces only the paths it was given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StoredPlace = { path: Uint8Array; bodyChecksum: bigint; firstLine: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct StoredPlace {
    /// The raw path bytes of the file holding the function.
    pub(crate) path: Vec<u8>,
    /// The stable checksum of the function body.
    pub(crate) body_checksum: u64,
    /// The one-based declaration line of the function.
    pub(crate) first_line: usize,
}
