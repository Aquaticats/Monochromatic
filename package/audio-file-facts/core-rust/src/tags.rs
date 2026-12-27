//! The tags read from every metadata revision,
//! kept as their file key,
//! display text and standard meaning.

/// Import the raw key meaning table.
use crate::raw_tag_meanings::raw_key_standards;
/// Import the text cleaner and raw value writer.
use crate::words::{
    clean_text,
    raw_value_text,
};
/// Import the standard tag type from symphonia.
use symphonia::core::meta::StandardTag;
/// Import the tag type from symphonia.
use symphonia::core::meta::Tag;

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
    /// Whether this record came from an ID3v1 tag.
    pub(crate) from_id3v1: bool,
}

/// Copies every tag and its subfields into records,
/// in file order.
pub(crate) fn collect_tags(
    tags: &[Tag],
    from_id3v1: bool,
    records: &mut Vec<TagRecord>,
) {
    for tag in tags {
        if records.len() >= MAX_TAG_RECORDS {
            return;
        }
        let raw_key = clean_text(&tag.raw.key);
        let raw_text = raw_value_text(&tag.raw.value);
        if raw_text.len() > MAX_TAG_TEXT_BYTES {
            continue;
        }
        if raw_key.eq_ignore_ascii_case("comm")
            && let Some(description) = itunes_comment_description(tag)
        {
            if !raw_text.is_empty() {
                records.push(TagRecord {
                    raw_key: description,
                    raw_text,
                    standard: None,
                    from_id3v1: false,
                });
            }
            continue;
        }
        if raw_text.is_empty() && tag.std.is_none() {
            continue;
        }
        if tag.std.is_none() {
            let meanings = raw_key_standards(&raw_key, &raw_text);
            if !meanings.is_empty() {
                for meaning in meanings {
                    if records.len() >= MAX_TAG_RECORDS {
                        return;
                    }
                    records.push(TagRecord {
                        raw_key: raw_key.clone(),
                        raw_text: raw_text.clone(),
                        standard: Some(meaning),
                        from_id3v1,
                    });
                }
                continue;
            }
        }
        records.push(TagRecord {
            raw_key: raw_key.clone(),
            raw_text,
            standard: tag.std.clone(),
            from_id3v1,
        });
        if tag.std.is_some() {
            continue;
        }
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
                    from_id3v1: false,
                });
            }
        }
    }
}

/// Finds the description of an iTunes technical comment,
/// which starts with iTun,
/// and returns it as the Other tags key.
fn itunes_comment_description(tag: &Tag) -> Option<String> {
    let sub_fields = tag.raw.sub_fields.as_deref()?;
    for field in sub_fields {
        if field.field == "SHORT_DESCRIPTION" {
            let description = raw_value_text(&field.value);
            if description.starts_with("iTun") {
                return Some(description);
            }
        }
    }
    return None;
}
