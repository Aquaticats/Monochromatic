//! What:
//!  Holds the hang limit the tests of this repository wait under,
//!  the waits that give up at it,
//!  and the one place a measured time is held to a limit.
//! Why:
//!  A test that waits for another thread or a started program gives up only after `A_HANG`,
//!  so a busy computer does not fail work that would still finish,
//!  and only a measured time that means something fails its limit in an optimized build
//!  (D184 in `package/music-player/design/decisions.md`).
//!  The same limit and waits stood as copies in several crates,
//!  and this package is their one home (AGENTS.md rule XPK).
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `waits_and_time_limits.rs`:
//!   the hang limit and the waits under it.
//! - `measured_time_limits.rs`:
//!   the place that holds a measured time to a limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './waits_and_time_limits.ts';
//! export * from './measured_time_limits.ts';
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// The place that holds a measured time to a limit.
mod measured_time_limits;
/// The hang limit and the waits under it.
mod waits_and_time_limits;

/// Hands out the place that holds a measured time to a limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { holdToTheLimit } from './measured_time_limits.ts';
/// ```
pub use crate::measured_time_limits::hold_to_the_limit;
/// Hands out the hang limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { A_HANG } from './waits_and_time_limits.ts';
/// ```
pub use crate::waits_and_time_limits::A_HANG;
/// Hands out the check that an action returns while a stand-in is held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { returnsWhileHeld } from './waits_and_time_limits.ts';
/// ```
pub use crate::waits_and_time_limits::returns_while_held;
/// Hands out the check that an action returns while another thread stays silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { returnsWithinAHang } from './waits_and_time_limits.ts';
/// ```
pub use crate::waits_and_time_limits::returns_within_a_hang;
/// Hands out the wait until a look finds an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { waitFor } from './waits_and_time_limits.ts';
/// ```
pub use crate::waits_and_time_limits::wait_for;
/// Hands out the wait until a state holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { waitUntil } from './waits_and_time_limits.ts';
/// ```
pub use crate::waits_and_time_limits::wait_until;

/// Sidecar tests for the hang limit,
/// its waits,
/// and the measured-time limit.
#[cfg(test)]
#[path = "waits_and_time_limits_tests.rs"]
mod tests;
