//! More tests of the report rules over made-up tag lists and facts.

use super::*;
use crate::ordering::finalize_facts;
use crate::words::{
    average_bit_rate,
    channels_text,
    clean_text,
    format_display_name,
    format_time,
    human_size,
};
/// The apps' number and text words are used as they stand.
#[test]
fn words_match_the_apps() {
    assert_eq!(human_size(512), "0.5 KB");
    assert_eq!(human_size(1024 * 1024), "1.0 MB");
    assert_eq!(human_size(1024 * 1024 * 1024), "1.0 GB");
    assert_eq!(format_time(187.0), "3:07");
    assert_eq!(format_time(-1.0), "0:00");
    assert_eq!(
        average_bit_rate(1_000_000, 100.0),
        Some("80 kbps".to_string())
    );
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
    assert_eq!(
        format_display_name("matroska", Some("Opus")),
        "Opus in Matroska"
    );
    assert_eq!(format_display_name("unknown", None), "UNKNOWN");
    assert_eq!(format_display_name("aac", Some("AAC")), "AAC");
    assert_eq!(format_display_name("caf", None), "CAF");
    assert_eq!(format_display_name("aiff", None), "AIFF");
    assert_eq!(format_display_name("matroska", None), "Matroska");
    let demuxers = [
        ("flac", "FLAC"),
        ("mp1", "MP1"),
        ("mp2", "MP2"),
        ("mp3", "MP3"),
        ("aac", "AAC"),
        ("caf", "CAF"),
        ("matroska", "Matroska"),
        ("mkv", "Matroska"),
        ("aiff", "AIFF"),
        ("wave", "WAV"),
        ("ogg", "Ogg"),
        ("isomp4", "MP4"),
    ];
    for (short_name, expected) in demuxers {
        assert_eq!(format_display_name(short_name, None), expected);
    }
    let opus = include_bytes!("../../../music-player/desktop-app/fixture/tone.opus");
    let facts = read_facts(std::io::Cursor::new(opus.as_slice()), None).expect("Opus details");
    assert_eq!(facts.format_name, "Opus");
}

/// The app duration wins over the header and sets the average bit rate.
#[test]
fn app_duration_leads_the_header() {
    let mut facts = empty_facts();
    facts.format_name = "MP3".to_string();
    facts.duration_secs = Some(200.0);
    finalize_facts(&mut facts);
    let mut app = app();
    app.duration_secs = Some(100.0);
    let groups = ordered_groups(Some(&facts), &app);
    assert_eq!(
        find_row(&groups, "Sound", "Duration").map(row_text),
        Some("1:40")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Bit rate").map(row_text),
        Some("80 kbps")
    );
}

/// Rating shows as a percentage and tempo as BPM.
#[test]
fn rating_and_tempo_read_in_plain_words() {
    let mut facts = empty_facts();
    facts.format_name = "FLAC".to_string();
    facts
        .tag_records
        .push(record("", "800000", Some(StandardTag::Rating(800_000))));
    facts
        .tag_records
        .push(record("", "120", Some(StandardTag::Bpm(120))));
    finalize_facts(&mut facts);
    let groups = ordered_groups(Some(&facts), &app());
    assert_eq!(
        find_row(&groups, "Release", "Rating").map(row_text),
        Some("80%")
    );
    assert_eq!(
        find_row(&groups, "Release", "Tempo").map(row_text),
        Some("120 BPM")
    );
}

/// A chapter without a title is named by its number and Created hides when the app has none.
#[test]
fn untitled_chapter_and_unknown_created() {
    let mut facts = empty_facts();
    facts.format_name = "FLAC".to_string();
    facts.chapters.push(ChapterFacts {
        start_secs: 1.0,
        title: None,
    });
    finalize_facts(&mut facts);
    let mut app = app();
    app.created = None;
    let groups = ordered_groups(Some(&facts), &app);
    assert_eq!(
        find_row(&groups, "Chapters", "0:01").map(row_text),
        Some("Chapter 1")
    );
    assert_eq!(find_row(&groups, "File", "Created").map(row_text), None);
}

/// Line breaks stay in long texts and collapse to a space elsewhere.
#[test]
fn line_breaks_depend_on_standing_below() {
    let mut facts = empty_facts();
    facts.format_name = "FLAC".to_string();
    facts.tag_records.push(record(
        "",
        "one\ntwo",
        Some(StandardTag::Comment("one\ntwo".to_string().into())),
    ));
    facts.tag_records.push(record(
        "",
        "three\nfour",
        Some(StandardTag::TrackTitle("three\nfour".to_string().into())),
    ));
    finalize_facts(&mut facts);
    let groups = ordered_groups(Some(&facts), &app());
    assert_eq!(
        find_row(&groups, "Comments and lyrics", "Comment").map(row_text),
        Some("one\ntwo")
    );
    assert_eq!(
        find_row(&groups, "", "Title").map(row_text),
        Some("three four")
    );
}

