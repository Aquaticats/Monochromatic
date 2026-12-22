//! What:
//!  JavaScript-compatible number spelling and whitespace trimming used by seed validation,
//!  derivation text and seed parsing.
//! Why:
//!  The seeded-random generator prints invalid numbers in its error messages
//!  and builds hashed text from `String(seed)`,
//!  so a Rust port that used Rust's own number display or `str::trim` would disagree on edge values
//!  such as exponent notation,
//!  negative zero and the no-break space.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! String(value); // ECMAScript Number::toString
//! text.trim();   // ECMAScript String.prototype.trim
//! ```

/// What:
///  The largest integer a JavaScript number holds exactly (2^53 - 1).
/// Why:
///  `Number.isSafeInteger` accepts only values whose absolute value is at most this bound,
///  which decides both valid seeds and valid integer ranges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_SAFE_INTEGER = 9_007_199_254_740_991;
/// ```
pub(crate) const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

/// What:
///  Tell whether a JavaScript number is a safe integer.
/// Why:
///  `createSeededRandom`,
///  `integer` and `parseSeed` all refuse fractional,
///  infinite and out-of-safe-range numbers before changing generator state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number.isSafeInteger(value)
/// ```
pub(crate) fn is_safe_integer(value: f64) -> bool {
    // What: `.is_finite()` is false for NaN, +Infinity and -Infinity.
    // Why: JavaScript's safe-integer check rejects every non-finite value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!Number.isFinite(value)) return false;
    // ```
    if !value.is_finite() {
        // What: `false` states the answer immediately from this branch.
        // Why: No finite comparison below is meaningful for NaN or infinity.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }
    // What: `.fract()` returns the fractional part of a finite float; an integer yields zero (or negative zero).
    // Why: A fractional value is not an integer, matching Number.isSafeInteger's rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (value % 1 !== 0) return false;
    // ```
    if value.fract() != 0.0 {
        // What: `false` says the fractional value is not an integer.
        // Why: Rejecting here keeps the range checks as the only remaining decision.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }
    // What: The final comparison keeps values from -MAX_SAFE_INTEGER through +MAX_SAFE_INTEGER inclusive.
    // Why: JavaScript cannot represent every integer outside that interval.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value >= -MAX_SAFE_INTEGER && value <= MAX_SAFE_INTEGER;
    // ```
    let within_safe_range: bool = (-MAX_SAFE_INTEGER..=MAX_SAFE_INTEGER).contains(&value);
    // What: Return whether the value stayed inside both safe bounds.
    // Why: This boolean is exactly Number.isSafeInteger for finite values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return withinSafeRange;
    // ```
    return within_safe_range;
}

/// What:
///  Spell a JavaScript number the way `String(value)` does for error messages.
/// Why:
///  Captured error messages pin `1.5`,
///  `-1`,
///  `9007199254740992`,
///  `0`,
///  `NaN` and `Infinity`,
///  and exponent formatting switches at 1e21 and 1e-7.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(value)
/// ```
pub(crate) fn javascript_number_to_string(value: f64) -> String {
    // What: `.is_nan()` detects the NaN value that JSON cannot carry.
    // Why: JavaScript spells every NaN as the word `NaN`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (Number.isNaN(value)) return "NaN";
    // ```
    if value.is_nan() {
        // What: `String::from("NaN")` allocates an owned string literal.
        // Why: The function returns an owned String for messages and text building.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return "NaN";
        // ```
        return String::from("NaN");
    }
    // What: Comparing with zero treats both +0 and -0 as equal; JavaScript spells both `0`.
    // Why: `String(-0)` is `"0"` in ECMAScript, unlike Rust's `Display` which prints `-0`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (value === 0) return "0";
    // ```
    if value == 0.0 {
        // What: Return the one-digit zero spelling.
        // Why: Both zero signs display identically in JavaScript.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return "0";
        // ```
        return String::from("0");
    }
    // What: `.is_infinite()` detects both infinities without catching finite values.
    // Why: JavaScript prints `Infinity` and `-Infinity`, while Rust prints `inf`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!Number.isFinite(value)) return value > 0 ? "Infinity" : "-Infinity";
    // ```
    if value.is_infinite() {
        // What: The sign decides which infinity word JavaScript uses.
        // Why: The two spellings differ only by the leading minus.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value > 0 ? "Infinity" : "-Infinity";
        // ```
        if value > 0.0 {
            // What: Positive infinity's JavaScript spelling.
            // Why: `String(Infinity)` is exactly this word.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return "Infinity";
            // ```
            return String::from("Infinity");
        }
        // What: Negative infinity's JavaScript spelling.
        // Why: `String(-Infinity)` keeps the minus sign.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return "-Infinity";
        // ```
        return String::from("-Infinity");
    }
    // What: A negative finite value formats its positive magnitude and then gets a leading minus.
    // Why: ECMAScript's digit algorithm is defined for non-negative numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (value < 0) return "-" + String(-value);
    // ```
    if value < 0.0 {
        // What: `-value` flips the sign to the positive magnitude.
        // Why: The recursive spelling helper expects a positive finite number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const magnitude = -value;
        // ```
        let magnitude: f64 = -value;
        // What: `format!("-{}", ...)` concatenates the sign with the magnitude's spelling.
        // Why: JavaScript's result is exactly a minus followed by the positive spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return "-" + positiveNumberToString(magnitude);
        // ```
        return format!("-{}", positive_finite_number_to_string(magnitude));
    }
    // What: For a non-negative finite value, format its shortest round-trip digits in scientific form.
    // Why: Rust's `LowerExp` gives the shortest decimal digits, which this function
    //  then places using ECMAScript's fixed/exponent thresholds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return positiveNumberToString(value);
    // ```
    return positive_finite_number_to_string(value);
}

/// What:
///  Spell a positive finite JavaScript number using ECMAScript's placement rules.
/// Why:
///  The shortest decimal digits are already known from Rust's scientific formatter;
///  only the fixed-versus-exponent cutoff and exponent sign remain to apply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function positiveNumberToString(value: number): string
/// ```
fn positive_finite_number_to_string(value: f64) -> String {
    // What: `format!("{value:e}")` gives shortest round-trip digits with an `e` exponent.
    // Why: ECMAScript also uses shortest digits, so only presentation needs rewriting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scientific = value.toExponential(); // shortest digits with exponent
    // ```
    let scientific: String = format!("{value:e}");
    // What: `.split_once('e')` divides the scientific text into mantissa and exponent text.
    // Why: Rust always writes `e` for a finite LowerExp value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [mantissa, exponentText] = scientific.split("e");
    // ```
    let (mantissa, exponent_text): (&str, &str) = scientific
        .split_once('e')
        // What: `.expect(...)` unwraps the infallible scientific form or panics with its message.
        // Why: A finite LowerExp string always contains `e`; reaching here would be a programming error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parts = scientific.split("e"); // always length 2
        // ```
        .expect("a finite f64 formatted with lower exponent notation has an e");
    // What: `.parse::<i32>()` turns the exponent digits into a signed integer.
    // Why: ECMAScript's digit placement counts the decimal exponent numerically.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exponent = Number(exponentText);
    // ```
    let exponent: i32 = exponent_text
        .parse::<i32>()
        // What: `.expect(...)` panics if the exponent text is not an integer.
        // Why: Rust formats the exponent as decimal digits with optional sign.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const exponent = Number(exponentText);
        // ```
        .expect("a floating point exponent is a base ten integer");
    // What: Collect every digit of the mantissa into one owned string, dropping its decimal point.
    // Why: ECMAScript's `s` digit sequence has no decimal point and `k` counts its digits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const digits = mantissa.replace(".", "");
    // ```
    let mut digits: String = String::new();
    for character in mantissa.chars() {
        if character == '.' {
            continue;
        }
        // What: `.push(character)` appends one decimal digit to the owned string.
        // Why: The digit sequence is built in order for the placement decisions below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // digits += character;
        // ```
        digits.push(character);
    }
    // What: `k` is the number of significant digits in `digits`.
    // Why: The ECMAScript algorithm takes k as its digit count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const k = digits.length;
    // ```
    let k: i32 = i32::try_from(digits.len())
        // What: `.expect(...)` unwraps the length conversion or panics on overflow.
        // Why: A mantissa length fits i32 for every finite f64 in practice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const k = digits.length;
        // ```
        .expect("a shortest f64 digit sequence fits in 32 bits");
    // What: `n` is the position of the decimal point relative to the first digit.
    // Why: ECMAScript's n equals exponent + 1 for a scientific mantissa with one leading digit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const n = exponent + 1;
    // ```
    let n: i32 = exponent + 1;
    // What: When k <= n <= 21, JavaScript writes the digits followed by n-k zeros.
    // Why: This is the integer range where ECMAScript uses plain decimal notation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (k <= n && n <= 21) return digits + "0".repeat(n - k);
    // ```
    if k <= n && n <= 21 {
        let trailing_zeros: usize = usize::try_from(n - k)
            // What: `.expect(...)` unwraps the non-negative zero count or panics.
            // Why: The branch already guarantees n >= k, so the difference is non-negative.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const zeros = n - k;
            // ```
            .expect("the fixed-notation branch has a non-negative zero count");
        for _ in 0..trailing_zeros {
            // What: `.push('0')` appends one trailing zero digit.
            // Why: Plain notation pads the integer with zeros up to n places.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // digits += "0";
            // ```
            digits.push('0');
        }
        // What: Return the padded digit sequence.
        // Why: In this branch JavaScript has no decimal point and no exponent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return digits;
        // ```
        return digits;
    }
    // What: When 0 < n <= 21, insert a decimal point after the first n digits.
    // Why: Fractional values in this range still use plain decimal notation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (n > 0 && n <= 21) return digits.slice(0, n) + "." + digits.slice(n);
    // ```
    if n > 0 && n <= 21 {
        let point_at: usize = usize::try_from(n)
            // What: `.expect(...)` unwraps the positive split index or panics.
            // Why: This branch guarantees n > 0 and fits the digit count.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const pointAt = n;
            // ```
            .expect("the fixed decimal branch has a positive split index");
        // What: Indexing `digits[..point_at]` borrows the leading digits as a string slice.
        // Why: The digits before the decimal point stay unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const whole = digits.slice(0, pointAt);
        // ```
        let whole: &str = &digits[..point_at];
        // What: Indexing `digits[point_at..]` borrows the fractional digits as a string slice.
        // Why: The digits after the point stay in order without rebuilding a vector.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fraction = digits.slice(pointAt);
        // ```
        let fraction: &str = &digits[point_at..];
        // What: `format!("{whole}.{fraction}")` builds the decimal string.
        // Why: JavaScript places exactly one decimal point between those slices.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return whole + "." + fraction;
        // ```
        return format!("{whole}.{fraction}");
    }
    // What: When -6 < n <= 0, JavaScript writes `0.` then -n zeros then the digits.
    // Why: Small values down to 1e-6 use plain decimal notation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (n > -6 && n <= 0) return "0." + "0".repeat(-n) + digits;
    // ```
    if n > -6 && n <= 0 {
        let leading_zeros: usize = usize::try_from(-n)
            // What: `.expect(...)` unwraps the zero count or panics.
            // Why: This branch guarantees -n is between 0 and 5.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const zeros = -n;
            // ```
            .expect("the small-decimal branch has a non-negative zero count");
        // What: `String::from("0.")` starts the plain decimal prefix.
        // Why: Every number in this branch is below one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let output = "0.";
        // ```
        let mut output: String = String::from("0.");
        for _ in 0..leading_zeros {
            // What: `.push('0')` adds one zero after the decimal point.
            // Why: ECMAScript pads to the first significant digit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // output += "0";
            // ```
            output.push('0');
        }
        // What: `.push_str(&digits)` appends the significant digits.
        // Why: The digits follow the padding with no further point.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // output += digits;
        // ```
        output.push_str(digits.as_str());
        // What: Return the completed small decimal spelling.
        // Why: This branch uses no exponent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return output;
        // ```
        return output;
    }
    // What: Otherwise JavaScript uses exponent notation with exponent `n - 1`.
    // Why: Values at or above 1e21 or below 1e-6 switch to scientific form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exponentValue = n - 1;
    // ```
    let displayed_exponent: i32 = n - 1;
    // What: A non-negative exponent gets an explicit plus sign in ECMAScript.
    // Why: JavaScript spells 1e21 as `1e+21`, not `1e21`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sign = displayedExponent >= 0 ? "+" : "-";
    // ```
    let sign: &str = if displayed_exponent >= 0 { "+" } else { "-" };
    // What: `-displayed_exponent` or the same value gives the exponent's magnitude for display.
    // Why: The sign is formatted separately, so the digits carry no minus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exponentAbsolute = Math.abs(displayedExponent);
    // ```
    let exponent_magnitude: u32 = displayed_exponent.unsigned_abs();
    // What: With one significant digit, JavaScript writes no decimal point in the mantissa.
    // Why: `1e+21` has just the digit, while `1.23e+21` keeps a point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (digits.length === 1) return digits + "e" + sign + exponentAbsolute;
    // ```
    if k == 1 {
        // What: `format!("{digits}e{sign}{exponent_magnitude}")` joins digit, e and exponent.
        // Why: This is ECMAScript's single-digit exponential spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return digits + "e" + sign + exponentAbsolute;
        // ```
        return format!("{digits}e{sign}{exponent_magnitude}");
    }
    // What: Slice the first significant digit and the remaining digits for the mantissa.
    // Why: ECMAScript places a decimal point after the first digit in multi-digit exponentials.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = digits.slice(0, 1);
    // const rest = digits.slice(1);
    // ```
    let first: &str = &digits[..1];
    let rest: &str = &digits[1..];
    // What: `format!("{first}.{rest}e{sign}{exponent_magnitude}")` builds the result.
    // Why: This matches JavaScript's multi-digit exponent spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return first + "." + rest + "e" + sign + exponentAbsolute;
    // ```
    return format!("{first}.{rest}e{sign}{exponent_magnitude}");
}

/// What:
///  Tell whether a character is whitespace that JavaScript `String.prototype.trim` removes.
/// Why:
///  Rust's `char::is_whitespace` differs at U+FEFF,
///  while JavaScript also trims the no-break space and the other ECMAScript WhiteSpace and LineTerminator code points.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^[\t\n\v\f\r \u00a0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000\ufeff]$/.test(character)
/// ```
fn is_javascript_whitespace(character: char) -> bool {
    // What: These single code points are ECMAScript WhiteSpace or LineTerminator values.
    // Why: Both ends of seed text are trimmed by exactly this set before parsing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ("\t\n\u000b\f\r \u00a0\u1680\u2028\u2029\u202f\u205f\u3000\ufeff".includes(character)) return true;
    // ```
    let is_single_whitespace: bool = character == '\u{0009}'
        || character == '\u{000A}'
        || character == '\u{000B}'
        || character == '\u{000C}'
        || character == '\u{000D}'
        || character == ' '
        || character == '\u{00A0}'
        || character == '\u{1680}'
        || character == '\u{2028}'
        || character == '\u{2029}'
        || character == '\u{202F}'
        || character == '\u{205F}'
        || character == '\u{3000}'
        || character == '\u{FEFF}';
    if is_single_whitespace {
        // What: Main true states that this code point is trimmed by JavaScript.
        // Why: The caller is testing membership in the ECMAScript whitespace set.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return true;
    }
    // What: U+2000 through U+200A is the contiguous Space_Separator range JavaScript trims.
    // Why: Those ten code points share one range check instead of ten comparisons.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return character >= "\u2000" && character <= "\u200a";
    // ```
    let is_space_separator_range: bool = ('\u{2000}'..='\u{200A}').contains(&character);
    // What: Return whether the character fell in that range.
    // Why: Every other character is not JavaScript whitespace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return isSpaceSeparatorRange;
    // ```
    return is_space_separator_range;
}

/// What:
///  Trim the whitespace JavaScript's `String.prototype.trim` removes from both ends.
/// Why:
///  Seed text accepts surrounding spaces,
///  tabs,
///  newlines and no-break spaces,
///  while the non-decimal check must see the trimmed text exactly as JavaScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim()
/// ```
pub(crate) fn trim_javascript_whitespace(text: &str) -> &str {
    // What: `.trim_matches(...)` removes characters matching the predicate from both ends.
    // Why: JavaScript `trim` strips the ECMAScript whitespace set from both ends only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.trim();
    // ```
    return text.trim_matches(is_javascript_whitespace);
}
