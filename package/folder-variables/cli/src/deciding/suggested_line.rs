//! What:
//! Builds the line that would allow exactly one project's name and value in its folder.
//! Why:
//! The program never writes the person's file,
//! so it shows the line instead.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const line = (name: string, valuePattern: string, folder: string) =>
//!   `{ "name": ["${escapeJson(name)}"], "value": ["${escapeJson(valuePattern)}"], "in": ["${escapeJson(folder)}"] }`;
//! ```

/// What:
/// Escapes every regex sign in a text,
/// so the pattern fits only that text.
/// Why:
/// A project folder such as `/home/a.b` must not become a pattern that also fits `/home/axb`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const escapeRegex = (text: string) => text.replace(/[.*+?^${}()|[\]\\\/]/g, '\\$&');
/// ```
pub fn escape_regex_text(text: &str) -> String {
    let mut escaped: String = String::new();
    for character in text.chars() {
        if "\\.+*?()|[]{}^$".contains(character) {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    return escaped;
}

/// Import the check for a character nobody can see.
/// What:
/// `is_unseen` says whether a character is a control or a direction sign.
/// Why:
/// A suggested line with such a character inside JSON stays printable and valid JSONC.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { is_unseen } from '../showing_characters_nobody_can_see';
/// ```
use crate::showing_characters_nobody_can_see::is_unseen;

/// What:
/// Escapes a text as a JSON string without its quotes.
/// Why:
/// The shown line has to be valid JSONC,
/// and a value may hold a quote,
/// a line break or a direction sign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const escapeJson = (text: string) => JSON.stringify(text).slice(1, -1);
/// ```
pub fn escape_json_text(text: &str) -> String {
    let mut escaped: String = String::new();
    for character in text.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            other if is_unseen(other) => {
                let mut units: [u16; 2] = [0; 2];
                for unit in other.encode_utf16(&mut units) {
                    escaped.push_str(&format!("\\u{unit:04x}"));
                }
            }
            other => escaped.push(other),
        }
    }
    return escaped;
}

/// What:
/// One text escaped as a JSON string after it is already a regex pattern.
/// Why:
/// The shown line must fit the intended text and must still parse as JSONC.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const escaped = (pattern: string) => escapeJson(pattern);
/// ```
fn escaped(pattern: &str) -> String {
    return escape_json_text(pattern);
}

/// What:
/// The allowed entry written with lists of one regex each.
/// `value_pattern` is already the regex for the value,
/// with `.*` where a variable is inserted.
/// Why:
/// The person can paste it into the allowed file to allow exactly this name,
/// value and folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function suggestedLine(name: string, valuePattern: string, folder: string): string
/// ```
pub fn suggested_line(
    name: &str,
    value_pattern: &str,
    folder: &str,
) -> String {
    return format!(
        "{{ \"name\": [\"{}\"], \"value\": [\"{}\"], \"in\": [\"{}\"] }}",
        escaped(&escape_regex_text(name)),
        escaped(value_pattern),
        escaped(&escape_regex_text(folder))
    );
}