/// Bit depth shows only for codecs that have one and float PCM says so.
#[test]
fn bit_depth_only_for_codecs_with_one() {
    use std::io::Cursor;
    let flac = include_bytes!("../../../music-player/desktop-app/fixture/seek.flac");
    let aac = include_bytes!("../../../music-player/desktop-app/fixture/tone.aac.m4a");
    let integer = read_facts(Cursor::new(flac.as_slice()), None).expect("24-bit FLAC");
    assert_eq!(
        (integer.bits_per_sample, integer.float_bits),
        (Some(24), false)
    );
    let lossy = read_facts(Cursor::new(aac.as_slice()), None).expect("AAC-LC");
    assert_eq!(lossy.bits_per_sample, None);
    for (format, bits, is_float) in [(1_u16, 24_u16, false), (3, 32, true)] {
        let width = bits / 8;
        let mut data = b"RIFF".to_vec();
        data.extend_from_slice(&(36 + u32::from(width)).to_le_bytes());
        data.extend_from_slice(b"WAVEfmt ");
        data.extend_from_slice(&16u32.to_le_bytes());
        data.extend_from_slice(&format.to_le_bytes());
        data.extend_from_slice(&1u16.to_le_bytes());
        let rate = 48_000u32;
        data.extend_from_slice(&rate.to_le_bytes());
        data.extend_from_slice(&(rate * u32::from(width)).to_le_bytes());
        data.extend_from_slice(&width.to_le_bytes());
        data.extend_from_slice(&bits.to_le_bytes());
        data.extend_from_slice(b"data");
        data.extend_from_slice(&u32::from(width).to_le_bytes());
        data.resize(data.len() + usize::from(width) + usize::from(width % 2), 0);
        let pcm = read_facts(Cursor::new(data), None).expect("PCM");
        assert_eq!(
            (pcm.bits_per_sample, pcm.float_bits),
            (Some(u32::from(bits)), is_float)
        );
    }
    let mut facts = empty_facts();
    facts.format_name = "FLAC".to_string();
    facts.bits_per_sample = Some(32);
    facts.float_bits = true;
    finalize_facts(&mut facts);
    let groups = ordered_groups(Some(&facts), &app());
    assert_eq!(
        find_row(&groups, "Sound", "Format").map(row_text),
        Some("FLAC, 32-bit float")
    );
}

/// ID3v1 fills only labels no other tag fills.
#[test]
fn id3v1_fills_only_empty_labels() {
    let mut facts = empty_facts();
    facts.format_name = "MP3".to_string();
    facts.tag_records.push(record(
        "TIT2",
        "Full Title",
        Some(StandardTag::TrackTitle("Full Title".to_string().into())),
    ));
    let mut old = record(
        "TAG",
        "Old Cut Title",
        Some(StandardTag::TrackTitle("Old Cut Title".to_string().into())),
    );
    old.from_id3v1 = true;
    facts.tag_records.push(old);
    finalize_facts(&mut facts);
    let groups = ordered_groups(Some(&facts), &app());
    assert_eq!(
        find_row(&groups, "", "Title").map(row_text),
        Some("Full Title")
    );
}

/// iTunes comments go to Other tags and subfields of placed tags do not.
#[test]
fn itunes_comments_and_subfields_are_placed() {
    let mut records = Vec::new();
    crate::tags::add_described(
        &mut records,
        "COMM",
        "normalized",
        &[("LANGUAGE", "eng"), ("SHORT_DESCRIPTION", "iTunNORM")],
    );
    crate::tags::add_described(
        &mut records,
        "COMM",
        "hello",
        &[("LANGUAGE", "eng"), ("SHORT_DESCRIPTION", "note")],
    );
    crate::tags::add_described(&mut records, "CUSTOM", "value", &[("FIELD", "subvalue")]);
    let mut facts = empty_facts();
    facts.format_name = "MP3".to_string();
    facts.tag_records = records;
    finalize_facts(&mut facts);
    let groups = ordered_groups(Some(&facts), &app());
    assert_eq!(
        find_row(&groups, "Other tags", "iTunNORM").map(row_text),
        Some("normalized")
    );
    assert_eq!(
        find_row(&groups, "Other tags", "SHORT_DESCRIPTION").map(row_text),
        None
    );
    assert_eq!(
        find_row(&groups, "Other tags", "COMM.SHORT_DESCRIPTION").map(row_text),
        None
    );
    assert_eq!(
        find_row(&groups, "Other tags", "CUSTOM.FIELD").map(row_text),
        Some("subvalue")
    );
    assert_eq!(
        find_row(&groups, "Comments and lyrics", "Comment").map(row_text),
        Some("hello")
    );
}

