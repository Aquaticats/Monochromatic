//! What:
//!  Linear scanning of the small XML constructs the parser drives:
//! names,
//! comments,
//! processing instructions,
//!  CDATA sections and start tags with their attributes.
//! Why:
//!  Each construct is scanned once from its opening delimiter to its closing delimiter with `str::find`,
//! so malformed input costs one pass and produces a positioned error instead of backtracking.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Scanner { constructor(public source: string, public offset = 0) {} scanName(): Span; scanComment(): Span }
//! ```

/// What:
/// Import the standard hash set (like a TS `Set<string>`).
/// Why:
/// Duplicate attribute names are caught in one pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const seen = new Set<string>();
/// ```
use std::collections::HashSet;

/// What:
/// Import the character classes.
/// Why:
/// Names,
/// whitespace and legal characters follow the XML grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isNameChar, isNameStartChar, isXmlChar, isXmlSpace } from './chars';
/// ```
use crate::chars::{
    is_name_char,
    is_name_start_char,
    is_xml_char,
    is_xml_space,
};
/// What:
/// Import the attribute decoder.
/// Why:
/// Values are validated and decoded as they are scanned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decodeAttributeValue } from './coding';
/// ```
use crate::coding::decode_attribute_value;
/// What:
/// Import the span and attribute record types.
/// Why:
/// The scanner reports where each construct sits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttributeData, XmlSpan } from './document';
/// ```
use crate::document::{
    AttributeData,
    XmlSpan,
};
/// What:
/// Import the parse failure type.
/// Why:
/// Every rejection is positioned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { XmlParseError } from './error';
/// ```
use crate::error::XmlParseError;

/// What:
///  A start tag the scanner has fully read.
/// Why:
///  The parser needs the name,
/// the attributes and whether the tag closes itself to decide whether to open a scope.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartTag = { name: Span; attributes: AttributeData[]; selfClosing: boolean; end: number };
/// ```
pub(crate) struct StartTag {
    /// Span of the element name.
    pub name: XmlSpan,
    /// Attributes in source order.
    pub attributes: Vec<AttributeData>,
    /// True for `<a />`.
    pub self_closing: bool,
    /// Offset one past the closing `>`.
    pub end: usize,
}

/// What:
///  A cursor over borrowed source text.
/// Why:
///  The scanner never copies the source;
/// it only moves an offset and slices what the parser keeps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Scanner { source: string; offset: number }
/// ```
pub(crate) struct Scanner<'a> {
    /// Borrowed UTF-8 source (`&str`,
    /// not an owned `String`,
    /// so nothing is copied).
    pub source: &'a str,
    /// Offset of the next unread byte.
    pub offset: usize,
}

/// What:
/// Add the scanning methods to the cursor.
/// Why:
/// Each construct is read by one method from its opener.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Scanner { scanName(): Span; scanComment(): Span; scanStartTag(): StartTag }
/// ```
impl<'a> Scanner<'a> {
    /// What:
    /// Build a positioned rejection at `offset`.
    /// Why:
    /// One call site shape for every scanner error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fail(offset: number, message: string): XmlParseError;
    /// ```
    pub fn fail(
        &self,
        offset: usize,
        message: &str,
    ) -> XmlParseError {
        // What: Build the positioned error from the whole source and the offset.
        // Why: The constructor turns the byte offset into a one-based line and column.
        return XmlParseError::at(self.source, offset, message);
    }

    /// What:
    /// Report whether the unread text starts with `prefix`.
    /// Why:
    /// Constructs are told apart by their opener.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startsWith(prefix: string): boolean { return this.source.startsWith(prefix, this.offset); }
    /// ```
    pub fn starts_with(
        &self,
        prefix: &str,
    ) -> bool {
        // What: `self.source[self.offset..]` slices the unread tail (a range index from the cursor to the end).
        // Why: Constructs are told apart by checking only what is still unread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.source.slice(this.offset).startsWith(prefix);
        // ```
        return self.source[self.offset..].starts_with(prefix);
    }

