//! Taking over another device's records.

/// Import the library facts holder and bare fact builder.
/// What:
///     `LibraryFacts` owns the facts map and `bare_fact` starts an unmeasured record.
/// Why:
///     Take-over stores taken facts and returns records to append.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LibraryFacts, bareFact } from "./library";
/// ```
use super::library::{
    LibraryFacts,
    bare_fact,
};
/// Import the recognition helpers shared with looks.
/// What:
///     `PresentIndex`,
/// `copy_optional_fields`,
/// `is_whole_measurement`,
/// `level_of`,
/// and `matches_same_path` are the matching and level rules.
/// Why:
///     Take-over must recognize files exactly as a look does and rank levels by kind and owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PresentIndex, copyOptionalFields, isWholeMeasurement, levelOf, matchesSamePath } from "./recognition";
/// ```
use super::recognition::{
    PresentIndex,
    copy_optional_fields,
    is_whole_measurement,
    level_of,
    matches_same_path,
};
/// Import the public level shape.
/// What:
///     `Level` carries gain,
///     peak,
///     and kind for comparisons.
/// Why:
///     Ranking needs the kind and conflict checking compares whole levels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Level } from "./types";
/// ```
use super::types::Level;
/// Import the observed file type.
/// What:
///     `ObservedFile` is one file present here,
///     with path,
///     size,
///     and time.
/// Why:
///     A foreign record is taken over only for a present file it recognizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ObservedFile } from "./types";
/// ```
use super::types::ObservedFile;
/// Import the public take-over shape.
/// What:
///     `TakeOverReport` carries the records to append.
/// Why:
///     The app writes exactly these records into its own facts file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TakeOverReport } from "./types";
/// ```
use super::types::TakeOverReport;
/// Import the fact record type.
/// What:
///     `TrackFact` is one fact from either device's file.
/// Why:
///     Foreign records are read from it and own records are built from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TrackFact } from "../appended_records/types";
/// ```
use crate::appended_records::TrackFact;
/// Import the map type used to keep the latest foreign record per path.
/// What:
///     `HashMap` maps each foreign path to its latest record reference.
/// Why:
///     Later foreign records replace earlier ones in linear time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Map<Uint8Array, TrackFact>
/// ```
use std::collections::HashMap;

/// What one priority level of measurement candidates amounts to.
/// What:
///     `BestPick` tracks the highest priority,
///     its level,
///     whether it is the device's own,
///     its fact,
///     and whether two levels conflict at that priority.
/// Why:
///     Own and whole measurements win by priority,
///     and conflicting levels at one priority take none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BestPick = { priority?: [boolean, boolean]; level?: Level; isOwn: boolean; conflict: boolean };
/// ```
struct BestPick<'a> {
    /// Highest priority seen so far,
    /// as (whole measurement,
    /// own device).
    priority: Option<(bool, bool)>,
    /// Level belonging to that priority.
    level: Option<Level>,
    /// Whether the fact at that priority is the device's own.
    is_own: bool,
    /// The fact holding that level.
    fact: Option<&'a TrackFact>,
    /// Whether two different levels share the highest priority.
    conflict: bool,
}

/// What:
///     `fn consider_level(...)` adds one measured candidate to the best pick.
/// Why:
///     Own-before-other and whole-before-estimate are ranked in one place,
///     and equal-priority disagreements are marked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function considerLevel(pick: BestPick, level: Level, fact: TrackFact, isOwn: boolean): void { ... }
/// ```
fn consider_level<'a>(
    pick: &mut BestPick<'a>,
    level: Level,
    fact: &'a TrackFact,
    is_own: bool,
) {
    // What:     Rank this candidate as (whole measurement, own device).
    // Why:      Both rules are compared lexicographically.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const priority = [isWholeMeasurement(level.kind), isOwn];
    // ```
    let priority: (bool, bool) = (is_whole_measurement(level.kind), is_own);
    // What:     Replace a lower priority with this candidate.
    // Why:      A whole measurement or own record outranks the previous one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pick.priority === undefined || priority > pick.priority) { pick = { priority, level, isOwn, fact, conflict: false }; return; }
    // ```
    if pick.priority.is_none() || priority > pick.priority.unwrap_or((false, false)) {
        pick.priority = Some(priority);
        pick.level = Some(level);
        pick.is_own = is_own;
        pick.fact = Some(fact);
        pick.conflict = false;
        return;
    }
    // What:     Ignore a lower priority candidate.
    // Why:      A better candidate already exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pick.priority !== undefined && priority < pick.priority) return;
    // ```
    if pick.priority != Some(priority) {
        return;
    }
    // What:     Mark a different level at the same priority as a conflict.
    // Why:      Two candidates with different levels take none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pick.level !== level) { pick.conflict = true; return; }
    // ```
    if pick.level != Some(level) {
        pick.conflict = true;
        return;
    }
    // What:     Choose the lexicographically smaller foreign fact on a tie.
    // Why:      Equal levels still need a deterministic source.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pick.fact !== undefined && fact.path < pick.fact.path) pick.fact = fact;
    // ```
    if let Some(current) = pick.fact
        && fact.path < current.path
    {
        pick.fact = Some(fact);
    }
}

