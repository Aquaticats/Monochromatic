//! What:
//!     Writing numbers as JavaScript does:
//!     `String(value)` and `value.toFixed(decimals)`.
//! Why:
//!     The plain line names counts with `String`
//!     and costs,
//!     times and peaks with fixed decimals,
//!     and Rust's own formatting differs
//!     at exact ties and at the exponent thresholds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! String(value); value.toFixed(decimals);
//! ```

/// What:
///     Write a number as JavaScript's `String(value)` does.
/// Why:
///     The line names processor counts and whole gibibytes with it,
///     and a count past the exponent threshold switches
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
    // The exponent spelling past the thresholds JavaScript sets:
    // at or over 10^21, or under 10^-6 away from zero.
    if value.abs() >= 1e21 || value.abs() < 1e-6 {
        // Rust's exponent spelling, such as `1.5e-7`, without the `+`.
        let scientific = format!("{value:e}");
        // The mantissa digits Rust wrote.
        let (mantissa, exponent_text) = scientific
            .split_once('e')
            .expect("Rust writes an exponent marker");
        // The exponent Rust wrote.
        let exponent: i32 = exponent_text.parse().expect("the exponent is an integer");
        // The sign JavaScript puts after `e`.
        let exponent_sign = if exponent >= 0 { "+" } else { "-" };
        // The mantissa and JavaScript's signed exponent.
        return format!("{mantissa}e{exponent_sign}{}", exponent.abs());
    }
    // Ordinary magnitudes: the shortest digits,
    // which both languages spell the same outside the exponent range.
    return format!("{value}");
}

/// What:
///     Write a number as JavaScript's `value.toFixed(decimals)` does.
/// Why:
///     The line prints times,
///     processor counts,
///     memory peaks and costs to fixed decimals,
///     rounding the exact binary value with ties going up,
///     where Rust's formatting rounds ties to even.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// value.toFixed(decimals);
/// ```
pub(crate) fn javascript_to_fixed(
    value: f64,
    decimals: usize,
) -> String {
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
    // At or past 10^21 JavaScript writes `String(value)` instead.
    if value.abs() >= 1e21 {
        return javascript_number_text(value);
    }
    // The sign JavaScript writes for a negative number,
    // kept even when the rounded digits are zero.
    let sign = if value < 0.0 { "-" } else { "" };
    // The exact binary value as a significand times a power of two:
    // the bit fields above the decimal point and below it.
    let bits = value.abs().to_bits();
    // The biased exponent field of the magnitude.
    let exponent_bits = ((bits >> 52) & 0x7ff) as i32;
    // The fraction field below the hidden bit.
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    // The significand and its binary exponent.
    let (significand, binary_exponent) = if exponent_bits == 0 {
        (fraction, -1074)
    } else {
        (fraction | 0x0010_0000_0000_0000, exponent_bits - 1023 - 52)
    };
    // The exact value scaled by 10^decimals, rounded to a whole
    // number with ties going up: the significand times 5^decimals
    // shifted by the binary exponent plus the decimal places.
    // The callers here ask for at most six places,
    // and a magnitude under 10^21 scaled by 10^6 stays far
    // inside a `u128`.
    let scaled_numerator = u128::from(significand) * 5u128.pow(decimals as u32);
    // The binary shift still to apply after the decimal scaling.
    let shift = binary_exponent + decimals as i32;
    // The rounded scaled whole number.
    let scaled: u128 = if significand == 0 {
        0
    } else if shift >= 0 {
        scaled_numerator << shift as u32
    } else {
        // Places of two the numerator must still be divided by.
        let places = (-shift) as u32;
        if places >= 128 {
            // Half of the divisor already exceeds every scaled
            // numerator these callers hand in, so it rounds down.
            0
        } else {
            let divisor: u128 = 1 << places;
            let quotient = scaled_numerator / divisor;
            let remainder = scaled_numerator % divisor;
            // Twice the remainder reaches the divisor at a tie,
            // and JavaScript takes the larger number there.
            if remainder * 2 >= divisor {
                quotient + 1
            } else {
                quotient
            }
        }
    };
    // The scaled digits without a decimal point.
    let digits = scaled.to_string();
    // No decimals asked for: the digits are the whole spelling.
    if decimals == 0 {
        return format!("{sign}{digits}");
    }
    // Pad on the left so a digit stands before the decimal point.
    let needed = decimals + 1;
    let whole = if digits.len() < needed {
        format!("{}{digits}", "0".repeat(needed - digits.len()))
    } else {
        digits
    };
    // The split between the whole and fractional digits.
    let split = whole.len() - decimals;
    // The signed spelling with its decimal point placed.
    return format!("{sign}{}.{}", &whole[..split], &whole[split..]);
}
