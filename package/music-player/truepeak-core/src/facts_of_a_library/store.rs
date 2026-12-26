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
/// Import the map that keeps each path once.
/// What:
///     `ValuesByPath` is this crate's map from a path's bytes to a value in little memory.
/// Why:
///     The facts are its values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ValuesByPath } from "../values_by_path";
/// ```
use crate::values_by_path::ValuesByPath;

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

/// The facts of one library,
/// one for each path,
/// found by path or by place.
/// Places run from zero to `len() - 1` and stay until a fact is removed.
pub(super) struct FactStore {
    /// This build's identity,
    /// the only one a stored level can have.
    identity: CacheIdentity,
    /// The facts' numbers,
    /// by path.
    kept: ValuesByPath<Numbers>,
}

/// The unit tests of the store.
#[cfg(test)]
#[path = "store_tests.rs"]
mod tests;

/// The store's operations.
impl FactStore {
    /// An empty store for one build's measurements.
    pub(super) fn new(identity: CacheIdentity) -> FactStore {
        // What:     `default()` makes an empty map.
        // Why:      Nothing is stored yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new FactStore(identity);
        // ```
        return FactStore {
            identity,
            kept: ValuesByPath::default(),
        };
    }

    /// How many facts are stored.
    pub(super) fn len(&self) -> usize {
        return self.kept.len();
    }

    /// Whether facts were removed,
    /// so a store made anew would be smaller.
    pub(super) fn has_removed(&self) -> bool {
        return self.kept.has_removed();
    }

    /// The place of a path's fact,
    /// or nothing.
    pub(super) fn find(
        &self,
        path: &[u8],
    ) -> Option<usize> {
        return self.kept.find(path);
    }

    /// Writes the path at a place into a buffer the caller reuses.
    pub(super) fn path_into(
        &self,
        place: usize,
        buffer: &mut Vec<u8>,
    ) {
        self.kept.path_into(place, buffer);
    }

    /// The path at a place,
    /// as bytes of its own.
    pub(super) fn path(
        &self,
        place: usize,
    ) -> Vec<u8> {
        return self.kept.path(place);
    }

    /// File size at a place.
    pub(super) fn size(
        &self,
        place: usize,
    ) -> u64 {
        return self.kept.value(place).size;
    }

    /// Modification time at a place.
    pub(super) fn time_nanos(
        &self,
        place: usize,
    ) -> i128 {
        // `as i128` reads the same 128 bits as a signed number again.
        return joined(self.kept.value(place).time) as i128;
    }

    /// Day the file at a place was first missed,
    /// or nothing when it is not marked gone.
    pub(super) fn gone_since_day(
        &self,
        place: usize,
    ) -> Option<u32> {
        let numbers: &Numbers = self.kept.value(place);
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
        let numbers: Numbers = *self.kept.value(place);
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
        let known: u8 = (if fact.duration_secs.is_some() {
            DURATION
        } else {
            0
        }) | (if fact.gain.is_some() { GAIN } else { 0 })
            | (if fact.measured_peak.is_some() {
                PEAK
            } else {
                0
            })
            | (if fact.measured_by.is_some() {
                MEASURED_HERE
            } else {
                0
            })
            | (if fact.content_id.is_some() {
                CONTENT
            } else {
                0
            })
            | (if fact.gone_since_day.is_some() {
                GONE
            } else {
                0
            });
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
        return *self.kept.value(place) == self.numbers_of(fact);
    }

    /// Stores a record over the fact of the same path,
    /// or as a new fact.
    /// Says whether the path was already held.
    pub(super) fn put(
        &mut self,
        fact: &TrackFact,
    ) -> bool {
        let numbers: Numbers = self.numbers_of(fact);
        // `&fact.path` lends the path's bytes.
        return self.kept.insert(&fact.path, numbers);
    }

    /// Removes a path's fact.
    /// The last fact moves into its place.
    /// Says whether there was one.
    pub(super) fn remove(
        &mut self,
        path: &[u8],
    ) -> bool {
        return self.kept.remove(path);
    }
}
