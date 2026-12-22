//! A small JSON reader and writer for the AT Driver wire format.
//!
//! The wire protocol is JSON text in WebSocket text frames.
//! Only the shapes the AT Driver draft uses are needed,
//! so this module carries a bounded parser and serializer rather than adding a dependency.

/// A parsed JSON value or one being serialized.
///
/// What:
///      `pub enum JsonValue { Null, Bool(bool), Number(String), String(String), Array(Vec<JsonValue>), Object(Vec<(String, JsonValue)>) }`.
///  Numbers keep their original text so integer identifiers cannot lose precision;
///  objects keep their entries in arrival order.
/// Why:
///      Responses echo command ids exactly and events carry spoken text that needs JSON escaping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JsonValue = null | boolean | { rawNumber: string } | string | JsonValue[] | [string, JsonValue][];
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JsonValue {
    /// The JSON `null` literal.
    Null,
    /// A JSON boolean literal.
    Bool(
        /// True or false.
        bool,
    ),
    /// A JSON number stored as its source text.
    Number(
        /// Validated JSON number text without leading or trailing space.
        String,
    ),
    /// A JSON string after escape decoding.
    String(
        /// The decoded UTF-8 text.
        String,
    ),
    /// A JSON array.
    Array(
        /// Elements in source order.
        Vec<JsonValue>,
    ),
    /// A JSON object.
    Object(
        /// Key and value pairs in source order;
        /// duplicate keys are kept.
        Vec<(String, JsonValue)>,
    ),
}

/// Maximum nesting depth the parser accepts.
///
/// What:
///      `const MAXIMUM_DEPTH: usize = 64;`.
/// Why:
///      Bounded recursion keeps a hostile client from overflowing the stack.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAXIMUM_DEPTH = 64;
/// ```
pub(super) const MAXIMUM_DEPTH: usize = 64;

/// Looks up a key in a JSON value when it is an object.
impl JsonValue {
    /// Reads the last value stored under `key`.
    ///
    /// What:
    ///      `pub fn get(&self, key: &str) -> Option<&JsonValue>`.
    /// Why:
    ///      Protocol fields are looked up by name from parsed objects.
    #[must_use]
    pub fn get(
        &self,
        key: &str,
    ) -> Option<&JsonValue> {
        let Self::Object(entries) = self else {
            return None;
        };
        let mut index = entries.len();
        while index > 0 {
            index -= 1;
            let (entry_key, value) = &entries[index];
            if entry_key == key {
                return Some(value);
            }
        }
        return None;
    }

    /// Reads this value as a string.
    ///
    /// What:
    ///      `pub fn as_str(&self) -> Option<&str>`.
    /// Why:
    ///      Method and capability fields must be JSON strings.
    #[must_use]
    pub fn as_str(&self) -> Option<&str> {
        if let Self::String(text) = self {
            return Some(text.as_str());
        }
        return None;
    }

    /// Reads this value as a non-negative integer identifier.
    ///
    /// What:
    ///      `pub fn as_u64(&self) -> Option<u64>`.
    ///  Fractional,
    ///  negative,
    ///  and out-of-range numbers return `None`.
    /// Why:
    ///      The draft gives command `id` the `uint` type.
    #[must_use]
    pub fn as_u64(&self) -> Option<u64> {
        let Self::Number(raw) = self else {
            return None;
        };
        if raw.is_empty() {
            return None;
        }
        for byte in raw.bytes() {
            if !byte.is_ascii_digit() {
                return None;
            }
        }
        return raw.parse::<u64>().ok();
    }

    /// Borrows this value as an array.
    ///
    /// What:
    ///      `pub fn as_array(&self) -> Option<&[JsonValue]>`.
    /// Why:
    ///      The `settings` and `keys` parameters are arrays.
    #[must_use]
    pub fn as_array(&self) -> Option<&[JsonValue]> {
        if let Self::Array(items) = self {
            return Some(items.as_slice());
        }
        return None;
    }

    /// Borrows this value as an object's pairs.
    ///
    /// What:
    ///      `pub fn as_entries(&self) -> Option<&[(String, JsonValue)]>`.
    /// Why:
    ///      Capabilities iterate every requested key,
    ///  not one at a time.
    #[must_use]
    pub fn as_entries(&self) -> Option<&[(String, JsonValue)]> {
        if let Self::Object(entries) = self {
            return Some(entries.as_slice());
        }
        return None;
    }

    /// Serializes this value to compact JSON text.
    ///
    /// What:
    ///      `pub fn serialize(&self) -> String`.
    /// Why:
    ///      Every response and event leaves the endpoint as one JSON text frame.
    #[must_use]
    pub fn serialize(&self) -> String {
        let mut output = String::new();
        self.write_into(&mut output);
        return output;
    }

    /// Appends this value's JSON text to `output`.
    ///
    /// What:
    ///      `fn write_into(&self, output: &mut String)`.
    /// Why:
    ///      The serializer writes once into the response buffer without temporary strings.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function writeInto(value: JsonValue, out: string[]): void { ... }
    /// ```
    fn write_into(
        &self,
        output: &mut String,
    ) {
        match self {
            Self::Null => output.push_str("null"),
            Self::Bool(value) => {
                if *value {
                    output.push_str("true");
                } else {
                    output.push_str("false");
                }
            }
            Self::Number(raw) => output.push_str(raw),
            Self::String(text) => write_json_string(text, output),
            Self::Array(items) => {
                output.push('[');
                let mut first = true;
                for item in items {
                    if !first {
                        output.push(',');
                    }
                    first = false;
                    item.write_into(output);
                }
                output.push(']');
            }
            Self::Object(entries) => {
                output.push('{');
                let mut first = true;
                for (key, value) in entries {
                    if !first {
                        output.push(',');
                    }
                    first = false;
                    write_json_string(key, output);
                    output.push(':');
                    value.write_into(output);
                }
                output.push('}');
            }
        }
    }
}

/// Builds a JSON object from borrowed keys and owned values.
///
/// What:
///      `pub fn object(entries: Vec<(&str, JsonValue)>) -> JsonValue`.
/// Why:
///      Response builders can list fields without repeating `to_string` on each key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const object = (entries: [string, JsonValue][]) => Object.fromEntries(entries);
/// ```
pub fn object(entries: Vec<(&str, JsonValue)>) -> JsonValue {
    let mut owned: Vec<(String, JsonValue)> = Vec::with_capacity(entries.len());
    for (key, value) in entries {
        owned.push((key.to_string(), value));
    }
    return JsonValue::Object(owned);
}

/// Writes one JSON string literal with quotes and escapes.
///
/// What:
///      `fn write_json_string(text: &str, output: &mut String)`.
/// Why:
///      Spoken text can hold quotes,
///  backslashes,
///  and control characters that would break the JSON message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const writeJsonString = (text: string, out: string[]) => out.push(JSON.stringify(text));
/// ```
fn write_json_string(
    text: &str,
    output: &mut String,
) {
    output.push('"');
    for character in text.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{0008}' => output.push_str("\\b"),
            '\u{000c}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            other => {
                if u32::from(other) < 0x20 {
                    output.push_str(&format!("\\u{:04x}", u32::from(other)));
                } else {
                    output.push(other);
                }
            }
        }
    }
    output.push('"');
}

/// Re-exports the parser entry point used by message validation.
pub(super) use super::json_parser::parse_json;
