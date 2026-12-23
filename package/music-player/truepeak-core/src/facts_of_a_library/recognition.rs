//! Path,
//! name,
//! level,
//! and candidate matching shared by looks and take-overs.

/// Import the private cache's shared recognition inputs.
/// What:
///     `is_whole_second`,
/// `stat_input`,
/// and `name_input` are the cache's own rules for coarse times and size-plus-name matches.
/// Why:
///     Facts must reuse these exact functions rather than keep a second copy of the rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isWholeSecond, statInput, nameInput } from "../cache_derive";
/// ```
use crate::cache_derive::{
    is_whole_second,
    name_input,
    stat_input,
};
/// Import the decision kind that tells an estimate from a whole measurement.
/// What:
///     `DecisionKind::ProbeEstimate` is the only estimate tag.
/// Why:
///     A whole measurement must win over an estimate during take-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DecisionKind } from "../decision";
/// ```
use crate::decision::DecisionKind;
/// Import the cache identity type.
/// What:
///     `CacheIdentity` is the build's measurement identity.
/// Why:
///     Only a level measured by this identity is usable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CacheIdentity } from "../policy";
/// ```
use crate::policy::CacheIdentity;
/// Import the record type stored per path.
/// What:
///     `TrackFact` is one track fact from the appended-record file.
/// Why:
///     Recognition indexes borrow and compare these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TrackFact } from "../appended_records/types";
/// ```
use crate::appended_records::TrackFact;
/// Import the public level and observed-file shapes.
/// What:
///     `Level` carries gain,
///     peak,
///     and kind;
///     `ObservedFile` carries path,
///     size,
///     and time.
/// Why:
///     Matching and selection produce and consume these shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Level, ObservedFile } from "./types";
/// ```
use super::types::{
    Level,
    ObservedFile,
};
/// Import the map types used by the indexes.
/// What:
///     `HashMap` maps keys to candidate lists.
/// Why:
///     Recognition must be linear at a million files instead of scanning all facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Use a Map keyed by an encoded byte string.
/// ```
use std::collections::HashMap;
/// Import the set type used to deduplicate candidates.
/// What:
///     `HashSet` remembers paths already collected from another index.
/// Why:
///     The same fact can match through both the stat and the name rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const seen = new Set<string>();
/// ```
use std::collections::HashSet;

/// What:
///     `pub(super) fn path_in_folder(path: &[u8], folder: &[u8]) -> bool`
///     says whether a path lies inside an opened folder.
/// Why:
///     A look inside the library must touch nothing outside the opened folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathInFolder(path: Uint8Array, folder: Uint8Array): boolean { ... }
/// ```
pub(super) fn path_in_folder(
    path: &[u8],
    folder: &[u8],
) -> bool {
    // What:     An empty folder is the library root and covers every path.
    // Why:      Root looks cover all records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (folder.length === 0) return true;
    // ```
    if folder.is_empty() {
        return true;
    }
    // What:     A path no longer than the folder is never a file inside it.
    // Why:      Files sit below the folder with a separator after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (path.length <= folder.length) return false;
    // ```
    if path.len() <= folder.len() || &path[..folder.len()] != folder {
        return false;
    }
    // What:     A folder ending in a separator already spans its children.
    // Why:      Avoid demanding a second separator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (folder[folder.length - 1] === 0x2f || folder[folder.length - 1] === 0x5c) return true;
    // ```
    let last_folder_byte = folder[folder.len() - 1];
    if last_folder_byte == b'/' || last_folder_byte == b'\\' {
        return true;
    }
    // What:     Require a path separator directly after the folder prefix.
    // Why:      Folder `A` must not capture a sibling folder `AB`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const next = path[folder.length];
    // return next === 0x2f || next === 0x5c;
    // ```
    let next = path[folder.len()];
    return next == b'/' || next == b'\\';
}

