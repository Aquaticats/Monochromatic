//! What:
//!  The stall ceiling a control plants for a step the kernel holds.
//! Why:
//!  The shipped bound is five minutes,
//!  and the control that runs the scratch commit step waits a short bound it plants here.
//!  It sits beside the ceilings it changes so the bottom folder names no other folder.
//!
//! Limits:
//!  Test-only.
//!  A release build reads no atomic here.

/// What:
///  `AtomicI64` is a signed 64-bit integer changed safely by several threads.
/// Why:
///  The value is the planted ceiling in milliseconds,
///  with -1 for none,
///  and the control and notice thread read it from different threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // let stallCeiling = -1;
/// ```
use std::sync::atomic::{
    AtomicI64,
    Ordering,
};
/// What:
///  `Duration` is an elapsed span of time.
/// Why:
///  The bound is stated and answered as a span of milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // number of milliseconds
/// ```
use std::time::Duration;

/// The bound a control planted for a step the kernel holds,
/// in milliseconds,
/// or -1 for none.
static STALL_CEILING: AtomicI64 = AtomicI64::new(-1);

/// Reset the planted stall ceiling to none.
/// Why:
///  A control takes the notice window before it plants anything,
///  and the window clears what another control left.
pub(crate) fn clear_the_stall_ceiling() {
    STALL_CEILING.store(-1, Ordering::SeqCst);
}

/// What:
///  Plant the bound a step the kernel holds is waited for,
///  so a control waits a second of it rather than the five minutes a real hold lasts.
/// Why:
///  The shipped bound is far from an ordinary slow disk,
///  which is more than a control of the notice can pay,
///  and a step the kernel holds is exactly what a control states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // plantTheStallCeiling(2_000);
/// ```
pub(crate) fn plant_the_stall_ceiling(bound: Duration) {
    STALL_CEILING.store(
        i64::try_from(bound.as_millis()).unwrap_or(i64::MAX),
        Ordering::SeqCst,
    );
}

/// The bound a control planted for a step the kernel holds,
/// or nothing when it planted none.
pub(crate) fn the_stall_ceiling_the_control_planted() -> Option<Duration> {
    return match STALL_CEILING.load(Ordering::SeqCst) {
        -1 => None,
        planted => Some(Duration::from_millis(
            u64::try_from(planted).unwrap_or(u64::MAX),
        )),
    };
}
