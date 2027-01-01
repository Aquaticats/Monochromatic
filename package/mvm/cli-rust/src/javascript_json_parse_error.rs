//! What:
//!     Walks JSON text and reproduces the exact message Node's `JSON.parse` throws when it is not JSON.
//! Why:
//!     `mvm --backend podman list` prints `JSON.parse`'s failure sentence when Podman's answer is not JSON;
//!     the Rust program keeps those bytes without starting Node.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function jsonParseError(message: string): string
//! ```

/// Import the failure shape shared with the JSON reader.
/// What:
///     `Failure` is how the scanner reports a syntax error.
///     Its sibling is `failure_message`,
/// which turns it into Node's sentence.
/// Why:
///     The grammar loop returns these failures to the message builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Failure } from './javascript-json-parse-failure.ts';
/// ```
use crate::javascript_json_parse_failure::Failure;

/// Import the message builder,
/// whitespace skipper and decimal digit check.
/// What:
///     `failure_message` renders one failure and `skip_whitespace` advances past JSON spaces;
///     `is_decimal_digit` checks a number's digits.
///     Their sibling is the token reader that uses the same helpers.
/// Why:
///     The grammar loop and finish check read the next token through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { failureMessage, isDecimalDigit, skipWhitespace } from './javascript-json-parse-failure.ts';
/// ```
use crate::javascript_json_parse_failure::{
    failure_message,
    is_decimal_digit,
    skip_whitespace,
};

/// Import the string and number readers.
/// What:
///     `parse_string` and `parse_number` read the two tokens that have errors inside them.
///     Their sibling is the grammar loop that starts them.
/// Why:
///     A value branch calls one of them at the cursor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseNumber, parseString } from './javascript-json-token-reading.ts';
/// ```
use crate::javascript_json_token_reading::{
    parse_number,
    parse_string,
};

/// What one JSON grammar state means while the scanner walks the text without recursion.
/// What:
///     Each variant names what the next non-whitespace character must begin:
///     `Value` a value,
///     `ObjectStart` the first key or `}`,
///     `ObjectKey` a key after a comma,
///     `ObjectColon` a colon,
///     `ObjectAfterValue` a comma or `}`,
///     `ArrayStart` the first value or `]`,
///     `ArrayValue` a value after a comma,
///     `ArrayAfterValue` a comma or `]`.
///     Their sibling is a recursive parser whose stack V8 also keeps in memory.
/// Why:
///     The grammar nests objects and arrays;
/// one loop with these states reads any depth with one small stack.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type State = 'value' | 'objectStart' | 'objectKey' | 'objectColon' | 'objectAfterValue' | 'arrayStart' | 'arrayValue' | 'arrayAfterValue';
/// ```
#[derive(Clone, Copy)]
enum State {
    /// A value must follow.
    Value,
    /// The first property name or `}` must follow.
    ObjectStart,
    /// A quoted property name must follow a comma.
    ObjectKey,
    /// A colon must follow a property name.
    ObjectColon,
    /// A comma or `}` must follow a property value.
    ObjectAfterValue,
    /// The first array element or `]` must follow.
    ArrayStart,
    /// An array element must follow a comma.
    ArrayValue,
    /// A comma or `]` must follow an array element.
    ArrayAfterValue,
}

/// What one open container is,
/// so its parent learns which state follows a closed value.
/// What:
///     `Object` is an open `{` and `Array` is an open `[`.
///     Its sibling is the whole state,
/// which this stack never stores.
/// Why:
///     A closed value continues either its parent container or the top-level trailing check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenContainer = 'object' | 'array';
/// ```
#[derive(Clone, Copy)]
enum OpenContainer {
    /// An object whose property list is being read.
    Object,
    /// An array whose element list is being read.
    Array,
}

