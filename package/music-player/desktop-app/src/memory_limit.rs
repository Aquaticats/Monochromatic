//! The memory limit for saved track levels on desktop (D144).
//!
//! What:
//! `chosen` is the whole-MB limit a person chose,
//! or `None` for Automatic;
//! every rule about the shown number,
//! its power-of-two steps,
//! its limits and the session field lives here.
//! Why:
//! the Settings page,
//! the session file and the cache actor all need the same whole-MB conversions and wording,
//! and truepeak-core's `cache_budget` owns the byte caps they map to.

/// Imports `OnceLock`,
/// which caches the device's memory sizes read once per process.
use std::sync::OnceLock;

/// Imports `cache_budget`,
/// which owns the automatic and chosen byte caps.
use truepeak_core::cache_budget;

/// What:
/// `AUTOMATIC` is the chosen limit of the default automatic state,
/// written as no whole-MB choice.
/// Why:
/// the window state and the session field share this value for Automatic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AUTOMATIC: number | null = null;
/// ```
pub const AUTOMATIC: Option<usize> = None;

/// What:
/// `MEGABYTE_BYTES` is one whole MB in bytes,
/// the unit the setting and `cache_budget::CAP_MIN` use.
/// Why:
/// the setting speaks whole MB while the cache caps are byte counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEGABYTE_BYTES = 1 << 20;
/// ```
pub const MEGABYTE_BYTES: usize = 1 << 20;

/// What:
/// `SESSION_KEY` is the session file field that stores a chosen limit.
/// Why:
/// loading reads the field by name so a corrupt value is reported with its key,
/// and Automatic writes no field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SESSION_KEY = "memory_limit_mb";
/// ```
pub const SESSION_KEY: &str = "memory_limit_mb";

/// What:
/// `DeviceMemory` holds the device's automatic and largest whole-MB sizes read once.
/// Why:
/// the window projects these on every update and a memory query through `sysinfo` must not run each time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DeviceMemory = { automaticMegabytes: number; largestMegabytes: number };
/// ```
struct DeviceMemory {
    /// Automatic limit in whole MB.
    automatic_megabytes: usize,
    /// Largest whole MB a person may choose.
    largest_megabytes: usize,
}

/// What:
/// `DEVICE_MEMORY` caches the one memory read for this process.
/// Why:
/// every projection and every step asks for these sizes,
/// and the device's memory does not change while the app runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEVICE_MEMORY = lazy(() => ({ automaticMegabytes: ..., largestMegabytes: ... }));
/// ```
static DEVICE_MEMORY: OnceLock<DeviceMemory> = OnceLock::new();

/// What:
/// `new_device_memory` converts the cache budget's automatic and largest caps into whole megabytes.
/// Why:
/// `DEVICE_MEMORY` fills its one slot with these two sizes on the first call.
fn new_device_memory() -> DeviceMemory {
    return DeviceMemory {
        automatic_megabytes: automatic_megabytes_from(cache_budget::automatic_cap()),
        largest_megabytes: largest_megabytes_from(cache_budget::largest_chosen_cap()),
    };
}

/// What:
/// `device_memory` reads the device memory once and returns the cached sizes.
/// Why:
/// the projection,
/// the session load and the stepper all need the same two whole-MB figures.
fn device_memory() -> &'static DeviceMemory {
    // What:     Fill the cache on the first call and return it on every later call. Tail expression.
    // Why:      A second sysinfo query on a projection path would slow every window update.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return DEVICE_MEMORY.getOrInit(() => {
    //   return {
    //     automaticMegabytes: automaticMegabytesFrom(cache_budget.automatic_cap()),
    //     largestMegabytes: largestMegabytesFrom(cache_budget.largest_chosen_cap()),
    //   };
    // });
    // ```
    return DEVICE_MEMORY.get_or_init(new_device_memory);
}

/// What:
/// `MEMORY_LABEL` names the setting in Settings,
/// its page and its screen-reader label.
/// Why:
/// one string keeps the row,
/// the number and the tests wording the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MEMORY_LABEL = "Memory for track levels";
/// ```
pub const MEMORY_LABEL: &str = "Memory for track levels";

