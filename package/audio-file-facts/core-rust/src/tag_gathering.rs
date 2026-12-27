//! Sorts the file's tags into the row bags of their D188 sections,
//! pairing track,
//! disc and movement numbers.

/// Import the audio facts type.
use crate::public_types::AudioFileFacts;
/// Import the public row types.
use crate::public_types::FactGroup;
/// Import the public row type.
use crate::public_types::FactRow;
/// Import the row bag that merges duplicate values.
use crate::row_bag::RowBag;
/// Import the standard tag entry resolver.
use crate::standard_tag_entry::Part;
/// Import the standard tag entry resolver.
use crate::standard_tag_entry::Section;
/// Import the standard tag entry resolver.
use crate::standard_tag_entry::StandardEntry;
/// Import the standard tag entry resolver.
use crate::standard_tag_entry::standard_tag_entry;
/// Import the text cleaner.
use crate::words::clean_text;

/// The order of the recording's own rows.
pub(crate) const RECORDING_ORDER: &[&str] = &[
    "Title",
    "Subtitle",
    "Version",
    "Artist",
    "Album",
    "Album artist",
    "Track",
    "Disc",
    "Date",
    "Genre",
];
/// The order of the File rows after the size and dates.
pub(crate) const FILE_ORDER: &[&str] = &["Encoder", "Encoder settings", "Encoded by"];
/// The order of the People rows.
pub(crate) const PEOPLE_ORDER: &[&str] = &[
    "Composer",
    "Lyricist",
    "Writer",
    "Arranger",
    "Conductor",
    "Ensemble",
    "Soloist",
    "Performer",
    "Remixer",
    "Producer",
    "Engineer",
];
/// The order of the Release rows.
pub(crate) const RELEASE_ORDER: &[&str] = &[
    "Work",
    "Movement",
    "Label",
    "Catalog number",
    "Original date",
    "Original artist",
    "Original album",
    "Country",
    "Medium",
    "Type",
    "Copyright",
    "License",
    "Language",
    "Mood",
    "Tempo",
    "Key",
    "Grouping",
    "Rating",
];

/// Rows that were gathered from the file's tags before being turned into groups.
#[derive(Default)]
pub(crate) struct Gathered {
    /// Rows of the recording itself.
    pub(crate) recording: RowBag,
    /// Rows of the People group.
    pub(crate) people: RowBag,
    /// Rows of the Release group.
    pub(crate) release: RowBag,
    /// Rows of levels written in the file.
    pub(crate) levels: RowBag,
    /// Rows of comments and lyrics.
    pub(crate) comments: RowBag,
    /// Rows of links and numbers.
    pub(crate) links: RowBag,
    /// Rows of the File group that come from tags.
    pub(crate) file_tags: RowBag,
    /// Rows of other tags.
    pub(crate) other: RowBag,
    /// Track numbers found in any tag.
    track_numbers: Vec<String>,
    /// Track totals found in any tag.
    track_totals: Vec<String>,
    /// Disc numbers found in any tag.
    disc_numbers: Vec<String>,
    /// Disc totals found in any tag.
    disc_totals: Vec<String>,
    /// Movement numbers found in any tag.
    movement_numbers: Vec<String>,
    /// Movement totals found in any tag.
    movement_totals: Vec<String>,
    /// Movement names found in any tag.
    movement_names: Vec<String>,
}

/// Sorts every tag record into its section and its pair,
/// date or other row.
pub(crate) fn gather_tags(facts: &AudioFileFacts) -> Gathered {
    let mut gathered = Gathered::default();
    for record in facts.tag_records.iter() {
        let Some(standard) = record.standard.as_ref() else {
            gathered.other.add_value(&record.raw_key, &record.raw_text, false);
            continue;
        };
        let Some(entry) = standard_tag_entry(standard) else {
            gathered.other.add_value(&record.raw_key, &record.raw_text, false);
            continue;
        };
        match entry.part {
            Part::TrackNumber => push_unique(&mut gathered.track_numbers, &entry.value),
            Part::TrackTotal => push_unique(&mut gathered.track_totals, &entry.value),
            Part::DiscNumber => push_unique(&mut gathered.disc_numbers, &entry.value),
            Part::DiscTotal => push_unique(&mut gathered.disc_totals, &entry.value),
            Part::MovementNumber => push_unique(&mut gathered.movement_numbers, &entry.value),
            Part::MovementTotal => push_unique(&mut gathered.movement_totals, &entry.value),
            Part::Date(rank) => gathered.recording.add_ranked(entry.label, &entry.value, rank),
            Part::OriginalDate(rank) => gathered.release.add_ranked(entry.label, &entry.value, rank),
            Part::Plain => place_plain(&mut gathered, entry, &record.raw_text),
        }
    }
    add_pair_row(
        &mut gathered.recording,
        "Track",
        &gathered.track_numbers,
        &gathered.track_totals,
    );
    add_pair_row(
        &mut gathered.recording,
        "Disc",
        &gathered.disc_numbers,
        &gathered.disc_totals,
    );
    return gathered;
}

