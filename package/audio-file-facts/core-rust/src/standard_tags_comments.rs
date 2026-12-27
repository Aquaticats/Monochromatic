//! Standard tags placed in the comments part of the list.
/// Helpers shared by the standard tag tables.
use crate::standard_tag_entry::{
    Part,
    Section,
    StandardEntry,
    content_advisory_text,
    entry,
    yes_no,
};
/// Standard tags whose home is the comments part;
/// others return `None`.
pub(crate) fn standard_tag_in_comments(
    standard: &symphonia::core::meta::StandardTag,
) -> Option<StandardEntry> {
    return match standard {
        symphonia::core::meta::StandardTag::ChapterTitle(v) => Some(entry(Section::Comments, "Chapter title", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Comment(v) => Some(entry(Section::Comments, "Comment", v.to_string(), true, Part::Plain)),
        symphonia::core::meta::StandardTag::Description(v) => Some(entry(Section::Comments, "Description", v.to_string(), true, Part::Plain)),
        symphonia::core::meta::StandardTag::Lyrics(v) => Some(entry(Section::Comments, "Lyrics", v.to_string(), true, Part::Plain)),
        symphonia::core::meta::StandardTag::PodcastDescription(v) => Some(entry(Section::Comments, "Podcast description", v.to_string(), true, Part::Plain)),
        symphonia::core::meta::StandardTag::Summary(v) => Some(entry(Section::Comments, "Summary", v.to_string(), true, Part::Plain)),
        symphonia::core::meta::StandardTag::Synopsis(v) => Some(entry(Section::Comments, "Synopsis", v.to_string(), true, Part::Plain)),
        symphonia::core::meta::StandardTag::Thanks(v) => Some(entry(Section::Comments, "Thanks", v.to_string(), true, Part::Plain)),
        _ => None,
    };
}
