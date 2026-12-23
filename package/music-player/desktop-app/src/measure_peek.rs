//! Reads each track's known length and peak without decoding anything.
//!
//! What:
//! `peek_measures` looks up a page's rows through the cache's page-at-a-time lookup and,
//! when a decision lacks a length,
//! reads the length from the file header;
//! `peek_measure` does the same for one track.
//! Why:
//! the window shows lengths and cached peaks as soon as the queue loads,
//! and the slow measurement starts only for tracks the cache does not hold.

/// Imports the path types that name the peeked tracks.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the header probe that supplies a missing length.
use crate::duration_probe::probe_duration_secs;
/// Imports the peak cache module and its handle that supply a cached decision.
use crate::peakcache::CacheHandle;
/// Imports the track measure and the decision conversion that peeking returns.
use crate::track_measure::{
    TrackMeasure,
    measure_from_decision,
};
/// Import the known-fact shape the file holds.
use crate::sweep_report::KnownFact;

/// What:
///     `fn finish_peek(path: &Path, decision: Option<Decision>) -> TrackMeasure` turns one cached decision into a
///     measure and probes the file header when the decision gave no length.
/// Why:
///     The cached decision carries the length and peak;
///     a track without one still shows its length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const finishPeek = (path: string, decision: Decision | null): TrackMeasure => {
///   const measure = decision ? measureFromDecision(decision) : emptyMeasure();
///   return measure.durationSecs !== null ? measure : { ...measure, durationSecs: probeDurationSecs(path) };
/// };
/// ```
fn finish_peek(
    path: &Path,
    decision: Option<truepeak_core::Decision>,
) -> TrackMeasure {
    // What:     Convert the cached decision to a measure, or start from the default empty one.
    // Why:      Rows without a cached decision still need a header length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const measure = decision ? measureFromDecision(decision) : emptyMeasure();
    // ```
    let measure: TrackMeasure = match decision {
        Some(found) => measure_from_decision(&found),
        None => TrackMeasure::default(),
    };
    // What:     Return the measure when it already has a length, otherwise add the header length.
    // Why:      Header reads happen only for tracks without a cached length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (measure.durationSecs !== null) return measure;
    // ```
    if measure.duration_secs.is_some() {
        return measure;
    }
    return TrackMeasure {
        duration_secs: probe_duration_secs(path),
        ..measure
    };
}

/// What:
///      `pub(crate) fn peek_measure(path: &Path, cache: &CacheHandle) -> TrackMeasure`.
///  One track's measure from the cache and the header,
/// with no decode.
/// Why:
///       A cached decision carries the length and the peak;
/// a track without one gets its length from the header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function peekMeasure(path: string, cache: CacheHandle): TrackMeasure {
///   const decision = cache.lookupPage([path])[0];
///   return finishPeek(path, decision);
/// }
/// ```
#[cfg(test)]
#[cfg(test)]
pub(crate) fn peek_measure(
    path: &Path,
    cache: &CacheHandle,
) -> TrackMeasure {
    // What:     Ask the cache for this one path's decision through the page lookup.
    // Why:      A scanned path uses its page's clusters, and an unscanned path still resolves in one request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decision = cache.lookupPage([path])[0];
    // ```
    let path_buf: PathBuf = path.to_path_buf();
    let mut decisions = cache.lookup_page(std::slice::from_ref(&path_buf));
    let decision = decisions.pop().flatten();
    // What:     Build the measure with a header length when needed. Tail expression.
    // Why:      One path and one measure stay paired with their path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return finishPeek(path, decision);
    // ```
    return finish_peek(path, decision);
}

/// Build a track's measure from the library file's known fact,
/// never opening the file.
/// Why:
/// rows whose facts are known are shown from there at every start and lookup.
pub(crate) fn measure_from_known_fact(fact: &KnownFact) -> TrackMeasure {
    let duration_secs: Option<f64> = match fact.duration_secs {
        Some(secs) if secs.is_finite() && secs > 0.0 => Some(secs),
        _ => None,
    };
    let Some(level) = fact.level else {
        return TrackMeasure {
            duration_secs,
            ..TrackMeasure::default()
        };
    };
    let decision = truepeak_core::Decision {
        gain: level.gain,
        kind: level.kind,
        measured_peak: level.measured_peak,
        duration_secs: fact.duration_secs.unwrap_or(0.0),
    };
    let mut measure = measure_from_decision(&decision);
    measure.duration_secs = duration_secs;
    return measure;
}

/// What:
///      `pub(crate) fn peek_measures(tracks: &[PathBuf], cache: &CacheHandle) -> Vec<(PathBuf, TrackMeasure)>`.
///  The measure of each track,
/// paired with its path,
/// in the same order.
/// Why:
///       The sweep reports the peeked measures page by page,
/// so the whole page is looked up as one view and the order matches the queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const peekMeasures = (tracks: string[], cache: CacheHandle) => {
///   const decisions = cache.lookupPage(tracks);
///   return tracks.map((p, i) => [p, finishPeek(p, decisions[i])]);
/// };
/// ```
pub(crate) fn peek_measures(
    tracks: &[PathBuf],
    cache: &CacheHandle,
) -> Vec<(PathBuf, TrackMeasure)> {
    // What:     Look up every requested row through the actor's page-grouped lookup.
    // Why:      One page read fills its rows, and all rows of one request keep their order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decisions = cache.lookupPage(tracks);
    // ```
    let decisions = cache.lookup_page(tracks);
    // What:     Convert the decisions into paired measures. Tail expression.
    // Why:      The sweep and the header probe share one conversion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return measuresFromDecisions(tracks, decisions);
    // ```
    return measures_from_decisions(tracks, &decisions);
}

/// What:
///     `pub(crate) fn measures_from_decisions(tracks, decisions)` pairs each path with the measure its decision
///     yields and probes the header length when the decision gave none.
/// Why:
///     The sweep already holds the decisions from a page lookup and must not look the page up twice to build reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const measuresFromDecisions = (tracks: string[], decisions: (Decision | null)[]) =>
///   tracks.map((p, i) => [p, finishPeek(p, decisions[i] ?? null)]);
/// ```
pub(crate) fn measures_from_decisions(
    tracks: &[PathBuf],
    decisions: &[Option<truepeak_core::Decision>],
) -> Vec<(PathBuf, TrackMeasure)> {
    // What:     Reserve one result slot per track in request order.
    // Why:      The sink consumes the result paired with each path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const measures: [string, TrackMeasure][] = [];
    // ```
    let mut measures: Vec<(PathBuf, TrackMeasure)> = Vec::with_capacity(tracks.len());
    // What:     Pair every path with its decision's measure, using the header length when needed.
    // Why:      The decision list matches the path list by index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < tracks.length; i++) measures.push([tracks[i], finishPeek(tracks[i], decisions[i] ?? null)]);
    // ```
    for (index, path) in tracks.iter().enumerate() {
        let decision = decisions.get(index).copied().flatten();
        measures.push((path.clone(), finish_peek(path, decision)));
    }
    return measures;
}

/// Unit tests of `measure_peek`,
/// in the sidecar file `measure_peek_tests.rs`.
/// Role of the module:
/// reads each track's known length and peak without decoding anything.
#[cfg(test)]
#[path = "measure_peek_tests.rs"]
mod tests;
