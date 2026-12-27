//! Places every standard tag in a section of the D188 list and gives its value as text.

/// Import the content advisory type from symphonia's metadata module.
use symphonia::core::meta::ContentAdvisory;
/// Import the standard tag type that this module classifies.
use symphonia::core::meta::StandardTag;

/// Import the comments tag table.
use crate::standard_tags_comments::standard_tag_in_comments;
/// Import the file tag table.
use crate::standard_tags_file::standard_tag_in_file;
/// Import the levels tag table.
use crate::standard_tags_levels::standard_tag_in_writtenlevels;
/// Import the links tag table.
use crate::standard_tags_links::standard_tag_in_links;
/// Import the people tag table.
use crate::standard_tags_people::standard_tag_in_people;
/// Import the recording tag table.
use crate::standard_tags_recording::standard_tag_in_recording;
/// Import the release tag table.
use crate::standard_tags_release::standard_tag_in_release;

/// Which part of the D188 list a tag belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Section {
    /// The recording's own rows,
    /// without a heading.
    Recording,
    /// The File group.
    File,
    /// The People group.
    People,
    /// The Release group.
    Release,
    /// The levels written in the file.
    WrittenLevels,
    /// Comments and lyrics.
    Comments,
    /// Links and numbers.
    Links,
    /// Other tags.
    Other,
}

/// The role a value plays when rows of one tag are put together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// A plain value.
    Plain,
    /// A track number in a track pair.
    TrackNumber,
    /// A track total in a track pair.
    TrackTotal,
    /// A disc number in a disc pair.
    DiscNumber,
    /// A disc total in a disc pair.
    DiscTotal,
    /// A movement number in a movement pair.
    MovementNumber,
    /// A movement total in a movement pair.
    MovementTotal,
    /// A part number in a part pair.
    PieceNumber,
    /// A part total in a part pair.
    PieceTotal,
    /// A volume number in a volume pair.
    VolumeNumber,
    /// A volume total in a volume pair.
    VolumeTotal,
    /// A TV season number in a season pair.
    SeasonNumber,
    /// A TV season total in a season pair.
    SeasonTotal,
    /// A TV episode number in an episode pair.
    EpisodeNumber,
    /// A TV episode total in an episode pair.
    EpisodeTotal,
    /// A release or recording date.
    Date {
        /// Larger ranks are more exact.
        rank: u8,
    },
    /// An original date.
    OriginalDate {
        /// Larger ranks are more exact.
        rank: u8,
    },
}

/// One standard tag placed in a section with its finished text.
#[derive(Clone, Debug)]
pub(crate) struct StandardEntry {
    /// Which group of the list holds it.
    pub(crate) section: Section,
    /// Its plain English label.
    pub(crate) label: &'static str,
    /// Its value as shown.
    pub(crate) value: String,
    /// Whether the text stands below its label over the whole width.
    pub(crate) stands_below: bool,
    /// How its value joins its row with other values of the same tag.
    pub(crate) part: Part,
}

/// Builds a standard entry.
pub(crate) fn entry(
    section: Section,
    label: &'static str,
    value: String,
    stands_below: bool,
    part: Part,
) -> StandardEntry {
    return StandardEntry {
        section,
        label,
        value,
        stands_below,
        part,
    };
}

/// Builds a plain one-line standard entry inside some section.
pub(crate) fn plain(
    section: Section,
    label: &'static str,
    value: impl Into<String>,
) -> Option<StandardEntry> {
    return Some(entry(section, label, value.into(), false, Part::Plain));
}

/// Writes a parts-per-million rating as an app percentage.
pub(crate) fn rating_text(ppm: u32) -> String {
    let percent = f64::from(ppm) / 10_000.0;
    if percent.fract() == 0.0 {
        return format!("{percent:.0}%");
    }
    return format!("{percent:.1}%");
}

/// Writes a true or false value as Yes or No.
pub(crate) fn yes_no(value: bool) -> String {
    if value {
        return "Yes".to_string();
    }
    return "No".to_string();
}

/// Writes a content advisory in plain English.
pub(crate) fn content_advisory_text(advisory: &ContentAdvisory) -> String {
    return match advisory {
        ContentAdvisory::None => "None".to_string(),
        ContentAdvisory::Explicit => "Explicit".to_string(),
        ContentAdvisory::Censored => "Censored".to_string(),
    };
}

/// Finds the place and text of a standard tag;
/// an unknown tag returns `None` and goes to Other tags.
pub(crate) fn standard_tag_entry(standard: &StandardTag) -> Option<StandardEntry> {
    if let Some(found) = standard_tag_in_recording(standard) {
        return Some(found);
    }
    if let Some(found) = standard_tag_in_file(standard) {
        return Some(found);
    }
    if let Some(found) = standard_tag_in_people(standard) {
        return Some(found);
    }
    if let Some(found) = standard_tag_in_release(standard) {
        return Some(found);
    }
    if let Some(found) = standard_tag_in_writtenlevels(standard) {
        return Some(found);
    }
    if let Some(found) = standard_tag_in_comments(standard) {
        return Some(found);
    }
    if let Some(found) = standard_tag_in_links(standard) {
        return Some(found);
    }
    return None;
}
