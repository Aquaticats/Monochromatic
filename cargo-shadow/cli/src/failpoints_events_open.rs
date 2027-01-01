//! What:
//! The test-only switch that makes the stop's open of `cgroup.events` answer `ENODEV`.
//! Why:
//! The kernel can remove a group at the moment its events file is opened,
//! and no fixture can time that removal from outside.
//! It sits in a file of its own
//! because `src/failpoints.rs` has no code line left (`rust/max-lines`,
//! 300),
//! and `src/control_group_stop.rs` declares it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // events-open.failpoints.ts (test builds only)
//! export function armEventsOpenNoDevice(): void
//! export function firesEventsOpenNoDevice(): boolean
//! ```

/// What:
/// `use std::cell::Cell;` imports the single-threaded mutable slot type.
/// Why:
/// The switch is one boolean that the thread that armed it reads back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let armed = false
/// ```
use std::cell::Cell;

thread_local! {
    /// Whether the next open of a group's `cgroup.events` answers `ENODEV`.
    static EVENTS_OPEN_NO_DEVICE: Cell<bool> = const { Cell::new(false) };
}

/// What:
/// `pub(crate) fn arm_events_open_no_device()` makes the next open of `cgroup.events` on this thread answer `ENODEV`.
/// Why:
/// The removal race cannot be timed from outside,
/// and the arm answers that state once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function armEventsOpenNoDevice(): void { eventsOpenNoDevice = true }
/// ```
pub(crate) fn arm_events_open_no_device() {
    EVENTS_OPEN_NO_DEVICE.with(|slot| {
        slot.set(true);
    });
}

/// What:
/// `pub(crate) fn fires_events_open_no_device() -> bool` says whether that open was armed,
/// and disarms it.
/// Why:
/// A control shows that its fault was reached,
/// and one arm reaches one open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function firesEventsOpenNoDevice(): boolean
/// ```
pub(crate) fn fires_events_open_no_device() -> bool {
    return EVENTS_OPEN_NO_DEVICE.with(Cell::take);
}
