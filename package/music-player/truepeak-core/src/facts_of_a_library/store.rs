//! The facts of one library in little memory,
//! one fact for each path.
//!
//! A `TrackFact` with its path kept twice in a standard map took several hundred bytes a track.
//! Here a folder's part of a path is kept once for all its files,
//! the file's part once in one block of bytes,
//! the numbers once without an `Option` around each,
//! and the table that finds a path holds four bytes a cell.
//! A `TrackFact` is made again when somebody asks for one.

/// Import the fact record the rest of the crate speaks in.
/// What:
///     `TrackFact` is one track's path,
///     size,
///     time,
///     and measurements as the file stores them.
/// Why:
///     Callers hand records in and get records back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TrackFact } from "../appended_records/types";
/// ```
use crate::appended_records::TrackFact;
/// Import the gain decision kind.
/// What:
///     `DecisionKind` is the one-byte tag saying how a level was reached.
/// Why:
///     It is stored as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DecisionKind } from "../decision";
/// ```
use crate::decision::DecisionKind;
/// Import the identity of a build's measurements.
/// What:
///     `CacheIdentity` is the four numbers naming what measured a level.
/// Why:
///     Every stored level has this build's identity,
///     so it is held once for all tracks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CacheIdentity } from "../policy";
/// ```
use crate::policy::CacheIdentity;
/// Import the table that finds a place by its key's hash.
/// What:
///     `PlacesByHash` holds places only,
///     no keys.
/// Why:
///     Paths and folders are kept once,
///     here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlacesByHash } from "./places_by_hash";
/// ```
use super::places_by_hash::PlacesByHash;
/// Import the standard library's randomly seeded hasher factory.
/// What:
///     `RandomState` makes hashers seeded differently in each process,
///     as `HashMap` does.
/// Why:
///     A hostile facts file cannot pick paths that all land in one cell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built into Map, so there is nothing to import.
/// ```
use std::collections::hash_map::RandomState;
/// Import the hashing interfaces.
/// What:
///     `BuildHasher` makes a hasher,
///     and `Hasher` takes bytes and gives the hash.
/// Why:
///     A path is hashed from its two parts without joining them first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built into Map, so there is nothing to import.
/// ```
use std::hash::{BuildHasher, Hasher};

/// How many facts one chunk of the list holds.
/// The list grows by a chunk,
/// so reading a large library never holds the old and the new list at once.
const CHUNK: usize = 4096;

/// Bit of `Numbers::known` set when the length is known.
const DURATION: u8 = 1;
/// Bit set when the gain is known.
const GAIN: u8 = 2;
/// Bit set when the measured peak is known.
const PEAK: u8 = 4;
/// Bit set when this build measured the level.
const MEASURED_HERE: u8 = 8;
/// Bit set when the content ID is known.
const CONTENT: u8 = 16;
/// Bit set when the file is marked gone.
const GONE: u8 = 32;

/// What:
///     `struct Numbers` is everything of a fact but its path.
///     `[u64; 2]` is a fixed pair of 64-bit numbers holding one 128-bit number:
///     the sibling `i128` or `u128` must start at a multiple of sixteen bytes,
///     which pads the record.
///     An absent value is zero and its bit in `known` is clear.
/// Why:
///     `Option<f64>` takes sixteen bytes and `Option<u128>` thirty two,
///     one bit says the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Numbers = { size: bigint; time: bigint; durationSecs: number; contentId: bigint; known: number /* bits */ };
/// ```
#[derive(Clone, Copy, PartialEq)]
struct Numbers {
    /// File size in bytes.
    size: u64,
    /// Modification time in nanoseconds,
    /// low half first.
    time: [u64; 2],
    /// Track length in seconds.
    duration_secs: f64,
    /// Content ID,
    /// low half first.
    content_id: [u64; 2],
    /// Normalization gain.
    gain: f32,
    /// Measured peak.
    measured_peak: f32,
    /// Day the file was first missed.
    gone_since_day: u32,
    /// How the level was reached,
    /// which needs one byte with its `Option`.
    decision_kind: Option<DecisionKind>,
    /// Which of the values are present.
    known: u8,
}

