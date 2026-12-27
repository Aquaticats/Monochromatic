//! Standard tags placed in the file part of the list.
/// Helpers shared by the standard tag tables.
use crate::standard_tag_entry::{
    Section,
    StandardEntry,
    plain,
};
/// Import the standard tag type from symphonia.
use symphonia::core::meta::StandardTag;
/// Standard tags whose home is the file part;
/// others return `None`.
pub(crate) fn standard_tag_in_file(standard: &StandardTag) -> Option<StandardEntry> {
    return match standard {
        StandardTag::EncodedBy(v) => plain(Section::File, "Encoded by", v.to_string()),
        StandardTag::Encoder(v) => plain(Section::File, "Encoder", v.to_string()),
        StandardTag::EncoderSettings(v) => plain(Section::File, "Encoder settings", v.to_string()),
        _ => None,
    };
}
