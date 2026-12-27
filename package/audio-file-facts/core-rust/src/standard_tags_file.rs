//! Standard tags placed in the file part of the list.
/// Helpers shared by the standard tag tables.
use crate::standard_tag_entry::{
    Part,
    Section,
    StandardEntry,
    content_advisory_text,
    entry,
    yes_no,
};
/// Standard tags whose home is the file part;
/// others return `None`.
pub(crate) fn standard_tag_in_file(
    standard: &symphonia::core::meta::StandardTag,
) -> Option<StandardEntry> {
    return match standard {
        symphonia::core::meta::StandardTag::EncodedBy(v) => Some(entry(Section::File, "Encoded by", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Encoder(v) => Some(entry(Section::File, "Encoder", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::EncoderSettings(v) => Some(entry(Section::File, "Encoder settings", v.to_string(), false, Part::Plain)),
        _ => None,
    };
}
