//! What:
//!     Writes a number with its unit,
//!     as a person reads it.
//! Why:
//!     The kernel counts in bytes and megahertz,
//!     and a graph has room for about nine letters.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const written = ({ unit, value }: { unit: Unit; value: number }): string => ...;
//! ```

/// How many bytes make the next larger unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BYTES_STEP } from './scale.ts';
/// ```
use crate::scale::BYTES_STEP;
/// What a number counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Unit } from '@monochromatic-dev/system-monitor';
/// ```
use monochromatic_system_monitor::Unit;

/// The units of memory and disk space,
/// each 1,024 times the one before,
/// written as KDE writes them.
const SIZES: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];

/// What stands where a reading is missing.
pub const NOTHING: &str = "–";

/// Below this a number is written with two digits after the point.
const TWO_DIGITS_BELOW: f64 = 9.995;

/// Below this a number is written with one digit after the point.
const ONE_DIGIT_BELOW: f64 = 99.95;

/// How many megahertz a gigahertz has.
const MEGAHERTZ_IN_A_GIGAHERTZ: f64 = 1_000.0;

/// What:
///     A number with three digits that count:
///     `1.53`,
///     `15.3`,
///     `153`.
///     `{value:.2}` in `format!` writes two digits after the point,
///     like `value.toFixed(2)`.
fn three_digits(value: f64) -> String {
    if value < TWO_DIGITS_BELOW {
        return format!("{value:.2}");
    }
    if value < ONE_DIGIT_BELOW {
        return format!("{value:.1}");
    }
    return format!("{value:.0}");
}

/// What:
///     A number with one digit after the point while it is small,
///     and none after that.
///     Zero is written without any.
fn short(value: f64) -> String {
    if value == 0.0 || value >= TWO_DIGITS_BELOW {
        return format!("{value:.0}");
    }
    return format!("{value:.1}");
}

/// What:
///     A whole number with a comma after each group of three digits.
fn with_commas(value: f64) -> String {
    let digits: String = format!("{value:.0}");
    let mut text: String = String::with_capacity(digits.len() + digits.len() / 3);
    // `char_indices` yields each letter with its position; `_` in numbers only helps the eye.
    for (position, digit) in digits.char_indices() {
        if position > 0 && (digits.len() - position).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    return text;
}

/// An amount in the largest unit that keeps it at 1 or more.
fn size(value: f64) -> String {
    let mut amount: f64 = value;
    let mut position: usize = 0;
    // The limit is a little below 1,024, because 1,023.9 would be written as 1024.
    while amount >= BYTES_STEP - 0.5 && position + 1 < SIZES.len() {
        amount /= BYTES_STEP;
        position += 1;
    }
    if position == 0 {
        return format!("{amount:.0} {}", SIZES[position]);
    }
    return format!("{} {}", three_digits(amount), SIZES[position]);
}

/// What:
///     A number with its unit,
///     or a dash when there is none.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const written = ({ unit, value }: { unit: Unit; value: number }): string => ...;
/// ```
pub fn written(
    unit: Unit,
    value: f64,
) -> String {
    if value.is_nan() {
        return NOTHING.to_string();
    }
    return match unit {
        Unit::Percent => format!("{}%", short(value)),
        Unit::Bytes => size(value),
        Unit::BytesPerSecond => format!("{}/s", size(value)),
        Unit::TimesPerSecond if value < TWO_DIGITS_BELOW => format!("{}/s", short(value)),
        Unit::TimesPerSecond => format!("{}/s", with_commas(value)),
        Unit::Celsius => format!("{value:.0} °C"),
        Unit::Megahertz if value >= MEGAHERTZ_IN_A_GIGAHERTZ => {
            format!("{} GHz", three_digits(value / MEGAHERTZ_IN_A_GIGAHERTZ))
        }
        Unit::Megahertz => format!("{value:.0} MHz"),
        Unit::Watts => format!("{} W", short(value)),
        Unit::TurnsPerMinute => format!("{} RPM", with_commas(value)),
        Unit::Tasks => three_digits(value),
    };
}

/// What:
///     A text as long as a number of the scale usually gets at most.
///     Only its length counts,
///     because the scale has a font whose signs are all equally wide.
/// Why:
///     The drawing starts behind the room for this text.
///     `500 MiB/s` turns into `1.00 GiB/s`,
///     and the drawing must not move by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const roomOnAScale = (unit: Unit): string => ...;
/// ```
pub fn room_on_a_scale(unit: Unit) -> &'static str {
    return match unit {
        Unit::Percent => "100%",
        Unit::Bytes => "0.00 MiB",
        Unit::BytesPerSecond => "0.00 MiB/s",
        Unit::TimesPerSecond => "10,000/s",
        Unit::Celsius => "100 °C",
        Unit::Megahertz => "0.00 GHz",
        Unit::Watts => "100 W",
        Unit::TurnsPerMinute => "1,000 RPM",
        Unit::Tasks => "10.0",
    };
}

