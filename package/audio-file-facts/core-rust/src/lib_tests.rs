//! Tests of the package over made-up tag lists and the shared words.

/// Import everything public under test.
use super::*;
/// Import the chapter record type.
use crate::chapter_facts::ChapterFacts;
/// Import the picture record type.
use crate::picture_facts::PictureFacts;
/// Import the tag record type.
use crate::tags::TagRecord;
/// Import the text helpers under test.
use crate::words::{
    average_bit_rate,
    channels_text,
    clean_text,
    codec_display_name,
    format_display_name,
    format_time,
    human_size,
    raw_value_text,
};
/// Import the standard tag type.
use symphonia::core::codecs::audio::well_known::CODEC_ID_OPUS;
/// Import the codec id type.
use symphonia::core::meta::RawValue;
/// Import the standard tag type.
use symphonia::core::meta::StandardTag;

/// A known-by-the-app value set with a size,
/// dates,
/// duration and finished level words.
fn app() -> KnownByTheApp {
    return KnownByTheApp {
        size_bytes: Some(1_000_000),
        modified: Some("2020-01-02 03:04".to_string()),
        created: Some("2020-01-01 00:00".to_string()),
        duration_secs: Some(100.0),
        true_peak: "-1.0 dBTP".to_string(),
        playback_level: "-2.0 dB".to_string(),
    };
}

/// An empty facts value with nothing known from the file.
fn empty_facts() -> AudioFileFacts {
    return AudioFileFacts::default();
}

/// One tag record with its file key and optional standard meaning.
fn record(raw_key: &str, raw_text: &str, standard: Option<StandardTag>) -> TagRecord {
    return TagRecord {
        raw_key: raw_key.to_string(),
        raw_text: raw_text.to_string(),
        standard,
    };
}

/// Finds one row among all groups by its heading and label.
fn find_row<'a>(groups: &'a [FactGroup], heading: &str, label: &str) -> Option<&'a FactRow> {
    for group in groups.iter() {
        if group.heading == heading {
            for row in group.rows.iter() {
                if row.label == label {
                    return Some(row);
                }
            }
        }
    }
    return None;
}

/// A broken file reads as None and still gives Sound and File groups with Unknown rows.
#[test]
fn a_broken_file_gives_unknown_sound_and_file_rows() {
    let source = Box::new(std::io::Cursor::new(b"not a sound file".to_vec()));
    let facts = read_facts(source, Some("flac"));
    assert!(facts.is_none());
    let app = KnownByTheApp {
        size_bytes: None,
        modified: None,
        created: None,
        duration_secs: None,
        true_peak: "Not measured yet".to_string(),
        playback_level: "Not measured yet".to_string(),
    };
    let groups = ordered_groups(facts.as_ref(), &app);
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].heading, "Sound");
    assert_eq!(groups[1].heading, "File");
    assert_eq!(groups[0].rows[0].value, "Unknown");
    assert_eq!(groups[0].rows[6].value, "Not measured yet");
}