/// What:
/// `RESET_LABEL` names the reset control that returns to Automatic.
/// Why:
/// the reset button carries this name for a screen reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RESET_LABEL = "Reset to Automatic";
/// ```
pub const RESET_LABEL: &str = "Reset to Automatic";

/// What:
/// `automatic_megabytes` gives the automatic limit in whole MB on this device.
/// Why:
/// while Automatic holds,
/// the number shown is the automatic size the cache opens with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function automaticMegabytes(): number { return automaticMegabytesFrom(cacheBudget.automaticCap()); }
/// ```
pub fn automatic_megabytes() -> usize {
    // What:     Take the cached automatic size in whole MB. Tail expression.
    // Why:      The stepper shows whole MB and projections must not query the machine each time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return deviceMemory().automaticMegabytes;
    // ```
    return device_memory().automatic_megabytes;
}

/// What:
/// `automatic_megabytes_from` converts a byte cap to the whole MB shown to a person,
/// at least one.
/// Why:
/// tests pass a known byte count without reading the machine's memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function automaticMegabytesFrom(capBytes: number): number { return Math.max(1, Math.floor(capBytes / MEGABYTE_BYTES)); }
/// ```
pub(crate) fn automatic_megabytes_from(cap_bytes: usize) -> usize {
    // What:     Divide the byte cap down to whole MB and keep at least one MB. Tail expression.
    // Why:      The stepper's smallest allowed choice is one MB.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.max(1, Math.floor(capBytes / MEGABYTE_BYTES));
    // ```
    return (cap_bytes / MEGABYTE_BYTES).max(1);
}

/// What:
/// `largest_megabytes` gives the largest whole MB a person may type on this device.
/// Why:
/// D144 limits the typed number to the memory the device has,
/// read from `cache_budget::largest_chosen_cap`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function largestMegabytes(): number { return largestMegabytesFrom(cacheBudget.largestChosenCap()); }
/// ```
pub fn largest_megabytes() -> usize {
    // What:     Take the cached largest size in whole MB. Tail expression.
    // Why:      The stepper's upper limit and the typed clamp use whole MB.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return deviceMemory().largestMegabytes;
    // ```
    return device_memory().largest_megabytes;
}

/// What:
/// `largest_megabytes_from` converts a total byte count to the largest whole MB allowed,
/// at least one.
/// Why:
/// tests check the clamp against a known device size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function largestMegabytesFrom(totalBytes: number): number { return Math.max(1, Math.floor(totalBytes / MEGABYTE_BYTES)); }
/// ```
pub(crate) fn largest_megabytes_from(total_bytes: usize) -> usize {
    // What:     Divide the total memory down to whole MB, at least one. Tail expression.
    // Why:      One MB is the smallest range the control can show.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.max(1, Math.floor(totalBytes / MEGABYTE_BYTES));
    // ```
    return (total_bytes / MEGABYTE_BYTES).max(1);
}

/// What:
/// `shown_megabytes` gives the number the control shows:
/// the chosen whole MB,
/// or the automatic size while Automatic holds.
/// Why:
/// D144 says the number shows the automatic size while Automatic holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shownMegabytes(chosen: number | null, automatic: number): number { return chosen ?? automatic; }
/// ```
pub fn shown_megabytes(
    chosen: Option<usize>,
    automatic: usize,
) -> usize {
    // What:     Take the chosen MB when there is one, otherwise the automatic size. Tail match.
    // Why:      The control shows one number in both states.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return chosen ?? automatic;
    // ```
    return match chosen {
        Some(megabytes) => megabytes,
        None => automatic,
    };
}

/// What:
/// `cap_bytes` converts the setting to the byte cap the cache uses:
/// `chosen_cap` for a chosen limit,
/// `automatic_cap` for Automatic.
/// Why:
/// the actor and its opening must take the cap from truepeak-core's one budget module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function capBytes(chosen: number | null): number {
///   return chosen === null ? cacheBudget.automaticCap() : cacheBudget.chosenCap(chosen);
/// }
/// ```
pub fn cap_bytes(chosen: Option<usize>) -> usize {
    // What:     Choose between the byte cap functions of `cache_budget`. Tail match.
    // Why:      Both the live change and the first opening ask for the same conversion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return chosen === null ? cache_budget.automatic_cap() : cache_budget.chosen_cap(chosen);
    // ```
    return match chosen {
        Some(megabytes) => cache_budget::chosen_cap(megabytes),
        None => cache_budget::automatic_cap(),
    };
}

