//! The number of decode workers a sweep spawns for its track count.

/// Import the standard thread API used to ask for available parallelism.
use std::thread;

/// Cores the operating system reports,
/// or one when it cannot say.
pub(super) fn cores() -> usize {
    return match thread::available_parallelism() {
        Ok(count) => count.get(),
        Err(_error) => 1,
    };
}

/// What:
///      `fn worker_count(track_count: usize) -> usize`.
///  The number of decode workers to spawn:
///  one per logical core,
///  clamped to the track count,
///  `0` for none.
/// Why:
///       Saturate the CPU without spawning idle threads for a short queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workerCount(trackCount: number): number {
///   if (trackCount === 0) return 0;
///   return Math.min(navigator.hardwareConcurrency ?? 1, trackCount);
/// }
/// ```
pub(super) fn worker_count(track_count: usize) -> usize {
    // What:     `if track_count == 0 { return 0; }`. Nothing to sweep.
    // Why:      Spawn no threads for an empty queue.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (trackCount === 0) return 0;
    // ```
    if track_count == 0 {
        return 0;
    }
    let cores: usize = cores();
    // What:     `cores.min(track_count)`. Never more workers than tracks. Tail -> return.
    // Why:      Extra threads beyond the work would just exit immediately.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.min(cores, trackCount);
    // ```
    return cores.min(track_count);
}
