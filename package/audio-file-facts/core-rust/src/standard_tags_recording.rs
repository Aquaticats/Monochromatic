//! Standard tags placed in the recording part of the list.
/// Helpers shared by the standard tag tables.
use crate::standard_tag_entry::{
    Part,
    Section,
    StandardEntry,
    content_advisory_text,
    entry,
    yes_no,
};
/// Standard tags whose home is the recording part;
/// others return `None`.
pub(crate) fn standard_tag_in_recording(
    standard: &symphonia::core::meta::StandardTag,
) -> Option<StandardEntry> {
    return match standard {
        symphonia::core::meta::StandardTag::Album(v) => Some(entry(Section::Recording, "Album", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::AlbumArtist(v) => Some(entry(Section::Recording, "Album artist", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Artist(v) => Some(entry(Section::Recording, "Artist", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::DiscNumber(v) => Some(entry(Section::Recording, "Disc", v.to_string(), false, Part::DiscNumber)),
        symphonia::core::meta::StandardTag::DiscTotal(v) => Some(entry(Section::Recording, "Disc", v.to_string(), false, Part::DiscTotal)),
        symphonia::core::meta::StandardTag::Genre(v) => Some(entry(Section::Recording, "Genre", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::RecordingDate(v) => Some(entry(Section::Recording, "Date", v.to_string(), false, Part::Date(3))),
        symphonia::core::meta::StandardTag::RecordingTime(v) => Some(entry(Section::Recording, "Date", v.to_string(), false, Part::Date(4))),
        symphonia::core::meta::StandardTag::RecordingYear(v) => Some(entry(Section::Recording, "Date", v.to_string(), false, Part::Date(1))),
        symphonia::core::meta::StandardTag::ReleaseDate(v) => Some(entry(Section::Recording, "Date", v.to_string(), false, Part::Date(5))),
        symphonia::core::meta::StandardTag::ReleaseTime(v) => Some(entry(Section::Recording, "Date", v.to_string(), false, Part::Date(6))),
        symphonia::core::meta::StandardTag::ReleaseYear(v) => Some(entry(Section::Recording, "Date", v.to_string(), false, Part::Date(2))),
        symphonia::core::meta::StandardTag::TrackNumber(v) => Some(entry(Section::Recording, "Track", v.to_string(), false, Part::TrackNumber)),
        symphonia::core::meta::StandardTag::TrackSubtitle(v) => Some(entry(Section::Recording, "Subtitle", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::TrackTitle(v) => Some(entry(Section::Recording, "Title", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::TrackTotal(v) => Some(entry(Section::Recording, "Track", v.to_string(), false, Part::TrackTotal)),
        symphonia::core::meta::StandardTag::Version(v) => Some(entry(Section::Recording, "Version", v.to_string(), false, Part::Plain)),
        _ => None,
    };
}
