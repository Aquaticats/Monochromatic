//! What:
//!     The number at the top of a graph whose readings have no natural end,
//!     and where a value stands on a scale.
//! Why:
//!     A person reads `2 GiB/s` at a glance and `1.87 GiB/s` not,
//!     and a scale that followed every reading would move all the time.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const roundTop = ({ unit, highest }: { unit: Unit; highest: number }): number => ...;
//! ```

/// What a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Unit;

/// How many bytes the next larger unit of memory has:
/// 1,024 bytes are 1 KiB.
pub const BYTES_STEP: f64 = 1_024.0;

/// What:
///     The steps a scale can end at within one power of ten.
/// Why:
///     Each is at most a third above the one before it,
///     so at least three quarters of a graph are used.
///     With whole numbers alone 1,001 MHz would end at 2,000,
///     and half of the graph would stay empty.
///     Half of each step can still be written with three digits,
///     which the middle of a scale needs.
const STEPS: [f64; 11] = [1.0, 1.2, 1.5, 2.0, 2.5, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0];

/// Above this many of a unit of memory,
/// the next round number is one of the next larger unit.
/// 1,000 would be so close to 1,024 that a scale would change its unit for nothing.
const LAST_STEP_OF_A_SIZE: f64 = 800.0;

/// How far a line stays away from the top and the bottom,
/// half its own thickness,
/// so that it is not cut in half there.
pub const HALF_A_LINE: f32 = 0.75;

/// What:
///     The lowest number a scale of this unit ends at.
/// Why:
///     A small graph has no numbers at its side.
///     Without a floor,
///     a disk that writes 10 KiB each second would look as busy as one that writes 2 GiB.
fn floor(unit: Unit) -> f64 {
    return match unit {
        Unit::Percent | Unit::Celsius => 100.0,
        Unit::Bytes | Unit::BytesPerSecond => BYTES_STEP * BYTES_STEP,
        Unit::TimesPerSecond => 10.0,
        Unit::Megahertz | Unit::TurnsPerMinute => 1_000.0,
        Unit::Watts => 50.0,
        Unit::Tasks => 1.0,
    };
}

/// What:
///     The next round number at or above `highest`:
///     one of the steps with zeros after it.
///     Amounts are rounded in their own unit,
///     so 600 MiB stays 600 MiB and 900 MiB becomes 1 GiB.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const roundTop = ({ unit, highest }: { unit: Unit; highest: number }): number => ...;
/// ```
pub fn round_top(
    unit: Unit,
    highest: f64,
) -> f64 {
    let wanted: f64 = highest.max(floor(unit));
    let mut size: f64 = 1.0;
    if matches!(unit, Unit::Bytes | Unit::BytesPerSecond) {
        while wanted / size > LAST_STEP_OF_A_SIZE {
            size *= BYTES_STEP;
        }
    }
    if wanted <= size {
        return size;
    }
    let power: f64 = 10f64.powf((wanted / size).log10().floor());
    for step in STEPS {
        let top: f64 = step * power * size;
        if top >= wanted {
            return top;
        }
    }
    return wanted;
}

/// What:
///     Where a value stands in the drawing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const down = ({ value, top, height }: Args): number => ...;
/// ```
pub fn down(
    value: f64,
    top: f64,
    height: f32,
) -> f32 {
    let room: f32 = (height - 2.0 * HALF_A_LINE).max(0.0);
    // `clamp` keeps a reading above the natural end inside the drawing; `NaN` stays `NaN`.
    return HALF_A_LINE + room * (1.0 - (value / top).clamp(0.0, 1.0) as f32);
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "scale_tests.rs"]
mod tests;
