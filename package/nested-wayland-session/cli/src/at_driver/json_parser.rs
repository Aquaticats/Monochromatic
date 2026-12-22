//! The bounded JSON document parser for AT Driver text messages.
//!
//! Every incoming WebSocket text frame is parsed through this bounded recursive-descent reader,
//! which rejects malformed syntax and stops nesting before it can overflow the stack.

/// The parsed value type and the maximum nesting bound.
use super::json_values_and_text::{JsonValue, MAXIMUM_DEPTH};

/// Parses one JSON document.
///
/// What:
///      `pub fn parse_json(text: &str) -> Result<JsonValue, String>`.
/// Why:
///      Each WebSocket text frame is parsed before any command field is read.
///
/// # Errors
///
/// Fails with a short diagnostic naming the byte position when the text is not JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const parseJson = (text: string): JsonValue => JSON.parse(text);
/// ```
pub fn parse_json(text: &str) -> Result<JsonValue, String> {
    let mut parser = Parser {
        text,
        bytes: text.as_bytes(),
        position: 0,
        depth: 0,
    };
    parser.skip_whitespace();
    let value = parser.parse_value()?;
    parser.skip_whitespace();
    if parser.position != parser.bytes.len() {
        return Err(format!(
            "unexpected trailing JSON content at byte {}",
            parser.position
        ));
    }
    return Ok(value);
}

/// The position and nesting state of one parse.
///
/// What:
///      `struct Parser<'a> { text, bytes, position, depth }`.
///  Borrows the input text for the whole parse and owns only its cursor and depth.
/// Why:
///      The parser walks the text once without building a token list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Parser { constructor(private text: string) { this.position = 0; this.depth = 0; } }
/// ```
pub(super) struct Parser<'a> {
    /// The original text for slicing UTF-8 characters.
    pub(super) text: &'a str,
    /// The same text as bytes for ASCII syntax checks.
    pub(super) bytes: &'a [u8],
    /// The next byte to read.
    pub(super) position: usize,
    /// Current array and object nesting depth.
    depth: usize,
}

