//! What:
//!     Reads JSON strings and numbers and reports their V8 syntax errors.
//! Why:
//!     Both tokens have errors that name a position inside the token.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function parseString(units, cursor): number
//! // function parseNumber(units, cursor): number
//! ```

/// Import the failure shape and digit checks shared with the JSON reader.
/// What:
///     `Failure` is how the scanner reports a syntax error and the two digit checks classify ASCII code units.
///     Its sibling is `failure_message`,
/// which turns a failure into Node's sentence.
/// Why:
///     String and number parsing report the same failure shapes as the rest of the scanner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Failure, isDecimalDigit, isHexDigit } from './javascript-json-parse-failure.ts';
/// ```
use crate::javascript_json_parse_failure::{
    Failure,
    is_decimal_digit,
    is_hex_digit,
};

/// Read one JSON string and answer the index just past its closing quote.
/// What:
///     `pub(crate) fn parse_string(units: &[u16], cursor: usize) -> Result<usize, Failure>` reads escapes and code units,
///     rejecting control characters and malformed escapes at their indexes.
///     Its sibling `parse_number` reads the other token that needs scanning.
/// Why:
///     A string is the only token whose errors name a position inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseString(units: number[], cursor: number): number { ... }
/// ```
pub(crate) fn parse_string(
    units: &[u16],
    cursor: usize,
) -> Result<usize, Failure> {
    // What: the next code unit to inspect, starting after the opening quote.
    // Why:  escapes and closing quote are read left to right.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let index = cursor + 1;
    // ```
    let mut index: usize = cursor + 1;
    loop {
        if index >= units.len() {
            // What: `Err(Failure::Positional(...))` builds the failure variant carrying V8's unfinished-string sentence.
            // Why:  the string ended before its closing quote.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'positional', prefix: 'Unterminated string in JSON', position: index };
            // ```
            return Err(Failure::Positional {
                message: "Unterminated string in JSON",
                position: index,
            });
        }
        // What: this code unit of the string.
        // Why:  the loop branches on quote, backslash and control character.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unit = units[index];
        // ```
        let unit: u16 = units[index];
        if unit == 0x22 {
            // What: the index after the closing quote is this string's answer.
            // Why:  the caller continues after the whole string.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return index + 1;
            // ```
            return Ok(index + 1);
        }
        if unit == 0x5C {
            index += 1;
            if index >= units.len() {
                // What: `Err(Failure::End)` reports input that stopped after a backslash.
                // Why:  V8 calls this the plain end of JSON input.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { kind: 'end' };
                // ```
                return Err(Failure::End);
            }
            // What: the character after the backslash.
            // Why:  it decides whether the escape is simple or a Unicode escape.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const escaped = units[index];
            // ```
            let escaped: u16 = units[index];
            let simple: bool = matches!(
                escaped,
                0x22 | 0x5C | 0x2F | 0x62 | 0x66 | 0x6E | 0x72 | 0x74
            );
            if simple {
                index += 1;
            } else if escaped == 0x75 {
                // What: how many hexadecimal digits a Unicode escape has.
                // Why:  the loop checks all four and reports the first wrong one.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let offset = 1; offset <= 4; offset += 1) { const at = index + offset; if (at >= units.length || !isHexDigit(units[at])) return { kind: 'positional', prefix: 'Bad Unicode escape in JSON', position: at }; }
                // ```
                let mut offset: usize = 1;
                while offset <= 4 {
                    let at: usize = index + offset;
                    if at >= units.len() || !is_hex_digit(units[at]) {
                        // What: the failure variant naming the Unicode escape sentence at the wrong digit.
                        // Why:  V8 reports the first digit that is not hexadecimal or the place it was needed.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // return { kind: 'positional', prefix: 'Bad Unicode escape in JSON', position: at };
                        // ```
                        return Err(Failure::Positional {
                            message: "Bad Unicode escape in JSON",
                            position: at,
                        });
                    }
                    offset += 1;
                }
                index += 5;
            } else {
                // What: the failure variant naming the bad escaped character at its index.
                // Why:  V8 reports the character after the backslash.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { kind: 'positional', prefix: 'Bad escaped character in JSON', position: index };
                // ```
                return Err(Failure::Positional {
                    message: "Bad escaped character in JSON",
                    position: index,
                });
            }
        } else if unit < 0x20 {
            // What: the failure variant naming a raw control character at its index.
            // Why:  JSON strings forbid unescaped code units below space.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'positional', prefix: 'Bad control character in string literal in JSON', position: index };
            // ```
            return Err(Failure::Positional {
                message: "Bad control character in string literal in JSON",
                position: index,
            });
        } else {
            index += 1;
        }
    }
}

