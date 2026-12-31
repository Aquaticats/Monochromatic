//! The tags read from every metadata revision,
//! kept as their file key,
//! display text and standard meaning.

/// Import the raw key meaning table.
use crate::{
    raw_tag_meanings::raw_key_standards,
    tag_values::StandardTag,
    words::clean_text,
};

/// Bound the work of ordering a single file as in the original player.
pub(crate) const MAX_TAG_RECORDS: usize = 4096;
/// Longest tag text kept,
/// matching the 256 KiB metadata cap;
/// longer values are left out.
pub(crate) const MAX_TAG_TEXT_BYTES: usize = 256 * 1024;

/// One tag as the file gave it,
/// with its typed meaning when known.
#[derive(Clone, Debug)]
pub(crate) struct TagRecord {
    /// The key the file uses,
    /// for Other tags.
    pub(crate) raw_key: String,
    /// The raw value as display text.
    pub(crate) raw_text: String,
    /// The standardized meaning used for grouping and display.
    pub(crate) standard: Option<StandardTag>,
    /// Whether this record came from an ID3v1 tag.
    pub(crate) from_id3v1: bool,
}

/// What:
/// Store one text value and its typed meanings without retaining the tag block.
/// Why:
/// A compound number can yield two rows,
/// but unknown and malformed fields still
/// belong in Other tags under the original spelling.
/// In TypeScript,
/// `append(records, meanings(key, text) ?? raw(key, text))`.
pub(crate) fn add_text(
    records: &mut Vec<TagRecord>,
    key: &str,
    value: &str,
) {
    add_text_from(records, key, value, false);
}

/// ID3v1 remains separate because it can only fill missing labels.
pub(crate) fn add_text_from(
    records: &mut Vec<TagRecord>,
    key: &str,
    value: &str,
    from_id3v1: bool,
) {
    if key.is_empty()
        || value.is_empty()
        || records.len() >= MAX_TAG_RECORDS
        || key.len() > MAX_TAG_TEXT_BYTES
        || value.len() > MAX_TAG_TEXT_BYTES
    {
        return;
    }
    let raw_key = clean_text(key);
    let raw_text = clean_text(value);
    if raw_text.is_empty() || raw_key.is_empty() {
        return;
    }
    let meanings = raw_key_standards(&raw_key, &raw_text);
    if meanings.is_empty() {
        records.push(TagRecord {
            raw_key,
            raw_text,
            standard: None,
            from_id3v1,
        });
        return;
    }
    let mut items = meanings.into_iter().peekable();
    while let Some(meaning) = items.next() {
        if items.peek().is_none() {
            records.push(TagRecord {
                raw_key,
                raw_text,
                standard: Some(meaning),
                from_id3v1,
            });
            return;
        }
        records.push(TagRecord {
            raw_key: raw_key.clone(),
            raw_text: raw_text.clone(),
            standard: Some(meaning),
            from_id3v1,
        });
        if records.len() >= MAX_TAG_RECORDS {
            return;
        }
    }
}

/// What:
/// Keep descriptions of unknown fields while leaving recognized values in their own rows.
/// Why:
/// iTunes uses the comment description as an internal field name.
/// Its value must
/// not become a normal comment,
/// and the language must not be displayed twice.
/// In TypeScript,
/// `if (description.startsWith("iTun")) add(description, value)`.
pub(crate) fn add_described(
    records: &mut Vec<TagRecord>,
    key: &str,
    value: &str,
    fields: &[(&str, &str)],
) {
    if key.eq_ignore_ascii_case("COMM")
        && let Some((_, label)) = fields
            .iter()
            .find(|(name, text)| return *name == "SHORT_DESCRIPTION" && text.starts_with("iTun"))
    {
        add_text(records, label, value);
        return;
    }
    let before = records.len();
    add_text(records, key, value);
    if records[before..]
        .iter()
        .any(|record| return record.standard.is_some())
    {
        return;
    }
    for (label, text) in fields {
        add_text(records, &format!("{key}.{label}"), text);
    }
}