    /// What:
    /// Return the byte at the cursor plus `ahead`,
    /// or `None` past the end.
    /// Why:
    /// Lookahead without slicing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// peek(ahead = 0): number | undefined;
    /// ```
    pub fn peek(
        &self,
        ahead: usize,
    ) -> Option<u8> {
        // What: `.get(...)` returns `Option<&u8>` (a borrowed reference), and `.copied()` turns it into
        // `Option<u8>` (the number itself); `as_bytes()` views the text as bytes.
        // Why: Lookahead needs a number, not a borrow into the source, and past the end is `None`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = new TextEncoder().encode(this.source); return bytes[this.offset + ahead];
        // ```
        return self.source.as_bytes().get(self.offset + ahead).copied();
    }

    /// What:
    /// Advance past XML whitespace and return how many bytes were skipped.
    /// Why:
    /// Tags allow whitespace between parts,
    /// and some places require at least one byte of it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// skipSpaces(): number;
    /// ```
    pub fn skip_spaces(&mut self) -> usize {
        // What: Remember the starting offset so the method can report how many bytes it moved.
        // Why: Callers need to know whether at least one whitespace byte separated two parts.
        let start: usize = self.offset;
        // What: `while let Some(byte) = self.peek(0)` loops while a byte exists at the cursor.
        // Why: A missing byte (end of input) ends the loop.
        while let Some(byte) = self.peek(0) {
            // What: Stop when the byte is not XML whitespace.
            // Why: Only spaces and line breaks between markup parts are skipped.
            if !is_xml_space(byte) {
                break;
            }
            // What: Move the cursor one byte forward.
            // Why: Whitespace was consumed.
            self.offset += 1;
        }
        // What: Return the number of bytes skipped.
        // Why: The caller compares it with zero to require a separator.
        return self.offset - start;
    }

    /// What:
    /// Read an XML Name at the cursor and return its span.
    /// Why:
    /// Element and attribute names must be exact Names so they can be compared and later written back.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scanName(what: string): Span;
    /// ```
    pub fn scan_name(
        &mut self,
        what: &str,
    ) -> Result<XmlSpan, XmlParseError> {
        // What: Remember where the name starts and grow its end one character at a time.
        // Why: The scanner reports the name as a byte range.
        let start: usize = self.offset;
        let mut end: usize = start;
        // What: `char_indices()` yields each character with its byte offset (`index`),
        // and `self.source[start..]` is a range slice of the unread text.
        // Why: Names are defined per Unicode character, but edits need byte offsets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [index, character] of [...this.source.slice(start)].entries()) { ... }
        // ```
        for (index, character) in self.source[start..].char_indices() {
            // What: The first character follows the start-name rule; later characters follow
            // the continuation rule. `let allowed: bool = if ...` needs the type because both
            // branches return a plain boolean.
            // Why: XML names are stricter at the first character.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const allowed = index === 0 ? isNameStartChar(character) : isNameChar(character);
            // ```
            let allowed: bool = if index == 0 {
                is_name_start_char(character)
            } else {
                is_name_char(character)
            };
            // What: Stop at the first character that cannot continue the name.
            // Why: The name ends there.
            if !allowed {
                break;
            }
            // What: `character.len_utf8()` is how many bytes this character uses;
            // the new end is start plus index plus that width.
            // Why: Ranges are measured in bytes.
            end = start + index + character.len_utf8();
        }
        // What: No character was accepted.
        // Why: A name that is at least one character long is required.
        if end == start {
            // What: `&format!(...)` builds the message and lends it to `fail`.
            // Why: The error names which name was expected.
            return Err(self.fail(start, &format!("expected {what} here")));
        }
        // What: Move the cursor past the name.
        // Why: The next scan starts after it.
        self.offset = end;
        // What: `Ok(...)` is the success variant of `Result`, wrapping the byte range.
        // Why: The caller gets the span or an error.
        return Ok(XmlSpan {
            start,
            end,
        });
    }

    /// What:
    /// Check that every character in `start..end` is a legal XML character.
    /// Why:
    /// Comments,
    /// CDATA and processing instructions are otherwise opaque,
    /// but control bytes still make a document malformed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// checkChars(start: number, end: number): void;
    /// ```
    fn check_characters(
        &self,
        start: usize,
        end: usize,
    ) -> Result<(), XmlParseError> {
        // What: Walk the characters of the slice `start..end` one at a time.
        // Why: Every one of them has to be a legal XML character.
        for (index, character) in self.source[start..end].char_indices() {
            // What: Test the character against the XML character class.
            // Why: One illegal character makes the whole document malformed.
            if !is_xml_char(character) {
                // What: Format the character's code point as hex for the message.
                // Why: The caller needs to know which code point is refused.
                let message: String = format!(
                    "U+{:04X} is not a character XML 1.0 allows",
                    u32::from(character)
                );
                // What: Report the position relative to the whole source, not the slice.
                // Why: Diagnostics use source byte offsets.
                return Err(self.fail(start + index, &message));
            }
        }
        // What: `Ok(())` is the success variant with no value (TS `void`).
        // Why: Every character passed.
        return Ok(());
    }

