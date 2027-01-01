//! Normalizes a raw tag key and hands it to the one standard tag table.

/// Import the shared standard tag type.
///
/// What:
///     `StandardTag` is one parsed kind and value from the table.
/// Why:
///     Callers receive these values to attach to tag records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type StandardTag } from './tag_values.ts';
/// ```
use crate::tag_values::StandardTag;

/// Import the table lookup that reads the raw text.
///
/// What:
///     `standard_tags_for_key` turns a normalized raw key and text into tags.
/// Why:
///     Keeping the lookup in `standard_tag_entry.rs` means raw names and their words,
///     groups and value rules live in one table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { standardTagsForKey } from './standard_tag_entry.ts';
/// ```
use crate::standard_tag_entry::standard_tags_for_key;

/// Says whether one byte needs uppercasing or separator replacement.
fn needs_normalizing(byte: u8) -> bool {
    return byte.is_ascii_lowercase() || byte == b' ' || byte == b'-';
}

/// Normalizes a raw key:
/// upper case,
/// with spaces,
/// underscores and hyphens equal.
pub(crate) fn normalized_key(key: &str) -> std::borrow::Cow<'_, str> {
    let mut needs_change = false;
    for byte in key.bytes() {
        if needs_normalizing(byte) {
            needs_change = true;
            break;
        }
    }
    if !needs_change {
        return std::borrow::Cow::Borrowed(key);
    }
    let mut out = String::with_capacity(key.len());
    for ch in key.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_uppercase());
        } else if ch == ' ' || ch == '_' || ch == '-' {
            out.push('_');
        } else {
            out.push(ch);
        }
    }
    return std::borrow::Cow::Owned(out);
}

/// Returns the standard tags a raw key and value mean,
/// empty when the name belongs to no known meaning.
pub(crate) fn raw_key_standards(
    key: &str,
    value: &str,
) -> Vec<StandardTag> {
    let normalized = normalized_key(key);
    return standard_tags_for_key(normalized.as_ref(), value);
}