/// Vorbis names for tempo and key stand under Release,
/// not Other tags.
#[test]
fn tempo_and_key_raw_names_stand_under_release() {
    let mut facts = empty_facts();
    facts.format_name = "FLAC".to_string();
    crate::tags::add_text(&mut facts.tag_records, "TEMPO", "92");
    crate::tags::add_text(&mut facts.tag_records, "KEY", "D minor");
    finalize_facts(&mut facts);
    let groups = ordered_groups(Some(&facts), &app());
    assert_eq!(
        find_row(&groups, "Release", "Tempo").map(row_text),
        Some("92 BPM")
    );
    assert_eq!(
        find_row(&groups, "Release", "Key").map(row_text),
        Some("D minor")
    );
    assert_eq!(find_row(&groups, "Other tags", "TEMPO").map(row_text), None);
    assert_eq!(find_row(&groups, "Other tags", "KEY").map(row_text), None);
}

/// The Vorbis name URL is an address and stands under Links and numbers,
/// not Other tags.
#[test]
fn url_raw_name_stands_under_links_and_numbers() {
    let mut facts = empty_facts();
    facts.format_name = "FLAC".to_string();
    crate::tags::add_text(&mut facts.tag_records, "URL", "https://example.org/song");
    finalize_facts(&mut facts);
    let groups = ordered_groups(Some(&facts), &app());
    assert_eq!(
        find_row(&groups, "Links and numbers", "Link").map(row_text),
        Some("https://example.org/song")
    );
    assert_eq!(find_row(&groups, "Other tags", "URL").map(row_text), None);
}

/// The same cue sheet with no whole-number duration still drops its lead-out.
#[test]
fn lead_out_at_a_fractional_end_is_left_out() {
    use crate::chapter_facts::ChapterFacts;
    // The lead-out rounds down to a whole nanosecond before the actual fractional end.
    let frames = 8_160_001_u64;
    let rate = 44_100;
    let end_nanos = frames * 1_000_000_000 / rate;
    let mut facts = empty_facts();
    facts.duration_secs = Some(frames as f64 / rate as f64);
    for start_secs in [150.0, 0.0, end_nanos as f64 / 1_000_000_000.0, 60.0] {
        facts.chapters.push(ChapterFacts {
            start_secs,
            title: None,
        });
    }
    finalize_facts(&mut facts);
    assert_eq!(
        facts
            .chapters
            .iter()
            .map(|chapter| return chapter.start_secs)
            .collect::<Vec<_>>(),
        [0.0, 60.0, 150.0]
    );
}

/// Rows that receive preformatted numbers take ownership without an
/// intermediate copy.
/// Text from the caller still needs control removal.
#[test]
fn dialog_numbers_group_at_thousands_and_app_text_keeps_one_line() {
    for (rate, expected) in [
        (999, "999 Hz"),
        (1_000, "1,000 Hz"),
        (1_000_000, "1,000,000 Hz"),
        (u32::MAX, "4,294,967,295 Hz"),
    ] {
        assert_eq!(crate::words::frequency_text(rate), expected);
    }
    let mut known = app();
    known.true_peak = "raw\r\nvalue\u{85}".to_owned();
    known.playback_level = "réglage".to_owned();
    let groups = ordered_groups(None, &known);
    assert_eq!(
        find_row(&groups, "Sound", "True peak").map(row_text),
        Some("raw value")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Playback level").map(row_text),
        Some("réglage")
    );
}

/// The order of unfamiliar labels must survive sorting the known fields.
#[test]
fn row_sort_keeps_the_file_order_for_unranked_labels_and_combines_duplicates() {
    let mut bag = crate::row_bag::RowBag::default();
    for (key, value) in [
        ("Second", "two"),
        ("Last", "a"),
        ("Third", "line\nthree"),
        ("First", "one"),
        ("Last", "a"),
        ("Last", "b"),
    ] {
        bag.add_value(key, value, false);
    }
    let rows = bag.into_rows(&["First", "Last"]);
    let actual = rows
        .iter()
        .map(|row| return (row.label.as_str(), row.value.as_str()))
        .collect::<Vec<_>>();
    assert_eq!(
        actual,
        [
            ("First", "one"),
            ("Last", "a; b"),
            ("Second", "two"),
            ("Third", "line three")
        ]
    );
}