/// Splits a 128-bit number into its low and high halves.
fn halves(value: u128) -> [u64; 2] {
    // What:     `as u64` keeps the low 64 bits, and `>> 64` moves the high ones down first.
    // Why:      Both halves are kept, so nothing is lost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [BigInt.asUintN(64, value), value >> 64n];
    // ```
    return [value as u64, (value >> 64) as u64];
}

/// Joins the halves of a 128-bit number.
fn joined(parts: [u64; 2]) -> u128 {
    // What:     `u128::from` widens without loss, `<<` shifts bits up, and `|` joins them.
    // Why:      The reverse of `halves`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parts[0] | (parts[1] << 64n);
    // ```
    return u128::from(parts[0]) | (u128::from(parts[1]) << 64);
}

/// Where a run of bytes starts in a block and how long it is,
/// both as 32-bit numbers.
#[derive(Clone, Copy)]
struct Span {
    /// First byte.
    start: u32,
    /// Count of bytes.
    length: u32,
}

/// Converts a place or length to the 32 bits it is stored in.
fn narrow(value: usize) -> u32 {
    // What:     `u32::try_from` fails when the number does not fit, and `expect` stops the program with these words.
    // Why:      A library of four billion tracks or four gigabytes of names does not fit any device this runs on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (value > 0xffffffff) throw new Error(...); return value;
    // ```
    return u32::try_from(value).expect("the facts of one library stay below 32 bits of places and name bytes");
}

/// The bytes a span names in a block.
fn bytes_of(
    block: &[u8],
    span: Span,
) -> &[u8] {
    // What:     `&block[a..b]` lends the bytes from `a` up to `b` without copying them.
    // Why:      A name is read where it lies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return block.subarray(start, start + length);
    // ```
    return &block[span.start as usize..span.start as usize + span.length as usize];
}

/// Adds bytes at the end of a block and says where they lie.
fn added(
    block: &mut Vec<u8>,
    bytes: &[u8],
) -> Span {
    let span: Span = Span { start: narrow(block.len()), length: narrow(bytes.len()) };
    // Copies the bytes onto the end of the block.
    block.extend_from_slice(bytes);
    return span;
}

/// Cuts a path after its last `/` into the folder's part and the file's part,
/// which joined are the path again.
fn cut(path: &[u8]) -> (&[u8], &[u8]) {
    // What:     `iter().rposition(..)` gives the place of the last byte the closure accepts, or nothing.
    //           `|byte| ...` is an arrow function, and `b'/'` is the byte value of the slash.
    // Why:      Files of one folder share everything up to here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const at = path.lastIndexOf(0x2f) + 1; return [path.subarray(0, at), path.subarray(at)];
    // ```
    let at: usize = match path.iter().rposition(|byte| return *byte == b'/') {
        Some(slash) => slash + 1,
        None => 0,
    };
    return path.split_at(at);
}

/// The hash of a path given as its two parts.
/// Every caller cuts with `cut`,
/// so one path is always hashed the same way.
fn hash_of_parts(
    seeds: &RandomState,
    folder: &[u8],
    name: &[u8],
) -> u64 {
    // What:     `build_hasher()` makes one seeded hasher; `write` feeds it and `finish` reads the hash.
    // Why:      The folder's length goes in too, so the two parts cannot be moved across the cut.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return hash(folder, folder.length, name);
    // ```
    let mut hasher = seeds.build_hasher();
    hasher.write(folder);
    hasher.write_usize(folder.len());
    hasher.write(name);
    return hasher.finish();
}

/// One stored fact:
/// its numbers,
/// which folder it lies in,
/// and where its file's part of the path lies.
#[derive(Clone, Copy)]
struct Slot {
    /// Everything but the path.
    numbers: Numbers,
    /// Place of the folder's part in `Folders::spans`.
    folder: u32,
    /// The file's part in `FactStore::names`.
    name: Span,
}

