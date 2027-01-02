//! What:
//!     Writing numbers as JavaScript does:
//!     `String(value)` and `value.toFixed(decimals)`,
//!     and reading stored JSON numbers and texts leniently.
//! Why:
//!     The summary lines and the record JSON today come from JavaScript number formatting,
//!     and a stored record with a missing or mistyped field reads as zero or empty text,
//!     as today's reader answers it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! String(value); value.toFixed(decimals);
//! ```

/// Import the deserializer traits the lenient readers pull a JSON value through.
/// What:
///     `Deserialize` reads a value through a format,
///     and `Deserializer` is that format's side of the trait.
///     Their sibling is the serializer pair,
/// which only writes.
/// Why:
///     The lenient field readers below take the JSON value first,
///     then answer zero or empty text for a field of the wrong kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a field reader over an unknown JSON value
/// ```
use serde::{
    Deserialize as _,
    Deserializer as _,
};

/// What:
///     Write a number as JavaScript's `String(value)` does.
/// Why:
///     The summary names virtual CPU counts with `String`,
///     the memory-kill line names the machine's memory with it,
///     and the record file's numbers take this spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(value);
/// ```
pub(crate) fn javascript_to_string(value: f64) -> String {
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
    if value == 0.0 {
        return String::from("0");
    }
    // JavaScript writes no exponent from one millionth up to (not including) 10^21;
    // Rust's plain spelling writes the same shortest digits there without an exponent.
    let magnitude = value.abs();
    if (1e-6..1e21).contains(&magnitude) {
        return format!("{value}");
    }
    // Outside that range JavaScript writes an exponent with a sign;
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
        (
            fraction | 0x0010_0000_0000_0000,
            exponent_bits - 1023 - 52,
        )
    };
    if significand == 0 {
        return false;
    }
    // The decimal scaling counts two for each decimal and five as an odd factor;
    // the scaled value is an odd half exactly when its power of two is -1.
    let trailing = significand.trailing_zeros() as i32;
    if trailing + exponent + decimals as i32 != -1 {
        return false;
    }
    // The odd if the mantissa after its twos times five to the decimals.
    let mut five_power: u128 = 1;
    for _ in 0..decimals {
        five_power *= 5;
    }
    let odd_scaled = u128::from(significand >> trailing) * five_power;
    // The scorer just below the tie: even means Rust formats the lower choice.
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
    // The spelling as bytes to step through from the last digit.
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
///     The summary prints every time,
///     processor count,
///     memory amount and cost to fixed decimals.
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
        return javascript_to_string(value);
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

/// What:
///     Read one stored number field,
///     answering zero for a missing or non-numeric one.
/// Why:
///     A stored record written by this program always carries its numbers,
///     and a foreign field reads as zero as today's reader answers it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'number' ? value : 0;
/// ```
pub(crate) fn as_number_or_zero<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    return match value.as_f64() {
        Some(number) => Ok(number),
        None => Ok(0.0),
    };
}

/// What:
///     Read one stored optional number field,
///     absent for a missing or non-numeric one.
/// Why:
///     Optional spans stay absent when the stored record did not carry a number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'number' ? value : undefined;
/// ```
pub(crate) fn as_optional_number<'de, D>(
    deserializer: D,
) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    return Ok(value.as_f64());
}

/// What:
///     Read one stored text field,
///     answering empty text for a missing or non-text one.
/// Why:
///     A stored record's date,
///     kind and provider read as empty words
///     rather than failing the whole list,
///     as today's reader answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'string' ? value : '';
/// ```
pub(crate) fn as_text_or_empty<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    return match value.as_str() {
        Some(text) => Ok(String::from(text)),
        None => Ok(String::new()),
    };
}

/// What:
///     Read one stored optional text field,
///     absent for a missing or non-text one.
/// Why:
///     An optional rental or size name stays absent when the stored record carried no text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'string' ? value : undefined;
/// ```
pub(crate) fn as_optional_text<'de, D>(
    deserializer: D,
) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    return Ok(value.as_str().map(String::from));
}

/// What:
///     Read one stored whole-number field,
///     answering zero for a missing or non-numeric one.
/// Why:
///     The record version reads as zero when the stored record carried no number for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof value === 'number' ? value : 0;
/// ```
pub(crate) fn as_whole_or_zero<'de, D>(deserializer: D) -> Result<u64, D::Error>
where
    D: Deserializer<'de>,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    return match value.as_f64() {
        Some(number) => Ok(number as u64),
        None => Ok(0),
    };
}

/// What:
///     Read one stored optional object,
///     absent when it is missing,
///     not an object,
///     or does not read as its type.
/// Why:
///     A stored cost or size of the wrong kind stays absent
///     rather than failing the whole record,
///     as today's reader answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the object when present and readable, else undefined
/// ```
pub(crate) fn as_optional_value<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    let value = serde_json::Value::deserialize(deserializer)?;
    return Ok(serde_json::from_value(value).unwrap_or_default());
}