/// Places a plain tag value into the row bag of its section.
fn place_plain(gathered: &mut Gathered, entry: StandardEntry, raw_text: &str) {
    let value = if entry.value.is_empty() {
        raw_text
    } else {
        entry.value.as_str()
    };
    match entry.section {
        Section::Recording => gathered
            .recording
            .add_value(entry.label, value, entry.stands_below),
        Section::File => gathered
            .file_tags
            .add_value(entry.label, value, entry.stands_below),
        Section::People => gathered
            .people
            .add_value(entry.label, value, entry.stands_below),
        Section::Release => {
            if entry.label == "Movement name" {
                push_unique(&mut gathered.movement_names, &clean_text(value));
                return;
            }
            gathered
                .release
                .add_value(entry.label, value, entry.stands_below);
        }
        Section::WrittenLevels => gathered
            .levels
            .add_value(entry.label, value, entry.stands_below),
        Section::Comments => gathered
            .comments
            .add_value(entry.label, value, entry.stands_below),
        Section::Links => gathered.links.add_value(entry.label, value, entry.stands_below),
    }
}

/// Pushes a cleaned value once into a list.
fn push_unique(values: &mut Vec<String>, value: &str) {
    let cleaned = clean_text(value);
    if !cleaned.is_empty() && !values.contains(&cleaned) {
        values.push(cleaned);
    }
}

/// Adds a pair row such as Track or Disc when either side has a value.
fn add_pair_row(bag: &mut RowBag, label: &str, numbers: &[String], totals: &[String]) {
    let value = pair_text(numbers, totals);
    if let Some(pair_value) = value {
        bag.add_value(label, &pair_value, false);
    }
}

/// Joins numbers and totals into one row value.
fn pair_text(numbers: &[String], totals: &[String]) -> Option<String> {
    if numbers.is_empty() && totals.is_empty() {
        return None;
    }
    let number_part = numbers.join(", ");
    let total_part = totals.join(", ");
    if number_part.is_empty() {
        return Some(total_part);
    }
    if total_part.is_empty() {
        return Some(number_part);
    }
    return Some(format!("{number_part} of {total_part}"));
}

/// Builds the recording's own rows with no heading.
pub(crate) fn recording_group(gathered: &Gathered) -> FactGroup {
    return FactGroup {
        heading: String::new(),
        rows: gathered.recording.rows_in_order(RECORDING_ORDER),
    };
}

/// Builds the Release rows,
/// including the movement pair and any movement names.
pub(crate) fn release_rows(gathered: &Gathered) -> Vec<FactRow> {
    let mut rows: Vec<FactRow> = gathered.release.rows_in_order(RELEASE_ORDER);
    let names: Vec<String> = gathered
        .movement_names
        .iter()
        .map(|name| {
            return clean_text(name);
        })
        .collect();
    let pair = pair_text(&gathered.movement_numbers, &gathered.movement_totals);
    let movement_value = match (names.is_empty(), pair) {
        (true, None) => None,
        (true, Some(pair_value)) => Some(pair_value),
        (false, None) => Some(names.join("; ")),
        (false, Some(pair_value)) => {
            let mut parts = names;
            parts.push(pair_value);
            Some(parts.join("; "))
        }
    };
    if let Some(value) = movement_value {
        rows.push(FactRow {
            label: "Movement".to_string(),
            value,
            stands_below_its_label: false,
        });
        rows.sort_by_key(|row| {
            let rank = RELEASE_ORDER
                .iter()
                .position(|label| {
                    return *label == row.label;
                })
                .unwrap_or(RELEASE_ORDER.len());
            return rank;
        });
    }
    return rows;
}