/// The recording and every section appear in D188 order with the expected rows.
#[test]
fn groups_follow_d188_order_and_rows() {
    let mut facts = empty_facts();
    facts.format_name = "FLAC".to_string();
    facts.bits_per_sample = Some(24);
    facts.sample_rate = Some(48_000);
    facts.channels = Some(2);
    facts.duration_secs = Some(100.0);
    facts.tag_records.push(record("TIT2", "Song", Some(StandardTag::TrackTitle("Song".to_string().into()))));
    facts.tag_records.push(record("", "Sub", Some(StandardTag::TrackSubtitle("Sub".to_string().into()))));
    facts.tag_records.push(record("", "Live", Some(StandardTag::Version("Live".to_string().into()))));
    facts.tag_records.push(record("TPE1", "Artist", Some(StandardTag::Artist("Artist".to_string().into()))));
    facts.tag_records.push(record("TALB", "Album", Some(StandardTag::Album("Album".to_string().into()))));
    facts.tag_records.push(record("", "AA", Some(StandardTag::AlbumArtist("AA".to_string().into()))));
    facts.tag_records.push(record("TRCK", "4", Some(StandardTag::TrackNumber(4))));
    facts.tag_records.push(record("TRCK", "12", Some(StandardTag::TrackTotal(12))));
    facts.tag_records.push(record("TPOS", "1", Some(StandardTag::DiscNumber(1))));
    facts.tag_records.push(record("TPOS", "2", Some(StandardTag::DiscTotal(2))));
    facts.tag_records.push(record("", "2020-05-01", Some(StandardTag::ReleaseDate("2020-05-01".to_string().into()))));
    facts.tag_records.push(record("", "Rock", Some(StandardTag::Genre("Rock".to_string().into()))));
    facts.tag_records.push(record("", "Bach", Some(StandardTag::Composer("Bach".to_string().into()))));
    facts.tag_records.push(record("", "Label", Some(StandardTag::Label("Label".to_string().into()))));
    facts.tag_records.push(record("", "-5 dB", Some(StandardTag::ReplayGainTrackGain("-5 dB".to_string().into()))));
    facts.tag_records.push(record("", "line1\nline2\u{7}", Some(StandardTag::Comment("line1\nline2\u{7}".to_string().into()))));
    facts.tag_records.push(record("", "https://example.test", Some(StandardTag::Url("https://example.test".to_string().into()))));
    facts.tag_records.push(record("", "MP3", Some(StandardTag::Encoder("MP3".to_string().into()))));
    facts.tag_records.push(record("MYTAG", "raw", None));
    facts.tag_records.push(record("BLOB", "3 bytes", None));
    facts.pictures.push(PictureFacts {
        kind: "Front cover".to_string(),
        format: "JPEG".to_string(),
        width: Some(1000),
        height: Some(1000),
        bytes: 240 * 1024,
    });
    facts.chapters.push(ChapterFacts {
        start_secs: 3.0,
        title: Some("Intro".to_string()),
    });
    let groups = ordered_groups(Some(&facts), &app());
    let headings: Vec<String> = groups
        .iter()
        .map(|group| {
            return group.heading.clone();
        })
        .collect();
    assert_eq!(
        headings,
        vec![
            "",
            "Sound",
            "File",
            "People",
            "Release",
            "Levels written in the file",
            "Comments and lyrics",
            "Chapters",
            "Links and numbers",
            "Other tags",
        ]
    );
    let recording = &groups[0];
    assert_eq!(recording.rows[0].value, "Song");
    assert_eq!(recording.rows[6].value, "4 of 12");
    assert_eq!(recording.rows[7].value, "1 of 2");
    assert_eq!(recording.rows[8].value, "2020-05-01");
    assert_eq!(recording.rows[9].value, "Rock");
    assert_eq!(find_row(&groups, "Sound", "Format").map(row_text), Some("FLAC, 24-bit"));
    assert_eq!(find_row(&groups, "Sound", "Channels").map(row_text), Some("2 (stereo)"));
    assert_eq!(find_row(&groups, "File", "Encoder").map(row_text), Some("MP3"));
    assert_eq!(
        find_row(&groups, "File", "Picture").map(row_text),
        Some("Front cover, JPEG, 1000 × 1000, 240.0 KB")
    );
    let comment = find_row(&groups, "Comments and lyrics", "Comment").expect("comment row");
    assert_eq!(comment.value, "line1\nline2");
    assert!(comment.stands_below_its_label);
    assert_eq!(find_row(&groups, "Chapters", "0:03").map(row_text), Some("Intro"));
    assert_eq!(find_row(&groups, "Other tags", "MYTAG").map(row_text), Some("raw"));
    assert_eq!(find_row(&groups, "Other tags", "BLOB").map(row_text), Some("3 bytes"));
}

