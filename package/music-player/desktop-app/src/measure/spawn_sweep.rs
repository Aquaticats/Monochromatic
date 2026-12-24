//! Starting a sweep on a thread of its own.

/// Import the sweep the thread runs and what it is built from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * from '../measure';
/// ```
use super::*;

/// What:
///      `pub(crate) fn spawn_queue_measurement(job: SweepJob)`.
///  Starts one detached sweep for a queue load.
/// Why:
///       The engine never waits on a sweep,
/// and each report carries the job's generation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnQueueMeasurement(job: SweepJob): void { startWorker(() => runSweep(job)); }
/// ```
pub(crate) fn spawn_queue_measurement(job: SweepJob) {
    spawn_sweep(job, None);
}

/// What:
///     `spawn_queue_measurement_of` sweeps a list that is only lent:
///     the sweep's thread copies it into the job and groups its pages.
///     `Arc<Vec<PathBuf>>` is a shared pointer to the queue's own list.
/// Why:
///     Copying and grouping a million paths on the controller's thread is heard as a gap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnQueueMeasurementOf(job: SweepJob, listed: readonly string[], root?: string): void
/// ```
pub(crate) fn spawn_queue_measurement_of(
    job: SweepJob,
    listed: Arc<Vec<PathBuf>>,
    root: Option<PathBuf>,
) {
    spawn_sweep(job, Some((listed, root)));
}

/// Start the sweep's thread,
/// which first fills the job's list when it was only lent.
fn spawn_sweep(
    mut job: SweepJob,
    lent: Option<(Arc<Vec<PathBuf>>, Option<PathBuf>)>,
) {
    // What:     record the new sweep here, on the caller's thread.
    // Why:      From this moment an earlier sweep takes no further track.
    job.sweeps.taken.sweep_starts(job.generation);
    // What:     `thread::spawn(move || run_sweep(job));`. Spawn the detached coordinator; the
    //           closure takes the whole job. The handle is dropped: the sweep runs to completion.
    // Why:      Background work that does not block the engine and needs no join or cancel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // startWorker(() => runSweep(job));
    // ```
    thread::spawn(move || {
        if let Some((listed, root)) = lent {
            let names = crate::relpath::relative_display_paths_in(&listed, root.as_deref());
            job.pages = crate::peakcache::pages::page_groups(&names);
            job.tracks = listed.to_vec();
        }
        let sink: SweepSink = Arc::clone(&job.sink);
        let (generation, refresh_id): (u64, Option<u64>) = (job.generation, job.refresh_id);
        // A refresh sweep tells the coalescer it ended even when the coordinator panicked, or the follow-up would never start.
        #[cfg_attr(
            dylint_lib = "monochromatic_lint_closure",
            expect(
                avoidable_closure,
                reason = "std::panic::catch_unwind takes only a callable that passes no argument to its body, so the job the sweep runs must be captured; catch_unwind is the only way to turn a panic of the sweep into a value"
            )
        )]
        let outcome =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| return run_sweep(job)));
        if outcome.is_err() {
            tracing::error!(generation, "the sweep coordinator panicked");
        }
        if let Some(id) = refresh_id {
            sink(SweepReport::RefreshDone {
                generation,
                id,
            });
        }
    });
}