/// The folders' parts of the paths,
/// each kept once.
#[derive(Default)]
struct Folders {
    /// All folder parts,
    /// one after another.
    bytes: Vec<u8>,
    /// Where each folder part lies.
    spans: Vec<Span>,
    /// Finds a folder's place by its bytes.
    by_hash: PlacesByHash,
}

/// The folder operations.
impl Folders {
    /// The bytes of the folder at a place.
    fn part(
        &self,
        place: u32,
    ) -> &[u8] {
        return bytes_of(&self.bytes, self.spans[place as usize]);
    }

    /// The place of a folder's part,
    /// added when it is new.
    fn place_of(
        &mut self,
        seeds: &RandomState,
        folder: &[u8],
    ) -> u32 {
        let hash: u64 = seeds.hash_one(folder);
        // What:     `if let Some(x) = ...` runs the block only when the table found one.
        // Why:      A known folder is not added again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (found !== undefined) return found;
        // ```
        if let Some(found) = self.by_hash.find(hash, |place| return self.part(place) == folder) {
            return found;
        }
        let place: u32 = narrow(self.spans.len());
        let span: Span = added(&mut self.bytes, folder);
        self.spans.push(span);
        // What:     `let Folders { .. } = self;` names the fields apart.
        // Why:      The table is changed while the callback reads the other two, which Rust allows only field by field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { bytes, spans, byHash } = this;
        // ```
        let Folders { bytes, spans, by_hash } = self;
        by_hash.insert(place, hash, |moved| return seeds.hash_one(bytes_of(bytes, spans[moved as usize])));
        return place;
    }
}

/// The facts of one library,
/// one for each path,
/// found by path or by place.
/// Places run from zero to `len() - 1` and stay until a fact is removed.
pub(super) struct FactStore {
    /// This build's identity,
    /// the only one a stored level can have.
    identity: CacheIdentity,
    /// Seeds of the two tables' hashes.
    seeds: RandomState,
    /// The facts,
    /// in chunks of `CHUNK`.
    chunks: Vec<Vec<Slot>>,
    /// The folders' parts.
    folders: Folders,
    /// The files' parts,
    /// one after another.
    names: Vec<u8>,
    /// Finds a fact's place by its path.
    by_path: PlacesByHash,
    /// Facts stored.
    count: usize,
    /// Facts removed since the store was made,
    /// whose name bytes are still in the block.
    removed: usize,
}

/// The unit tests of the store.
#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;

/// The store's operations.
impl FactStore {
    /// An empty store for one build's measurements.
    pub(super) fn new(identity: CacheIdentity) -> FactStore {
        // What:     `Vec::new()`, `default()`, and `RandomState::new()` make empty lists, empty tables, and fresh seeds.
        // Why:      Nothing is stored yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new FactStore(identity);
        // ```
        return FactStore {
            identity,
            seeds: RandomState::new(),
            chunks: Vec::new(),
            folders: Folders::default(),
            names: Vec::new(),
            by_path: PlacesByHash::default(),
            count: 0,
            removed: 0,
        };
    }

    /// How many facts are stored.
    pub(super) fn len(&self) -> usize {
        return self.count;
    }

    /// Whether facts were removed,
    /// so a store made anew would be smaller.
    pub(super) fn has_removed(&self) -> bool {
        return self.removed > 0;
    }

    /// The fact record at a place.
    fn slot(
        &self,
        place: usize,
    ) -> &Slot {
        return &self.chunks[place / CHUNK][place % CHUNK];
    }

    /// The place of a path's fact,
    /// or nothing.
    pub(super) fn find(
        &self,
        path: &[u8],
    ) -> Option<usize> {
        // What:     `let (folder, name) = ...` takes the two returned values apart.
        // Why:      Stored paths are compared part by part.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [folder, name] = cut(path);
        // ```
        let (folder, name) = cut(path);
        let found: Option<u32> = self.by_path.find(hash_of_parts(&self.seeds, folder, name), |place| {
            let slot: &Slot = self.slot(place as usize);
            return bytes_of(&self.names, slot.name) == name && self.folders.part(slot.folder) == folder;
        });
        // What:     `?` returns "nothing" early when `found` is `None`.
        // Why:      An unknown path has no place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (found === undefined) return undefined;
        // ```
        return Some(found? as usize);
    }