/// Continue after one complete value,
/// answering the next state or the final trailing-text failure.
/// What:
///     `fn finish_value(stack: &[OpenContainer], units: &[u16], cursor: usize)` skips whitespace,
///     checks trailing text at the top level and otherwise picks the comma or closing-bracket state of the parent.
///     Its sibling is the scanner loop,
/// which calls it after every scalar and every closed container.
/// Why:
///     Both scalars and containers end a value,
/// and every end must follow the same rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishValue(stack, units, cursor): State | string | null { ... }
/// ```
fn finish_value(
    stack: &[OpenContainer],
    units: &[u16],
    cursor: usize,
) -> Result<Option<State>, Failure> {
    // What: the next index that is not whitespace.
    // Why:  the parent or the top-level check reads the next token from here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const after = skipWhitespace(units, cursor);
    // ```
    let after: usize = skip_whitespace(units, cursor);
    let Some(parent) = stack.last() else {
        if after < units.len() {
            // What: the failure variant for characters after the whole JSON value.
            // Why:  V8 names the first such character with its line and column.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'positional', prefix: 'Unexpected non-whitespace character after JSON', position: after };
            // ```
            return Err(Failure::Positional {
                message: "Unexpected non-whitespace character after JSON",
                position: after,
            });
        }
        // What: `Ok(None)` reports valid JSON that ended cleanly.
        // Why:  the caller's loop returns no error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return null;
        // ```
        return Ok(None);
    };
    // What: the state that continues the parent after its child value.
    // Why:  an object checks for comma or brace and an array for comma or bracket.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return parent === 'object' ? 'objectAfterValue' : 'arrayAfterValue';
    // ```
    return Ok(Some(match parent {
        OpenContainer::Object => State::ObjectAfterValue,
        OpenContainer::Array => State::ArrayAfterValue,
    }));
}