/// Equal values from two tag kinds stand once and differing values share one row.
#[test]
fn duplicate_and_multiple_values_merge() {
    let mut facts = empty_facts();
    facts.format_name = "MP3".to_string();
    facts.tag_records.push(record("TIT2", "Same", Some(StandardTag::TrackTitle("Same".to_string().into()))));
    facts.tag_records.push(record("TITLE", "Same", Some(StandardTag::TrackTitle("Same".to_string().into()))));
    facts.tag_records.push(record("TPE1", "One", Some(StandardTag::Artist("One".to_string().into()))));
    facts.tag_records.push(record("ARTIST", "Two", Some(StandardTag::Artist("Two".to_string().into()))));
    let groups = ordered_groups(Some(&facts), &app());
    assert_eq!(find_row(&groups, "", "Title").map(row_text), Some("Same"));
    assert_eq!(find_row(&groups, "", "Artist").map(row_text), Some("One; Two"));
}

/// Dates pick the most exact value and original dates and names go to Release.
#[test]
fn dates_and_original_values() {
    let mut facts = empty_facts();
    facts.format_name = "FLAC".to_string();
    facts.tag_records.push(record("", "2020", Some(StandardTag::ReleaseYear(2020))));
    facts.tag_records.push(record("", "2020", Some(StandardTag::ReleaseYear(2020))));
    facts.tag_records.push(record("", "2019-02-03", Some(StandardTag::RecordingDate("2019-02-03".to_string().into()))));
    facts.tag_records.push(record("", "2020-05-01", Some(StandardTag::ReleaseDate("2020-05-01".to_string().into()))));
    facts.tag_records.push(record("", "1998", Some(StandardTag::OriginalReleaseYear(1998))));
    facts.tag_records.push(record("", "1997-06-07", Some(StandardTag::OriginalRecordingDate("1997-06-07".to_string().into()))));
    facts.tag_records.push(record("", "Orig Artist", Some(StandardTag::OriginalArtist("Orig Artist".to_string().into()))));
    facts.tag_records.push(record("", "Orig Album", Some(StandardTag::OriginalAlbum("Orig Album".to_string().into()))));
    facts.tag_records.push(record("", "Adagio", Some(StandardTag::MovementName("Adagio".to_string().into()))));
    facts.tag_records.push(record("", "2", Some(StandardTag::MovementNumber(2))));
    facts.tag_records.push(record("", "4", Some(StandardTag::MovementTotal(4))));
    let groups = ordered_groups(Some(&facts), &app());
    assert_eq!(find_row(&groups, "", "Date").map(row_text), Some("2020-05-01"));
    assert_eq!(
        find_row(&groups, "Release", "Original date").map(row_text),
        Some("1997-06-07")
    );
    assert_eq!(
        find_row(&groups, "Release", "Original artist").map(row_text),
        Some("Orig Artist")
    );
    assert_eq!(
        find_row(&groups, "Release", "Movement").map(row_text),
        Some("Adagio; 2 of 4")
    );
}

/// Sound rows use the app's words and average bit rate skips picture bytes.
#[test]
fn sound_rows_and_bit_rate() {
    let mut facts = empty_facts();
    facts.format_name = "FLAC".to_string();
    facts.bits_per_sample = Some(24);
    facts.sample_rate = Some(48_000);
    facts.channels = Some(2);
    facts.duration_secs = Some(100.0);
    facts.pictures.push(PictureFacts {
        kind: "Front cover".to_string(),
        format: "JPEG".to_string(),
        width: None,
        height: None,
        bytes: 102_400,
    });
    let groups = ordered_groups(Some(&facts), &app());
    let sound = &groups[0];
    assert_eq!(sound.rows[0].value, "FLAC, 24-bit");
    assert_eq!(sound.rows[1].value, "72 kbit/s");
    assert_eq!(sound.rows[2].value, "48000 Hz");
    assert_eq!(sound.rows[3].value, "2 (stereo)");
    assert_eq!(sound.rows[4].value, "1:40");
    assert_eq!(sound.rows[5].value, "-1.0 dBTP");
    assert_eq!(sound.rows[6].value, "-2.0 dB");
}

