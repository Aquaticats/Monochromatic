//! What:
//!     Converting a guest's `/proc/stat` ticks into processor seconds.
//! Why:
//!     The guest only writes raw kernel counts,
//!     and the host derives processor seconds from the wall time the guest measured.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! busyTickSecondsOf({ busyEnd, busyStart, guestCpuCount, guestSeconds, totalEnd, totalStart });
//! ```

/// What:
///     Processor seconds represented by the ticks the guest read.
/// Why:
///     A guest without cgroup usage still measures its processor time from `/proc/stat`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// busyTickSecondsOf({ busyEnd, busyStart, guestCpuCount, guestSeconds, totalEnd, totalStart });
/// ```
pub(crate) fn busy_tick_seconds_of(
    busy_start: f64,
    busy_end: f64,
    guest_cpu_count: f64,
    guest_seconds: f64,
    total_start: f64,
    total_end: f64,
) -> f64 {
    // Processor seconds one tick stands for, from the total ticks of the wall time.
    let tick_seconds = if guest_seconds > 0.0 {
        (guest_seconds * guest_cpu_count) / 1.0_f64.max(total_end - total_start)
    } else {
        0.0
    };
    return 0.0_f64.max(busy_end - busy_start) * tick_seconds;
}
