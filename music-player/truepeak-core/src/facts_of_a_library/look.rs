//! Applying one look at the opened folder.

/// Import the library facts holder and bare fact builder.
/// What:
///     `LibraryFacts` owns the map and counters,
///     and `bare_fact` starts an unmeasured fact.
/// Why:
///     The look mutates the facts and reports records to append.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LibraryFacts, bareFact } from "./library";
/// ```
use super::library::{
    LibraryFacts,
    bare_fact,
};
/// Import the observed file and chosen-candidate recognition helpers.
/// What:
///     `CandidateChoice`,
/// `FactIndex`,
/// `choose_candidate`,
/// `copy_optional_fields`,
/// `matches_same_path`,
/// and `path_in_folder` are the shared matching rules.
/// Why:
///     A look recognizes files through the same rules as take-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FactIndex, chooseCandidate, copyOptionalFields, matchesSamePath, pathInFolder } from "./recognition";
/// ```
use super::recognition::{
    CandidateChoice,
    FactIndex,
    choose_candidate,
    copy_optional_fields,
    matches_same_path,
    path_in_folder,
};
/// Import the compact store of the facts.
/// What:
///     `FactStore` finds a fact's place by its path and reads it there.
/// Why:
///     Planning asks it about each observed file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FactStore } from "./store";
/// ```
use super::store::FactStore;
/// Import the observed file type.
/// What:
///     `ObservedFile` carries path,
///     size,
///     and time of one looked file.
/// Why:
///     Plans are built from observed files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ObservedFile } from "./types";
/// ```
use super::types::ObservedFile;
/// Import the public look shapes.
/// What:
///     `FolderLook` is the look input and `LookReport` is the answer.
/// Why:
///     The entry point consumes one and returns the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FolderLook, LookReport } from "./types";
/// ```
use super::types::{
    FolderLook,
    LookReport,
};
/// Import the fact record type.
/// What:
///     `TrackFact` is the fact stored per path and returned to append.
/// Why:
///     Plans carry one new or updated fact until the map is free to mutate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TrackFact } from "../appended_records/types";
/// ```
use crate::appended_records::TrackFact;
/// Import the set type for observed paths.
/// What:
///     `HashSet` remembers which paths the look saw.
/// Why:
///     Missing-file processing skips every observed path in constant time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const observedPaths = new Set<string>();
/// ```
use std::collections::HashSet;

/// How one observed file relates to the facts.
/// What:
///     `Class` tells known unchanged,
///     known updated,
///     new,
///     or changed.
/// Why:
///     The report lists paths by these classes and the map takes the attached fact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Class = "knownUnchanged" | "knownUpdated" | "new" | "changed";
/// ```
enum Class {
    /// Recognized with the same path,
    /// size,
    /// time,
    /// and gone state.
    KnownUnchanged,
    /// Recognized with a new fact to store.
    KnownUpdated,
    /// No candidate fit.
    New,
    /// Same path but another content or metadata.
    Changed,
}

/// One observed file and what the look decided for it.
/// What:
///     `PlannedFile` holds the observed file's path,
///     its class,
///     and the new fact when one must be stored.
/// Why:
///     Building all plans first lets the immutable recognition index end before mutation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlannedFile = { path: Uint8Array; class: Class; fact?: TrackFact };
/// ```
struct PlannedFile {
    /// Path below the library root.
    path: Vec<u8>,
    /// Classification for the report.
    class: Class,
    /// New fact to store,
    /// absent when the fact is unchanged.
    fact: Option<Box<TrackFact>>,
}

/// What:
///     `lies_at_or_below` says whether `path` is one of `places` or lies below one.
///     The empty place is the library root,
///     above every path.
/// Why:
///     Such a file was not read,
///     so nothing is known about it.
///     It asks the set once per folder level,
///     however many places there are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const liesAtOrBelow = (path: string, places: Set<string>) => ancestorsAndSelf(path).some((p) => places.has(p));
/// ```
fn lies_at_or_below(
    path: &[u8],
    places: &HashSet<&[u8]>,
) -> bool {
    if places.contains(path) || places.contains(b"".as_slice()) {
        return true;
    }
    // `.enumerate()` pairs each byte with its position; `b'/'` is the byte of the slash.
    for (end, byte) in path.iter().enumerate() {
        // `&path[..end]` lends the bytes before the slash: a folder the path lies in.
        if *byte == b'/' && places.contains(&path[..end]) {
            return true;
        }
    }
    return false;
}

