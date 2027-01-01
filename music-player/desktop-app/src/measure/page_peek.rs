//! Page-first peek reporting for the background sweep.
//!
//! What:
//! `report_peeked_pages` looks each page up as one view,
//! reports its screen rows,
//! and looks up the rest of a fitting page without another store read.
//! `report_peeked_measures` announces a refresh's new rows.
//! Why:
//! page-first lookup costs one store read per fitting page and stops after the screen on a wide page;
//! keeping the reporting helpers beside `measure.rs` keeps that file within its line limit.

/// Import the set that receives exact paths found during the page peek.
use std::collections::HashSet;
/// Import the path type of the tracks being reported.
use std::path::PathBuf;

/// Import the header probe that reads a missing length once.
use crate::duration_probe::probe_duration_secs;
/// Import the known-fact measure builder and the duration probe for one missing length.
use crate::measure_peek::measure_from_known_fact;
/// Import the decision-to-measure conversion and the read-only peek wrapper.
use crate::measure_peek::{
    measures_from_decisions,
    peek_measures,
};
/// Import the file stamp helper for recording a probed length into the facts.
use crate::peakcache::file_stamp;
/// Import the sweep job and the report the sink receives.
use crate::sweep_report::{
    KnownFact,
    SweepJob,
    SweepReport,
};
/// Import the decision kind that separates exact decisions from probe estimates.
use truepeak_core::DecisionKind;

/// What:
///      `const MEASURE_REPORT_CHUNK: usize = 128;`.
///  How many peeked tracks go into one report.
/// Why:
///       Large libraries are announced in batches,
/// so the window is updated a few times,
/// not once per track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEASURE_REPORT_CHUNK = 128;
/// ```
const MEASURE_REPORT_CHUNK: usize = 128;

/// What:
///     `const SCREEN_ROWS: usize = 20` is how many rows a 1080p window shows at the design's 48 px minimum row height.
/// Why:
///     A page wider than one read is looked up for the rows on screen first;
///     the design measures a 1080p window at about 20 rows and an 8K-tall screen at most 160,
///     so the sweep starts with the typical screen slice and the viewport command refines it to the built rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCREEN_ROWS = 20;
/// ```
const SCREEN_ROWS: usize = 20;

/// What:
///      `pub(super) fn report_peeked_measures(job: &SweepJob)`.
///  Sends every track's cached decision and header length in chunks.
/// Why:
///       Rows get lengths and cached peaks before any decode,
/// and chunks keep the window updates few.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportPeekedMeasures(job: SweepJob): void { for (const chunk of chunks(job.tracks)) job.sink(peekMeasures(chunk)); }
/// ```
pub(super) fn report_peeked_measures(
    tracks: &[PathBuf],
    job: &SweepJob,
) {
    for chunk in tracks.chunks(MEASURE_REPORT_CHUNK) {
        let measures = peek_measures(chunk, &job.cache);
        (job.sink)(SweepReport::Peeked {
            generation: job.generation,
            measures,
        });
    }
}

/// What:
///     `pub(super) fn report_decisions(job, tracks, decisions, known)` reports one lookup's measures in chunks and records its
///     exact rows in `known`.
/// Why:
///     Both the on-screen lookup and the rest-of-page lookup share this bookkeeping without a second cache read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reportDecisions = (job, tracks, decisions, known) => {
///   tracks.forEach((p, i) => { const d = decisions[i]; if (d && d.kind !== "probeEstimate") known.add(p); });
///   for (const chunk of chunks(measuresFromDecisions(tracks, decisions), 128)) job.sink({ kind: "peeked", generation: job.generation, measures: chunk });
/// };
/// ```
pub(super) fn report_decisions(
    job: &SweepJob,
    tracks: &[PathBuf],
    decisions: &[Option<truepeak_core::Decision>],
    known: &mut HashSet<PathBuf>,
) {
    // What:     Mark every row whose decision is exact (not a probe estimate) as already exact.
    // Why:      The sweep's workers skip these rows without a second cache query.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // tracks.forEach((p, i) => { const d = decisions[i]; if (d && d.kind !== "probeEstimate") known.add(p); });
    // ```
    for (index, path) in tracks.iter().enumerate() {
        if let Some(Some(decision)) = decisions.get(index)
            && decision.kind != DecisionKind::ProbeEstimate
        {
            known.insert(path.clone());
        }
    }
    // What:     Convert this lookup's decisions into paired measures.
    // Why:      The reports carry the same path and measure shape as before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const measures = measuresFromDecisions(tracks, decisions);
    // ```
    let measures = measures_from_decisions(tracks, decisions);
    // What:     Send the measures in chunks sized like the old queue peek.
    // Why:      The window handles a bounded report without one giant update.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const chunk of chunks(measures, 128)) job.sink({ kind: "peeked", generation: job.generation, measures: chunk });
    // ```
    for chunk in measures.chunks(MEASURE_REPORT_CHUNK) {
        (job.sink)(SweepReport::Peeked {
            generation: job.generation,
            measures: chunk.to_vec(),
        });
    }
}