/// What:
///     `fn unanimous_content(foreign: &[&TrackFact]) -> Option<u128>`
///     returns the one content ID all fitting foreign records agree on.
/// Why:
///     A content ID is taken only when it is unambiguous.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unanimousContent(foreign: TrackFact[]): bigint | undefined { ... }
/// ```
fn unanimous_content(foreign: &[&TrackFact]) -> Option<u128> {
    // What:     Track the first content ID and refuse any different one.
    // Why:      Conflicting content IDs mean no content ID is taken.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let found: bigint | undefined = undefined;
    // ```
    let mut found: Option<u128> = None;
    for fact in foreign {
        if let Some(content_id) = fact.content_id {
            match found {
                None => found = Some(content_id),
                Some(existing) if existing == content_id => {}
                Some(_) => return None,
            }
        }
    }
    return found;
}

/// What:
///     `pub(super) fn take_over(...) -> TakeOverReport` takes usable facts from another device's records.
/// Why:
///     The public `LibraryFacts::take_over` delegates here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeOver(library: LibraryFacts, otherRecords: TrackFact[], present: ObservedFile[]): TakeOverReport { ... }
/// ```
pub(super) fn take_over(
    library: &mut LibraryFacts,
    other_records: &[TrackFact],
    present: &[ObservedFile],
) -> TakeOverReport {
    // What:     Keep only the latest foreign record per path.
    // Why:      Records arrive in file order and a later one replaces an earlier one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const latest = new Map<Uint8Array, TrackFact>();
    // ```
    let mut latest: HashMap<&[u8], &TrackFact> = HashMap::new();
    for fact in other_records {
        latest.insert(fact.path.as_slice(), fact);
    }
    // What:     Index every file present here.
    // Why:      Each foreign record finds its matching present files in constant time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const presentIndex = buildPresentIndex(present);
    // ```
    let present_index: PresentIndex<'_> = PresentIndex::build(present);
    // What:     Group fitting foreign records under each present path.
    // Why:      Multiple foreign records may fit one present file and must be compared together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const byPresent = new Map<Uint8Array, TrackFact[]>();
    // ```
    let mut by_present: HashMap<&[u8], Vec<&TrackFact>> = HashMap::new();
    for fact in latest.values() {
        for file in present_index.matches(fact) {
            by_present
                .entry(file.path.as_slice())
                .or_default()
                .push(*fact);
        }
    }
    // What:     Sort each candidate list by foreign path.
    // Why:      Selection stays deterministic independent of map order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const list of byPresent.values()) list.sort((a, b) => compareBytes(a.path, b.path));
    // ```
    for list in by_present.values_mut() {
        list.sort_by(|a, b| return a.path.cmp(&b.path));
    }
    // What:     Visit matched present paths in sorted order.
    // Why:      Output records stay deterministic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const paths = [...byPresent.keys()].sort(compareBytes);
    // ```
    let mut paths: Vec<&[u8]> = by_present.keys().copied().collect();
    paths.sort();
    // What:     Start an empty report.
    // Why:      Each taken path adds its record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const report: TakeOverReport = { recordsToAdd: [] };
    // ```
    let mut report: TakeOverReport = TakeOverReport::default();
    // What:     Handle each present path with fitting foreign records.
    // Why:      The device's own level and the foreign candidates meet here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const path of paths) { ... }
    // ```
    for path in paths {
        // What:     Find the present file and its foreign candidates.
        // Why:      The fact built for it needs its observed path,
        //           size,
        //           and time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = presentIndex.exact.get(path); if (file === undefined) continue;
        // const foreign = byPresent.get(path)!;
        // ```
        let file: &ObservedFile = match present_index.exact.get(path) {
            Some(found) => *found,
            None => continue,
        };
        let foreign: &Vec<&TrackFact> = match by_present.get(path) {
            Some(list) => list,
            None => continue,
        };
        // What:     Find our own fact when it recognizes this present file.
        // Why:      The device's own level outranks another device's of the same kind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const at = library.facts.find(file.path); const own = at !== undefined && matchesSamePath(facts, at, file) ? facts.fact(at) : undefined;
        // ```
        let own: Option<TrackFact> = library
            .facts
            .find(&file.path)
            .filter(|at| {
                return matches_same_path(
                    library.facts.size(*at),
                    library.facts.time_nanos(*at),
                    &file.path,
                    file,
                );
            })
            .map(|at| return library.facts.fact(at));
        // `as_ref()` lends the record inside the `Option` without moving it.
        let own_ref: Option<&TrackFact> = own.as_ref();
        // What:     Start the best-pick with our own measured level when present.
        // Why:      Own priority is decided by the same ranking as foreign levels.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pick: BestPick = { isOwn: false, conflict: false };
        // ```
        let mut pick: BestPick<'_> = BestPick {
            priority: None,
            level: None,
            is_own: false,
            fact: None,
            conflict: false,
        };
        if let Some(own_fact) = own_ref
            && let Some(own_level) = level_of(own_fact, library.current_identity)
        {
            consider_level(&mut pick, own_level, own_fact, true);
        }
        // What:     Rank every usable foreign level.
        // Why:      Whole beats estimate and own beats another of the same kind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const fact of foreign) { const level = levelOf(fact, identity); if (level) considerLevel(pick, level, fact, false); }
        // ```
        for fact in foreign {
            if let Some(level) = level_of(fact, library.current_identity) {
                consider_level(&mut pick, level, fact, false);
            }
        }
        // What:     Take the chosen foreign fact only when it is a foreign winner with no conflict.
        // Why:      An own winner or a conflict takes nothing from the other device.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const chosenForeign = pick.conflict || pick.priority === undefined || pick.is_own ? undefined : pick.fact;
        // ```
        if pick.conflict {
            continue;
        }
        let chosen_foreign: Option<&TrackFact> = if pick.priority.is_none() || pick.is_own {
            None
        } else {
            pick.fact
        };
        // What:     Decide the content ID with ours first and foreign unanimity second.
        // Why:      Own facts win and conflicting foreign IDs are ambiguous.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ownContent = own_ref?.contentId; const finalContent = ownContent ?? unanimousContent(foreign);
        // ```
        let own_content: Option<u128> = own_ref.and_then(|fact| return fact.content_id);
        let final_content: Option<u128> = match own_content {
            Some(content) => Some(content),
            None => unanimous_content(foreign),
        };
        // What:     Decide whether anything new is taken.
        // Why:      An unchanged or fitting-nothing record leaves no trace and adds no record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const levelChange = chosenForeign !== undefined;
        // const contentChange = ownContent === undefined && finalContent !== undefined;
        // if (!levelChange && !contentChange) continue;
        // ```
        let level_change: bool = chosen_foreign.is_some();
        let content_change: bool = own_content.is_none() && final_content.is_some();
        if !level_change && !content_change {
            continue;
        }
        // What:     Start the new own fact from our matching fact or a bare fact.
        // Why:      Our path,
        //           size,
        //           and time describe the file here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let next = own_ref !== undefined ? { ...own_ref } : bareFact(file);
        // ```
        let mut next: TrackFact = match own_ref {
            Some(existing) => existing.clone(),
            None => bare_fact(file),
        };
        next.path = file.path.clone();
        next.size = file.size;
        next.time_nanos = file.time_nanos;
        next.gone_since_day = None;
        // What:     Copy the chosen foreign level and length.
        // Why:      What is taken over becomes a record of the device's own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (chosenForeign !== undefined) { copyOptionalFields(chosenForeign, next); next.measuredBy = identity; }
        // ```
        if let Some(foreign_fact) = chosen_foreign {
            let length: Option<f64> = foreign_fact.duration_secs.or(next.duration_secs);
            copy_optional_fields(foreign_fact, &mut next);
            next.duration_secs = length;
            next.measured_by = Some(library.current_identity);
        }
        // What:     Store the decided content ID over whatever the copy of the foreign fields left.
        // Why:      Ours stays when a foreign level is taken; a taken one saves a read when the file is measured.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // next.contentId = finalContent;
        // ```
        next.content_id = final_content;
        // What:     Store the fact and append its record when it changed.
        // Why:      An unchanged library adds no record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (library.storeFact(next.clone())) report.recordsToAdd.push(next);
        // ```
        if library.store_fact(next.clone()) {
            report.records_to_add.push(next);
        }
    }
    // What:     Sort the returned records by path.
    // Why:      The append order is deterministic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // report.recordsToAdd.sort((a, b) => compareBytes(a.path, b.path));
    // ```
    report
        .records_to_add
        .sort_by(|a, b| return a.path.cmp(&b.path));
    // What:     Return the report.
    // Why:      The app appends exactly these records to its own file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return report;
    // ```
    return report;
}
