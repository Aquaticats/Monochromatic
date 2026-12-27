//! Sorts the file's tags into the row bags of their D188 sections,
//! pairing track,
//! disc and movement numbers.

/// Import the public row types.
use crate::public_types::FactGroup;
/// Import the public row type.
use crate::public_types::FactRow;
/// Import the row bag that merges duplicate values.
use crate::row_bag::RowBag;
/// Import the tag record type.
use crate::tags::TagRecord;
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
    "Part",
    "Volume",
    "TV season",
    "TV episode",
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
    "Distributor",
    "Production studio",
];

/// Numbers and totals for one paired row.
#[derive(Default)]
struct PairValues {
    /// Numbers found in any tag.
    numbers: Vec<String>,
    /// Totals found in any tag.
    totals: Vec<String>,
}

/// Every paired row a tag can fill.
#[derive(Default)]
struct Pairs {
    /// Track number and total.
    track: PairValues,
    /// Disc number and total.
    disc: PairValues,
    /// Movement number and total.
    movement: PairValues,
    /// Part number and total.
    part: PairValues,
    /// Volume number and total.
    volume: PairValues,
    /// TV season number and total.
    season: PairValues,
    /// TV episode number and total.
    episode: PairValues,
}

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
    /// Paired tag numbers and totals.
    pairs: Pairs,
    /// Movement names found in any tag.
    movement_names: Vec<String>,
}

/// Sorts every tag record into its section and its pair,
/// date or other row.
pub(crate) fn gather_tags(records: &[TagRecord]) -> Gathered {
    let mut gathered = Gathered::default();
    for record in records.iter().filter(|record| {
        return !record.from_id3v1;
    }) {
        place_record(&mut gathered, record);
    }
    for record in records.iter().filter(|record| {
        return record.from_id3v1;
    }) {
        place_id3v1_record(&mut gathered, record);
    }
    let recording_pairs = [
        ("Track", &gathered.pairs.track),
        ("Disc", &gathered.pairs.disc),
    ];
    for (label, pair) in recording_pairs {
        if let Some(value) = pair_text(&pair.numbers, &pair.totals) {
            gathered.recording.add_value(label, &value, false);
        }
    }
    let release_pairs = [
        ("Part", &gathered.pairs.part),
        ("Volume", &gathered.pairs.volume),
        ("TV season", &gathered.pairs.season),
        ("TV episode", &gathered.pairs.episode),
    ];
    for (label, pair) in release_pairs {
        if let Some(value) = pair_text(&pair.numbers, &pair.totals) {
            gathered.release.add_value(label, &value, false);
        }
    }
    return gathered;
}

/// Places one non-ID3v1 record into its row.
fn place_record(gathered: &mut Gathered, record: &TagRecord) {
    let Some(standard) = record.standard.as_ref() else {
        gathered.other.add_value(&record.raw_key, &record.raw_text, false);
        return;
    };
    let Some(entry) = standard_tag_entry(standard) else {
        gathered.other.add_value(&record.raw_key, &record.raw_text, false);
        return;
    };
    apply_entry(gathered, entry, &record.raw_text);
}

/// Places an ID3v1 record only when no other tag filled its label.
fn place_id3v1_record(gathered: &mut Gathered, record: &TagRecord) {
    let entry = record
        .standard
        .as_ref()
        .and_then(standard_tag_entry);
    let Some(entry) = entry else {
        if !gathered.other.has_label(&record.raw_key) {
            gathered.other.add_value(&record.raw_key, &record.raw_text, false);
        }
        return;
    };
    if !entry_is_filled(gathered, &entry) {
        apply_entry(gathered, entry, &record.raw_text);
    }
}

/// Says whether another tag already filled the row this entry names.
fn entry_is_filled(gathered: &Gathered, entry: &StandardEntry) -> bool {
    let pair = match entry.part {
        Part::TrackNumber | Part::TrackTotal => Some(&gathered.pairs.track),
        Part::DiscNumber | Part::DiscTotal => Some(&gathered.pairs.disc),
        Part::MovementNumber | Part::MovementTotal => Some(&gathered.pairs.movement),
        Part::PartNumber | Part::PartTotal => Some(&gathered.pairs.part),
        Part::VolumeNumber | Part::VolumeTotal => Some(&gathered.pairs.volume),
        Part::SeasonNumber | Part::SeasonTotal => Some(&gathered.pairs.season),
        Part::EpisodeNumber | Part::EpisodeTotal => Some(&gathered.pairs.episode),
        _ => None,
    };
    if let Some(values) = pair {
        return !values.numbers.is_empty() || !values.totals.is_empty();
    }
    return match entry.part {
        Part::Date(_) => gathered.recording.has_label(entry.label),
        Part::OriginalDate(_) => gathered.release.has_label(entry.label),
        _ => plain_is_filled(gathered, entry),
    };
}

