//! Standard tags placed in the writtenlevels part of the list.
/// Helpers shared by the standard tag tables.
use crate::standard_tag_entry::{
    Section,
    StandardEntry,
    plain,
};
/// Import the standard tag type from symphonia.
use symphonia::core::meta::StandardTag;
/// Standard tags whose home is the writtenlevels part;
/// others return `None`.
pub(crate) fn standard_tag_in_writtenlevels(standard: &StandardTag) -> Option<StandardEntry> {
    return match standard {
        StandardTag::Mp3GainAlbumMinMax(v) => {
            plain(Section::WrittenLevels, "MP3Gain album", v.to_string())
        }
        StandardTag::Mp3GainMinMax(v) => plain(Section::WrittenLevels, "MP3Gain", v.to_string()),
        StandardTag::Mp3GainUndo(v) => plain(Section::WrittenLevels, "MP3Gain undo", v.to_string()),
        StandardTag::ReplayGainAlbumGain(v) => plain(
            Section::WrittenLevels,
            "ReplayGain album gain",
            v.to_string(),
        ),
        StandardTag::ReplayGainAlbumPeak(v) => plain(
            Section::WrittenLevels,
            "ReplayGain album peak",
            v.to_string(),
        ),
        StandardTag::ReplayGainAlbumRange(v) => plain(
            Section::WrittenLevels,
            "ReplayGain album range",
            v.to_string(),
        ),
        StandardTag::ReplayGainReferenceLoudness(v) => plain(
            Section::WrittenLevels,
            "ReplayGain reference loudness",
            v.to_string(),
        ),
        StandardTag::ReplayGainTrackGain(v) => plain(
            Section::WrittenLevels,
            "ReplayGain track gain",
            v.to_string(),
        ),
        StandardTag::ReplayGainTrackPeak(v) => plain(
            Section::WrittenLevels,
            "ReplayGain track peak",
            v.to_string(),
        ),
        StandardTag::ReplayGainTrackRange(v) => plain(
            Section::WrittenLevels,
            "ReplayGain track range",
            v.to_string(),
        ),
        _ => None,
    };
}