/// What:
///     `fn last_separator(bytes: &[u8]) -> Option<usize>` finds the last path separator.
/// Why:
///     Splitting a raw path into its file name and its parent folder needs one linear scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastSeparator(bytes: Uint8Array): number | undefined { ... }
/// ```
fn last_separator(bytes: &[u8]) -> Option<usize> {
    // What:     Remember the greatest index holding `/` or `\`.
    // Why:      Both separators appear in cross-platform fact paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let found: number | undefined = undefined;
    // ```
    let mut found: Option<usize> = None;
    // What:     Walk bytes once.
    // Why:      One pass keeps the rule linear.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < bytes.length; index += 1) { ... }
    // ```
    for (index, byte) in bytes.iter().enumerate() {
        if *byte == b'/' || *byte == b'\\' {
            found = Some(index);
        }
    }
    // What:     Return the index or no value.
    // Why:      A path without a separator has no parent component.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return found;
    // ```
    return found;
}

/// What:
///     `fn names_of_path(path: &[u8]) -> Option<(&str, &str)>` gives the file name
///     and its immediate parent folder's name.
/// Why:
///     The private cache's name rule uses these two names,
///     and non-UTF-8 paths cannot pass them to its string functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesOfPath(path: Uint8Array): [string, string] | undefined { ... }
/// ```
fn names_of_path(path: &[u8]) -> Option<(&str, &str)> {
    // What:     Split at the last separator into parent bytes and file name bytes.
    // Why:      The file name is the component after the separator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const split = lastSeparator(path);
    // const parentBytes = split === undefined ? path.subarray(0, 0) : path.subarray(0, split);
    // const nameBytes = split === undefined ? path : path.subarray(split + 1);
    // ```
    let split: Option<usize> = last_separator(path);
    let parent_bytes: &[u8] = match split {
        Some(index) => &path[..index],
        None => &path[..0],
    };
    let name_bytes: &[u8] = match split {
        Some(index) => &path[index + 1..],
        None => path,
    };
    // What:     An empty file name cannot match a cache name.
    // Why:      A trailing separator names no file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (nameBytes.length === 0) return undefined;
    // ```
    if name_bytes.is_empty() {
        return None;
    }
    // What:     Take the last component of the parent path as the folder's name.
    // Why:      The private cache's name input uses the immediate folder's name only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parentSplit = lastSeparator(parentBytes);
    // const parentNameBytes = parentSplit === undefined ? parentBytes : parentBytes.subarray(parentSplit + 1);
    // ```
    let parent_name_bytes: &[u8] = match last_separator(parent_bytes) {
        Some(index) => &parent_bytes[index + 1..],
        None => parent_bytes,
    };
    // What:     Convert both names to UTF-8 or refuse the rule.
    // Why:      The cache functions take `&str`; an invalid name stays exact-only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = decodeUtf8(nameBytes); const parent = decodeUtf8(parentNameBytes);
    // if (name === undefined || parent === undefined) return undefined;
    // ```
    let name: &str = match std::str::from_utf8(name_bytes) {
        Ok(text) => text,
        Err(_) => return None,
    };
    let parent: &str = match std::str::from_utf8(parent_name_bytes) {
        Ok(text) => text,
        Err(_) => return None,
    };
    // What:     Return the parent folder's name and the file's name.
    // Why:      Both cache input builders need them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [parent, name];
    // ```
    return Some((parent, name));
}

/// What:
///     `pub(super) fn stat_key(size: u64, time_nanos: i128, path: &[u8]) -> Option<Vec<u8>>`
///     builds the private cache's size-and-time key when the time is whole-second.
/// Why:
///     Whole-second times fold modulo fifteen minutes with the file's name,
///     and size and time alone never count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function statKey(size: bigint, timeNanos: bigint, path: Uint8Array): Uint8Array | undefined { ... }
/// ```
pub(super) fn stat_key(
    size: u64,
    time_nanos: i128,
    path: &[u8],
) -> Option<Vec<u8>> {
    // What:     Refuse a non-whole-second time.
    // Why:      Its stat input would carry size and time alone,
    //           which must never recognize a file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isWholeSecond(timeNanos)) return undefined;
    // ```
    if !is_whole_second(time_nanos) {
        return None;
    }
    // What:     Read the file's name from its path or refuse.
    // Why:      The whole-second rule appends the file's name.
    // Gotcha:   `?` returns `None` early when `names_of_path` has no UTF-8 pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = namesOfPath(path); if (names === undefined) return undefined;
    // ```
    let names: (&str, &str) = names_of_path(path)?;
    // What:     Call the private cache's own stat input builder.
    // Why:      Reusing it keeps the byte layout and folding rule identical.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return statInput(size, timeNanos, names[1]);
    // ```
    let name: &str = names.1;
    return Some(stat_input(size, time_nanos, name));
}

