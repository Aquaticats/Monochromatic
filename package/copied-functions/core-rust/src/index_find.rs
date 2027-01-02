//! What:
//!     Asking an open index which functions of a commit stand elsewhere.
//! Why:
//!     A commit looks up only the functions it brings,
//!     reading the sorted place records by binary search instead of the whole index.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // index-find.ts
//! // findCopies(index, files) and placesWithChecksum(index, checksum).
//! ```

/// What:
///     The found-function record type carried in the answer.
/// Why:
///     Each reported copy includes the incoming function and its other places.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Function as FunctionRecord } from './function-found.ts';
/// ```
use crate::function_found::Function;
/// What:
///     The file input type whose functions are looked up.
/// Why:
///     A commit hands in each changed file with its found functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { IndexedFile } from './index-build.ts';
/// ```
use crate::index_build::IndexedFile;
/// What:
///     The error answer for a damaged index seen while asking.
/// Why:
///     A failed record check stops the answer instead of naming a wrong place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { IndexUnreadable } from './index-error.ts';
/// ```
use crate::index_error::IndexUnreadable;
/// What:
///     The open index type and its record readers.
/// Why:
///     Asking binary-searches place records and reads the matched paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Index } from './index-open.ts';
/// ```
use crate::index_open::Index;
/// What:
///     The caller's byte reader bound the open index carries.
/// Why:
///     Asking is an inherent method on any open index.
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
///     The ordered maps and sets that group checksums and handed-in paths.
/// Why:
///     One index lookup serves every incoming function with the same checksum,
///     and handed-in paths are excluded by lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BTreeMap, BTreeSet } from './sorted-collections.ts';
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// What:
///     One place where a function body stands:
///     its path,
///     first line and checksum.
/// Why:
///     The caller names another place beside the incoming function in a commit message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FunctionPlace = { path: Uint8Array; firstLine: number; bodyChecksum: bigint };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FunctionPlace {
    /// The path of the file holding the function,
    /// as raw bytes.
    pub path: Vec<u8>,
    /// The one-based line where the function declaration starts.
    pub first_line: usize,
    /// The stable checksum of the function body.
    pub body_checksum: u64,
}

/// What:
///     One function handed in that stands elsewhere,
///     with all its other places.
/// Why:
///     A commit message names the incoming function and every other place that copies its body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FunctionCopy = { path: Uint8Array; function: FunctionRecord; otherPlaces: FunctionPlace[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FunctionCopy {
    /// The path of the incoming file that holds the function.
    pub path: Vec<u8>,
    /// The incoming function record itself.
    pub function: Function,
    /// Every other place with the same body checksum.
    pub other_places: Vec<FunctionPlace>,
}

/// What:
///     Orders two places by path bytes,
///     then first line,
///     then checksum.
/// Why:
///     One named comparison gives a stable answer order without an inline closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function comparePlaces(left: FunctionPlace, right: FunctionPlace): number
/// ```
fn compare_places(
    left: &FunctionPlace,
    right: &FunctionPlace,
) -> Ordering {
    let path_order = left.path.cmp(&right.path);
    if path_order != Ordering::Equal {
        return path_order;
    }
    let line_order = left.first_line.cmp(&right.first_line);
    if line_order != Ordering::Equal {
        return line_order;
    }
    return left.body_checksum.cmp(&right.body_checksum);
}

/// What:
///     The index queries that answer which functions stand elsewhere.
/// Why:
///     One binary search per checksum reads only a few fixed place records and their paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Index<R>
/// ```
impl<R: IndexBytes> Index<R> {
    /// What:
    ///     Finds every indexed place whose body checksum equals the one asked for.
    /// Why:
    ///     Sorted place records let one binary search jump near the checksum,
    ///     then only equal records are scanned.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// placesWithChecksum(bodyChecksum: bigint): FunctionPlace[]
    /// ```
    pub(crate) fn places_with_checksum(
        &mut self,
        body_checksum: u64,
    ) -> Result<Vec<FunctionPlace>, IndexUnreadable> {
        let mut low: u64 = 0;
        let mut high: u64 = self.place_count;
        while low < high {
            let middle = low + (high - low) / 2;
            let record = self.read_place(middle)?;
            if record.body_checksum < body_checksum {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        let mut places: Vec<FunctionPlace> = Vec::new();
        let mut index = low;
        while index < self.place_count {
            let record = self.read_place(index)?;
            if record.body_checksum > body_checksum {
                break;
            }
            if record.body_checksum == body_checksum {
                let path = self.read_path(record.path_offset)?;
                let Ok(first_line) = usize::try_from(record.first_line) else {
                    return Err(IndexUnreadable);
                };
                places.push(FunctionPlace {
                    path,
                    first_line,
                    body_checksum: record.body_checksum,
                });
            }
            index += 1;
        }
        return Ok(places);
    }

    /// What:
    ///     Reports every incoming function that stands elsewhere in the index or the same batch.
    /// Why:
    ///     A function whose path is handed in is an older state of that file and does not count;
    ///     two incoming functions with the same body still count for each other.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// findCopies(files: IndexedFile[]): FunctionCopy[]
    /// ```
    pub fn find_copies(
        &mut self,
        files: &[IndexedFile],
    ) -> Result<Vec<FunctionCopy>, IndexUnreadable> {
        let mut incoming: Vec<(&[u8], &Function)> = Vec::new();
        let mut handed_in_paths: BTreeSet<&[u8]> = BTreeSet::new();
        for file in files {
            handed_in_paths.insert(file.path.as_slice());
            for function in &file.functions {
                incoming.push((file.path.as_slice(), function));
            }
        }
        let mut groups: BTreeMap<u64, Vec<usize>> = BTreeMap::new();
        for (position, (_path, function)) in incoming.iter().enumerate() {
            groups
                .entry(function.body_checksum)
                .or_default()
                .push(position);
        }
        let mut index_places: BTreeMap<u64, Vec<FunctionPlace>> = BTreeMap::new();
        for checksum in groups.keys() {
            let places = self.places_with_checksum(*checksum)?;
            index_places.insert(*checksum, places);
        }
        let mut copies: Vec<FunctionCopy> = Vec::new();
        for (position, (path, function)) in incoming.iter().enumerate() {
            let mut other_places: Vec<FunctionPlace> = Vec::new();
            if let Some(places) = index_places.get(&function.body_checksum) {
                for place in places {
                    if !handed_in_paths.contains(place.path.as_slice()) {
                        other_places.push(place.clone());
                    }
                }
            }
            if let Some(group) = groups.get(&function.body_checksum) {
                for other_position in group {
                    if *other_position == position {
                        continue;
                    }
                    let Some((other_path, other_function)) = incoming.get(*other_position) else {
                        continue;
                    };
                    other_places.push(FunctionPlace {
                        path: other_path.to_vec(),
                        first_line: other_function.first_line,
                        body_checksum: other_function.body_checksum,
                    });
                }
            }
            if other_places.is_empty() {
                continue;
            }
            other_places.sort_by(compare_places);
            other_places.dedup();
            copies.push(FunctionCopy {
                path: path.to_vec(),
                function: (*function).clone(),
                other_places,
            });
        }
        return Ok(copies);
    }
}
