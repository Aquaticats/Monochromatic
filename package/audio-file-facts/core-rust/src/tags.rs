//! The tags read from every metadata revision,
//! kept as their file key,
//! display text and standard meaning.

/// Import the standard tag type from symphonia.
use symphonia::core::meta::StandardTag;
/// Import the tag type from symphonia.
use symphonia::core::meta::Tag;
/// Import the text cleaner and raw value writer.
use crate::words::{
    clean_text,
    raw_value_text,
};

/// Most tag records kept from one file;
/// more tags beyond this are left out to keep rows bounded.
pub(crate) const MAX_TAG_RECORDS: usize = 4096;
/// Longest tag text kept,
/// matching the 256 KiB metadata cap;
/// longer values are left out.
pub(crate) const MAX_TAG_TEXT_BYTES: usize = 256 * 1024;

/// One tag as the file gave it,
/// with its standard meaning when symphonia names one.
#[derive(Clone, Debug)]
pub(crate) struct TagRecord {
    /// The key the file uses,
    /// for Other tags.
    pub(crate) raw_key: String,
    /// The raw value as display text.
    pub(crate) raw_text: String,
    /// The standard tag symphonia assigned,
    /// when it assigned one.
    pub(crate) standard: Option<StandardTag>,
}

/// Copies every tag and its subfields into records,
/// in file order.
pub(crate) fn collect_tags(tags: &[Tag], records: &mut Vec<TagRecord>) {
    for tag in tags {
        if records.len() >= MAX_TAG_RECORDS {
            return;
        }
        let raw_key = clean_text(&tag.raw.key);
        let raw_text = raw_value_text(&tag.raw.value);
        if raw_text.len() > MAX_TAG_TEXT_BYTES {
            continue;
        }
        if raw_text.is_empty() && tag.std.is_none() {
            continue;
        }
        records.push(TagRecord {
            raw_key: raw_key.clone(),
            raw_text,
            standard: tag.std.clone(),
        });
        if let Some(sub_fields) = tag.raw.sub_fields.as_deref() {
            for field in sub_fields {
                if records.len() >= MAX_TAG_RECORDS {
                    return;
                }
                let sub_value = raw_value_text(&field.value);
                if sub_value.is_empty() || sub_value.len() > MAX_TAG_TEXT_BYTES {
                    continue;
                }
                records.push(TagRecord {
                    raw_key: format!("{}.{}", raw_key, clean_text(&field.field)),
                    raw_text: sub_value,
                    standard: None,
                });
            }
        }
    }
}
