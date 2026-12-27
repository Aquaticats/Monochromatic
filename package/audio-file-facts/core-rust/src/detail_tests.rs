//! More tests of the report rules over made-up tag lists and facts.

use super::*;
use crate::ordering::finalize_facts;
use crate::words::{
    average_bit_rate,
    channels_text,
    clean_text,
    codec_bit_depth_kind,
    codec_display_name,
    format_display_name,
    format_time,
    human_size,
};
use symphonia::core::codecs::audio::well_known::{
    CODEC_ID_AAC,
    CODEC_ID_FLAC,
    CODEC_ID_PCM_F32LE,
    CODEC_ID_PCM_S24LE,
};
use symphonia::core::meta::{
    RawTag,
    RawTagSubField,
    Tag,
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
    assert_eq!(codec_display_name(CODEC_ID_OPUS), "Opus");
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
    assert_eq!(codec_bit_depth_kind(CODEC_ID_FLAC), Some(false));
    assert_eq!(codec_bit_depth_kind(CODEC_ID_AAC), None);
    assert_eq!(codec_bit_depth_kind(CODEC_ID_PCM_S24LE), Some(false));
    assert_eq!(codec_bit_depth_kind(CODEC_ID_PCM_F32LE), Some(true));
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
    let itunes_raw = RawTag::new_with_sub_fields(
        "COMM",
        "normalized",
        vec![
            RawTagSubField::new("LANGUAGE", "eng"),
            RawTagSubField::new("SHORT_DESCRIPTION", "iTunNORM"),
        ]
        .into_boxed_slice(),
    );
    let itunes_tag = Tag::new_std(
        itunes_raw,
        StandardTag::Comment("normalized".to_string().into()),
    );
    let normal_raw = RawTag::new_with_sub_fields(
        "COMM",
        "hello",
        vec![
            RawTagSubField::new("LANGUAGE", "eng"),
            RawTagSubField::new("SHORT_DESCRIPTION", "note"),
        ]
        .into_boxed_slice(),
    );
    let normal_tag = Tag::new_std(normal_raw, StandardTag::Comment("hello".to_string().into()));
    let unknown_raw = RawTag::new_with_sub_fields(
        "CUSTOM",
        "value",
        vec![RawTagSubField::new("FIELD", "subvalue")].into_boxed_slice(),
    );
    let unknown_tag = Tag::new(unknown_raw);
    let mut records = Vec::new();
    crate::tags::collect_tags(&[itunes_tag, normal_tag, unknown_tag], false, &mut records);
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
    facts.tag_records.push(record("TEMPO", "92", None));
    facts.tag_records.push(record("KEY", "D minor", None));
    let mut tags: Vec<symphonia::core::meta::Tag> = Vec::new();
    for tag in facts.tag_records.iter().cloned() {
        tags.push(symphonia::core::meta::Tag::new(
            symphonia::core::meta::RawTag::new(tag.raw_key, tag.raw_text),
        ));
    }
    facts.tag_records.clear();
    crate::tags::collect_tags(&tags, false, &mut facts.tag_records);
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
    let tags = vec![symphonia::core::meta::Tag::new(
        symphonia::core::meta::RawTag::new("URL", "https://example.org/song"),
    )];
    let mut facts = empty_facts();
    facts.format_name = "FLAC".to_string();
    crate::tags::collect_tags(&tags, false, &mut facts.tag_records);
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
    use symphonia::core::meta::{
        Chapter,
        ChapterGroup,
        ChapterGroupItem,
    };
    use symphonia::core::units::Time;
    // 8,160,001 samples at 44,100 Hz is the end; Symphonia time for it is just before that end.
    let end_nanos: u64 = 8_160_001 * 1_000_000_000 / 44_100;
    let secs = (end_nanos / 1_000_000_000) as i64;
    let nanos = (end_nanos % 1_000_000_000) as u32;
    let mut items: Vec<ChapterGroupItem> = Vec::new();
    for start_secs in [0, 60, 150] {
        items.push(ChapterGroupItem::Chapter(Chapter {
            start_time: Time::try_new(start_secs, 0).expect("whole seconds"),
            end_time: None,
            start_byte: None,
            end_byte: None,
            tags: Vec::new(),
            visuals: Vec::new(),
        }));
    }
    items.push(ChapterGroupItem::Chapter(Chapter {
        start_time: Time::try_new(secs, nanos).expect("the fractional end"),
        end_time: None,
        start_byte: None,
        end_byte: None,
        tags: Vec::new(),
        visuals: Vec::new(),
    }));
    let group = ChapterGroup {
        items,
        tags: Vec::new(),
        visuals: Vec::new(),
    };
    let mut chapters: Vec<crate::chapter_facts::ChapterFacts> = Vec::new();
    crate::chapter_facts::collect_chapters(&group, Some(8_160_001.0 / 44_100.0), &mut chapters);
    assert_eq!(chapters.len(), 3);
}
