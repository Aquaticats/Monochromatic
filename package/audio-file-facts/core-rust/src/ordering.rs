//! Builds the finished rows in the order of D188.

/// Import the audio facts type.
use crate::public_types::AudioFileFacts;
/// Import the public group type.
use crate::public_types::FactGroup;
/// Import the public row type.
use crate::public_types::FactRow;
/// Import the app-known values type.
use crate::public_types::KnownByTheApp;
/// Import the row bag that merges duplicate values.
use crate::row_bag::RowBag;
/// Import the tag gathering helpers.
use crate::tag_gathering::{
    FILE_ORDER,
    PEOPLE_ORDER,
    gather_tags,
    recording_group,
    release_rows,
};
/// Import the number and text formatters.
use crate::words::{
    average_bit_rate,
    channels_text,
    clean_text,
    format_time,
    human_size,
};

/// Heading of the Sound group.
const SOUND_HEADING: &str = "Sound";
/// Heading of the File group.
const FILE_HEADING: &str = "File";
/// Heading of the People group.
const PEOPLE_HEADING: &str = "People";
/// Heading of the Release group.
const RELEASE_HEADING: &str = "Release";
/// Heading of the levels written in the file.
const LEVELS_HEADING: &str = "Levels written in the file";
/// Heading of comments and lyrics.
const COMMENTS_HEADING: &str = "Comments and lyrics";
/// Heading of chapters.
const CHAPTERS_HEADING: &str = "Chapters";
/// Heading of links and numbers.
const LINKS_HEADING: &str = "Links and numbers";
/// Heading of other tags.
const OTHER_HEADING: &str = "Other tags";

/// The finished rows in the order of D188;
/// `None` for a file that could not be read.
pub fn ordered_groups(facts: Option<&AudioFileFacts>, app: &KnownByTheApp) -> Vec<FactGroup> {
    let mut groups: Vec<FactGroup> = Vec::new();
    match facts {
        Some(present) => {
            let gathered = gather_tags(present);
            let recording = recording_group(&gathered);
            if !recording.rows.is_empty() {
                groups.push(recording);
            }
            groups.push(sound_group(Some(present), app));
            groups.push(file_group(Some(present), app, &gathered.file_tags));
            push_if_rows(
                &mut groups,
                PEOPLE_HEADING,
                gathered.people.rows_in_order(PEOPLE_ORDER),
            );
            push_if_rows(&mut groups, RELEASE_HEADING, release_rows(&gathered));
            push_if_rows(
                &mut groups,
                LEVELS_HEADING,
                gathered.levels.rows_in_order(&[]),
            );
            push_if_rows(
                &mut groups,
                COMMENTS_HEADING,
                gathered.comments.rows_in_order(&[]),
            );
            push_if_rows(&mut groups, CHAPTERS_HEADING, chapter_rows(present));
            push_if_rows(&mut groups, LINKS_HEADING, gathered.links.rows_in_order(&[]));
            push_if_rows(&mut groups, OTHER_HEADING, gathered.other.rows_in_order(&[]));
        }
        None => {
            groups.push(sound_group(None, app));
            groups.push(file_group(None, app, &RowBag::new()));
        }
    }
    return groups;
}

/// Pushes a group only when it has rows.
fn push_if_rows(groups: &mut Vec<FactGroup>, heading: &str, rows: Vec<FactRow>) {
    if rows.is_empty() {
        return;
    }
    groups.push(FactGroup {
        heading: heading.to_string(),
        rows,
    });
}

