//! What:
//!     Turns counters that only grow into how fast they grow.
//! Why:
//!     The kernel counts bytes and errors since the start of the computer,
//!     and a person wants to see what happens now.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Counters { perSecond({ key, now, seconds }): number | undefined }
//! ```

/// What:
///     `HashMap` is the standard library's `Map`.
/// Why:
///     Each counter is remembered under its own name,
///     and names come and go with disks and network cards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Map<string, number>()`.
/// ```
use std::collections::HashMap;

/// What:
///     The last value of every counter.
/// Why:
///     A speed is the difference between two looks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Counters { #last = new Map<string, bigint>(); }
/// ```
#[derive(Debug, Default)]
pub struct Counters {
    /// The last value under each name.
    /// `u64` is a whole number up to 2 to the power of 64,
    /// the kernel's own type for counters;
    /// its sibling `u32` runs over after 4 GiB.
    last: HashMap<String, u64>,
}

/// The methods of the counters.
impl Counters {
    /// What:
    ///     How much a counter grew in one second since the last call with this name.
    ///     `None` on the first call,
    ///     when no time passed,
    ///     and when the counter went back.
    ///     `&str` borrows the name.
    /// Why:
    ///     A counter goes back when a card or disk was taken out and put in again;
    ///     the difference would be a huge wrong number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// perSecond(key: string, now: bigint, seconds: number): number | undefined
    /// ```
    pub fn per_second(
        &mut self,
        key: &str,
        now: u64,
        seconds: f64,
    ) -> Option<f64> {
        // `match` runs the arm that fits: `Some` when the name is known, `None` when it is new.
        // `get_mut` lends the stored number for changing.
        let before: u64 = match self.last.get_mut(key) {
            // `replace` puts the new number in place and returns the old one, without a new copy of the name.
            Some(remembered) => std::mem::replace(remembered, now),
            None => {
                self.last.insert(key.to_string(), now);
                return None;
            }
        };
        if seconds <= 0.0 {
            return None;
        }
        // `checked_sub` answers `None` when the result would be below zero.
        let grown: u64 = now.checked_sub(before)?;
        // `as f64` turns the whole number into a `number`.
        return Some(grown as f64 / seconds);
    }
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "speed_from_a_counter_tests.rs"]
mod tests;