/// Read one JSON number and answer the index just past it.
/// What:
///     `pub(crate) fn parse_number(units: &[u16], cursor: usize) -> Result<usize, Failure>` reads the sign,
///     integer,
///     fraction and exponent parts and reports V8's number errors at their indexes.
///     Its sibling `parse_string` reads quoted text.
/// Why:
///     JSON numbers have three failure sentences of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseNumber(units: number[], cursor: number): number { ... }
/// ```
pub(crate) fn parse_number(
    units: &[u16],
    cursor: usize,
) -> Result<usize, Failure> {
    // What: the next code unit to inspect.
    // Why:  each number part advances it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let index = cursor;
    // ```
    let mut index: usize = cursor;
    if units[index] == 0x2D {
        index += 1;
        if index >= units.len() || !is_decimal_digit(units[index]) {
            // What: the failure variant for a minus sign with no digit after it.
            // Why:  V8 words this as no number after the minus sign.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'positional', prefix: 'No number after minus sign in JSON', position: index };
            // ```
            return Err(Failure::Positional {
                message: "No number after minus sign in JSON",
                position: index,
            });
        }
    }
    if units[index] == 0x30 {
        index += 1;
        if index < units.len() && is_decimal_digit(units[index]) {
            // What: the failure variant for a leading zero followed by another digit.
            // Why:  JSON has no numbers with leading zeros.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'positional', prefix: 'Unexpected number in JSON', position: index };
            // ```
            return Err(Failure::Positional {
                message: "Unexpected number in JSON",
                position: index,
            });
        }
    } else {
        while index < units.len() && is_decimal_digit(units[index]) {
            index += 1;
        }
    }
    if index < units.len() && units[index] == 0x2E {
        index += 1;
        if index >= units.len() || !is_decimal_digit(units[index]) {
            // What: the failure variant for a decimal point with no digit after it.
            // Why:  V8 calls the fractional number unterminated.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'positional', prefix: 'Unterminated fractional number in JSON', position: index };
            // ```
            return Err(Failure::Positional {
                message: "Unterminated fractional number in JSON",
                position: index,
            });
        }
        index += 1;
        while index < units.len() && is_decimal_digit(units[index]) {
            index += 1;
        }
    }
    if index < units.len() && (units[index] == 0x65 || units[index] == 0x45) {
        index += 1;
        if index < units.len() && (units[index] == 0x2B || units[index] == 0x2D) {
            index += 1;
        }
        if index >= units.len() || !is_decimal_digit(units[index]) {
            // What: the failure variant for an exponent with no digit after it.
            // Why:  V8 says the exponent part is missing a number.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'positional', prefix: 'Exponent part is missing a number in JSON', position: index };
            // ```
            return Err(Failure::Positional {
                message: "Exponent part is missing a number in JSON",
                position: index,
            });
        }
        index += 1;
        while index < units.len() && is_decimal_digit(units[index]) {
            index += 1;
        }
    }
    // What: the index where this number ended.
    // Why:  the caller checks the next token or trailing text from there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return index;
    // ```
    return Ok(index);
}