/// What:
///     `pub(super) fn name_key(size: u64, path: &[u8]) -> Option<Vec<u8>>`
///     builds the private cache's size-plus-folder-name-and-file-name key.
/// Why:
///     The name rule recognizes copies and moves that keep the folder's and file's names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nameKey(size: bigint, path: Uint8Array): Uint8Array | undefined { ... }
/// ```
pub(super) fn name_key(
    size: u64,
    path: &[u8],
) -> Option<Vec<u8>> {
    // What:     Read parent folder name and file name or refuse.
    // Why:      Both names enter the private cache's name input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const names = namesOfPath(path); if (names === undefined) return undefined;
    // ```
    let names: (&str, &str) = names_of_path(path)?;
    // What:     Call the private cache's own name input builder.
    // Why:      Reusing it keeps the length prefixes and names identical.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return nameInput(size, names[0], names[1]);
    // ```
    let parent: &str = names.0;
    let name: &str = names.1;
    return Some(name_input(size, parent, name));
}

/// Steps in which file systems and programs give a file's time,
/// in nanoseconds,
/// the coarsest first.
/// What:
///     a second (FAT,
///     archives,
///     Android's media index),
///     a millisecond (Android's document providers),
///     and a microsecond (some programs that copy files).
/// Why:
///     ext4,
///     Btrfs and NTFS keep finer times,
///     so one file has a time of its own on each device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TIME_STEPS_NANOS = [1_000_000_000n, 1_000_000n, 1_000n] as const;
/// ```
const TIME_STEPS_NANOS: [i128; 3] = [1_000_000_000, 1_000_000, 1_000];

/// What:
///     `fn is_one_moment(one: i128, other: i128) -> bool` compares two times as finely as the coarser of them was given.
/// Why:
///     the desktop writes a file's time in nanoseconds and Android sees the same file's in milliseconds.
///     Compared exactly,
///     every level of the one would be measured again on the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isOneMoment(one: bigint, other: bigint): boolean { ... }
/// ```
fn is_one_moment(
    one: i128,
    other: i128,
) -> bool {
    // What:     Find the coarsest step that one of the times lies on exactly, and compare whole steps.
    //           `rem_euclid` and `div_euclid` round down also for times before 1970, as cutting a time does.
    // Why:      A time that lies on a step was most likely cut to it, so the finer one is cut the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const step of TIME_STEPS_NANOS) {
    //   if (one % step === 0n || other % step === 0n) return floorDiv(one, step) === floorDiv(other, step);
    // }
    // ```
    for step in TIME_STEPS_NANOS {
        if one.rem_euclid(step) == 0 || other.rem_euclid(step) == 0 {
            return one.div_euclid(step) == other.div_euclid(step);
        }
    }
    return one == other;
}

/// What:
///     `pub(super) fn matches_same_path(fact: &TrackFact, file: &ObservedFile) -> bool`
///     says whether a stored fact recognizes a looked file at the same path.
/// Why:
///     The size matches exactly and the time as finely as both devices can tell it,
///     and a whole-second time shifted by a multiple of fifteen minutes still matches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matchesSamePath(fact: TrackFact, file: ObservedFile): boolean { ... }
/// ```
pub(super) fn matches_same_path(
    fact: &TrackFact,
    file: &ObservedFile,
) -> bool {
    // What:     A different size is a different file.
    // Why:      Size is part of every recognition rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fact.size !== file.size) return false;
    // ```
    if fact.size != file.size {
        return false;
    }
    // What:     One moment recognizes the file at once.
    // Why:      Path,
    //           size,
    //           and time all match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isOneMoment(fact.timeNanos, file.timeNanos)) return true;
    // ```
    if is_one_moment(fact.time_nanos, file.time_nanos) {
        return true;
    }
    // What:     Compare the two private cache stat keys.
    // Why:      Whole-second times fold modulo fifteen minutes with the file's name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const left = statKey(fact.size, fact.timeNanos, fact.path);
    // const right = statKey(file.size, file.timeNanos, file.path);
    // return left !== undefined && right !== undefined && equalBytes(left, right);
    // ```
    let left: Option<Vec<u8>> = stat_key(fact.size, fact.time_nanos, &fact.path);
    let right: Option<Vec<u8>> = stat_key(file.size, file.time_nanos, &file.path);
    return match (left, right) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    };
}

