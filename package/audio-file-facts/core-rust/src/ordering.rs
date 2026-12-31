//! Builds the finished rows in the order of D188.

/// Import the chapter record type.
use crate::chapter_facts::ChapterFacts;
/// Import the picture record type.
use crate::picture_facts::PictureFacts;
/// Import the audio facts type.
use crate::public_types::AudioFileFacts;
/// Import the public group type.
use crate::public_types::FactGroup;
/// Import the public row type.
use crate::public_types::FactRow;
/// Import the app-known values type.
use crate::public_types::KnownByTheApp;
/// Import the prepared facts type.
use crate::public_types::PreparedFacts;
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
    bit_depth_text,
    bit_rate_bits_text,
    channels_text,
    format_time,
    frequency_text,
    human_size,
    single_line,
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

/// Builds the rows that depend on the file alone,
/// once,
/// and drops the raw tags.
pub(crate) fn finalize_facts(facts: &mut AudioFileFacts) {
    // A cue-sheet lead-out marker is a boundary rather than a playable chapter.
    facts.chapters.retain(|chapter| {
        return chapter.start_secs.is_finite()
            && chapter.start_secs >= 0.0
            && facts.duration_secs.is_none_or(|duration| {
                return duration - chapter.start_secs >= crate::chapter_facts::MIN_SOUND_LEFT_SECS;
            });
    });
    facts
        .chapters
        .sort_by(|a, b| return a.start_secs.total_cmp(&b.start_secs));
    let gathered = gather_tags(&facts.tag_records);
    let mut file_rows = picture_rows(&facts.pictures);
    file_rows.extend(gathered.file_tags.rows_in_order(FILE_ORDER));
    facts.prepared = PreparedFacts {
        recording: recording_group(&gathered).rows,
        file_rows,
        people: gathered.people.rows_in_order(PEOPLE_ORDER),
        release: release_rows(&gathered),
        levels: gathered.levels.rows_in_order(&[]),
        comments: gathered.comments.rows_in_order(&[]),
        chapters: chapter_rows(&facts.chapters),
        links: gathered.links.rows_in_order(&[]),
        other: gathered.other.rows_in_order(&[]),
    };
    facts.tag_records.clear();
}

/// The finished rows in the order of D188;
/// `None` for a file that could not be read.
pub fn ordered_groups(
    facts: Option<&AudioFileFacts>,
    app: &KnownByTheApp,
) -> Vec<FactGroup> {
    let mut groups: Vec<FactGroup> = Vec::new();
    match facts {
        Some(present) => {
            let prepared = &present.prepared;
            let duration_secs = duration_of(Some(present), app);
            let (sound_bit_rate, file_bit_rate) = bit_rates(Some(present), app, duration_secs);
            push_if_rows(&mut groups, "", prepared.recording.clone());
            groups.push(sound_group(
                Some(present),
                app,
                duration_secs,
                &sound_bit_rate,
            ));
            groups.push(file_group(
                app,
                &prepared.file_rows,
                file_bit_rate.as_deref(),
            ));
            push_if_rows(&mut groups, PEOPLE_HEADING, prepared.people.clone());
            push_if_rows(&mut groups, RELEASE_HEADING, prepared.release.clone());
            push_if_rows(&mut groups, LEVELS_HEADING, prepared.levels.clone());
            push_if_rows(&mut groups, COMMENTS_HEADING, prepared.comments.clone());
            push_if_rows(&mut groups, CHAPTERS_HEADING, prepared.chapters.clone());
            push_if_rows(&mut groups, LINKS_HEADING, prepared.links.clone());
            push_if_rows(&mut groups, OTHER_HEADING, prepared.other.clone());
        }
        None => {
            let duration_secs = duration_of(None, app);
            let (sound_bit_rate, file_bit_rate) = bit_rates(None, app, duration_secs);
            groups.push(sound_group(None, app, duration_secs, &sound_bit_rate));
            groups.push(file_group(app, &[], file_bit_rate.as_deref()));
        }
    }
    return groups;
}

/// Pushes a group only when it has rows.
fn push_if_rows(
    groups: &mut Vec<FactGroup>,
    heading: &str,
    rows: Vec<FactRow>,
) {
    if rows.is_empty() {
        return;
    }
    groups.push(FactGroup {
        heading: heading.to_string(),
        rows,
    });
}

/// The duration the Sound rows show:
/// the app's own when present,
/// else the file's.
fn duration_of(
    facts: Option<&AudioFileFacts>,
    app: &KnownByTheApp,
) -> Option<f64> {
    if app.duration_secs.is_some() {
        return app.duration_secs;
    }
    return match facts {
        Some(present) => present.duration_secs,
        None => None,
    };
}