/// Copy out the known facts of a few tracks.
/// What:
///     `&[PathBuf]` lends a slice of paths;
/// the result holds one optional fact for each,
/// in order.
/// Why:
///     The controller changes the map while the sweep runs,
///     so the lock is held for these rows only and never for a loop that reads files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function knownRows(job: SweepJob, tracks: string[]): (KnownFact | undefined)[]
/// ```
fn known_rows(
    job: &SweepJob,
    tracks: &[PathBuf],
) -> Vec<Option<KnownFact>> {
    // What:     `lock()` waits for the lock; `unwrap_or_else` takes it even after a thread failed holding it.
    //           The lock opens when the function ends.
    // Why:      A half-written row cannot exist in this map.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return tracks.map((p) => knownFacts.get(p));
    // ```
    let facts = job
        .known_facts
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    // `with_capacity` reserves room for one row per path.
    let mut rows: Vec<Option<KnownFact>> = Vec::with_capacity(tracks.len());
    for path in tracks {
        // `get` hands back a copy of the fact.
        rows.push(facts.get(path));
    }
    return rows;
}

/// Add to `known` every queued track that already has a level,
/// so that no worker measures it.
/// What:
///     `&mut HashSet<PathBuf>` lends the set for change.
/// Why:
///     This runs on the sweep's thread,
/// so the controller copies no set of a million paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteKnownLevels(job: SweepJob, known: Set<string>): void
/// ```
pub(super) fn note_known_levels(
    job: &SweepJob,
    known: &mut HashSet<PathBuf>,
) {
    // The same chunk size as the reports keeps each hold of the lock short.
    for chunk in job.tracks.chunks(MEASURE_REPORT_CHUNK) {
        for (path, stored) in chunk.iter().zip(known_rows(job, chunk)) {
            // `if let` runs for a fact that is there; `is_some()` asks whether it has a level.
            if let Some(fact) = stored
                && fact.level.is_some()
            {
                known.insert(path.clone());
            }
        }
    }
}

/// Report rows the library file knows from there,
/// never asking the private cache or opening a file except once for a missing length.
/// Why:
/// the file is the only place for levels while the folder can be written.
pub(super) fn report_known_facts(
    job: &SweepJob,
    tracks: &[PathBuf],
    known: &mut HashSet<PathBuf>,
) {
    for chunk in tracks.chunks(MEASURE_REPORT_CHUNK) {
        let mut measures: Vec<(PathBuf, crate::track_measure::TrackMeasure)> = Vec::new();
        // The rows are copied out first, so the lock is open again before any file is touched.
        let stored_rows: Vec<Option<KnownFact>> = known_rows(job, chunk);
        for (path, stored) in chunk.iter().zip(stored_rows) {
            let Some(mut fact) = stored else {
                continue;
            };
            if let Some(level) = fact.level {
                known.insert(path.clone());
                let duration_missing: bool = match fact.duration_secs {
                    Some(secs) => !(secs.is_finite() && secs > 0.0),
                    None => true,
                };
                if duration_missing
                    && let Some(secs) = probe_duration_secs(path)
                    && secs.is_finite()
                    && secs > 0.0
                {
                    fact.duration_secs = Some(secs);
                    if let Some(on_measured) = job.on_measured.as_ref()
                        && let Some(stamp) = file_stamp(path)
                    {
                        let decision = truepeak_core::Decision {
                            gain: level.gain,
                            kind: level.kind,
                            measured_peak: level.measured_peak,
                            duration_secs: secs,
                        };
                        on_measured(path, stamp, &decision);
                    }
                }
            }
            if fact.level.is_some() || fact.duration_secs.is_some() {
                measures.push((path.clone(), measure_from_known_fact(&fact)));
            }
        }
        if !measures.is_empty() {
            (job.sink)(SweepReport::Peeked {
                generation: job.generation,
                measures,
            });
        }
    }
}

