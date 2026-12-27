//! Standard tags placed in the comments part of the list.
/// Helpers shared by the standard tag tables.
use crate::standard_tag_entry::{
    Part,
    Section,
    StandardEntry,
    entry,
    plain,
};
/// Import the standard tag type from symphonia.
use symphonia::core::meta::StandardTag;
/// Standard tags whose home is the comments part;
/// others return `None`.
pub(crate) fn standard_tag_in_comments(standard: &StandardTag) -> Option<StandardEntry> {
    return match standard {
        StandardTag::ChapterTitle(v) => plain(Section::Comments, "Chapter title", v.to_string()),
        StandardTag::Comment(v) => Some(entry(
            Section::Comments,
            "Comment",
            v.to_string(),
            true,
            Part::Plain,
        )),
        StandardTag::Description(v) => Some(entry(
            Section::Comments,
            "Description",
            v.to_string(),
            true,
            Part::Plain,
        )),
        StandardTag::Lyrics(v) => Some(entry(
            Section::Comments,
            "Lyrics",
            v.to_string(),
            true,
            Part::Plain,
        )),
        StandardTag::PodcastDescription(v) => Some(entry(
            Section::Comments,
            "Podcast description",
            v.to_string(),
            true,
            Part::Plain,
        )),
        StandardTag::Summary(v) => Some(entry(
            Section::Comments,
            "Summary",
            v.to_string(),
            true,
            Part::Plain,
        )),
        StandardTag::Synopsis(v) => Some(entry(
            Section::Comments,
            "Synopsis",
            v.to_string(),
            true,
            Part::Plain,
        )),
        StandardTag::Thanks(v) => Some(entry(
            Section::Comments,
            "Thanks",
            v.to_string(),
            true,
            Part::Plain,
        )),
        _ => None,
    };
}
