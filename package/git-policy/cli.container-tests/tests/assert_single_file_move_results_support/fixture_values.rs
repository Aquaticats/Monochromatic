//! What:
//!  Normalizes a fixture outcome's disposable root and commit hashes.
//! Why:
//!  Captured outcomes record the temporary root as `<root>`
//!  and every forty-character lowercase hash as `<hash>`,
//!  so the Rust replay is compared on the behavior and not on the temp path.

/// Import JSON values.
use serde_json::Value;

/// What:
///  `is_word_byte` answers whether a byte can belong to a JavaScript word.
/// Why:
///  Hash normalization checks the same word boundaries as `\b` in JavaScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /[A-Za-z0-9_]/.test(character);
/// ```
fn is_word_byte(byte: u8) -> bool {
    return byte.is_ascii_alphanumeric() || byte == b'_';
}

/// What:
///  `is_lower_hex` answers whether a byte is a lowercase hexadecimal digit.
/// Why:
///  Only forty-character lowercase runs are commit hashes the capture normalizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /[0-9a-f]/.test(character);
/// ```
fn is_lower_hex(byte: u8) -> bool {
    return matches!(byte, b'0'..=b'9' | b'a'..=b'f');
}

/// What:
///  `normalize_text` replaces the disposable root and commit hashes in one string.
/// Why:
///  Reports and error sentences embed the temporary root,
///  while the committed expected values spell only the markers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replaceAll(root, '<root>').replace(/\b[0-9a-f]{40}\b/g, '<hash>');
/// ```
fn normalize_text(
    text: &str,
    root: &str,
) -> String {
    // The root-replaced text before hash normalization.
    let replaced: String = if root.is_empty() {
        text.to_string()
    } else {
        text.replace(root, "<root>")
    };
    // The bytes of the root-replaced text.
    let bytes: &[u8] = replaced.as_bytes();
    // The normalized output built in one pass.
    let mut out: String = String::new();
    // The byte position being read.
    let mut at: usize = 0;
    while at < bytes.len() {
        // Whether a word boundary stands before this byte.
        let boundary_before: bool = at == 0 || !is_word_byte(bytes[at - 1]);
        if boundary_before && at + 40 <= bytes.len() {
            // Whether this run is exactly forty lowercase hex digits.
            let mut is_hash: bool = bytes[at..at + 40]
                .iter()
                .all(|byte| return is_lower_hex(*byte));
            if is_hash && at + 40 < bytes.len() && is_word_byte(bytes[at + 40]) {
                is_hash = false;
            }
            if is_hash {
                out.push_str("<hash>");
                at += 40;
                continue;
            }
        }
        // The next character copied unchanged.
        let character: char = replaced[at..]
            .chars()
            .next()
            .expect("at stands before a character");
        out.push(character);
        at += character.len_utf8();
    }
    return out;
}

/// Normalize every string field of one JSON value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalizeValue(value, root);
/// ```
pub fn normalize_value(
    value: &Value,
    root: &str,
) -> Value {
    return match value {
        Value::String(text) => Value::String(normalize_text(text.as_str(), root)),
        Value::Array(items) => {
            return Value::Array(
                items
                    .iter()
                    .map(|item| return normalize_value(item, root))
                    .collect(),
            );
        }
        Value::Object(map) => {
            // The converted object.
            let mut converted = serde_json::Map::new();
            for (key, item) in map {
                converted.insert(key.clone(), normalize_value(item, root));
            }
            return Value::Object(converted);
        }
        other => other.clone(),
    };
}

/// Compare one normalized outcome with its captured expected value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual).toEqual(expected);
/// ```
pub fn assert_captured(
    case_name: &str,
    actual: &Value,
    expected: &Value,
) {
    assert_eq!(
        actual,
        expected,
        "case {case_name} differs from its captured outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}

/// Build one JSON object from ordered key and value pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(pairs);
/// ```
pub fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    // The object being built.
    let mut map = serde_json::Map::new();
    for (key, value) in pairs {
        map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}
