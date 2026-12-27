//! Standard tags placed in the recording part of the list.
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
/// Standard tags whose home is the recording part;
/// others return `None`.
pub(crate) fn standard_tag_in_recording(standard: &StandardTag) -> Option<StandardEntry> {
    return match standard {
        StandardTag::Album(v) => plain(Section::Recording, "Album", v.to_string()),
        StandardTag::AlbumArtist(v) => plain(Section::Recording, "Album artist", v.to_string()),
        StandardTag::Artist(v) => plain(Section::Recording, "Artist", v.to_string()),
        StandardTag::DiscNumber(v) => Some(entry(
            Section::Recording,
            "Disc",
            v.to_string(),
            false,
            Part::DiscNumber,
        )),
        StandardTag::DiscTotal(v) => Some(entry(
            Section::Recording,
            "Disc",
            v.to_string(),
            false,
            Part::DiscTotal,
        )),
        StandardTag::Genre(v) => plain(Section::Recording, "Genre", v.to_string()),
        StandardTag::RecordingDate(v) => Some(entry(
            Section::Recording,
            "Date",
            v.to_string(),
            false,
            Part::Date {
                rank: 3,
            },
        )),
        StandardTag::RecordingTime(v) => Some(entry(
            Section::Recording,
            "Date",
            v.to_string(),
            false,
            Part::Date {
                rank: 4,
            },
        )),
        StandardTag::RecordingYear(v) => Some(entry(
            Section::Recording,
            "Date",
            v.to_string(),
            false,
            Part::Date {
                rank: 1,
            },
        )),
        StandardTag::ReleaseDate(v) => Some(entry(
            Section::Recording,
            "Date",
            v.to_string(),
            false,
            Part::Date {
                rank: 5,
            },
        )),
        StandardTag::ReleaseTime(v) => Some(entry(
            Section::Recording,
            "Date",
            v.to_string(),
            false,
            Part::Date {
                rank: 6,
            },
        )),
        StandardTag::ReleaseYear(v) => Some(entry(
            Section::Recording,
            "Date",
            v.to_string(),
            false,
            Part::Date {
                rank: 2,
            },
        )),
        StandardTag::TrackNumber(v) => Some(entry(
            Section::Recording,
            "Track",
            v.to_string(),
            false,
            Part::TrackNumber,
        )),
        StandardTag::TrackSubtitle(v) => plain(Section::Recording, "Subtitle", v.to_string()),
        StandardTag::TrackTitle(v) => plain(Section::Recording, "Title", v.to_string()),
        StandardTag::TrackTotal(v) => Some(entry(
            Section::Recording,
            "Track",
            v.to_string(),
            false,
            Part::TrackTotal,
        )),
        StandardTag::Version(v) => plain(Section::Recording, "Version", v.to_string()),
        _ => None,
    };
}