/// What:
/// `cap_and_transient` gives the resident cap and its transient sorting budget in bytes.
/// Why:
/// `PrivacyCacheLibrary::set_cap` and `open` both need the pair for the same limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function capAndTransient(chosen: number | null): [number, number] {
///   const cap = capBytes(chosen);
///   return [cap, cacheBudget.transientForCap(cap)];
/// }
/// ```
pub fn cap_and_transient(chosen: Option<usize>) -> (usize, usize) {
    // What:     Compute the cap first and then its transient budget.
    // Why:      The transient budget depends on the cap and the machine's spare memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cap = capBytes(chosen);
    // ```
    let cap: usize = cap_bytes(chosen);
    // What:     Pair the cap with its transient budget. Tail expression.
    // Why:      Both store caps travel together to the cache library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [cap, cacheBudget.transientForCap(cap)];
    // ```
    return (cap, cache_budget::transient_for_cap(cap));
}

/// What:
/// `previous_power_of_two_megabytes` gives the next smaller whole-MB power of two,
/// or `None` below two MB.
/// Why:
/// the minus button steps to that size (D144).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function previousPowerOfTwoMegabytes(current: number): number | null {
///   if (current <= 1) return null;
///   return 1 << (Math.floor(Math.log2(current - 1)));
/// }
/// ```
pub fn previous_power_of_two_megabytes(current: usize) -> Option<usize> {
    // What:     Stop at one MB, where no smaller positive power of two exists.
    // Why:      The minus button is unavailable there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (current <= 1) return null;
    // ```
    if current <= 1 {
        return None;
    }
    // What:     Find the highest bit of the number just below `current`.
    // Why:      Shifting one there gives the power of two strictly smaller than `current`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shift = 63 - Math.clz32(current - 1);
    // ```
    let shift: u32 = usize::BITS - 1 - (current - 1).leading_zeros();
    // What:     Build that power of two and wrap it as present. Tail expression.
    // Why:      The caller treats `None` as the lower end of the range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 1 << shift;
    // ```
    return Some(1_usize << shift);
}

/// What:
/// `next_power_of_two_megabytes` gives the next larger whole-MB power of two that still fits the
/// device's memory,
/// or `None` when none does.
/// Why:
/// the plus button steps to that size and stops at the device limit (D144).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextPowerOfTwoMegabytes(current: number, largest: number): number | null {
///   if (current >= largest) return null;
///   const next = current > 0 && (current & (current - 1)) === 0 ? current * 2 : nextPowerOfTwo(current);
///   return next !== null && next <= largest ? next : null;
/// }
/// ```
pub fn next_power_of_two_megabytes(
    current: usize,
    largest: usize,
) -> Option<usize> {
    // What:     Stop when the current size already reaches the device's memory.
    // Why:      No larger size is allowed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (current >= largest) return null;
    // ```
    if current >= largest {
        return None;
    }
    // What:     Double a power of two and round any other number up to the next power of two.
    // Why:      "The next larger power of two" is strictly greater than the shown number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const next = current.isPowerOfTwo() ? current * 2 : current.nextPowerOfTwo();
    // ```
    let next: Option<usize> = if current.is_power_of_two() {
        current.checked_mul(2)
    } else {
        current.checked_next_power_of_two()
    };
    // What:     Keep the next power only when it fits the device's memory. Tail match.
    // Why:      A step past the device limit has no valid size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return next !== null && next <= largest ? next : null;
    // ```
    return match next {
        Some(megabytes) if megabytes <= largest => Some(megabytes),
        Some(_) | None => None,
    };
}

