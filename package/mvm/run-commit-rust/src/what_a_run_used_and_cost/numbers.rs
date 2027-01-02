//! What:
//!     Writing numbers as JavaScript does:
//!     `String(value)` and `value.toFixed(decimals)`.
//! Why:
//!     The summary lines and the record JSON today come from JavaScript number formatting,
//!     and Rust's own formatting differs at exact ties and at the exponent thresholds.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! String(value); value.toFixed(decimals);
//! ```

/// What:
///     Write a number as JavaScript's `String(value)` does.
/// Why:
///     The summary names virtual CPU counts with `String`,
///     and record JSON spells every number with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(value);
/// ```
pub fn javascript_to_string(value: f64) -> String {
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
    // The sign, kept off the magnitude while the digits are read.
    let negative = value < 0.0;
    // The magnitude whose shortest spelling is written.
    let magnitude = value.abs();
    // Rust's shortest spelling in exponent form, such as `1.25e-1`.
    let scientific = format!("{magnitude:e}");
    // The text before the exponent marker.
    let (mantissa, exponent_text) = scientific
        .split_once('e')
        .expect("Rust always writes an exponent marker");
    // The mantissa's digits with its decimal point removed.
    let digits = mantissa.replace('.', "");
    // The decimal exponent written after `e`.
    let exponent: i32 = exponent_text.parse().expect("the exponent is an integer");
    // Digits after the first significant digit.
    let length = digits.len() as i32;
    // Position of the decimal point relative to the first digit.
    let point = exponent + 1;
    // The sign prefix JavaScript adds for a negative number.
    let sign = if negative { "-" } else { "" };
    if point > 0 && point <= 21 {
        if length <= point {
            // A whole number whose trailing zeros JavaScript writes out.
            let zeros = "0".repeat((point - length) as usize);
            return format!("{sign}{digits}{zeros}");
        }
        // A number with digits after the decimal point and no exponent.
        return format!(
            "{sign}{}.{}",
            &digits[..point as usize],
            &digits[point as usize..]
        );
    }
    if point > -6 && point <= 0 {
        // A small number written with leading zeros after `0.`.
        let zeros = "0".repeat((-point) as usize);
        return format!("{sign}0.{zeros}{digits}");
    }
    // An exponent spelling, with a fraction only when more than one digit stands.
    let fraction = if digits.len() > 1 {
        format!(".{}", &digits[1..])
    } else {
        String::new()
    };
    // The exponent shown is one less than the decimal point's position.
    let shown = point - 1;
    // The sign JavaScript puts after `e`.
    let exponent_sign = if shown >= 0 { "+" } else { "-" };
    return format!(
        "{sign}{}{fraction}e{exponent_sign}{}",
        digits.split_at(1).0,
        shown.abs()
    );
}

/// What:
///     A nonnegative signless decimal digit string,
///     least significant digit first.
/// Why:
///     `toFixed` rounds the exact binary value,
///     and only exact decimal digits show where a tie falls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// number[]; // little-endian decimal digits
/// ```
struct DecimalDigits {
    /// What:
    ///     The digits,
    ///     least significant first.
    /// Why:
    ///     Multiplication and carry run from the smallest place up.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// digits: number[];
    /// ```
    digits: Vec<u8>,
}

/// What:
///     Operations on an exact decimal digit string.
/// Why:
///     `toFixed` rounds the exact binary value,
///     which only exact digits show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DecimalDigits { ... }
/// ```
impl DecimalDigits {
    /// What:
    ///     Build the digit string of a small whole number.
    /// Why:
    ///     The binary significand is at most 53 bits and starts the exact expansion.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromU64(value: bigint): number[]
    /// ```
    fn from_u64(mut value: u64) -> DecimalDigits {
        if value == 0 {
            return DecimalDigits {
                digits: vec![0],
            };
        }
        let mut digits: Vec<u8> = Vec::new();
        while value > 0 {
            digits.push((value % 10) as u8);
            value /= 10;
        }
        return DecimalDigits {
            digits,
        };
    }