/// What:
///     `pub(super) fn level_of(fact: &TrackFact, identity: CacheIdentity) -> Option<Level>`
///     extracts the usable level when its identity matches the build's.
/// Why:
///     A level from another identity is not used and counts as not measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function levelOf(fact: TrackFact, identity: CacheIdentity): Level | undefined { ... }
/// ```
pub(super) fn level_of(
    fact: &TrackFact,
    identity: CacheIdentity,
) -> Option<Level> {
    // What:     Refuse a fact whose measuring identity differs.
    // Why:      Only the current build identity's levels are usable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fact.measuredBy !== identity) return undefined;
    // ```
    if fact.measured_by != Some(identity) {
        return None;
    }
    // What:     Require all three level fields to be present.
    // Why:      A partial record does not form a playable level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gain = fact.gain; const peak = fact.measuredPeak; const kind = fact.decisionKind;
    // if (gain === undefined || peak === undefined || kind === undefined) return undefined;
    // ```
    let gain: f32 = fact.gain?;
    let measured_peak: f32 = fact.measured_peak?;
    let kind: DecisionKind = fact.decision_kind?;
    // What:     Return the level.
    // Why:      Callers compare or show its fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { gain, measuredPeak: peak, kind };
    // ```
    return Some(Level {
        gain,
        measured_peak,
        kind,
    });
}

/// What:
///     `pub(super) fn is_whole_measurement(kind: DecisionKind) -> bool`
///     says whether a decision is a whole measurement rather than an estimate.
/// Why:
///     A whole measurement goes before an estimate during take-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isWholeMeasurement(kind: DecisionKind): boolean { return kind !== "probeEstimate"; }
/// ```
pub(super) fn is_whole_measurement(kind: DecisionKind) -> bool {
    // What:     Only `ProbeEstimate` is an estimate.
    // Why:      `ShortFullScan` and `FullScanExact` both scanned the whole track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return kind !== "probeEstimate";
    // ```
    return kind != DecisionKind::ProbeEstimate;
}

/// The index of existing facts used to recognize files at new paths.
/// What:
///     `FactIndex` maps coarse stat keys and name keys to the facts that carry them.
/// Why:
///     A look over a million files must find moved or copied files without scanning all facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FactIndex = { stat: Map<string, TrackFact[]>; name: Map<string, TrackFact[]> };
/// ```
pub(super) struct FactIndex<'a> {
    /// Facts grouped by their whole-second size-and-time key.
    pub(super) stat: HashMap<Vec<u8>, Vec<&'a TrackFact>>,
    /// Facts grouped by their size and folder-and-file-name key.
    pub(super) name: HashMap<Vec<u8>, Vec<&'a TrackFact>>,
}