/// The cursor movements and value parsers of one JSON document.
impl Parser<'_> {
    /// Skips JSON whitespace.
    ///
    /// What:
    ///      `fn skip_whitespace(&mut self)`.
    /// Why:
    ///      Compact and pretty JSON both follow the same grammar.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// while (" \t\r\n".includes(text[position])) position += 1;
    /// ```
    fn skip_whitespace(&mut self) {
        while self.position < self.bytes.len() {
            match self.bytes[self.position] {
                b' ' | b'\t' | b'\r' | b'\n' => self.position += 1,
                _ => break,
            }
        }
    }

    /// Reads the next byte without consuming it.
    ///
    /// What:
    ///      `fn peek(&self) -> Option<u8>`.
    /// Why:
    ///      Dispatch on the next syntax character keeps the parser explicit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const peek = (): number | undefined => bytes[position];
    /// ```
    pub(super) fn peek(&self) -> Option<u8> {
        if self.position < self.bytes.len() {
            return Some(self.bytes[self.position]);
        }
        return None;
    }

    /// Parses one JSON value.
    ///
    /// What:
    ///      `fn parse_value(&mut self) -> Result<JsonValue, String>`.
    /// Why:
    ///      Objects and arrays recurse through this one entry point.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function parseValue(): JsonValue { switch (peek()) { case "{": return parseObject(); ... } }
    /// ```
    fn parse_value(&mut self) -> Result<JsonValue, String> {
        match self.peek() {
            None => return Err("expected a JSON value at end of input".to_string()),
            Some(b'{') => return self.parse_object(),
            Some(b'[') => return self.parse_array(),
            Some(b'"') => {
                let text = self.parse_string()?;
                return Ok(JsonValue::String(text));
            }
            Some(b't') => return self.parse_literal("true", JsonValue::Bool(true)),
            Some(b'f') => return self.parse_literal("false", JsonValue::Bool(false)),
            Some(b'n') => return self.parse_literal("null", JsonValue::Null),
            Some(byte) if byte == b'-' || byte.is_ascii_digit() => return self.parse_number(),
            Some(byte) => {
                return Err(format!(
                    "unexpected JSON byte {:?} at byte {}",
                    char::from(byte),
                    self.position
                ));
            }
        }
    }

    /// Parses a fixed literal such as `true`.
    ///
    /// What:
    ///      `fn parse_literal(&mut self, literal: &str, value: JsonValue) -> Result<JsonValue, String>`.
    /// Why:
    ///      The three JSON keywords share one exact-match check.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (!text.startsWith(literal, position)) throw new Error("bad literal");
    /// position += literal.length; return value;
    /// ```
    fn parse_literal(
        &mut self,
        literal: &str,
        value: JsonValue,
    ) -> Result<JsonValue, String> {
        let end = self.position + literal.len();
        if end > self.bytes.len() || &self.bytes[self.position..end] != literal.as_bytes() {
            return Err(format!(
                "expected JSON literal {literal} at byte {}",
                self.position
            ));
        }
        self.position = end;
        return Ok(value);
    }

    /// Parses an object and its key-value pairs.
    ///
    /// What:
    ///      `fn parse_object(&mut self) -> Result<JsonValue, String>`.
    /// Why:
    ///      Every AT Driver command arrives as a JSON object.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function parseObject(): JsonValue { ... }
    /// ```
    fn parse_object(&mut self) -> Result<JsonValue, String> {
        if self.depth >= MAXIMUM_DEPTH {
            return Err(format!(
                "JSON nesting is deeper than {MAXIMUM_DEPTH} at byte {}",
                self.position
            ));
        }
        self.depth += 1;
        self.position += 1;
        let mut entries: Vec<(String, JsonValue)> = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(b'}') {
            self.position += 1;
            self.depth -= 1;
            return Ok(JsonValue::Object(entries));
        }
        loop {
            self.skip_whitespace();
            if self.peek() != Some(b'"') {
                return Err(format!(
                    "expected an object key string at byte {}",
                    self.position
                ));
            }
            let key = self.parse_string()?;
            self.skip_whitespace();
            if self.peek() != Some(b':') {
                return Err(format!(
                    "expected ':' after object key at byte {}",
                    self.position
                ));
            }
            self.position += 1;
            self.skip_whitespace();
            let value = self.parse_value()?;
            entries.push((key, value));
            self.skip_whitespace();
            match self.peek() {
                Some(b',') => {
                    self.position += 1;
                }
                Some(b'}') => {
                    self.position += 1;
                    self.depth -= 1;
                    return Ok(JsonValue::Object(entries));
                }
                _ => {
                    return Err(format!(
                        "expected ',' or '}}' in object at byte {}",
                        self.position
                    ));
                }
            }
        }
    }

    /// Parses an array of values.
    ///
    /// What:
    ///      `fn parse_array(&mut self) -> Result<JsonValue, String>`.
    /// Why:
    ///      The `settings` and `keys` parameters arrive as JSON arrays.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function parseArray(): JsonValue { ... }
    /// ```
    fn parse_array(&mut self) -> Result<JsonValue, String> {
        if self.depth >= MAXIMUM_DEPTH {
            return Err(format!(
                "JSON nesting is deeper than {MAXIMUM_DEPTH} at byte {}",
                self.position
            ));
        }
        self.depth += 1;
        self.position += 1;
        let mut items: Vec<JsonValue> = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(b']') {
            self.position += 1;
            self.depth -= 1;
            return Ok(JsonValue::Array(items));
        }
        loop {
            self.skip_whitespace();
            let value = self.parse_value()?;
            items.push(value);
            self.skip_whitespace();
            match self.peek() {
                Some(b',') => {
                    self.position += 1;
                }
                Some(b']') => {
                    self.position += 1;
                    self.depth -= 1;
                    return Ok(JsonValue::Array(items));
                }
                _ => {
                    return Err(format!(
                        "expected ',' or ']' in array at byte {}",
                        self.position
                    ));
                }
            }
        }
    }
}

/// Unit tests for JSON parsing and serialization.
#[cfg(test)]
#[path = "json_values_and_text_tests.rs"]
mod tests;