    /// Writes the path at a place into a buffer the caller reuses.
    pub(super) fn path_into(
        &self,
        place: usize,
        buffer: &mut Vec<u8>,
    ) {
        let slot: &Slot = self.slot(place);
        buffer.clear();
        buffer.extend_from_slice(self.folders.part(slot.folder));
        buffer.extend_from_slice(bytes_of(&self.names, slot.name));
    }

    /// The path at a place,
    /// as bytes of its own.
    pub(super) fn path(
        &self,
        place: usize,
    ) -> Vec<u8> {
        let slot: &Slot = self.slot(place);
        // What:     `concat()` joins the two borrowed parts into one new `Vec<u8>`, sized exactly.
        // Why:      The caller keeps the path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Uint8Array([...folder, ...name]);
        // ```
        return [self.folders.part(slot.folder), bytes_of(&self.names, slot.name)].concat();
    }

    /// File size at a place.
    pub(super) fn size(
        &self,
        place: usize,
    ) -> u64 {
        return self.slot(place).numbers.size;
    }

    /// Modification time at a place.
    pub(super) fn time_nanos(
        &self,
        place: usize,
    ) -> i128 {
        // `as i128` reads the same 128 bits as a signed number again.
        return joined(self.slot(place).numbers.time) as i128;
    }

    /// Day the file at a place was first missed,
    /// or nothing when it is not marked gone.
    pub(super) fn gone_since_day(
        &self,
        place: usize,
    ) -> Option<u32> {
        let numbers: &Numbers = &self.slot(place).numbers;
        // What:     `(bits != 0).then_some(x)` is `Some(x)` when true and `None` when false.
        // Why:      The bit says whether the number means anything.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return known & GONE ? goneSinceDay : undefined;
        // ```
        return (numbers.known & GONE != 0).then_some(numbers.gone_since_day);
    }

    /// The record of the fact at a place,
    /// made anew.
    pub(super) fn fact(
        &self,
        place: usize,
    ) -> TrackFact {
        let numbers: Numbers = self.slot(place).numbers;
        // What:     A closure that asks whether one bit of `known` is set.
        // Why:      Each optional field reads its own bit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const has = (bit: number) => (numbers.known & bit) !== 0;
        // ```
        let has = |bit: u8| return numbers.known & bit != 0;
        return TrackFact {
            path: self.path(place),
            size: numbers.size,
            time_nanos: joined(numbers.time) as i128,
            duration_secs: has(DURATION).then_some(numbers.duration_secs),
            gain: has(GAIN).then_some(numbers.gain),
            measured_peak: has(PEAK).then_some(numbers.measured_peak),
            decision_kind: numbers.decision_kind,
            measured_by: has(MEASURED_HERE).then_some(self.identity),
            content_id: has(CONTENT).then(|| return joined(numbers.content_id)),
            gone_since_day: self.gone_since_day(place),
        };
    }

    /// The stored form of a record's numbers.
    /// A record's `measured_by` is nothing or this build's identity:
    /// loading strips any other,
    /// and every change stamps this one.
    fn numbers_of(
        &self,
        fact: &TrackFact,
    ) -> Numbers {
        // Checked in debug builds, which the tests run.
        debug_assert!(fact.measured_by.is_none_or(|by| return by == self.identity));
        // What:     `if x.is_some() { bit } else { 0 }` per field, joined with `|`.
        // Why:      One byte remembers which values are present.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const known = (fact.durationSecs !== undefined ? DURATION : 0) | ...;
        // ```
        let known: u8 = (if fact.duration_secs.is_some() { DURATION } else { 0 })
            | (if fact.gain.is_some() { GAIN } else { 0 })
            | (if fact.measured_peak.is_some() { PEAK } else { 0 })
            | (if fact.measured_by.is_some() { MEASURED_HERE } else { 0 })
            | (if fact.content_id.is_some() { CONTENT } else { 0 })
            | (if fact.gone_since_day.is_some() { GONE } else { 0 });
        // `unwrap_or(0.0)` and `unwrap_or(0)` store zero for an absent value.
        return Numbers {
            size: fact.size,
            time: halves(fact.time_nanos as u128),
            duration_secs: fact.duration_secs.unwrap_or(0.0),
            content_id: halves(fact.content_id.unwrap_or(0)),
            gain: fact.gain.unwrap_or(0.0),
            measured_peak: fact.measured_peak.unwrap_or(0.0),
            gone_since_day: fact.gone_since_day.unwrap_or(0),
            decision_kind: fact.decision_kind,
            known,
        };
    }