    /// What:
    /// Skip a comment at the cursor (`<!-- ... -->`) and return its span.
    /// Why:
    /// The body is opaque,
    /// so markup-looking text inside it is never seen as an element;
    /// `--` inside is rejected.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scanComment(): Span;
    /// ```
    pub fn scan_comment(&mut self) -> Result<XmlSpan, XmlParseError> {
        // What: Record where `<!--` starts and where its body begins (four bytes later).
        // Why: The body is skipped and the whole span is returned.
        let start: usize = self.offset;
        let body_start: usize = start + 4;
        // What: `find` returns the byte offset of `-->` wrapped in `Option`; `let Some(...) else`
        // runs the else branch when it is `None` and otherwise binds the length.
        // Why: An unclosed comment is malformed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const length = this.source.slice(bodyStart).indexOf("-->");
        // if (length < 0) throw this.fail(start, "this comment is never closed with -->");
        // ```
        let Some(length) = self.source[body_start..].find("-->") else {
            return Err(self.fail(start, "this comment is never closed with -->"));
        };
        // What: The body ends where the closing delimiter starts.
        // Why: Both checks below inspect only the body.
        let body_end: usize = body_start + length;
        // What: Look for `--` inside the body, binding its relative offset in `Some`.
        // Why: XML forbids `--` inside a comment.
        if let Some(inside) = self.source[body_start..body_end].find("--") {
            return Err(self.fail(body_start + inside, "-- is not allowed inside a comment"));
        }
        // What: Check whether the body's last byte is `-`.
        // Why: The closing delimiter would otherwise make `--->`, which is forbidden.
        if body_end > body_start && self.source.as_bytes()[body_end - 1] == b'-' {
            return Err(self.fail(body_end - 1, "a comment must not end with --->"));
        }
        // What: The trailing `?` returns early if any body character is illegal for XML.
        // Why: Comments are opaque but still subject to character legality.
        self.check_characters(body_start, body_end)?;
        // What: Moving past the body and the three closing bytes puts the cursor after the comment.
        // Why: The caller continues scanning there.
        self.offset = body_end + 3;
        // What: Return the span from `<!--` through `-->`.
        // Why: The parser records where the comment sat.
        return Ok(XmlSpan {
            start,
            end: self.offset,
        });
    }

    /// What:
    /// Skip a processing instruction at the cursor (`<?target ... ?>`) and return its span.
    /// Why:
    /// The XML declaration is only legal at the very start,
    /// so a target spelled `xml` is rejected here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scanProcessingInstruction(): Span;
    /// ```
    pub fn scan_processing_instruction(&mut self) -> Result<XmlSpan, XmlParseError> {
        // What: Record the start, then step past the `<?` opener.
        // Why: The target name starts right after it.
        let start: usize = self.offset;
        self.offset += 2;
        // What: Scan the target name; `?` propagates a scan error out of this method.
        // Why: A processing instruction must start with an XML Name.
        let target: XmlSpan = self.scan_name("a processing instruction target")?;
        // What: Compare the target slice without case, since XML reserves `xml` in any case.
        // Why: A declaration is only legal at the document start, not here.
        if self.source[target.start..target.end].eq_ignore_ascii_case("xml") {
            return Err(self.fail(
                start,
                "an XML declaration is only allowed at the very start of the document",
            ));
        }
        // What: Find `?>` from the cursor, with `let Some ... else` for the missing case.
        // Why: An unclosed processing instruction is malformed.
        let Some(length) = self.source[self.offset..].find("?>") else {
            return Err(self.fail(start, "this processing instruction is never closed with ?>"));
        };
        // What: The instruction body ends at the closing `?>`.
        // Why: Character checking covers the body.
        let body_end: usize = self.offset + length;
        // What: Check the body's characters and propagate any error.
        // Why: Control characters inside are still illegal.
        self.check_characters(self.offset, body_end)?;
        // What: Step past the body and the two closing bytes.
        // Why: The cursor lands after the instruction.
        self.offset = body_end + 2;
        // What: Return the whole instruction span.
        // Why: The parser needs its range.
        return Ok(XmlSpan {
            start,
            end: self.offset,
        });
    }

