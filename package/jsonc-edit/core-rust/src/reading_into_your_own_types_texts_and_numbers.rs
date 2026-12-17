//! What:
//! Turns the texts and numbers of a document into those of Rust.
//! Why:
//! JSON allows texts and numbers that Rust cannot hold,
//! and each of them needs words that say so.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function textOf(text: JsoncText): string;
//! function visitNumber(number: JsoncNumber, visitor: Visitor): unknown;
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
/// A text that is lent when it can be and owned when it must be.
/// Why:
/// The caller keeps the text,
/// so it is copied here when it was only lent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No equivalent: a TS engine shares strings by itself.
/// ```
use std::borrow::Cow;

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
/// Texts and numbers in their spelling.
/// Why:
/// They are what a document consists of,
/// and here they become what a type asks for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JsoncNumber, JsoncText } from './spelling';
/// ```
use crate::spelling::{
    JsoncNumber,
    JsoncText,
};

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
/// Gives the decoded text or says why there is none.
/// Why:
/// Keys and values need the same words for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textOf(text: JsoncText): string
/// ```
pub(crate) fn text_of(text: &JsoncText) -> Result<String, JsoncShapeError> {
    return text
        .decoded()
        .map(Cow::into_owned)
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
/// function visitNumber(number: JsoncNumber, visitor: Visitor): unknown
/// ```
pub(crate) fn visit_number<'de, V: Visitor<'de>>(
    number: &JsoncNumber,
    visitor: V,
) -> Result<V::Value, JsoncShapeError> {
    let identity = number.identity();
    let raw: &str = number.spelling();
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