/// What:
/// `clamp_megabytes` holds a typed whole MB inside one MB to the device's memory.
/// Why:
/// D144 says a number outside the range becomes the nearest allowed one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clampMegabytes(typed: number, largest: number): number { return Math.min(Math.max(1, typed), Math.max(1, largest)); }
/// ```
pub fn clamp_megabytes(
    typed: usize,
    largest: usize,
) -> usize {
    // What:     Clamp the typed size between one and the largest allowed MB. Tail expression.
    // Why:      Both ends of the range become the nearest allowed size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.min(Math.max(1, typed), Math.max(1, largest));
    // ```
    return typed.clamp(1, largest.max(1));
}

/// What:
/// `step_megabytes` gives the increment assistive technology reports for the stepper.
/// Why:
/// the number's step follows the powers of two the buttons lead to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepMegabytes(current: number, largest: number): number {
///   const next = nextPowerOfTwoMegabytes(current, largest);
///   if (next !== null) return next - current;
///   const previous = previousPowerOfTwoMegabytes(current);
///   return previous !== null ? current - previous : 1;
/// }
/// ```
pub fn step_megabytes(
    current: usize,
    largest: usize,
) -> usize {
    // What:     Prefer the distance to the next larger power of two, then the smaller one, then one.
    // Why:      One meaningful increment describes both buttons at any point of the range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const next = nextPowerOfTwoMegabytes(current, largest);
    // ```
    return match next_power_of_two_megabytes(current, largest) {
        Some(next) => next - current,
        None => match previous_power_of_two_megabytes(current) {
            Some(previous) => current - previous,
            None => 1,
        },
    };
}

/// What:
/// `supporting_line` gives the line under the Settings row's title:
/// the automatic size while Automatic holds,
/// otherwise the chosen size.
/// Why:
/// D144 and the brief require "Automatic,
/// up to N MB on this device" or "Up to N MB".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function supportingLine(chosen: number | null, automatic: number): string {
///   return chosen === null ? `Automatic, up to ${automatic} MB on this device` : `Up to ${chosen} MB`;
/// }
/// ```
pub fn supporting_line(
    chosen: Option<usize>,
    automatic: usize,
) -> String {
    // What:     Choose the automatic or the chosen wording. Tail match.
    // Why:      The Settings row and the page say the state in plain words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return chosen === null ? "Automatic, up to N MB on this device" : "Up to N MB";
    // ```
    return match chosen {
        Some(megabytes) => format!("Up to {megabytes} MB"),
        None => format!("Automatic, up to {automatic} MB on this device"),
    };
}

/// What:
/// `decrease_description` names the size the minus button leads to.
/// Why:
/// D144 requires each button to say the new size to a screen reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decreaseDescription(current: number): string {
///   const previous = previousPowerOfTwoMegabytes(current);
///   return previous === null ? "Smaller, already at the smallest size" : `Smaller, to ${previous} megabytes`;
/// }
/// ```
pub fn decrease_description(current: usize) -> String {
    // What:     Name the smaller power of two, or the lower end of the range. Tail match.
    // Why:      A screen reader hears what pressing the button gives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const previous = previousPowerOfTwoMegabytes(current);
    // return previous === null ? "Smaller, already at the smallest size" : `Smaller, to ${previous} megabytes`;
    // ```
    return match previous_power_of_two_megabytes(current) {
        Some(megabytes) => format!("Smaller, to {megabytes} megabytes"),
        None => "Smaller, already at the smallest size".to_owned(),
    };
}

/// What:
/// `increase_description` names the size the plus button leads to.
/// Why:
/// D144 requires each button to say the new size to a screen reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function increaseDescription(current: number, largest: number): string {
///   const next = nextPowerOfTwoMegabytes(current, largest);
///   return next === null ? "Larger, already at the largest size" : `Larger, to ${next} megabytes`;
/// }
/// ```
pub fn increase_description(
    current: usize,
    largest: usize,
) -> String {
    // What:     Name the larger power of two, or the upper end of the range. Tail match.
    // Why:      A screen reader hears what pressing the button gives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const next = nextPowerOfTwoMegabytes(current, largest);
    // return next === null ? "Larger, already at the largest size" : `Larger, to ${next} megabytes`;
    // ```
    return match next_power_of_two_megabytes(current, largest) {
        Some(megabytes) => format!("Larger, to {megabytes} megabytes"),
        None => "Larger, already at the largest size".to_owned(),
    };
}

