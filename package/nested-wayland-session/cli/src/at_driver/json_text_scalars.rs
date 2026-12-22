//! JSON string and number scalar parsing for the bounded AT Driver parser.
//!
//! These methods extend the bounded document parser with escape decoding,
//! UTF-16 surrogate pairs,
//! and strict JSON number syntax.

/// The parsed JSON value type.
use super::json_values_and_text::JsonValue;
/// The document parser whose cursor these scalar readers advance.
use super::json_parser::Parser;

/// String and number parsing on the shared document parser cursor.
impl Parser<'_> {
/// Parses a JSON string with escape sequences.
    ///
    /// What:
    ///      `fn parse_string(&mut self) -> Result<String, String>`.
    /// Why:
    ///      Command ids are numbers,
    ///  but methods,
    ///  capability keys,
    ///  and spoken text are strings that may hold escapes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function parseString(): string { ... }
    /// ```
    pub(super) fn parse_string(&mut self) -> Result<String, String> {
        self.position += 1;
        let mut decoded = String::new();
        while self.position < self.bytes.len() {
            let byte = self.bytes[self.position];
            if byte == b'"' {
                self.position += 1;
                return Ok(decoded);
            }
            if byte == b'\\' {
                self.position += 1;
                self.parse_escape(&mut decoded)?;
                continue;
            }
            if byte < 0x20 {
                return Err(format!(
                    "unescaped control byte 0x{byte:02x} in string at byte {}",
                    self.position
                ));
            }
            if byte < 0x80 {
                decoded.push(char::from(byte));
                self.position += 1;
                continue;
            }
            let remainder = &self.text[self.position..];
            let Some(character) = remainder.chars().next() else {
                return Err(format!("truncated UTF-8 character at byte {}", self.position));
            };
            decoded.push(character);
            self.position += character.len_utf8();
        }
        return Err("unterminated JSON string at end of input".to_string());
    }

    /// Decodes one escape sequence after a backslash.
    ///
    /// What:
    ///      `fn parse_escape(&mut self, output: &mut String) -> Result<(), String>`.
    /// Why:
    ///      JSON strings may use `\"`,
    ///  `\\`,
    ///  control escapes,
    ///  or `\u` with UTF-16 surrogate pairs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const parseEscape = (out: string[]) => { const c = next(); ... };
    /// ```
    fn parse_escape(
        &mut self,
        output: &mut String,
    ) -> Result<(), String> {
        let Some(byte) = self.peek() else {
            return Err("unterminated JSON escape at end of input".to_string());
        };
        self.position += 1;
        match byte {
            b'"' => output.push('"'),
            b'\\' => output.push('\\'),
            b'/' => output.push('/'),
            b'b' => output.push('\u{0008}'),
            b'f' => output.push('\u{000c}'),
            b'n' => output.push('\n'),
            b'r' => output.push('\r'),
            b't' => output.push('\t'),
            b'u' => {
                let first = self.parse_hex4()?;
                let code_point = if (0xd800..=0xdbff).contains(&first) {
                    if self.peek() != Some(b'\\') {
                        return Err(format!(
                            "high surrogate U+{first:04X} has no following low surrogate at byte {}",
                            self.position
                        ));
                    }
                    self.position += 1;
                    if self.peek() != Some(b'u') {
                        return Err(format!(
                            "high surrogate U+{first:04X} has no following \\u escape at byte {}",
                            self.position
                        ));
                    }
                    self.position += 1;
                    let second = self.parse_hex4()?;
                    if !(0xdc00..=0xdfff).contains(&second) {
                        return Err(format!(
                            "high surrogate U+{first:04X} is followed by U+{second:04X}, not a low surrogate"
                        ));
                    }
                    0x10000 + ((first - 0xd800) << 10) + (second - 0xdc00)
                } else if (0xdc00..=0xdfff).contains(&first) {
                    return Err(format!("unexpected lone low surrogate U+{first:04X}"));
                } else {
                    first
                };
                let Some(character) = char::from_u32(code_point) else {
                    return Err(format!("invalid Unicode code point U+{code_point:04X}"));
                };
                output.push(character);
            }
            other => {
                return Err(format!(
                    "unknown JSON escape \\{} at byte {}",
                    char::from(other),
                    self.position - 1
                ));
            }
        }
        return Ok(());
    }

    /// Parses four hexadecimal digits of a `\u` escape.
    ///
    /// What:
    ///      `fn parse_hex4(&mut self) -> Result<u32, String>`.
    /// Why:
    ///      Surrogate pairs need both code units before they become one character.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const parseHex4 = () => parseInt(text.slice(position, position += 4), 16);
    /// ```
    fn parse_hex4(&mut self) -> Result<u32, String> {
        if self.position + 4 > self.bytes.len() {
            return Err(format!(
                "truncated \\u escape at byte {}",
                self.position
            ));
        }
        let mut value: u32 = 0;
        for offset in 0..4 {
            let byte = self.bytes[self.position + offset];
            let digit = match byte {
                b'0'..=b'9' => u32::from(byte - b'0'),
                b'a'..=b'f' => u32::from(byte - b'a' + 10),
                b'A'..=b'F' => u32::from(byte - b'A' + 10),
                _ => {
                    return Err(format!(
                        "invalid hexadecimal digit in \\u escape at byte {}",
                        self.position + offset
                    ));
                }
            };
            value = (value << 4) | digit;
        }
        self.position += 4;
        return Ok(value);
    }

    /// Parses a JSON number and keeps its source text.
    ///
    /// What:
    ///      `fn parse_number(&mut self) -> Result<JsonValue, String>`.
    /// Why:
    ///      Command ids need exact integer checking while settings may carry any JSON value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const parseNumber = () => ({ rawNumber: text.slice(start, validateNumber(start)) });
    /// ```
    pub(super) fn parse_number(&mut self) -> Result<JsonValue, String> {
        let start = self.position;
        if self.peek() == Some(b'-') {
            self.position += 1;
        }
        match self.peek() {
            Some(b'0') => {
                self.position += 1;
                if let Some(next) = self.peek()
                    && next.is_ascii_digit()
                {
                    return Err(format!(
                        "JSON number has a leading zero at byte {}",
                        self.position
                    ));
                }
            }
            Some(byte) if byte.is_ascii_digit() => {
                self.position += 1;
                while let Some(next) = self.peek() {
                    if !next.is_ascii_digit() {
                        break;
                    }
                    self.position += 1;
                }
            }
            _ => {
                return Err(format!(
                    "JSON number has no digits at byte {}",
                    self.position
                ));
            }
        }
        if self.peek() == Some(b'.') {
            self.position += 1;
            let fraction_start = self.position;
            while let Some(next) = self.peek() {
                if !next.is_ascii_digit() {
                    break;
                }
                self.position += 1;
            }
            if self.position == fraction_start {
                return Err(format!(
                    "JSON number has no fraction digits at byte {}",
                    self.position
                ));
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.position += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.position += 1;
            }
            let exponent_start = self.position;
            while let Some(next) = self.peek() {
                if !next.is_ascii_digit() {
                    break;
                }
                self.position += 1;
            }
            if self.position == exponent_start {
                return Err(format!(
                    "JSON number has no exponent digits at byte {}",
                    self.position
                ));
            }
        }
        let raw = self.text[start..self.position].to_string();
        return Ok(JsonValue::Number(raw));
    }
}