/// Missing sound values say Unknown and the app duration fills the gap.
#[test]
fn sound_unknowns_and_app_duration() {
    let mut facts = empty_facts();
    facts.format_name = "MP3".to_string();
    let mut app = app();
    app.duration_secs = Some(65.0);
    let groups = ordered_groups(Some(&facts), &app);
    assert_eq!(find_row(&groups, "Sound", "Bit rate").map(row_text), Some("Unknown"));
    assert_eq!(find_row(&groups, "Sound", "Sample rate").map(row_text), Some("Unknown"));
    assert_eq!(find_row(&groups, "Sound", "Channels").map(row_text), Some("Unknown"));
    assert_eq!(find_row(&groups, "Sound", "Duration").map(row_text), Some("1:05"));
    assert_eq!(find_row(&groups, "File", "Encoder").map(row_text), None);
}

/// The apps' number and text words are used as they stand.
#[test]
fn words_match_the_apps() {
    assert_eq!(human_size(512), "0.5 KB");
    assert_eq!(human_size(1024 * 1024), "1.0 MB");
    assert_eq!(human_size(1024 * 1024 * 1024), "1.0 GB");
    assert_eq!(format_time(187.0), "3:07");
    assert_eq!(format_time(-1.0), "0:00");
    assert_eq!(average_bit_rate(1_000_000, 100.0), Some("80 kbit/s".to_string()));
    assert_eq!(average_bit_rate(1_000_000, 0.0), None);
    assert_eq!(channels_text(1), "1 (mono)");
    assert_eq!(channels_text(2), "2 (stereo)");
    assert_eq!(channels_text(6), "6");
    assert_eq!(clean_text("a\u{7}b\r\nc\rd"), "ab\nc\nd");
    assert_eq!(format_display_name("flac", None), "FLAC");
    assert_eq!(format_display_name("mp3", Some("MP3")), "MP3");
    assert_eq!(format_display_name("wave", Some("PCM")), "WAV");
    assert_eq!(format_display_name("isomp4", Some("AAC")), "AAC in MP4");
    assert_eq!(format_display_name("ogg", Some("Opus")), "Opus");
    assert_eq!(format_display_name("ogg", Some("Vorbis")), "Vorbis");
    assert_eq!(format_display_name("ogg", Some("FLAC")), "FLAC in Ogg");
    assert_eq!(format_display_name("matroska", Some("Opus")), "Opus in Matroska");
    assert_eq!(format_display_name("unknown", None), "unknown");
    assert_eq!(codec_display_name(CODEC_ID_OPUS), "Opus");
}

/// Raw tag values that are no text say only how much of them there is.
#[test]
fn raw_values_become_text() {
    let binary = RawValue::from(&b"abc"[..]);
    let flag = RawValue::Boolean(true);
    let marker = RawValue::Flag;
    let float = RawValue::Float(1.5);
    let signed = RawValue::SignedInt(-2);
    let unsigned = RawValue::UnsignedInt(7);
    let text = RawValue::from("hi\u{7}");
    let list = RawValue::from(vec!["a".to_string(), "b".to_string()]);
    assert_eq!(raw_value_text(&binary), "3 bytes");
    assert_eq!(raw_value_text(&flag), "Yes");
    assert_eq!(raw_value_text(&marker), "Yes");
    assert_eq!(raw_value_text(&float), "1.5");
    assert_eq!(raw_value_text(&signed), "-2");
    assert_eq!(raw_value_text(&unsigned), "7");
    assert_eq!(raw_value_text(&text), "hi");
    assert_eq!(raw_value_text(&list), "a; b");
}

/// Borrows a row value for comparison in assertions.
fn row_text(row: &FactRow) -> &str {
    return row.value.as_str();
}