    /// What:
    ///     Multiply the digit string by a small whole number.
    /// Why:
    ///     Scaling by five and by two turns the exact binary value into exact decimal digits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (let i = 0, carry = 0; i < digits.length || carry; i++) { ... }
    /// ```
    fn multiply_small(
        &mut self,
        factor: u32,
    ) {
        let mut carry: u32 = 0;
        for digit in self.digits.iter_mut() {
            let product = u32::from(*digit) * factor + carry;
            *digit = (product % 10) as u8;
            carry = product / 10;
        }
        while carry > 0 {
            self.digits.push((carry % 10) as u8);
            carry /= 10;
        }
    }

    /// What:
    ///     The digits as text,
    ///     most significant first.
    /// Why:
    ///     Rounding and placing the decimal point read the spelling from the left.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// digits.reverse().join('');
    /// ```
    fn text(&self) -> String {
        return self
            .digits
            .iter()
            .rev()
            .map(|digit| return char::from(b'0' + *digit))
            .collect();
    }
}

/// What:
///     The exact decimal digits of a nonnegative finite number and their scale.
/// Why:
///     Every binary fraction ends in decimal,
///     so its exact value can be spelled without rounding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exactDecimalOf(value: number): { digits: string; scale: number }
/// ```
fn exact_decimal_of(value: f64) -> (String, i32) {
    // The bit pattern whose fields hold the significand and exponent.
    let bits = value.to_bits();
    // The biased exponent field.
    let exponent_bits = ((bits >> 52) & 0x7ff) as i32;
    // The fraction field below the hidden bit.
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    if exponent_bits == 0 && fraction == 0 {
        return (String::from("0"), 0);
    }
    // The significand and its power of two.
    let (significand, exponent) = if exponent_bits == 0 {
        (fraction, -1074)
    } else {
        (fraction | 0x0010_0000_0000_0000, exponent_bits - 1023 - 52)
    };
    let mut digits = DecimalDigits::from_u64(significand);
    if exponent >= 0 {
        for _ in 0..exponent {
            digits.multiply_small(2);
        }
        return (digits.text(), 0);
    }
    // The number of decimal places the exact value needs.
    let scale = -exponent;
    for _ in 0..scale {
        digits.multiply_small(5);
    }
    return (digits.text(), scale);
}

/// What:
///     Add one to a nonempty decimal digit string.
/// Why:
///     Rounding a fixed-decimal spelling up carries through a run of nines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addOne(text: string): string { ... }
/// ```
fn add_one(text: &str) -> String {
    let mut bytes: Vec<u8> = text.as_bytes().to_vec();
    for index in (0..bytes.len()).rev() {
        if bytes[index] == b'9' {
            bytes[index] = b'0';
        } else {
            bytes[index] += 1;
            return String::from_utf8(bytes).expect("digits stay UTF-8");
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
pub fn javascript_to_fixed(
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
    // The sign JavaScript writes for a negative number that is not negative zero.
    let sign = if value < 0.0 { "-" } else { "" };
    // The exact decimal digits and their scale of the magnitude.
    let (exact, scale) = exact_decimal_of(value.abs());
    // JavaScript always writes at least one digit before the decimal point.
    let minimum_length = (scale as usize) + 1;
    let padded = if exact.len() < minimum_length {
        format!("{}{exact}", "0".repeat(minimum_length - exact.len()))
    } else {
        exact
    };
    // Digits dropped from the exact value to reach the asked decimals.
    let dropped = scale - decimals as i32;
    // The rounded integer digits, with no decimal point yet.
    let rounded = if dropped > 0 {
        let keep = padded.len() - dropped as usize;
        // The first dropped digit decides the rounding; five or more rounds away from zero.
        let round_up = padded.as_bytes()[keep] >= b'5';
        let kept = &padded[..keep];
        if round_up {
            add_one(kept)
        } else {
            String::from(kept)
        }
    } else {
        format!("{padded}{}", "0".repeat((-dropped) as usize))
    };
    if decimals == 0 {
        return format!("{sign}{rounded}");
    }
    // Pad so a digit always stands before the decimal point.
    let needed = decimals + 1;
    let whole = if rounded.len() < needed {
        format!("{}{rounded}", "0".repeat(needed - rounded.len()))
    } else {
        rounded
    };
    // The split between the whole digits and the decimal digits.
    let split = whole.len() - decimals;
    return format!("{sign}{}.{}", &whole[..split], &whole[split..]);
}