/// What:
///     `impl<'a> FactIndex<'a>` builds the index from the library's facts and finds the facts that fit one looked file.
/// Why:
///     the builder and `candidates_for` share the two key forms,
/// so a stat key and a name key are computed the same way on both sides.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FactIndex { build(facts); candidatesFor(file); }
/// ```
impl<'a> FactIndex<'a> {
    /// What:
    ///     `pub(super) fn build(facts: &'a HashMap<Vec<u8>, TrackFact>) -> FactIndex<'a>`
    ///     indexes every current fact by both coarse rules.
    /// Why:
    ///     One linear pass prepares every lookup the look will make.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function buildFactIndex(facts: Map<string, TrackFact>): FactIndex { ... }
    /// ```
    pub(super) fn build(facts: &'a HashMap<Vec<u8>, TrackFact>) -> FactIndex<'a> {
        // What:     Empty lists keyed by stat and name inputs.
        // Why:      Every fact is added to whichever keys it has.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stat = new Map(); const name = new Map();
        // ```
        let mut stat: HashMap<Vec<u8>, Vec<&'a TrackFact>> = HashMap::new();
        let mut name: HashMap<Vec<u8>, Vec<&'a TrackFact>> = HashMap::new();
        // What:     Index each fact under its keys.
        // Why:      A later query finds it in constant time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const fact of facts.values()) { ... }
        // ```
        for fact in facts.values() {
            if let Some(key) = stat_key(fact.size, fact.time_nanos, &fact.path) {
                stat.entry(key).or_default().push(fact);
            }
            if let Some(key) = name_key(fact.size, &fact.path) {
                name.entry(key).or_default().push(fact);
            }
        }
        // What:     Return the two maps.
        // Why:      The look queries them without mutating the facts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { stat, name };
        // ```
        return FactIndex {
            stat,
            name,
        };
    }

    /// What:
    ///     `pub(super) fn candidates_for(&self, file: &ObservedFile) -> Vec<&'a TrackFact>`
    ///     collects facts at other paths that match a looked file.
    /// Why:
    ///     The look uses these candidates for moved,
    ///     copied,
    ///     or time-shifted files.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function candidatesFor(file: ObservedFile): TrackFact[] { ... }
    /// ```
    pub(super) fn candidates_for(&self, file: &ObservedFile) -> Vec<&'a TrackFact> {
        // What:     Collected candidates,
        //           a seen-path set,
        //           and the file's own path to exclude.
        // Why:      The same path is handled by the exact rule and must not fall back to name matching.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const out: TrackFact[] = []; const seen = new Set<Uint8Array>();
        // ```
        let mut out: Vec<&'a TrackFact> = Vec::new();
        let mut seen: HashSet<&[u8]> = HashSet::new();
        // What:     Query the whole-second stat key when the looked time is whole-second.
        // Why:      This is the FAT time-shift and cross-folder stat rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const key = statKey(file.size, file.timeNanos, file.path);
        // if (key !== undefined) for (const fact of stat.get(key) ?? []) { ... }
        // ```
        if let Some(key) = stat_key(file.size, file.time_nanos, &file.path)
            && let Some(list) = self.stat.get(&key)
        {
            for fact in list {
                if fact.path.as_slice() == file.path.as_slice() {
                    continue;
                }
                if seen.insert(fact.path.as_slice()) {
                    out.push(fact);
                }
            }
        }
        // What:     Query the size-plus-folder-and-file-name key.
        // Why:      This is the private cache's name rule for copies and moves.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const key = nameKey(file.size, file.path);
        // if (key !== undefined) for (const fact of name.get(key) ?? []) { ... }
        // ```
        if let Some(key) = name_key(file.size, &file.path)
            && let Some(list) = self.name.get(&key)
        {
            for fact in list {
                if fact.path.as_slice() == file.path.as_slice() {
                    continue;
                }
                if seen.insert(fact.path.as_slice()) {
                    out.push(fact);
                }
            }
        }
        // What:     Sort candidates by path.
        // Why:      The chosen candidate and test results stay deterministic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out.sort((a, b) => compareBytes(a.path, b.path));
        // ```
        out.sort_by(|a, b| return a.path.cmp(&b.path));
        // What:     Return the unique candidates.
        // Why:      The look decides whether levels agree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return out;
        // ```
        return out;
    }
}

/// What one look's candidate facts amount to.
/// What:
///     `CandidateChoice` is no candidate,
///     one chosen candidate,
///     or several candidates whose levels disagree.
/// Why:
///     Two fitting candidates with different levels mean none of their levels may be taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CandidateChoice<T> = { kind: "none" } | { kind: "taken"; fact: T } | { kind: "conflictingLevels" };
/// ```
#[derive(Clone, Copy)]
pub(super) enum CandidateChoice<'a> {
    /// No stored fact matched the looked file.
    None,
    /// One fact matched and its fields may be copied.
    Taken(
        /// The borrowed stored fact that fitted the looked file.
        &'a TrackFact,
    ),
    /// Several facts matched with different usable levels.
    ConflictingLevels,
}