/// What:
///     `pub(super) fn apply_look(...) -> LookReport` applies one folder look to the facts.
/// Why:
///     The public `LibraryFacts::apply_look` delegates here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyLook(library: LibraryFacts, look: FolderLook, day: number): LookReport { ... }
/// ```
pub(super) fn apply_look(
    library: &mut LibraryFacts,
    look: &FolderLook,
    unread: &[Vec<u8>],
    day: u32,
) -> LookReport {
    // What:     Keep only observed files inside the opened folder.
    // Why:      Nothing outside the opened folder may be touched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const observed = look.files.filter(f => pathInFolder(f.path, look.openedFolder));
    // ```
    let observed: Vec<&ObservedFile> = look
        .files
        .iter()
        .filter(|file| return path_in_folder(&file.path, &look.opened_folder))
        .collect();
    // What:     Look each observed path up once and keep its place, or nothing when the path is new here.
    //           `Option<usize>` is a place or nothing.
    // Why:      Planning reads the place, and the facts not named by any place are the missing ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const foundPlaces = observed.map(f => library.facts.find(f.path));
    // ```
    let found_places: Vec<Option<usize>> = observed
        .iter()
        .map(|file| return library.facts.find(&file.path))
        .collect();
    // What:     `vec![false; n]` is a list of `n` falses; the loop ticks each fact a file was seen for.
    // Why:      Files seen here must never be marked gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const seen = new Array(library.facts.length).fill(false);
    // ```
    let mut seen: Vec<bool> = vec![false; library.facts.len()];
    // What:     Collect the sizes of the files whose path is new.
    // Why:      Only they are matched against other paths, and only a fact of the same size can match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const newSizes = new Set<bigint>();
    // ```
    let mut new_sizes: HashSet<u64> = HashSet::new();
    for (file, place) in observed.iter().zip(&found_places) {
        // `match` takes the place out: tick it, or remember the new file's size.
        match *place {
            Some(at) => seen[at] = true,
            None => {
                new_sizes.insert(file.size);
            }
        }
    }
    // What:     Build the recognition index over the facts of those sizes.
    // Why:      Fallback matching stays linear at a million files, and a look with no new path builds nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = buildFactIndex(library.facts, newSizes);
    // ```
    let index: FactIndex = FactIndex::build(&library.facts, &new_sizes);
    // What:     Plan each observed file without mutating the store yet.
    // Why:      Every file is judged against the facts as they were before this look.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plans = observed.map((file, i) => planFile(library, index, file, foundPlaces[i]));
    // ```
    let mut plans: Vec<PlannedFile> = Vec::with_capacity(observed.len());
    for (file, place) in observed.iter().zip(&found_places) {
        plans.push(plan_file(
            &library.facts,
            &index,
            file,
            *place,
            library.current_identity,
        ));
    }
    // Frees the index before the facts change.
    drop(index);
    // What:     Start an empty report.
    // Why:      Plans and missing files fill its lists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const report = emptyLookReport();
    // ```
    let mut report: LookReport = LookReport::default();
    // What:     Store each planned fact and classify its path.
    // Why:      The report says known,
    //           new,
    //           or changed and returns the appended records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const plan of plans) { ... }
    // ```
    for plan in plans {
        match plan.class {
            Class::KnownUnchanged => {
                report.known.push(plan.path);
            }
            Class::KnownUpdated => {
                report.known.push(plan.path);
                // `*fact` takes the record out of its box.
                if let Some(fact) = plan.fact
                    && library.store_fact((*fact).clone())
                {
                    report.records_to_add.push(*fact);
                }
            }
            Class::New => {
                report.new_files.push(plan.path);
                if let Some(fact) = plan.fact
                    && library.store_fact((*fact).clone())
                {
                    report.records_to_add.push(*fact);
                }
            }
            Class::Changed => {
                report.changed.push(plan.path);
                if let Some(fact) = plan.fact
                    && library.store_fact((*fact).clone())
                {
                    report.records_to_add.push(*fact);
                }
            }
        }
    }
    // What:     Handle missing files only after an error-free look.
    // Why:      An errored look must mark nothing as gone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (look.endedWithoutError) { ... }
    // ```
    if look.ended_without_error {
        // What:     Collect paths inside the opened folder that were not observed.
        // Why:      Only these files could be gone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const missing = seen.flatMap((s, at) => s ? [] : [facts.path(at)]).filter(inFolderAndRead).sort();
        // ```
        // What:     `unread.iter().map(Vec::as_slice).collect()` gathers borrowed views of the unread paths into a set.
        //           `&[u8]` is a borrowed run of bytes; its sibling `Vec<u8>` owns them.
        // Why:      Each missing fact is asked about, and there can be as many unread paths as facts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const places = new Set(unread);
        // ```
        let places: HashSet<&[u8]> = unread.iter().map(Vec::as_slice).collect();
        let mut missing: Vec<Vec<u8>> = Vec::new();
        // One buffer takes each unseen path in turn, so a path is copied only when it is missing.
        let mut unseen: Vec<u8> = Vec::new();
        for (at, was_seen) in seen.iter().enumerate() {
            if *was_seen {
                continue;
            }
            library.facts.path_into(at, &mut unseen);
            if path_in_folder(&unseen, &look.opened_folder) && !lies_at_or_below(&unseen, &places) {
                missing.push(unseen.clone());
            }
        }
        missing.sort();
        // What:     Mark or drop each missing path by its gone day.
        // Why:      Same-day misses keep the level until a later day still misses it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const path of missing) { ... }
        // ```
        for path in missing {
            // What:     Find the fact and read its recorded gone day.
            // Why:      An earlier drop may have moved places, so each path is found again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const at = library.facts.find(path); const goneDay = library.facts.goneSinceDay(at);
            // ```
            let Some(at) = library.facts.find(&path) else {
                continue;
            };
            let gone_day: Option<u32> = library.facts.gone_since_day(at);
            // What:     Handle a file already marked gone.
            // Why:      A later missing day drops it,
            //           while the same day keeps it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (goneDay !== undefined) { if (day > goneDay) drop(); continue; }
            // ```
            if let Some(previous) = gone_day {
                if day > previous {
                    if library.drop_fact(&path) {
                        report.gone.push(path.clone());
                        report.dropped.push(path);
                    }
                } else {
                    report.gone.push(path);
                }
                continue;
            }
            // What:     Mark a first miss with the day and keep its level.
            // Why:      Half a sync or a card taken out costs no level.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const marked = { ...library.facts.get(path), goneSinceDay: day };
            // ```
            let mut marked: TrackFact = library.facts.fact(at);
            marked.gone_since_day = Some(day);
            if library.store_fact(marked.clone()) {
                report.records_to_add.push(marked);
            }
            report.gone.push(path);
        }
    }
    // What:     Sort every report list and the records by path.
    // Why:      Reports stay deterministic independent of map order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // report.known.sort(); report.newFiles.sort(); report.changed.sort(); report.gone.sort(); report.dropped.sort();
    // report.recordsToAdd.sort((a, b) => compareBytes(a.path, b.path));
    // ```
    report.known.sort();
    report.new_files.sort();
    report.changed.sort();
    report.gone.sort();
    report.dropped.sort();
    report
        .records_to_add
        .sort_by(|a, b| return a.path.cmp(&b.path));
    // What:     Return the completed report.
    // Why:      The app writes the records and shows the classifications.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return report;
    // ```
    return report;
}

