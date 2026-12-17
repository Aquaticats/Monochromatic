//! What:
//! Turns the texts and numbers of a document into those of Rust.
//! Why:
//! JSON allows texts and numbers that Rust cannot hold,
//! and each of them needs words that say so.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function textOf(units: readonly number[]): string;
//! function visitNumber(raw: string, identity: JsoncNumberIdentity, visitor: Visitor): unknown;
//! ```

/// What:
/// The parts of `serde` that are used here:
/// `Visitor` takes a value,
/// and `Error` makes an error out of a message.
/// Why:
/// A number is handed over as the kind that it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Error, Visitor } from 'serde';
/// ```
use serde::de::{
    Error,
    Visitor,
};

/// What:
/// The exact value of a number.
/// Why:
/// `1`,
/// `1.0` and `1e0` are the same number,
/// so all of them fit a whole number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { JsoncNumberIdentity } from './number';
/// ```
use crate::number::JsoncNumberIdentity;

/// What:
/// The error that names the way to a wrong value.
/// Why:
/// A text or number that cannot be held is such an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JsoncShapeError } from './reading_into_your_own_types_errors';
/// ```
use crate::reading_into_your_own_types_errors::JsoncShapeError;

/// What:
/// A function that turns stored code units into a Rust text.
/// Why:
/// JSON allows half of a surrogate pair,
/// which no Rust text can hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { unitsToString } from './text_units';
/// ```
use crate::text_units::units_to_string;

/// What:
/// How many digits the longest whole number of 64 bits has.
/// `ilog10` is the place of the first digit,
/// counted from 0.
/// Why:
/// A number with more digits is not written out in full first,
/// because `1e999999999` is short and its digits are not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOST_DIGITS = String(2n ** 64n - 1n).length;
/// ```
const MOST_DIGITS: usize = u64::MAX.ilog10() as usize + 1;

/// What:
/// Turns code units into a text or says why that cannot be.
/// Why:
/// Keys and values need the same words for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textOf(units: readonly number[]): string
/// ```
pub(crate) fn text_of(units: &[u16]) -> Result<String, JsoncShapeError> {
    return units_to_string(units)
        .map_err(|_| return JsoncShapeError::custom("text holds half of a surrogate pair"));
}

/// What:
/// Hands a number over as a whole number when it is one,
/// and as a 64-bit float otherwise.
/// Why:
/// A type that wants a whole number refuses a float,
/// and it should take every spelling of a whole number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function visitNumber(raw: string, identity: JsoncNumberIdentity, visitor: Visitor): unknown
/// ```
pub(crate) fn visit_number<'de, V: Visitor<'de>>(
    raw: &str,
    identity: &JsoncNumberIdentity,
    visitor: V,
) -> Result<V::Value, JsoncShapeError> {
    // What:
    // `parse` turns a text into a number.
    // It refuses a text with a minus sign here,
    // because `usize` holds no negative numbers;
    // its sibling `isize` does.
    // `if let Ok(zeros) = ...` runs the block only when it worked.
    // Why:
    // The exponent of the exact value says how many zeros follow the digits.
    // A negative one means that there are digits behind the point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const zeros = Number(identity.exponent);
    // if (zeros >= 0 && identity.digits.length + zeros <= MOST_DIGITS) { /* ... */ }
    // ```
    if let Ok(zeros) = identity.exponent().parse::<usize>()
        && identity.digits().len().saturating_add(zeros) <= MOST_DIGITS
    {
        let digits = format!("{}{}", identity.digits(), "0".repeat(zeros));
        if !identity.is_negative()
            && let Ok(whole) = digits.parse::<u64>()
        {
            return visitor.visit_u64(whole);
        }
        if identity.is_negative()
            && let Ok(whole) = format!("-{digits}").parse::<i64>()
        {
            return visitor.visit_i64(whole);
        }
    }
    return match raw.parse::<f64>() {
        Ok(float) if float.is_finite() => visitor.visit_f64(float),
        _ => Err(JsoncShapeError::custom(format!(
            "number {raw} is too large to be read"
        ))),
    };
}
