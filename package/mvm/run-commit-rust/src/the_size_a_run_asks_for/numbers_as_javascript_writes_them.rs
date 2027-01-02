//! What:
//!     Writing numbers as JavaScript does:
//!     `String(value)` and `value.toFixed(decimals)`.
//! Why:
//!     The plain line names counts with `String`
//!     and costs,
//!     times and peaks with fixed decimals,
//!     and Rust's formatting agrees everywhere
//!     except at an exact tie (see `javascript_to_fixed`).
//!     `monochromatic-javascript-text` holds no `String(value)`
//!     spelling (its `number` file holds the reading side only),
//!     so this file spells it in a few lines.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! String(value); value.toFixed(decimals);
//! ```

/// What:
///     Write a number as JavaScript's `String(value)` does.
/// Why:
///     The line names processor counts and whole gibibytes with it,
///     and a count past the exponent thresholds switches
///     to the exponent spelling there too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(value);
/// ```
pub(crate) fn javascript_number_text(value: f64) -> String {
    // The not-a-number spelling JavaScript writes.
    if value.is_nan() {
        return String::from("NaN");
    }
    // The infinite spellings JavaScript writes.
    if value.is_infinite() {
        return if value < 0.0 {
            String::from("-Infinity")
        } else {
            String::from("Infinity")
        };
    }
    // Zero in either sign, which JavaScript spells without a sign.
    if value == 0.0 {
        return String::from("0");
    }
    // JavaScript writes no exponent from one millionth up to (not including) 10^21;
    // Rust's plain spelling writes the same shortest digits there without an exponent.
    let magnitude = value.abs();
    if (1e-6..1e21).contains(&magnitude) {
        return format!("{value}");
    }
    // Outside that range JavaScript writes a signed exponent;
    // Rust's exponent spelling lacks the plus, so add it.
    let scientific = format!("{value:e}");
    if scientific.contains("e-") {
        return scientific;
    }
    return scientific.replace('e', "e+");
}

/// What:
///     Whether an exact halfway value rounds down to an even last digit
///     under Rust formatting,
///     where JavaScript rounds it up.
/// Why:
///     Both formatters pick the closest decimal;
///     they differ only at an exact tie,
///     and only when the even choice is the lower one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // value * 2 ** (decimals + 1) is an odd integer congruent to 1 modulo 4
/// ```
pub(crate) fn tie_rounds_down_to_even(
    magnitude: f64,
    decimals: usize,
) -> bool {
    if !magnitude.is_finite() || magnitude == 0.0 {
        return false;
    }
    let bits = magnitude.to_bits();
    let exponent_bits = ((bits >> 52) & 0x7ff) as i32;
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    let (significand, exponent) = if exponent_bits == 0 {
        (fraction, -1074)
    } else {
        (fraction | 0x0010_0000_0000_0000, exponent_bits - 1023 - 52)
    };
    if significand == 0 {
        return false;
    }
    // The scaled value is an odd half exactly when its power of two is -1.
    let trailing = significand.trailing_zeros() as i32;
    if trailing + exponent + decimals as i32 != -1 {
        return false;
    }
    let mut five_power: u128 = 1;
    for _ in 0..decimals {
        five_power *= 5;
    }
    let odd_scaled = u128::from(significand >> trailing) * five_power;
    // Even means Rust formats the lower choice, so JavaScript steps up.
    return ((odd_scaled - 1) / 2) % 2 == 0;
}

/// What:
///     Add one unit of the last place to a plain decimal spelling.
/// Why:
///     The tie correction steps the even lower choice up to the choice
///     JavaScript picks,
///     carrying through a run of nines if one stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // increment the digit string before the decimal point is reinserted
/// ```
fn add_one_unit(formatted: &str) -> String {
    let mut bytes: Vec<u8> = Vec::from(formatted.as_bytes());
    for index in (0..bytes.len()).rev() {
        match bytes[index] {
            b'.' => continue,
            b'9' => bytes[index] = b'0',
            _digit => {
                bytes[index] += 1;
                return String::from_utf8(bytes).expect("digits stay UTF-8");
            }
        }
    }
    bytes.insert(0, b'1');
    return String::from_utf8(bytes).expect("digits stay UTF-8");
}

/// What:
///     Write a number as JavaScript's `value.toFixed(decimals)` does.
/// Why:
///     The line prints times,
///     processor counts,
///     memory peaks and costs to fixed decimals,
///     rounding the exact binary value with ties going up,
///     where Rust rounds ties to even;
///     only that tie case is stepped up here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.toFixed(decimals);
/// ```
pub(crate) fn javascript_to_fixed(
    value: f64,
    decimals: usize,
) -> String {
    if value.is_nan() {
        return String::from("NaN");
    }
    if value.is_infinite() {
        return if value < 0.0 {
            String::from("-Infinity")
        } else {
            String::from("Infinity")
        };
    }
    if value.abs() >= 1e21 {
        return javascript_number_text(value);
    }
    let magnitude = value.abs();
    let formatted = format!("{magnitude:.decimals$}");
    let digits = if tie_rounds_down_to_even(magnitude, decimals) {
        add_one_unit(formatted.as_str())
    } else {
        formatted
    };
    if value < 0.0 {
        return format!("-{digits}");
    }
    return digits;
}