/// What:
///     Whether numbers of this kind can get longer than that.
///     The others change to a larger unit first,
///     or end at 100.
pub fn can_outgrow_its_room(unit: Unit) -> bool {
    return matches!(
        unit,
        Unit::TimesPerSecond | Unit::Watts | Unit::TurnsPerMinute | Unit::Tasks
    );
}

/// What:
///     The unit several values are written in together,
///     and how many of the smallest unit make one of it.
///     The largest value decides.
fn shared_unit(
    unit: Unit,
    highest: f64,
) -> (f64, String) {
    if matches!(unit, Unit::Bytes | Unit::BytesPerSecond) {
        let mut one: f64 = 1.0;
        let mut position: usize = 0;
        while highest / one >= BYTES_STEP - 0.5 && position + 1 < SIZES.len() {
            one *= BYTES_STEP;
            position += 1;
        }
        let ending: &str = if unit == Unit::BytesPerSecond {
            "/s"
        } else {
            ""
        };
        return (one, format!("{}{ending}", SIZES[position]));
    }
    if unit == Unit::Megahertz && highest >= MEGAHERTZ_IN_A_GIGAHERTZ {
        return (MEGAHERTZ_IN_A_GIGAHERTZ, "GHz".to_string());
    }
    let text: &str = match unit {
        Unit::Percent => "%",
        Unit::TimesPerSecond => "/s",
        Unit::Celsius => "°C",
        Unit::Megahertz => "MHz",
        Unit::Watts => "W",
        Unit::TurnsPerMinute => "RPM",
        // The load has no unit, and amounts were answered above.
        Unit::Tasks | Unit::Bytes | Unit::BytesPerSecond => "",
    };
    return (1.0, text.to_string());
}

/// What:
///     The unit that values with this largest one are written in together.
/// Why:
///     A small graph has room for `14 2.1 MiB/s`,
///     and not for `14.2 MiB/s 2.10 MiB/s`.
///     Numbers in the same unit can also be compared at a glance,
///     as their lines are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unitAlike = ({ unit, highest }: Args): string => ...;
/// ```
pub fn unit_alike(
    unit: Unit,
    highest: f64,
) -> String {
    return shared_unit(unit, highest).1;
}

/// What:
///     A value without its unit,
///     written like the largest one beside it.
///     One that is too small to show in that unit is `<0.1` and never 0.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const numberAlike = ({ unit, value, highest }: Args): string => ...;
/// ```
pub fn number_alike(
    unit: Unit,
    value: f64,
    highest: f64,
) -> String {
    /// Below this a value would be written as `0.0`.
    const TOO_SMALL: f64 = 0.05;
    if value.is_nan() {
        return NOTHING.to_string();
    }
    let amount: f64 = value / shared_unit(unit, highest).0;
    if unit == Unit::Celsius {
        return format!("{amount:.0}");
    }
    if unit == Unit::TurnsPerMinute {
        return with_commas(amount);
    }
    if amount > 0.0 && amount < TOO_SMALL {
        return "<0.1".to_string();
    }
    if amount < TWO_DIGITS_BELOW {
        return short(amount);
    }
    return with_commas(amount);
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "amounts_tests.rs"]
mod tests;
