//! Standard tags placed in the writtenlevels part of the list.
/// Helpers shared by the standard tag tables.
use crate::standard_tag_entry::{
    Part,
    Section,
    StandardEntry,
    content_advisory_text,
    entry,
    yes_no,
};
/// Standard tags whose home is the writtenlevels part;
/// others return `None`.
pub(crate) fn standard_tag_in_writtenlevels(
    standard: &symphonia::core::meta::StandardTag,
) -> Option<StandardEntry> {
    return match standard {
        symphonia::core::meta::StandardTag::Mp3GainAlbumMinMax(v) => Some(entry(Section::WrittenLevels, "MP3Gain album", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Mp3GainMinMax(v) => Some(entry(Section::WrittenLevels, "MP3Gain", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::Mp3GainUndo(v) => Some(entry(Section::WrittenLevels, "MP3Gain undo", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::ReplayGainAlbumGain(v) => Some(entry(Section::WrittenLevels, "ReplayGain album gain", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::ReplayGainAlbumPeak(v) => Some(entry(Section::WrittenLevels, "ReplayGain album peak", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::ReplayGainAlbumRange(v) => Some(entry(Section::WrittenLevels, "ReplayGain album range", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::ReplayGainReferenceLoudness(v) => Some(entry(Section::WrittenLevels, "ReplayGain reference loudness", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::ReplayGainTrackGain(v) => Some(entry(Section::WrittenLevels, "ReplayGain track gain", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::ReplayGainTrackPeak(v) => Some(entry(Section::WrittenLevels, "ReplayGain track peak", v.to_string(), false, Part::Plain)),
        symphonia::core::meta::StandardTag::ReplayGainTrackRange(v) => Some(entry(Section::WrittenLevels, "ReplayGain track range", v.to_string(), false, Part::Plain)),
        _ => None,
    };
}