    /// What:
    /// Skip a CDATA section at the cursor and return its content span (without the delimiters).
    /// Why:
    /// The content is literal text,
    /// so `<` and `&` inside it are not markup.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scanCdata(): { whole: Span; content: Span };
    /// ```
    pub fn scan_cdata(&mut self) -> Result<(XmlSpan, XmlSpan), XmlParseError> {
        // What: Record the start and where the content begins after the nine-byte `<![CDATA[` opener.
        // Why: Two spans are returned: the whole section and its content.
        let start: usize = self.offset;
        let content_start: usize = start + 9;
        // What: Find the closing `]]>`, binding its length or failing.
        // Why: An unclosed CDATA section is malformed.
        let Some(length) = self.source[content_start..].find("]]>") else {
            return Err(self.fail(start, "this CDATA section is never closed with ]]>"));
        };
        // What: The content ends where `]]>` starts.
        // Why: The other span covers only the literal text.
        let content_end: usize = content_start + length;
        // What: Validate the content characters, propagating errors.
        // Why: CDATA is literal text but still must be legal XML.
        self.check_characters(content_start, content_end)?;
        // What: Step past the content and the three closing bytes.
        // Why: The cursor is now after the section.
        self.offset = content_end + 3;
        // What: Return a tuple of two spans (TS `[whole, content]`); `start:` and `end:`
        // are shorthand field names in the struct literal.
        // Why: The parser keeps the content span and skips the whole section.
        return Ok((
            XmlSpan {
                start,
                end: self.offset,
            },
            XmlSpan {
                start: content_start,
                end: content_end,
            },
        ));
    }

    /// What:
    /// Read one quoted attribute value at the cursor and return its attribute record.
    /// Why:
    /// The record keeps the value span (inside the quotes) so an edit can replace just the value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scanAttribute(): AttributeData;
    /// ```
    fn scan_attribute(&mut self) -> Result<AttributeData, XmlParseError> {
        // What: Read the attribute name and propagate any scan error.
        // Why: Every attribute starts with an XML Name.
        let name: XmlSpan = self.scan_name("an attribute name")?;
        // What: Skip whitespace between the name and `=`, then require the `=` byte.
        // Why: XML allows spaces around the equals sign.
        self.skip_spaces();
        if self.peek(0) != Some(b'=') {
            return Err(self.fail(self.offset, "expected = after the attribute name"));
        }
        self.offset += 1;
        self.skip_spaces();
        // What: `peek(0)` is an `Option`; `.unwrap_or(0)` substitutes byte zero when absent.
        // Why: The next check needs a plain byte, and zero cannot be a quote.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const quoteByte = this.peek(0) ?? 0;
        // ```
        let quote_byte: u8 = self.peek(0).unwrap_or(0);
        // What: Accept only a double or single quote; `b'"'` and `b'\''` are byte literals.
        // Why: Attribute values must be quoted.
        if quote_byte != b'"' && quote_byte != b'\'' {
            return Err(self.fail(self.offset, "an attribute value must start with a quote"));
        }
        // What: Convert the quote byte to a `char` so the search below matches the same character.
        // Why: `str::find` looks for a character here.
        let quote: char = char::from(quote_byte);
        // What: The raw value starts just after the opening quote.
        // Why: Edits replace only the bytes inside the quotes.
        let value_start: usize = self.offset + 1;
        // What: Find the matching closing quote, binding its distance or failing.
        // Why: An unterminated value is malformed.
        let Some(length) = self.source[value_start..].find(quote) else {
            return Err(self.fail(
                self.offset,
                "this attribute value is never closed with its quote",
            ));
        };
        // What: Build the span of the raw value between the quotes.
        // Why: The edit layer needs that exact range.
        let value: XmlSpan = XmlSpan {
            start: value_start,
            end: value_start + length,
        };
        // What: `match` splits the `Result` into `Ok(text)` or `Err(error)`;
        // the error branch returns a scanner failure positioned at the raw offset.
        // Why: Decoding rejects bad references and illegal characters.
        let decoded: String = match decode_attribute_value(&self.source[value.start..value.end]) {
            Ok(text) => text,
            Err(error) => return Err(self.fail(value.start + error.offset, &error.message)),
        };
        // What: The cursor moves past the closing quote.
        // Why: The next attribute or tag end follows it.
        self.offset = value.end + 1;
        // What: Return the record with shorthand fields for name, value, quote and decoded text.
        // Why: The parser stores all four.
        return Ok(AttributeData {
            name,
            value,
            quote,
            decoded,
        });
    }