/// What:
/// `reset_line` states what the reset control does or that Automatic is already in use.
/// Why:
/// the reset row shows the line and its screen-reader description carries what pressing it does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resetLine(chosen: number | null, automatic: number): string {
///   return chosen === null
///     ? "Automatic is already in use"
///     : `Use the automatic limit, up to ${automatic} MB on this device`;
/// }
/// ```
pub fn reset_line(
    chosen: Option<usize>,
    automatic: usize,
) -> String {
    // What:     Say the reset is disabled at Automatic, otherwise what it restores. Tail match.
    // Why:      The disabled state and the action both read as plain words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return chosen === null ? "Automatic is already in use" : `Use the automatic limit, up to ${automatic} MB on this device`;
    // ```
    return match chosen {
        Some(_megabytes) => {
            format!("Use the automatic limit, up to {automatic} MB on this device")
        }
        None => "Automatic is already in use".to_owned(),
    };
}

/// What:
/// `stored_or_automatic` reads one session field:
/// a whole number from one MB to the device's memory is the chosen limit,
/// and a missing field is Automatic quietly;
/// anything else is logged and becomes Automatic.
/// Why:
/// one unreadable field must never cost the other session settings,
/// and a file written before the setting existed still loads as Automatic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storedOrAutomatic(stored: JsonValue | undefined, largest: number): number | null {
///   if (stored === undefined || stored === null) return null;
///   const n = typeof stored === "number" && Number.isInteger(stored) && stored >= 1 && stored <= largest ? stored : null;
///   if (n === null) console.warn(`memory_limit_mb: ${stored} is not a whole number of MB from 1 to ${largest}; using Automatic`);
///   return n;
/// }
/// ```
pub fn stored_or_automatic(
    stored: Option<&serde_json::Value>,
    largest: usize,
) -> Option<usize> {
    // What:     Answer Automatic quietly when the file has no field.
    // Why:      An old session file has none and must load unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stored === undefined) return null;
    // ```
    let value = stored?;
    // What:     Treat an explicit null as Automatic as quietly as a missing key.
    // Why:      Null is the natural way to write "no chosen size".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (value === null) return null;
    // ```
    if value.is_null() {
        return None;
    }
    // What:     Accept only an unsigned whole number inside the device's range.
    // Why:      Fractions, strings, zero and sizes past the device's memory are unreadable values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = typeof value === "number" && Number.isInteger(value) && value >= 1 && value <= largest ? value : null;
    // ```
    let largest_number: u64 = u64::try_from(largest).unwrap_or(u64::MAX);
    // What:     Extract the stored number as a non-negative 64-bit integer, if it is one.
    // Why:      JSON numbers arrive as 64-bit or floating values and only whole ones are valid.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = typeof value === "number" ? value : null;
    // ```
    let held: Option<usize> = match value.as_u64() {
        Some(number) if (1..=largest_number).contains(&number) => usize::try_from(number).ok(),
        Some(_) | None => None,
    };
    // What:     Return the valid whole number when there is one. Tail guard.
    // Why:      The caller needs no warning for a good value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (held !== null) return held;
    // ```
    if let Some(megabytes) = held {
        return Some(megabytes);
    }
    // What:     Log the unreadable field with its key and value.
    // Why:      A person can find and fix the stored value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.warn(`saved memory limit is not a whole number of MB from 1 to ${largest}; using Automatic`);
    // ```
    tracing::warn!(
        key = SESSION_KEY,
        %value,
        largest,
        "the saved memory limit is not a whole number of MB on this device; using Automatic",
    );
    // What:     Answer Automatic after the warning. Tail expression.
    // Why:      An unreadable value means Automatic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return null;
    // ```
    return None;
}

/// Tests for the limits,
/// the power-of-two steps,
/// the wording and the stored field in `memory_limit_tests.rs`.
#[cfg(test)]
#[path = "memory_limit_tests.rs"]
mod tests;