    /// Whether the fact at a place is exactly this record,
    /// whose path is that place's.
    pub(super) fn holds(
        &self,
        place: usize,
        fact: &TrackFact,
    ) -> bool {
        return self.slot(place).numbers == self.numbers_of(fact);
    }

    /// Stores a record over the fact of the same path,
    /// or as a new fact.
    /// Says whether the path was already held.
    pub(super) fn put(
        &mut self,
        fact: &TrackFact,
    ) -> bool {
        let numbers: Numbers = self.numbers_of(fact);
        // A known path keeps its place and its name bytes.
        if let Some(place) = self.find(&fact.path) {
            self.chunks[place / CHUNK][place % CHUNK].numbers = numbers;
            return true;
        }
        let (folder, name) = cut(&fact.path);
        let folder_place: u32 = self.folders.place_of(&self.seeds, folder);
        let name_span: Span = added(&mut self.names, name);
        if self.count % CHUNK == 0 {
            self.chunks.push(Vec::new());
        }
        let place: u32 = narrow(self.count);
        self.chunks[self.count / CHUNK].push(Slot { numbers, folder: folder_place, name: name_span });
        self.count += 1;
        let hash: u64 = hash_of_parts(&self.seeds, folder, name);
        // What:     Name the fields apart, as in `Folders::place_of`.
        // Why:      The table changes while the callback reads the facts and names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // byPath.insert(place, hash, moved => hashAt(moved));
        // ```
        let FactStore { seeds, chunks, folders, names, by_path, .. } = self;
        by_path.insert(place, hash, |moved| {
            let slot: &Slot = &chunks[moved as usize / CHUNK][moved as usize % CHUNK];
            return hash_of_parts(seeds, folders.part(slot.folder), bytes_of(names, slot.name));
        });
        return false;
    }

    /// Removes a path's fact.
    /// The last fact moves into its place.
    /// Says whether there was one.
    pub(super) fn remove(
        &mut self,
        path: &[u8],
    ) -> bool {
        // What:     `let Some(x) = ... else { return false; };` binds the found value or leaves the function.
        // Why:      An unknown path has nothing to remove.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (place === undefined) return false;
        // ```
        let Some(place) = self.find(path) else {
            return false;
        };
        let last: usize = self.count - 1;
        let (folder, name) = cut(path);
        let hash: u64 = hash_of_parts(&self.seeds, folder, name);
        let FactStore { seeds, chunks, folders, names, by_path, .. } = self;
        let hash_at = |at: u32| {
            let slot: &Slot = &chunks[at as usize / CHUNK][at as usize % CHUNK];
            return hash_of_parts(seeds, folders.part(slot.folder), bytes_of(names, slot.name));
        };
        by_path.remove(narrow(place), hash, hash_at);
        if place != last {
            let moved_hash: u64 = hash_at(narrow(last));
            by_path.rename(narrow(last), narrow(place), moved_hash);
            chunks[place / CHUNK][place % CHUNK] = chunks[last / CHUNK][last % CHUNK];
        }
        // What:     `pop()` drops the last element of the last chunk.
        // Why:      The list is one shorter, and an emptied chunk goes too.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // chunks.at(-1).pop();
        // ```
        chunks[last / CHUNK].pop();
        if last % CHUNK == 0 {
            chunks.pop();
        }
        self.count -= 1;
        self.removed += 1;
        return true;
    }
}
