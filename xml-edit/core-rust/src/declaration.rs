//! What:
//!  Scanning and checking of the optional XML declaration,
//! `<?xml version="1.0" encoding="UTF-8"?>`.
//! Why:
//!  The editor reads and writes UTF-8 `&str` text under XML 1.0,
//! so a declaration naming another version or encoding is refused with a diagnostic rather than silently mis-decoded.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function scanDeclaration(scanner: Scanner): Span;
//! ```

/// What:
/// Import the byte-range type.
/// Why:
/// The declaration scanner returns where it sat.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { XmlSpan } from './document';
/// ```
use crate::document::XmlSpan;
/// What:
/// Import the parse failure type.
/// Why:
/// Unsupported declarations are refused with a position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { XmlParseError } from './error';
/// ```
use crate::error::XmlParseError;
/// What:
/// Import the scanner cursor.
/// Why:
/// The declaration methods extend it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Scanner } from './scan';
/// ```
use crate::scan::Scanner;

/// What:
/// Add the declaration methods to the scanner.
/// Why:
/// They share its cursor and error helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Scanner { atDeclaration(): boolean; scanDeclaration(): XmlSpan }
/// ```
impl Scanner<'_> {
    /// What:
    ///  True when the unread text opens an XML declaration:
    /// `<?xml` followed by whitespace.
    /// Why:
    ///  `<?xml-stylesheet ...?>` is an ordinary processing instruction and must not be mistaken for it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// atDeclaration(): boolean;
    /// ```
    pub fn at_declaration(&self) -> bool {
        // What: Require the five characters `<?xml` at the cursor.
        // Why: `<?xml-stylesheet` and other instructions must not match.
        if !self.starts_with("<?xml") {
            return false;
        }
        // What: `match` on `peek(5)` gives the byte after `<?xml` in `Some`, or `None` at the end.
        // Why: The declaration keyword ends only at whitespace, not at `-` or another name byte.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const byte = this.source.charCodeAt(this.offset + 5);
        // return byte === 0x20 || byte === 0x09 || byte === 0x0D || byte === 0x0A;
        // ```
        return match self.peek(5) {
            Some(byte) => byte == b' ' || byte == b'\t' || byte == b'\r' || byte == b'\n',
            None => false,
        };
    }

    /// What:
    /// Read one `name="value"` pseudo-attribute and return the name and value texts.
    /// Why:
    /// Declaration parts look like attributes but follow a fixed order and plain-text values.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scanPseudoAttribute(): [string, string];
    /// ```
    fn scan_pseudo_attribute(&mut self) -> Result<(String, String), XmlParseError> {
        // What: Read the field name and propagate any scan error.
        // Why: Declaration fields follow the Name grammar.
        let name: XmlSpan = self.scan_name("a declaration field name")?;
        // What: Skip spaces, require `=`, then skip spaces again.
        // Why: XML allows whitespace around the equals sign.
        self.skip_spaces();
        if self.peek(0) != Some(b'=') {
            return Err(self.fail(self.offset, "expected = after the declaration field name"));
        }
        self.offset += 1;
        self.skip_spaces();
        // What: Take the next byte, or zero when absent, and require a quote.
        // Why: Declaration values are quoted.
        let quote_byte: u8 = self.peek(0).unwrap_or(0);
        if quote_byte != b'"' && quote_byte != b'\'' {
            return Err(self.fail(self.offset, "a declaration value must start with a quote"));
        }
        // What: Record where the value text starts after the opening quote.
        // Why: The slice below copies from there.
        let value_start: usize = self.offset + 1;
        // What: Find the matching quote; `let Some ... else` fails when none exists.
        // Why: An unterminated declaration value is malformed.
        let Some(length) = self.source[value_start..].find(char::from(quote_byte)) else {
            return Err(self.fail(
                self.offset,
                "this declaration value is never closed with its quote",
            ));
        };
        // What: `.to_string()` allocates an owned `String` copy from the borrowed slice.
        // Why: The returned pair must outlive the borrowed source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = this.source.slice(valueStart, valueStart + length);
        // ```
        let value: String = self.source[value_start..value_start + length].to_string();
        // What: Move the cursor past the value and the closing quote.
        // Why: The next field or `?>` follows.
        self.offset = value_start + length + 1;
        // What: Return the field name and value as owned strings.
        // Why: The caller checks both without borrowing the source.
        return Ok((self.source[name.start..name.end].to_string(), value));
    }

    /// What:
    ///  Scan the XML declaration at the cursor and return its span.
    /// Why:
    ///  Only `version="1.0"`,
    /// an optional UTF-8 `encoding` and an optional `standalone="yes|no"` are in scope,
    ///  in that order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scanDeclaration(): Span;
    /// ```
    pub fn scan_declaration(&mut self) -> Result<XmlSpan, XmlParseError> {
        // What: Record where the declaration starts and skip the five bytes of `<?xml`.
        // Why: The returned span starts there.
        let start: usize = self.offset;
        self.offset += 5;
        // Rank of the last field read: 0 none, 1 version, 2 encoding, 3 standalone.
        // Why: XML fixes the field order, so a rank enforces both order and no repeats.
        let mut rank: u8 = 0;
        loop {
            // What: Skip the whitespace before the next field or `?>`.
            // Why: The gap size decides whether a field is separated from the previous one.
            let gap: usize = self.skip_spaces();
            // What: `?>` ends the declaration.
            // Why: No fields remain after the closing delimiter.
            if self.starts_with("?>") {
                break;
            }
            // What: A field with no preceding whitespace is refused.
            // Why: `version="1.0"encoding=...` is malformed.
            if gap == 0 {
                return Err(self.fail(
                    self.offset,
                    "declaration fields must be separated by whitespace",
                ));
            }
            // What: Remember where this field starts for error positions.
            // Why: A refused field is reported at its start, not after it was read.
            let field_offset: usize = self.offset;
            // What: Read one field and propagate any scanner error;
            // the tuple pattern binds both owned strings from the returned pair.
            // Why: Each field has a name and a value.
            let (name, value): (String, String) = self.scan_pseudo_attribute()?;
            if name == "version" && rank == 0 {
                // What: Only version 1.0 is accepted.
                // Why: The crate implements XML 1.0 only.
                if value != "1.0" {
                    // What: `{value:?}` formats the string with quotes.
                    // Why: The message names the unsupported version.
                    let message: String =
                        format!("XML version {value:?} is unsupported: only 1.0 is in scope");
                    return Err(self.fail(field_offset, &message));
                }
                // What: Record that version was read.
                // Why: The next allowed field is encoding.
                rank = 1;
            } else if name == "encoding" && rank == 1 {
                // What: Compare the encoding ignoring ASCII case.
                // Why: `utf-8` and `UTF-8` name the same encoding.
                if !value.eq_ignore_ascii_case("utf-8") {
                    // What: Format the refused encoding name.
                    // Why: The caller needs to know which value was unsupported.
                    let message: String =
                        format!("encoding {value:?} is unsupported: the editor reads UTF-8 text");
                    return Err(self.fail(field_offset, &message));
                }
                // What: Record that encoding was read.
                // Why: Only standalone may follow.
                rank = 2;
            } else if name == "standalone" && rank < 3 && rank > 0 {
                // What: Accept only `yes` or `no`.
                // Why: XML defines standalone as one of those two values.
                if value != "yes" && value != "no" {
                    return Err(self.fail(field_offset, "standalone must be \"yes\" or \"no\""));
                }
                // What: Record that standalone was read.
                // Why: No field may follow it.
                rank = 3;
            } else {
                // What: Any other name or order is refused.
                // Why: XML declaration fields are fixed and ordered.
                let message: String =
                    format!("unexpected or out-of-order declaration field {name:?}");
                return Err(self.fail(field_offset, &message));
            }
        }
        // What: Rank zero means no field was read at all.
        // Why: Every declaration must begin with version.
        if rank == 0 {
            return Err(self.fail(start, "an XML declaration must start with version=\"1.0\""));
        }
        // What: Step past the closing `?>`.
        // Why: The cursor lands after the declaration.
        self.offset += 2;
        // What: Return the declaration span.
        // Why: The parser skips it as prolog.
        return Ok(XmlSpan {
            start,
            end: self.offset,
        });
    }
}