/// What:
///     `fn plan_file(...) -> PlannedFile` classifies one observed file against the current facts.
/// Why:
///     Exact path,
///     coarse same-path,
///     fallback candidates,
///     and changed files are decided in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planFile(facts: FactStore, index: FactIndex, file: ObservedFile, place: number | undefined, identity: CacheIdentity): PlannedFile { ... }
/// ```
fn plan_file(
    facts: &FactStore,
    index: &FactIndex,
    file: &ObservedFile,
    place: Option<usize>,
    identity: crate::policy::CacheIdentity,
) -> PlannedFile {
    // What:     Check for a fact at the same path first.
    // Why:      Same-path replacement must not use the name fallback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (place !== undefined) { ... }
    // ```
    if let Some(at) = place {
        if matches_same_path(facts.size(at), facts.time_nanos(at), &file.path, file) {
            // What:     Exact metadata with no gone marker is unchanged.
            // Why:      An unchanged library adds no record.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (existing.size === file.size && existing.timeNanos === file.timeNanos && existing.goneSinceDay === undefined) return knownUnchanged;
            // ```
            if facts.size(at) == file.size
                && facts.time_nanos(at) == file.time_nanos
                && facts.gone_since_day(at).is_none()
            {
                return PlannedFile {
                    path: file.path.clone(),
                    class: Class::KnownUnchanged,
                    fact: None,
                };
            }
            // What:     Update time and clear a gone marker on a recognized file.
            // Why:      FAT time shifts or a returning file become one appended record with the level kept.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const next = { ...existing, size: file.size, timeNanos: file.timeNanos, goneSinceDay: undefined };
            // return { path: file.path, class: "knownUpdated", fact: next };
            // ```
            let mut next: TrackFact = facts.fact(at);
            next.size = file.size;
            next.time_nanos = file.time_nanos;
            next.gone_since_day = None;
            return PlannedFile {
                path: file.path.clone(),
                class: Class::KnownUpdated,
                fact: Some(Box::new(next)),
            };
        }
        // What:     Same path but different content or metadata is changed.
        // Why:      Its old level must not carry to another file even of the same size.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { path: file.path, class: "changed", fact: bareFact(file) };
        // ```
        return PlannedFile {
            path: file.path.clone(),
            class: Class::Changed,
            fact: Some(Box::new(bare_fact(file))),
        };
    }
    // What:     Ask the index for facts at other paths that fit this file.
    // Why:      A moved,
    //           copied,
    //           or time-shifted file keeps its level only when recognized.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const candidates = index.candidatesFor(file);
    // ```
    // What:     Make the records of the places the index names; `iter().collect()` then lends each of them.
    let records: Vec<TrackFact> = index
        .candidates_for(facts, file)
        .into_iter()
        .map(|at| return facts.fact(at))
        .collect();
    let candidates: Vec<&TrackFact> = records.iter().collect();
    // What:     Choose a candidate or detect conflicting levels.
    // Why:      Two candidates with different levels take none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const choice = chooseCandidate(candidates, identity);
    // ```
    let choice: CandidateChoice<'_> = choose_candidate(&candidates, identity);
    match choice {
        CandidateChoice::None => {
            // What:     Build a bare fact for a new file.
            // Why:      Nothing known fits this path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { path: file.path, class: "new", fact: bareFact(file) };
            // ```
            return PlannedFile {
                path: file.path.clone(),
                class: Class::New,
                // `Box::new` puts the record behind a pointer, so a plan without one stays small.
                fact: Some(Box::new(bare_fact(file))),
            };
        }
        CandidateChoice::ConflictingLevels => {
            // What:     Keep the recognized path but copy no candidate fields.
            // Why:      No candidate's level may be taken when two levels disagree.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { path: file.path, class: "known", fact: bareFact(file) };
            // ```
            return PlannedFile {
                path: file.path.clone(),
                class: Class::KnownUpdated,
                fact: Some(Box::new(bare_fact(file))),
            };
        }
        CandidateChoice::Taken(candidate) => {
            // What:     Copy the chosen candidate's measurement fields.
            // Why:      The level,
            //           length,
            //           and content ID survive the move or copy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const next = bareFact(file); copyOptionalFields(candidate, next);
            // ```
            let mut next: TrackFact = bare_fact(file);
            copy_optional_fields(candidate, &mut next);
            // What:     Return the recognized update.
            // Why:      The observed path's record is appended with the restored level.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { path: file.path, class: "known", fact: next };
            // ```
            return PlannedFile {
                path: file.path.clone(),
                class: Class::KnownUpdated,
                fact: Some(Box::new(next)),
            };
        }
    }
}
