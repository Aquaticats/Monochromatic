//! What:
//!  Linear JSONC token and comment scanning over a borrowed source string.
//! Why:
//!  The published parser models required by this port either lose surrogate data or use regex.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Scanner = { source: string; offset: number };
//! ```

/// What:
///  Import comment and parse-error values from the owned value model.
/// Why:
///  Scanner errors and trivia must use the same interface as parser results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { JsoncComment, JsoncCommentKind, JsoncParseError } from './value';
/// ```
use crate::error::JsoncParseError;
/// What:
///  Import the recorder that collects value and key positions as the parser advances.
/// Why:
///  The scanner is the one value every parser step already receives,
/// so it carries the recorder
///  and the parser's function signatures stay unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SpanRecorder } from './span';
/// ```
use crate::span::SpanRecorder;
/// What:
/// The two kinds of spelling that a scanned token becomes.
/// Why:
/// The scanner checks a token and keeps it as it was written.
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
///      Import the comment types the scanner returns for trivia.
/// Why:
///       Comments are data in this crate,
///  so scanning produces the same types the document stores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { JsoncComment, JsoncCommentKind } from './value';
/// ```
use crate::value::{
    JsoncComment,
    JsoncCommentKind,
};

/// What:
///  Borrow a source string and track its next UTF-8 byte offset.
/// Why:
///  The scanner never copies whole input merely to navigate it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Scanner = { source: string; offset: number };
/// ```
pub struct Scanner<'a> {
    /// What:
    ///  Borrowed UTF-8 source,
    ///  unlike an owned `String` that would copy it.
    /// Why:
    ///  Parsed nodes retain only their required raw scalar slices.
    pub source: &'a str,
    /// What:
    ///  The next source byte,
    ///  not a UTF-16 index.
    /// Why:
    ///  Errors and raw slices point directly at Rust UTF-8 input.
    pub offset: usize,
    /// What:
    ///  Collector of value and key positions;
    ///  disabled for a plain parse.
    /// Why:
    ///  The parser reports each event to it and never reads it back until the parse ends.
    pub spans: SpanRecorder<'a>,
}

/// What:
///  Same-line comments and whether the one separating comma was consumed.
/// Why:
///  A value's trailing comment attaches to that value,
///  not the next entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Trailing = { comments: JsoncComment[]; comma: boolean };
/// ```
pub struct Trailing {
    /// Comments seen on the current line.
    pub comments: Vec<JsoncComment>,
    /// Whether one comma was consumed.
    pub comma: bool,
}