/// Builds the Sound group;
/// empty fields say Unknown.
fn sound_group(facts: Option<&AudioFileFacts>, app: &KnownByTheApp) -> FactGroup {
    let mut rows: Vec<FactRow> = Vec::new();
    let duration_secs = facts
        .and_then(|present| {
            return present.duration_secs.or(app.duration_secs);
        })
        .or(app.duration_secs);
    let format_value = match facts {
        Some(present) if !present.format_name.is_empty() => match present.bits_per_sample {
            Some(bits) => format!("{}, {}-bit", present.format_name, bits),
            None => present.format_name.clone(),
        },
        _ => "Unknown".to_string(),
    };
    rows.push(simple_row("Format", &format_value));
    let bit_rate = match (app.size_bytes, duration_secs) {
        (Some(size_bytes), Some(seconds)) => {
            let picture_bytes: usize = facts
                .map(|present| {
                    return present
                        .pictures
                        .iter()
                        .map(|picture| {
                            return picture.bytes;
                        })
                        .sum();
                })
                .unwrap_or(0);
            let audio_bytes = size_bytes.saturating_sub(picture_bytes as u64);
            average_bit_rate(audio_bytes, seconds)
        }
        _ => None,
    };
    rows.push(simple_row(
        "Bit rate",
        &bit_rate.unwrap_or_else(|| {
            return "Unknown".to_string();
        }),
    ));
    let rate_value = facts
        .and_then(|present| {
            return present.sample_rate;
        })
        .map(|rate| {
            return format!("{rate} Hz");
        })
        .unwrap_or_else(|| {
            return "Unknown".to_string();
        });
    rows.push(simple_row("Sample rate", &rate_value));
    let channels_value = facts
        .and_then(|present| {
            return present.channels;
        })
        .map(channels_text)
        .unwrap_or_else(|| {
            return "Unknown".to_string();
        });
    rows.push(simple_row("Channels", &channels_value));
    let duration_value = duration_secs.map(format_time).unwrap_or_else(|| {
        return "Unknown".to_string();
    });
    rows.push(simple_row("Duration", &duration_value));
    rows.push(simple_row("True peak", &app.true_peak));
    rows.push(simple_row("Playback level", &app.playback_level));
    return FactGroup {
        heading: SOUND_HEADING.to_string(),
        rows,
    };
}

/// Builds the File group;
/// size and dates always show.
fn file_group(facts: Option<&AudioFileFacts>, app: &KnownByTheApp, file_tags: &RowBag) -> FactGroup {
    let mut rows: Vec<FactRow> = Vec::new();
    let size_value = app.size_bytes.map(human_size).unwrap_or_else(|| {
        return "Unknown".to_string();
    });
    rows.push(simple_row("File size", &size_value));
    rows.push(simple_row(
        "Modified",
        app.modified.as_deref().unwrap_or("Unknown"),
    ));
    rows.push(simple_row(
        "Created",
        app.created.as_deref().unwrap_or("Unknown"),
    ));
    if let Some(present) = facts {
        for picture in present.pictures.iter() {
            let mut parts: Vec<String> = Vec::new();
            if !picture.kind.is_empty() && picture.kind != "Picture" {
                parts.push(picture.kind.clone());
            }
            parts.push(picture.format.clone());
            if let (Some(width), Some(height)) = (picture.width, picture.height) {
                parts.push(format!("{width} × {height}"));
            }
            parts.push(human_size(picture.bytes as u64));
            rows.push(simple_row("Picture", &parts.join(", ")));
        }
    }
    rows.extend(file_tags.rows_in_order(FILE_ORDER));
    return FactGroup {
        heading: FILE_HEADING.to_string(),
        rows,
    };
}

/// Builds one row per chapter:
/// its time as the label and its title as the value.
fn chapter_rows(facts: &AudioFileFacts) -> Vec<FactRow> {
    let mut rows: Vec<FactRow> = Vec::new();
    for chapter in facts.chapters.iter() {
        rows.push(simple_row(
            &format_time(chapter.start_secs),
            chapter.title.as_deref().unwrap_or("Unknown"),
        ));
    }
    return rows;
}

/// Builds a one-line row whose text is cleaned.
fn simple_row(label: &str, value: &str) -> FactRow {
    return FactRow {
        label: label.to_string(),
        value: clean_text(value),
        stands_below_its_label: false,
    };
}
