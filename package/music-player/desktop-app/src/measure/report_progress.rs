//! Sending one progress report for a sweep's generation.

/// Import the parent module's sweep types and imports.
use super::*;

/// What:
///      `pub(super) fn report_progress(shared: &SweepShared, done: usize)`.
///  Sends one progress report for the sweep's generation.
/// Why:
///       The window shows `done` of `total` while the sweep runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reportProgress = (shared: SweepShared, done: number) => shared.sink({ kind: "progress", done, total: shared.tracks.length });
/// ```
pub(super) fn report_progress(
    shared: &SweepShared,
    done: usize,
) {
    (shared.sink)(SweepReport::Progress {
        generation: shared.generation,
        done,
        total: shared.tracks.len(),
    });
}