/// What:
///     `pub(super) fn report_peeked_pages(job, known)` looks up every page in display order,
///     reports its screen rows,
///     and looks up the rest of the page only when one read brought the whole page in.
/// Why:
///     A page whose records fit one read fills its screen and the rest of the page from one store read;
///     a page wider
///     than one read stops after the on-screen rows instead of reading its off-screen folders ahead of the scroll.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reportPeekedPages = (job, known) => {
///   const pages = job.pages.length > 0 ? job.pages : [job.tracks.map((_, i) => i)];
///   for (const page of pages) { ... }
/// };
/// ```
pub(super) fn report_peeked_pages(
    job: &SweepJob,
    known: &mut HashSet<PathBuf>,
) -> bool {
    // False once any page lookup found the cache closed or not yet opened by the keystore answer.
    let mut all_available: bool = true;
    // What:     Build the fallback single-page indices when a test job carries no page grouping.
    // Why:      A job with empty `pages` treats all its tracks as one page so the lookup path stays the same.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fallbackPage = Array.from({ length: job.tracks.length }, (_, i) => i);
    // ```
    let fallback_page: Vec<usize> = (0..job.tracks.len()).collect();
    // What:     Borrow the job's page index groups, or the single fallback page.
    // Why:      The loop below needs one slice type either way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pages: number[][] = job.pages.length > 0 ? job.pages : [fallbackPage];
    // ```
    let pages: &[Vec<usize>] = if job.pages.is_empty() {
        std::slice::from_ref(&fallback_page)
    } else {
        &job.pages
    };
    for page in pages {
        // What:     Collect this page's track paths in queue order from the page's queue indices.
        // Why:      The lookup API takes paths and returns decisions in that same order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pagePaths = page.map((i) => job.tracks[i]!);
        // ```
        let mut page_paths: Vec<PathBuf> = Vec::with_capacity(page.len());
        for &index in page {
            if let Some(path) = job.tracks.get(index) {
                page_paths.push(path.clone());
            }
        }
        if page_paths.is_empty() {
            continue;
        }
        // What:     Take the page's leading rows as the screen slice, capped at the typical screen count.
        // Why:      One read brings a fitting page in whole anyway; on a wide page only these rows' folders are read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const screenLen = Math.min(pagePaths.length, SCREEN_ROWS);
        // const screenPaths = pagePaths.slice(0, screenLen);
        // ```
        let screen_len: usize = page_paths.len().min(SCREEN_ROWS);
        let screen_paths: &[PathBuf] = &page_paths[..screen_len];
        // What:     Look up the screen rows and ask whether the page came in whole.
        // Why:      The flag decides whether the rest of the page may be looked up without reading folders ahead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const screenLookup = job.cache.lookupPageWithFit(screenPaths);
        // ```
        let screen_lookup = job.cache.lookup_page_with_fit(screen_paths);
        all_available = all_available && screen_lookup.available;
        // What:     Report the screen rows and record which are exact.
        // Why:      The window gets its cached peaks and lengths from the page's single read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // reportDecisions(job, screenPaths, screenLookup.decisions, known);
        // ```
        report_decisions(job, screen_paths, &screen_lookup.decisions, known);
        if !screen_lookup.whole_page || page_paths.len() <= screen_len {
            continue;
        }
        // What:     Look up the rest of the page only when the whole page is already in the chunk cache.
        // Why:      This costs no store read and fills the rest of a fitting page without reading ahead on a wide one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const restPaths = pagePaths.slice(screenLen);
        // const restLookup = job.cache.lookupPageWithFit(restPaths);
        // reportDecisions(job, restPaths, restLookup.decisions, known);
        // ```
        let rest_paths: &[PathBuf] = &page_paths[screen_len..];
        let rest_lookup = job.cache.lookup_page_with_fit(rest_paths);
        all_available = all_available && rest_lookup.available;
        report_decisions(job, rest_paths, &rest_lookup.decisions, known);
    }
    return all_available;
}