/// What:
///     `pub(super) fn choose_candidate<'a>(...) -> CandidateChoice<'a>`
///     picks one matching fact unless usable levels disagree.
/// Why:
///     Size and name matches can find more than one fact,
///     and different levels make any choice wrong.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chooseCandidate(candidates: TrackFact[], identity: CacheIdentity): CandidateChoice { ... }
/// ```
pub(super) fn choose_candidate<'a>(
    candidates: &[&'a TrackFact],
    identity: CacheIdentity,
) -> CandidateChoice<'a> {
    // What:     No candidates means the file is new.
    // Why:      Nothing in the facts recognized it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (candidates.length === 0) return { kind: "none" };
    // ```
    if candidates.is_empty() {
        return CandidateChoice::None;
    }
    // What:     Collect the distinct usable levels among candidates.
    // Why:      More than one distinct level is a conflict.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const levels: Level[] = [];
    // for (const fact of candidates) { const level = levelOf(fact, identity); if (level && !levels.includes(level)) levels.push(level); }
    // ```
    let mut levels: Vec<Level> = Vec::new();
    for fact in candidates {
        if let Some(level) = level_of(fact, identity)
            && !levels.contains(&level)
        {
            levels.push(level);
        }
    }
    // What:     Refuse when two different levels fit.
    // Why:      The brief says none is taken in that case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (levels.length > 1) return { kind: "conflictingLevels" };
    // ```
    if levels.len() > 1 {
        return CandidateChoice::ConflictingLevels;
    }
    // What:     Prefer a candidate that carries a usable level.
    // Why:      An unmeasured candidate next to a measured one adds nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const fact of candidates) if (levelOf(fact, identity)) return { kind: "taken", fact };
    // ```
    for fact in candidates {
        if level_of(fact, identity).is_some() {
            return CandidateChoice::Taken(fact);
        }
    }
    // What:     Otherwise take the first sorted candidate.
    // Why:      Deterministic choice when no levels are involved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { kind: "taken", fact: candidates[0] };
    // ```
    return CandidateChoice::Taken(candidates[0]);
}

/// What:
///     `pub(super) fn copy_optional_fields(source: &TrackFact, target: &mut TrackFact)`
///     copies measurement,
///     length,
///     and content ID from a chosen fact.
/// Why:
///     A moved or taken-over file keeps these fields while taking its own path,
///     size,
///     and time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyOptionalFields(source: TrackFact, target: TrackFact): void { ... }
/// ```
pub(super) fn copy_optional_fields(
    source: &TrackFact,
    target: &mut TrackFact,
) {
    // What:     Copy every optional fact field except the gone day.
    // Why:      The destination file is here now and has its own absence state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // target.durationSecs = source.durationSecs; target.gain = source.gain; ... target.contentId = source.contentId;
    // ```
    target.duration_secs = source.duration_secs;
    target.gain = source.gain;
    target.measured_peak = source.measured_peak;
    target.decision_kind = source.decision_kind;
    target.measured_by = source.measured_by;
    target.content_id = source.content_id;
}

/// The index of files present here used to match another device's facts.
/// What:
///     `PresentIndex` groups the observed files by path,
///     whole-second stat key,
///     and name key.
/// Why:
///     Taking over a million foreign facts must not scan all present files per record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PresentIndex = { exact: Map<Uint8Array, ObservedFile>; stat: Map<string, ObservedFile[]>; name: Map<string, ObservedFile[]> };
/// ```
pub(super) struct PresentIndex<'a> {
    /// Observed files by exact path.
    /// Observed files by exact path.
    pub(super) exact: HashMap<&'a [u8], &'a ObservedFile>,
    /// Observed whole-second files by stat key.
    pub(super) stat: HashMap<Vec<u8>, Vec<&'a ObservedFile>>,
    /// Observed files by name key.
    pub(super) name: HashMap<Vec<u8>, Vec<&'a ObservedFile>>,
}