/// Says whether a plain label already has a row or value.
fn plain_is_filled(gathered: &Gathered, entry: &StandardEntry) -> bool {
    if entry.section == Section::Release && entry.label == "Movement name" {
        return !gathered.movement_names.is_empty();
    }
    return bag_for_section(gathered, entry.section).has_label(entry.label);
}

/// Borrows the row bag of one section.
fn bag_for_section(gathered: &Gathered, section: Section) -> &RowBag {
    return match section {
        Section::Recording => &gathered.recording,
        Section::File => &gathered.file_tags,
        Section::People => &gathered.people,
        Section::Release => &gathered.release,
        Section::WrittenLevels => &gathered.levels,
        Section::Comments => &gathered.comments,
        Section::Links => &gathered.links,
        Section::Other => &gathered.other,
    };
}

/// Applies one resolved standard entry to its pair,
/// date or plain row.
fn apply_entry(gathered: &mut Gathered, entry: StandardEntry, raw_text: &str) {
    match entry.part {
        Part::TrackNumber => push_unique(&mut gathered.pairs.track.numbers, &entry.value),
        Part::TrackTotal => push_unique(&mut gathered.pairs.track.totals, &entry.value),
        Part::DiscNumber => push_unique(&mut gathered.pairs.disc.numbers, &entry.value),
        Part::DiscTotal => push_unique(&mut gathered.pairs.disc.totals, &entry.value),
        Part::MovementNumber => {
            push_unique(&mut gathered.pairs.movement.numbers, &entry.value);
        }
        Part::MovementTotal => {
            push_unique(&mut gathered.pairs.movement.totals, &entry.value);
        }
        Part::PartNumber => push_unique(&mut gathered.pairs.part.numbers, &entry.value),
        Part::PartTotal => push_unique(&mut gathered.pairs.part.totals, &entry.value),
        Part::VolumeNumber => push_unique(&mut gathered.pairs.volume.numbers, &entry.value),
        Part::VolumeTotal => push_unique(&mut gathered.pairs.volume.totals, &entry.value),
        Part::SeasonNumber => push_unique(&mut gathered.pairs.season.numbers, &entry.value),
        Part::SeasonTotal => push_unique(&mut gathered.pairs.season.totals, &entry.value),
        Part::EpisodeNumber => push_unique(&mut gathered.pairs.episode.numbers, &entry.value),
        Part::EpisodeTotal => push_unique(&mut gathered.pairs.episode.totals, &entry.value),
        Part::Date(rank) => gathered.recording.add_ranked(entry.label, &entry.value, rank),
        Part::OriginalDate(rank) => gathered.release.add_ranked(entry.label, &entry.value, rank),
        Part::Plain => place_plain(gathered, entry, raw_text),
    }
}

/// Places a plain tag value into the row bag of its section.
fn place_plain(gathered: &mut Gathered, entry: StandardEntry, raw_text: &str) {
    let value = if entry.value.is_empty() {
        raw_text
    } else {
        entry.value.as_str()
    };
    if entry.section == Section::Release && entry.label == "Movement name" {
        push_unique(&mut gathered.movement_names, &clean_text(value));
        return;
    }
    let bag = match entry.section {
        Section::Recording => &mut gathered.recording,
        Section::File => &mut gathered.file_tags,
        Section::People => &mut gathered.people,
        Section::Release => &mut gathered.release,
        Section::WrittenLevels => &mut gathered.levels,
        Section::Comments => &mut gathered.comments,
        Section::Links => &mut gathered.links,
        Section::Other => &mut gathered.other,
    };
    bag.add_value(entry.label, value, entry.stands_below);
}

/// Pushes a cleaned value once into a list.
fn push_unique(values: &mut Vec<String>, value: &str) {
    let cleaned = clean_text(value);
    if !cleaned.is_empty() && !values.contains(&cleaned) {
        values.push(cleaned);
    }
}

/// Joins numbers and totals into one row value.
pub(crate) fn pair_text(numbers: &[String], totals: &[String]) -> Option<String> {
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
    let pair = pair_text(&gathered.pairs.movement.numbers, &gathered.pairs.movement.totals);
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