/// What:
///  Convert an ASCII hexadecimal digit to its nibble value.
/// Why:
///  `\u` escapes represent UTF-16 code units,
///  including lone surrogates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hexDigit(byte: number): number | undefined;
/// ```
fn hex_digit(byte: u8) -> Option<u16> {
    if byte.is_ascii_digit() {
        // What: `Some` is the present variant of `Option`.
        // Why: The digit is known valid and contributes a nibble to the code unit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return byte - 48;
        // ```
        return Some(u16::from(byte - b'0'));
    }
    let lower = byte.to_ascii_lowercase();
    if (b'a'..=b'f').contains(&lower) {
        return Some(u16::from(lower - b'a') + 10);
    }
    // What: `None` means the source byte cannot be a hex digit.
    // Why: The string scanner must reject malformed `\u` text before emission.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
/// How many bytes a string is looked at in one step:
/// as many as fit into one `u64`,
/// a whole number of 64 bits.
/// Its sibling `u128` would hold twice as many and is worked on in two halves.
/// Why:
/// One number can then be compared instead of eight bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STEP = 8;
/// ```
const STEP: usize = size_of::<u64>();

/// What:
/// Repeats a byte in every place of a 64-bit number.
/// Why:
/// All eight bytes of a step are compared with it at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const everywhere = (byte: number): bigint => BigInt(byte) * 0x0101010101010101n;
/// ```
const fn everywhere(byte: u8) -> u64 {
    return u64::from_ne_bytes([byte; STEP]);
}

/// What:
/// Marks the bytes of a step that end a run of plain characters in a string:
/// the closing quote,
/// a backslash or a control character.
/// The highest bit of such a byte is set in the answer.
/// Why:
/// Taking 1 from every byte borrows from the highest bit only where the byte was 0,
/// and taking 0x20 does so where it was a control character.
/// A borrow can also mark bytes behind the first one by mistake,
/// so only the first mark counts.
/// A byte of 0x80 or more belongs to a character beyond ASCII;
/// `!bytes` keeps it from being marked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function marks(bytes: bigint): bigint;
/// ```
fn marks(bytes: u64) -> u64 {
    let no_quote: u64 = bytes ^ everywhere(b'"');
    let no_backslash: u64 = bytes ^ everywhere(b'\\');
    let quotes: u64 = no_quote.wrapping_sub(everywhere(1)) & !no_quote;
    let backslashes: u64 = no_backslash.wrapping_sub(everywhere(1)) & !no_backslash;
    let controls: u64 = bytes.wrapping_sub(everywhere(0x20)) & !bytes;
    return (quotes | backslashes | controls) & everywhere(0x80);
}

/// What:
/// Counts the bytes in front of the first one that ends a run of plain characters.
/// `first_chunk` gives the next eight bytes,
/// or `None` when fewer are left.
/// Why:
/// Most of a document is strings,
/// and most of a string is such a run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lengthOfPlainRun = (bytes: Uint8Array): number => bytes.findIndex(endsARun);
/// ```
fn length_of_plain_run(bytes: &[u8]) -> usize {
    let mut length: usize = 0;
    while let Some(step) = bytes[length..].first_chunk::<STEP>() {
        // The first byte is the lowest one in the number,
        // so the lowest mark belongs to the first byte that ends the run.
        let found: u64 = marks(u64::from_le_bytes(*step));
        if found != 0 {
            return length + found.trailing_zeros() as usize / 8;
        }
        length += STEP;
    }
    while bytes
        .get(length)
        .is_some_and(|byte| return *byte != b'"' && *byte != b'\\' && *byte >= 0x20)
    {
        length += 1;
    }
    return length;
}

/// What:
///      The scanner's token,
///  trivia and error operations.
/// Why:
///       One cursor type owns source navigation,
///  so the parser never indexes the document itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Scanner { byte(): number | undefined; consume(expected: number): boolean; string(): [number[], string] }
/// ```
impl<'a> Scanner<'a> {
    /// What:
    ///  Create a source-borrowing scanner positioned at the start.
    /// Why:
    ///  The parser owns its scanner and never mutates caller-owned input.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function scanner(source: string): Scanner { return { source, offset: 0 }; }
    /// ```
    pub fn new(source: &'a str) -> Self {
        return Self {
            source,
            offset: 0,
            spans: SpanRecorder::new(source, false),
        };
    }

    /// What:
    ///  Create a scanner whose recorder keeps the position of every value and key it passes.
    /// Why:
    ///  Callers that report `line:col` need positions;
    ///  everyone else uses [`Scanner::new`] and pays nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function scannerWithSpans(source: string): Scanner { return { source, offset: 0, spans: new SpanRecorder(source, true) }; }
    /// ```
    pub fn with_spans(source: &'a str) -> Self {
        return Self {
            source,
            offset: 0,
            spans: SpanRecorder::new(source, true),
        };
    }

    /// What:
    ///  Read the current byte without changing the scanner offset.
    /// Why:
    ///  Parser branches can select syntax before committing input consumption.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function byte(state: Scanner): number | undefined { return source.charCodeAt(offset); }
    /// ```
    pub fn byte(&self) -> Option<u8> {
        // What: `get` yields an `Option<&u8>` borrowed from UTF-8 bytes; `copied` returns an owned byte.
        // Why: Out-of-range reads stay explicit absence rather than an invalid slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return sourceBytes[offset];
        // ```
        return self.source.as_bytes().get(self.offset).copied();
    }

    /// What:
    ///  Consume one expected ASCII byte when it is present.
    /// Why:
    ///  Container delimiters and punctuation move the cursor exactly once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function consume(expected: number): boolean;
    /// ```
    pub fn consume(
        &mut self,
        expected: u8,
    ) -> bool {
        if self.byte() != Some(expected) {
            return false;
        }
        self.offset += 1;
        return true;
    }

    /// What:
    ///  Build a parse error at the current UTF-8 byte offset.
    /// Why:
    ///  Callers receive a source position and neutral operation message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function error(message: string): JsoncParseError { return { offset, message }; }
    /// ```
    pub fn error(
        &self,
        message: &str,
    ) -> JsoncParseError {
        return JsoncParseError {
            offset: self.offset,
            message: message.to_string(),
        };
    }

    /// What:
    ///  Consume one C-style line or block comment,
    ///  without its delimiters.
    /// Why:
    ///  The parser attaches the body to a key or value instead of dropping it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function scanComment(): JsoncComment;
    /// ```
    fn comment(&mut self) -> Result<JsoncComment, JsoncParseError> {
        let start = self.offset + 2;
        if self.source.as_bytes().get(self.offset + 1) == Some(&b'/') {
            self.offset = start;
            // JSONC line comments stop before either CR or LF, so CRLF is not part of the body.
            while self.byte().is_some() && self.byte() != Some(b'\n') && self.byte() != Some(b'\r')
            {
                self.offset += 1;
            }
            // What: `Ok` wraps the parsed comment as a successful result.
            // Why: The content remains untrimmed for deterministic round trips.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'inline', text: source.slice(start, offset) };
            // ```
            return Ok(JsoncComment {
                kind: JsoncCommentKind::Line,
                text: self.source[start..self.offset].to_string(),
            });
        }
        if self.source.as_bytes().get(self.offset + 1) == Some(&b'*') {
            self.offset = start;
            while self.offset + 1 < self.source.len() {
                if self.byte() == Some(b'*')
                    && self.source.as_bytes().get(self.offset + 1) == Some(&b'/')
                {
                    let text = self.source[start..self.offset].to_string();
                    self.offset += 2;
                    return Ok(JsoncComment {
                        kind: JsoncCommentKind::Block,
                        text,
                    });
                }
                self.offset += 1;
            }
            return Err(self.error("unterminated block comment"));
        }
        return Err(self.error("expected JSONC comment"));
    }

    /// What:
    ///  Skip JSON whitespace and gather comments before the next token.
    /// Why:
    ///  Leading comments must be assigned to the following key or value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function trivia(): JsoncComment[];
    /// ```
    pub fn trivia(&mut self) -> Result<Vec<JsoncComment>, JsoncParseError> {
        // What: `Vec<JsoncComment>` is an owned growable list, unlike borrowed `&[JsoncComment]` or fixed arrays.
        // Why: The parser will merge this ordered list into one attached comment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const comments: JsoncComment[] = [];
        // ```
        let mut comments: Vec<JsoncComment> = Vec::new();
        loop {
            if self.byte() == Some(b' ')
                || self.byte() == Some(b'\t')
                || self.byte() == Some(b'\r')
                || self.byte() == Some(b'\n')
            {
                self.offset += 1;
            } else if self.byte() == Some(b'/')
                && (self.source.as_bytes().get(self.offset + 1) == Some(&b'/')
                    || self.source.as_bytes().get(self.offset + 1) == Some(&b'*'))
            {
                // What: `?` returns a scanner error immediately or unwraps its successful comment.
                // Why: Unterminated comments cannot silently disappear during parsing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // comments.push(scanComment());
                // ```
                comments.push(self.comment()?);
            } else {
                break;
            }
        }
        return Ok(comments);
    }

    /// What:
    ///  Gather at most one comma and following comments on a value's line.
    /// Why:
    ///  Inline comments belong to the value just parsed even after its comma.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function captureTrailing(): { comments: JsoncComment[]; comma: boolean };
    /// ```
    pub fn capture_trailing(&mut self) -> Result<Trailing, JsoncParseError> {
        let mut comments = Vec::new();
        let mut comma = false;
        loop {
            if self.byte() == Some(b' ') || self.byte() == Some(b'\t') || self.byte() == Some(b'\r')
            {
                self.offset += 1;
            } else if self.byte() == Some(b',') && !comma {
                comma = true;
                self.offset += 1;
            } else if self.byte() == Some(b'/')
                && (self.source.as_bytes().get(self.offset + 1) == Some(&b'/')
                    || self.source.as_bytes().get(self.offset + 1) == Some(&b'*'))
            {
                comments.push(self.comment()?);
            } else {
                break;
            }
        }
        return Ok(Trailing {
            comments,
            comma,
        });
    }

    /// What:
    ///  Consume exactly four hexadecimal digits after a JSON `\u` marker.
    /// Why:
    ///  Every code unit remains valid even when it represents a lone surrogate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function codeUnit(): number { /* four hex digits */ }
    /// ```
    fn code_unit(&mut self) -> Result<u16, JsoncParseError> {
        let mut value: u16 = 0;
        for _ in 0..4 {
            // What: `let Some` extracts a present source byte; absence returns a parse error.
            // Why: A short escape must not silently become a different code unit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const byte = sourceBytes[offset]; if (byte === undefined) throw Error('short escape');
            // ```
            let Some(byte) = self.byte() else {
                return Err(self.error("incomplete Unicode escape"));
            };
            let Some(digit) = hex_digit(byte) else {
                return Err(self.error("invalid Unicode escape digit"));
            };
            value = value * 16 + digit;
            self.offset += 1;
        }
        return Ok(value);
    }

    /// What:
    ///  Scan one JSON text and keep its spelling.
    /// Why:
    ///  The escapes are checked here,
    ///  and nobody has to decode a text that nobody reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function scanString(): JsoncText;
    /// ```
    pub fn string(&mut self) -> Result<JsoncText, JsoncParseError> {
        return self.quoted(None).map(JsoncText::from_checked);
    }

    /// What:
    ///  Walk over one quoted token and give its spelling.
    ///  With a list in `units` the decoded code units are added to it.
    ///  `Option<&mut Vec<u16>>` is a list that is lent and may be changed,
    ///  or none.
    /// Why:
    ///  Checking a text and decoding it follow the same rules,
    ///  so the rules stand in one place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function quoted(units?: number[]): string;
    /// ```
    pub fn quoted(
        &mut self,
        mut units: Option<&mut Vec<u16>>,
    ) -> Result<&'a str, JsoncParseError> {
        let start = self.offset;
        if !self.consume(b'"') {
            return Err(self.error("expected double-quoted JSON string"));
        }
        loop {
            // Most of a string has nothing special in it,
            // so a whole run is taken at once.
            let run = self.offset;
            self.offset += length_of_plain_run(&self.source.as_bytes()[run..]);
            if let Some(list) = &mut units {
                let plain = &self.source[run..self.offset];
                if plain.is_ascii() {
                    // An ASCII character is the same number in UTF-8 and UTF-16.
                    list.extend(plain.bytes().map(u16::from));
                } else {
                    list.extend(plain.encode_utf16());
                }
            }
            let Some(byte) = self.byte() else {
                return Err(self.error("unterminated JSON string"));
            };
            if byte == b'"' {
                self.offset += 1;
                return Ok(&self.source[start..self.offset]);
            }
            if byte == b'\\' {
                self.offset += 1;
                let Some(escape) = self.byte() else {
                    return Err(self.error("unterminated JSON escape"));
                };
                self.offset += 1;
                if escape == b'u' {
                    let unit = self.code_unit()?;
                    if let Some(list) = &mut units {
                        list.push(unit);
                    }
                    continue;
                }
                let simple_escape = if escape == b'"' {
                    Some(u16::from(b'"'))
                } else if escape == b'\\' {
                    Some(u16::from(b'\\'))
                } else if escape == b'/' {
                    Some(u16::from(b'/'))
                } else if escape == b'b' {
                    Some(8)
                } else if escape == b'f' {
                    Some(12)
                } else if escape == b'n' {
                    Some(10)
                } else if escape == b'r' {
                    Some(13)
                } else if escape == b't' {
                    Some(9)
                } else {
                    None
                };
                let Some(decoded) = simple_escape else {
                    return Err(self.error("invalid JSON string escape"));
                };
                if let Some(list) = &mut units {
                    list.push(decoded);
                }
                continue;
            }
            // Everything that stands for itself is in the run,
            // so only a control character is left.
            return Err(self.error("unescaped JSON control character"));
        }
    }

    /// What:
    ///  Scan one JSON number and keep its spelling.
    /// Why:
    ///  Large integers and exponents must not pass through `f64`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function scanNumber(): JsoncNumber;
    /// ```
    pub fn number(&mut self) -> Result<JsoncNumber, JsoncParseError> {
        let start = self.offset;
        while let Some(byte) = self.byte() {
            if byte.is_ascii_digit()
                || byte == b'-'
                || byte == b'+'
                || byte == b'.'
                || byte == b'e'
                || byte == b'E'
            {
                self.offset += 1;
            } else {
                break;
            }
        }
        // What: `map_err` replaces a failure and leaves a success alone.
        // Why: The message of the number names the broken part,
        //      and the place in the document is known only here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { return JsoncNumber.fromToken(token); } catch (error) { throw at(start, error); }
        // ```
        return JsoncNumber::from_token(&self.source[start..self.offset]).map_err(|error| {
            return JsoncParseError {
                offset: start,
                message: error.to_string(),
            };
        });
    }
}