    /// What:
    /// Read a whole start tag at the cursor (`<name a="1" b='2'>` or `<name />`).
    /// Why:
    /// Attributes must be separated by whitespace and unique,
    /// which only the tag as a whole can check.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scanStartTag(): StartTag;
    /// ```
    pub fn scan_start_tag(&mut self) -> Result<StartTag, XmlParseError> {
        // What: Step past `<` and read the element name, propagating errors.
        // Why: Every start tag opens with `<name`.
        self.offset += 1;
        let name: XmlSpan = self.scan_name("an element name after <")?;
        // What: `Vec::new()` makes an empty growable list; `HashSet::new()` makes an empty set
        // that uses `&str` slices as keys.
        // Why: Attributes keep source order in the list; the set detects duplicates.
        let mut attributes: Vec<AttributeData> = Vec::new();
        let mut seen: HashSet<&str> = HashSet::new();
        loop {
            // What: Skip whitespace and remember how many bytes were skipped.
            // Why: A gap is required between two attributes.
            let gap: usize = self.skip_spaces();
            // What: Read the next byte, binding it in `Some` or failing at end of input.
            // Why: A tag that ends before `>` is malformed.
            let Some(byte) = self.peek(0) else {
                return Err(self.fail(name.start - 1, "this start tag is never closed with >"));
            };
            // What: `>` ends the tag and `/` may start `/>`; both leave the attribute loop.
            // Why: Anything else begins another attribute.
            if byte == b'>' || byte == b'/' {
                break;
            }
            // What: No whitespace between the name and this attribute means no separation.
            // Why: XML requires whitespace between attributes.
            if gap == 0 {
                return Err(self.fail(self.offset, "attributes must be separated by whitespace"));
            }
            // What: Read one attribute, propagating a scan error.
            // Why: Each attribute is scanned by the same helper.
            let attribute: AttributeData = self.scan_attribute()?;
            // What: Slice the attribute name text out of the source.
            // Why: The duplicate set is keyed by the name text.
            let attribute_name: &str = &self.source[attribute.name.start..attribute.name.end];
            // What: `seen.insert(...)` returns false when the name was already in the set.
            // Why: Duplicate attribute names are malformed XML.
            if !seen.insert(attribute_name) {
                // What: `{attribute_name:?}` inserts the name with quotes for the message.
                // Why: The caller needs to know which attribute appeared twice.
                let message: String =
                    format!("attribute {attribute_name:?} appears twice in this tag");
                return Err(self.fail(attribute.name.start, &message));
            }
            // What: Keep the attribute in source order.
            // Why: Edits and output preserve attribute order.
            attributes.push(attribute);
        }
        // What: The tag is self-closing when the byte at the cursor is `/`.
        // Why: `<a />` has no end tag.
        let self_closing: bool = self.peek(0) == Some(b'/');
        if self_closing {
            // What: A self-closing tag must have `>` right after `/`.
            // Why: `/` followed by anything else is malformed.
            if self.peek(1) != Some(b'>') {
                return Err(self.fail(
                    self.offset,
                    "expected > right after / in an empty-element tag",
                ));
            }
            // What: Move past the `/` so the shared step below consumes `>`.
            // Why: Both tag endings advance over one final byte.
            self.offset += 1;
        }
        // What: Move past the closing `>`.
        // Why: The cursor lands after the whole start tag.
        self.offset += 1;
        // What: Return the tag record with its name, attributes, flag and end offset.
        // Why: The parser opens an element from these fields.
        return Ok(StartTag {
            name,
            attributes,
            self_closing,
            end: self.offset,
        });
    }
}