/// The Sound group's bit rate and the File group's row with the whole file's rate for a moving picture.
fn bit_rates(
    facts: Option<&AudioFileFacts>,
    app: &KnownByTheApp,
    duration_secs: Option<f64>,
) -> (String, Option<String>) {
    let mut moving_picture = false;
    if let Some(present) = facts {
        moving_picture = present.has_moving_picture;
    }
    if moving_picture {
        let known_sound_rate = match facts {
            Some(present) => present.sound_bit_rate_bps,
            None => None,
        };
        if let Some(bits_per_second) = known_sound_rate {
            let text = match bit_rate_bits_text(bits_per_second) {
                Some(text) => text,
                None => "Unknown".to_string(),
            };
            return (text, None);
        }
        let file_rate = match (app.size_bytes, duration_secs) {
            (Some(size_bytes), Some(seconds)) => average_bit_rate(size_bytes, seconds),
            _ => None,
        };
        let file_text = match file_rate {
            Some(text) => text,
            None => "Unknown".to_string(),
        };
        return ("Unknown".to_string(), Some(file_text));
    }
    if let Some(present) = facts
        && let Some(bits_per_second) = present.sound_bit_rate_bps
    {
        let text = match bit_rate_bits_text(bits_per_second) {
            Some(text) => text,
            None => "Unknown".to_string(),
        };
        return (text, None);
    }
    let bit_rate = match (app.size_bytes, duration_secs) {
        (Some(size_bytes), Some(seconds)) => {
            let mut picture_bytes: usize = 0;
            if let Some(present) = facts {
                for picture in present.pictures.iter() {
                    picture_bytes += picture.bytes;
                }
            }
            let audio_bytes = size_bytes.saturating_sub(picture_bytes as u64);
            average_bit_rate(audio_bytes, seconds)
        }
        _ => None,
    };
    let text = match bit_rate {
        Some(text) => text,
        None => "Unknown".to_string(),
    };
    return (text, None);
}

/// Builds the Sound group;
/// empty fields say Unknown.
fn sound_group(
    facts: Option<&AudioFileFacts>,
    app: &KnownByTheApp,
    duration_secs: Option<f64>,
    bit_rate_text: &str,
) -> FactGroup {
    let mut rows: Vec<FactRow> = Vec::new();
    let format_value = match facts {
        Some(present) if !present.format_name.is_empty() => match present.bits_per_sample {
            Some(bits) => format!(
                "{}, {}",
                present.format_name,
                bit_depth_text(bits, present.float_bits)
            ),
            None => present.format_name.clone(),
        },
        _ => "Unknown".to_string(),
    };
    rows.push(simple_row("Format", &format_value));
    rows.push(simple_row("Bit rate", bit_rate_text));
    let sample_rate = match facts {
        Some(present) => present.sample_rate,
        None => None,
    };
    let rate_value = match sample_rate {
        Some(rate) => frequency_text(rate),
        None => "Unknown".to_string(),
    };
    rows.push(simple_row("Sample rate", &rate_value));
    let channel_count = match facts {
        Some(present) => present.channels,
        None => None,
    };
    let channels_value = match channel_count {
        Some(count) => channels_text(count),
        None => "Unknown".to_string(),
    };
    rows.push(simple_row("Channels", &channels_value));
    let duration_value = match duration_secs {
        Some(seconds) => format_time(seconds),
        None => "Unknown".to_string(),
    };
    rows.push(simple_row("Duration", &duration_value));
    rows.push(simple_row("True peak", &app.true_peak));
    rows.push(simple_row("Playback level", &app.playback_level));
    return FactGroup {
        heading: SOUND_HEADING.to_string(),
        rows,
    };
}

/// Builds the File group;
/// size and the dates the app knows always show.
fn file_group(
    app: &KnownByTheApp,
    file_rows: &[FactRow],
    bit_rate_with_the_picture: Option<&str>,
) -> FactGroup {
    let mut rows: Vec<FactRow> = Vec::new();
    let size_value = match app.size_bytes {
        Some(bytes) => human_size(bytes),
        None => "Unknown".to_string(),
    };
    rows.push(simple_row("File size", &size_value));
    if let Some(rate) = bit_rate_with_the_picture {
        rows.push(simple_row("Bit rate with the picture", rate));
    }
    rows.push(simple_row(
        "Modified",
        app.modified.as_deref().unwrap_or("Unknown"),
    ));
    if let Some(created) = app.created.as_deref() {
        rows.push(simple_row("Created", created));
    }
    rows.extend(file_rows.iter().cloned());
    return FactGroup {
        heading: FILE_HEADING.to_string(),
        rows,
    };
}

/// Builds one row for each picture from its facts only.
fn picture_rows(pictures: &[PictureFacts]) -> Vec<FactRow> {
    let mut rows: Vec<FactRow> = Vec::new();
    for picture in pictures.iter() {
        let mut parts: Vec<String> = Vec::new();
        if !picture.kind.is_empty() && picture.kind != "Picture" && picture.kind != "Other" {
            parts.push(picture.kind.clone());
        }
        parts.push(picture.format.clone());
        if let (Some(width), Some(height)) = (picture.width, picture.height) {
            parts.push(format!("{width} × {height}"));
        }
        parts.push(human_size(picture.bytes as u64));
        rows.push(simple_row("Picture", &parts.join(", ")));
    }
    return rows;
}

/// Builds one row per chapter:
/// its time as the label and its title or number as the value.
fn chapter_rows(chapters: &[ChapterFacts]) -> Vec<FactRow> {
    let mut rows: Vec<FactRow> = Vec::new();
    let mut number = 1;
    for chapter in chapters.iter() {
        let default_title = format!("Chapter {number}");
        rows.push(simple_row(
            &format_time(chapter.start_secs),
            chapter.title.as_deref().unwrap_or(&default_title),
        ));
        number += 1;
    }
    return rows;
}

/// Builds a one-line row whose text is cleaned.
fn simple_row(
    label: &str,
    value: &str,
) -> FactRow {
    return FactRow {
        label: label.to_string(),
        value: single_line(value),
        stands_below_its_label: false,
    };
}
