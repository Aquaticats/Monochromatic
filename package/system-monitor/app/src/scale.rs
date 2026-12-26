//! What:
//!     The number at the top of a graph whose readings have no natural end.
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
///     A processor that runs at 5.1 GHz fits under 6 GHz.
///     With only 1,
///     2 and 5 its line would hang in the lower half of a graph up to 10 GHz.
const STEPS: [f64; 8] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0];

/// Above this many of a unit of memory,
/// the next round number is one of the next larger unit.
const LAST_STEP_OF_A_SIZE: f64 = 500.0;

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
///     one digit with zeros after it.
///     Amounts are rounded in their own unit,
///     so 600 MiB becomes 1 GiB.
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

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "scale_tests.rs"]
mod tests;