/// What:
///     `impl<'a> PresentIndex<'a>` builds the index of files present here and finds the present files that fit one foreign fact.
/// Why:
///     the builder and `matches` share the path,
/// stat and name keys,
/// so a foreign fact is matched by the same rules the files were indexed by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PresentIndex { build(present); matches(fact); }
/// ```
impl<'a> PresentIndex<'a> {
    /// What:
    ///     `pub(super) fn build(present: &'a [ObservedFile]) -> PresentIndex<'a>`
    ///     indexes every file present here.
    /// Why:
    ///     Each foreign record is then matched in constant time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function buildPresentIndex(present: ObservedFile[]): PresentIndex { ... }
    /// ```
    pub(super) fn build(present: &'a [ObservedFile]) -> PresentIndex<'a> {
        // What:     Three empty maps for the three match rules.
        // Why:      The exact map serves same-path checks,
        //           and the others serve fallback matches.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const exact = new Map(); const stat = new Map(); const name = new Map();
        // ```
        let mut exact: HashMap<&'a [u8], &'a ObservedFile> = HashMap::new();
        let mut stat: HashMap<Vec<u8>, Vec<&'a ObservedFile>> = HashMap::new();
        let mut name: HashMap<Vec<u8>, Vec<&'a ObservedFile>> = HashMap::new();
        // What:     Add each present file under its keys.
        // Why:      All lookups share one prepared index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const file of present) { ... }
        // ```
        for file in present {
            exact.insert(file.path.as_slice(), file);
            if let Some(key) = stat_key(file.size, file.time_nanos, &file.path) {
                stat.entry(key).or_default().push(file);
            }
            if let Some(key) = name_key(file.size, &file.path) {
                name.entry(key).or_default().push(file);
            }
        }
        // What:     Return the index.
        // Why:      Take-over queries it for every foreign record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { exact, stat, name };
        // ```
        return PresentIndex {
            exact,
            stat,
            name,
        };
    }

    /// What:
    ///     `pub(super) fn matches(&self, fact: &TrackFact) -> Vec<&'a ObservedFile>`
    ///     finds present files that a foreign fact recognizes.
    /// Why:
    ///     A foreign fact is taken over only for a file here that it recognizes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function matches(fact: TrackFact): ObservedFile[] { ... }
    /// ```
    pub(super) fn matches(&self, fact: &TrackFact) -> Vec<&'a ObservedFile> {
        // What:     Check the exact path first when a present file has it.
        // Why:      Same-path replacement must not fall back to the name rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const same = exact.get(fact.path);
        // if (same !== undefined) return matchesSamePath(fact, same) ? [same] : [];
        // ```
        if let Some(same) = self.exact.get(fact.path.as_slice()) {
            if matches_same_path(fact, same) {
                return vec![*same];
            }
            return Vec::new();
        }
        // What:     Collect fallback matches from the stat and name indexes.
        // Why:      The file may have moved,
        //           been copied,
        //           or had its whole-second time shifted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const out: ObservedFile[] = []; const seen = new Set<Uint8Array>();
        // ```
        let mut out: Vec<&'a ObservedFile> = Vec::new();
        let mut seen: HashSet<&[u8]> = HashSet::new();
        if let Some(key) = stat_key(fact.size, fact.time_nanos, &fact.path)
            && let Some(list) = self.stat.get(&key)
        {
            for file in list {
                if seen.insert(file.path.as_slice()) {
                    out.push(file);
                }
            }
        }
        if let Some(key) = name_key(fact.size, &fact.path)
            && let Some(list) = self.name.get(&key)
        {
            for file in list {
                if seen.insert(file.path.as_slice()) {
                    out.push(file);
                }
            }
        }
        // What:     Sort matches by path.
        // Why:      Results and chosen facts stay deterministic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out.sort((a, b) => compareBytes(a.path, b.path));
        // ```
        out.sort_by(|a, b| return a.path.cmp(&b.path));
        // What:     Return the matching present files.
        // Why:      Take-over adds the foreign fact to each one's candidates.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return out;
        // ```
        return out;
    }
}