/// Produce the message Node's `JSON.parse` throws for text that is not JSON,
/// or nothing when the text is valid JSON.
/// What:
///     `pub(crate) fn javascript_json_parse_error(text: &str) -> Option<String>` walks the text as UTF-16 code units
///     with one explicit stack and returns V8's exact message for the first syntax error.
///     Its sibling `serde_json::from_str` parses the valid text into a value.
/// Why:
///     The podman listing prints Node's own error sentence for a Podman answer that is not JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function jsonParseError(text: string): string | undefined { try { JSON.parse(text); return undefined; } catch (error) { return error.message; } }
/// ```
pub(crate) fn javascript_json_parse_error(text: &str) -> Option<String> {
    // What: the three JavaScript words V8 names alone without an unexpected-token sentence.
    // Why:  Node prints `"undefined" is not valid JSON` and the same for NaN and Infinity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (text === 'undefined' || text === 'NaN' || text === 'Infinity') return `"${text}" is not valid JSON`;
    // ```
    if text == "undefined" || text == "NaN" || text == "Infinity" {
        return Some(format!("\"{text}\" is not valid JSON"));
    }
    // What: every code unit of the text, the way JavaScript indexes strings.
    // Why:  V8's positions, columns and snippets count UTF-16 code units.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const units = Array.from(text, (c) => c.charCodeAt(0)); // simplified two-unit characters
    // ```
    let units: Vec<u16> = text.encode_utf16().collect();
    // What: the index of the next code unit to read.
    // Why:  the scanner advances it and reports failures at it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cursor = 0;
    // ```
    let mut cursor: usize = 0;
    // What: the open containers from outermost to innermost.
    // Why:  closing one returns to its parent or finishes the top level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stack: OpenContainer[] = [];
    // ```
    let mut stack: Vec<OpenContainer> = Vec::new();
    // What: what the next token must begin.
    // Why:  the grammar starts by reading one value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let state = 'value';
    // ```
    let mut state: State = State::Value;
    loop {
        match state {
            State::Value => {
                cursor = skip_whitespace(units.as_slice(), cursor);
                if cursor >= units.len() {
                    // What: `Some(...)` wraps the ready message for input that ends before a value.
                    // Why:  the scanner's caller prints it.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return 'Unexpected end of JSON input';
                    // ```
                    return Some(failure_message(units.as_slice(), Failure::End));
                }
                // What: the code unit that starts the value.
                // Why:  its branch picks a string, container, literal or number.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const unit = units[cursor];
                // ```
                let unit: u16 = units[cursor];
                let parsed: Result<bool, Failure> = if unit == 0x22 {
                    match parse_string(units.as_slice(), cursor) {
                        Ok(next) => {
                            cursor = next;
                            Ok(true)
                        }
                        Err(failure) => Err(failure),
                    }
                } else if unit == 0x7B {
                    cursor += 1;
                    stack.push(OpenContainer::Object);
                    state = State::ObjectStart;
                    Ok(false)
                } else if unit == 0x5B {
                    cursor += 1;
                    stack.push(OpenContainer::Array);
                    state = State::ArrayStart;
                    Ok(false)
                } else if unit == 0x74 || unit == 0x66 || unit == 0x6E {
                    // What: the literal word this starting letter must spell.
                    // Why:  true, false and null are read character by character.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const word = unit === 0x74 ? 'true' : unit === 0x66 ? 'false' : 'null';
                    // ```
                    let word: &str = if unit == 0x74 {
                        "true"
                    } else if unit == 0x66 {
                        "false"
                    } else {
                        "null"
                    };
                    let bytes: Vec<u16> = word.encode_utf16().collect();
                    // What: whether the whole literal matched.
                    // Why:  a mismatch or end stops the scan with the right failure.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // let ok = true;
                    // ```
                    let mut ok: bool = true;
                    let mut failure: Failure = Failure::End;
                    let mut offset: usize = 0;
                    while offset < bytes.len() {
                        let at: usize = cursor + offset;
                        if at >= units.len() {
                            failure = Failure::End;
                            ok = false;
                            break;
                        }
                        if units[at] != bytes[offset] {
                            // What: V8 names a quote or a number-shaped character with its own sentence,
                            // and every other wrong character as an unexpected token.
                            // Why:  the tokenizer classifies the character it found while a literal was due.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const actual = units[at];
                            // failure = actual === 0x22 ? { kind: 'positional', prefix: 'Unexpected string in JSON', position: at } : (isDecimalDigit(actual) || actual === 0x2d ? { kind: 'positional', prefix: 'Unexpected number in JSON', position: at } : { kind: 'token', position: at });
                            // ```
                            let actual: u16 = units[at];
                            failure = if actual == 0x22 {
                                Failure::Positional {
                                    message: "Unexpected string in JSON",
                                    position: at,
                                }
                            } else if actual == 0x2D || is_decimal_digit(actual) {
                                Failure::Positional {
                                    message: "Unexpected number in JSON",
                                    position: at,
                                }
                            } else {
                                Failure::Token {
                                    position: at,
                                }
                            };
                            ok = false;
                            break;
                        }
                        offset += 1;
                    }
                    if ok {
                        cursor += bytes.len();
                        Ok(true)
                    } else {
                        Err(failure)
                    }
                } else if unit == 0x2D || is_decimal_digit(unit) {
                    match parse_number(units.as_slice(), cursor) {
                        Ok(next) => {
                            cursor = next;
                            Ok(true)
                        }
                        Err(failure) => Err(failure),
                    }
                } else {
                    Err(Failure::Token {
                        position: cursor,
                    })
                };
                match parsed {
                    Ok(true) => match finish_value(stack.as_slice(), units.as_slice(), cursor) {
                        Ok(Some(next)) => state = next,
                        Ok(None) => return None,
                        Err(failure) => {
                            return Some(failure_message(units.as_slice(), failure));
                        }
                    },
                    Ok(false) => {}
                    Err(failure) => {
                        return Some(failure_message(units.as_slice(), failure));
                    }
                }
            }
            State::ObjectStart => {
                cursor = skip_whitespace(units.as_slice(), cursor);
                if cursor < units.len() && units[cursor] == 0x7D {
                    cursor += 1;
                    stack.pop();
                    match finish_value(stack.as_slice(), units.as_slice(), cursor) {
                        Ok(Some(next)) => state = next,
                        Ok(None) => return None,
                        Err(failure) => {
                            return Some(failure_message(units.as_slice(), failure));
                        }
                    }
                } else if cursor < units.len() && units[cursor] == 0x22 {
                    match parse_string(units.as_slice(), cursor) {
                        Ok(next) => {
                            cursor = next;
                            state = State::ObjectColon;
                        }
                        Err(failure) => {
                            return Some(failure_message(units.as_slice(), failure));
                        }
                    }
                } else {
                    // What: the failure variant for a first object member that is not a quoted key or `}`.
                    // Why:  V8 reports the expected property name at this index.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return failureMessage(units, { kind: 'positional', prefix: "Expected property name or '}' in JSON", position: cursor });
                    // ```
                    let failure = Failure::Positional {
                        message: "Expected property name or '}' in JSON",
                        position: cursor,
                    };
                    return Some(failure_message(units.as_slice(), failure));
                }
            }
            State::ObjectKey => {
                cursor = skip_whitespace(units.as_slice(), cursor);
                if cursor < units.len() && units[cursor] == 0x22 {
                    match parse_string(units.as_slice(), cursor) {
                        Ok(next) => {
                            cursor = next;
                            state = State::ObjectColon;
                        }
                        Err(failure) => {
                            return Some(failure_message(units.as_slice(), failure));
                        }
                    }
                } else {
                    // What: the failure variant for a member after a comma that does not begin with a quote.
                    // Why:  V8 demands a double-quoted property name after a comma.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return failureMessage(units, { kind: 'positional', prefix: 'Expected double-quoted property name in JSON', position: cursor });
                    // ```
                    let failure = Failure::Positional {
                        message: "Expected double-quoted property name in JSON",
                        position: cursor,
                    };
                    return Some(failure_message(units.as_slice(), failure));
                }
            }
            State::ObjectColon => {
                cursor = skip_whitespace(units.as_slice(), cursor);
                if cursor < units.len() && units[cursor] == 0x3A {
                    cursor += 1;
                    state = State::Value;
                } else {
                    // What: the failure variant for a property name with no colon after it.
                    // Why:  V8 reports the expected colon at the first other character or the end.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return failureMessage(units, { kind: 'positional', prefix: "Expected ':' after property name in JSON", position: cursor });
                    // ```
                    let failure = Failure::Positional {
                        message: "Expected ':' after property name in JSON",
                        position: cursor,
                    };
                    return Some(failure_message(units.as_slice(), failure));
                }
            }
            State::ObjectAfterValue => {
                cursor = skip_whitespace(units.as_slice(), cursor);
                if cursor < units.len() && units[cursor] == 0x2C {
                    cursor += 1;
                    state = State::ObjectKey;
                } else if cursor < units.len() && units[cursor] == 0x7D {
                    cursor += 1;
                    stack.pop();
                    match finish_value(stack.as_slice(), units.as_slice(), cursor) {
                        Ok(Some(next)) => state = next,
                        Ok(None) => return None,
                        Err(failure) => {
                            return Some(failure_message(units.as_slice(), failure));
                        }
                    }
                } else {
                    // What: the failure variant for a property value followed by neither comma nor `}`.
                    // Why:  V8 reports the missing separator at this index or the end.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return failureMessage(units, { kind: 'positional', prefix: "Expected ',' or '}' after property value in JSON", position: cursor });
                    // ```
                    let failure = Failure::Positional {
                        message: "Expected ',' or '}' after property value in JSON",
                        position: cursor,
                    };
                    return Some(failure_message(units.as_slice(), failure));
                }
            }
            State::ArrayStart => {
                cursor = skip_whitespace(units.as_slice(), cursor);
                if cursor >= units.len() {
                    return Some(failure_message(units.as_slice(), Failure::End));
                }
                if units[cursor] == 0x5D {
                    cursor += 1;
                    stack.pop();
                    match finish_value(stack.as_slice(), units.as_slice(), cursor) {
                        Ok(Some(next)) => state = next,
                        Ok(None) => return None,
                        Err(failure) => {
                            return Some(failure_message(units.as_slice(), failure));
                        }
                    }
                } else {
                    state = State::Value;
                }
            }
            State::ArrayValue => {
                state = State::Value;
            }
            State::ArrayAfterValue => {
                cursor = skip_whitespace(units.as_slice(), cursor);
                if cursor < units.len() && units[cursor] == 0x2C {
                    cursor += 1;
                    state = State::ArrayValue;
                } else if cursor < units.len() && units[cursor] == 0x5D {
                    cursor += 1;
                    stack.pop();
                    match finish_value(stack.as_slice(), units.as_slice(), cursor) {
                        Ok(Some(next)) => state = next,
                        Ok(None) => return None,
                        Err(failure) => {
                            return Some(failure_message(units.as_slice(), failure));
                        }
                    }
                } else {
                    // What: the failure variant for an array element followed by neither comma nor `]`.
                    // Why:  V8 reports the missing separator at this index or the end.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return failureMessage(units, { kind: 'positional', prefix: "Expected ',' or ']' after array element in JSON", position: cursor });
                    // ```
                    let failure = Failure::Positional {
                        message: "Expected ',' or ']' after array element in JSON",
                        position: cursor,
                    };
                    return Some(failure_message(units.as_slice(), failure));
                }
            }
        }
    }
}
