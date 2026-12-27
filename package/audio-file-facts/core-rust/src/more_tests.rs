//! More report tests over made-up tag lists.

use super::*;

/// The recording and every section appear in D188 order with the expected rows.
#[test]
fn groups_follow_d188_order_and_rows() {
    let mut facts = empty_facts();
    facts.format_name = "FLAC".to_string();
    facts.bits_per_sample = Some(24);
    facts.sample_rate = Some(48_000);
    facts.channels = Some(2);
    facts.duration_secs = Some(100.0);
    facts.tag_records.push(record(
        "TIT2",
        "Song",
        Some(StandardTag::TrackTitle("Song".to_string().into())),
    ));
    facts.tag_records.push(record(
        "",
        "Sub",
        Some(StandardTag::TrackSubtitle("Sub".to_string().into())),
    ));
    facts.tag_records.push(record(
        "",
        "Live",
        Some(StandardTag::Version("Live".to_string().into())),
    ));
    facts.tag_records.push(record(
        "TPE1",
        "Artist",
        Some(StandardTag::Artist("Artist".to_string().into())),
    ));
    facts.tag_records.push(record(
        "TALB",
        "Album",
        Some(StandardTag::Album("Album".to_string().into())),
    ));
    facts.tag_records.push(record(
        "",
        "AA",
        Some(StandardTag::AlbumArtist("AA".to_string().into())),
    ));
    facts
        .tag_records
        .push(record("TRCK", "4", Some(StandardTag::TrackNumber(4))));
    facts
        .tag_records
        .push(record("TRCK", "12", Some(StandardTag::TrackTotal(12))));
    facts
        .tag_records
        .push(record("TPOS", "1", Some(StandardTag::DiscNumber(1))));
    facts
        .tag_records
        .push(record("TPOS", "2", Some(StandardTag::DiscTotal(2))));
    facts.tag_records.push(record(
        "",
        "2020-05-01",
        Some(StandardTag::ReleaseDate("2020-05-01".to_string().into())),
    ));
    facts.tag_records.push(record(
        "",
        "Rock",
        Some(StandardTag::Genre("Rock".to_string().into())),
    ));
    facts.tag_records.push(record(
        "",
        "Bach",
        Some(StandardTag::Composer("Bach".to_string().into())),
    ));
    facts.tag_records.push(record(
        "",
        "Label",
        Some(StandardTag::Label("Label".to_string().into())),
    ));
    facts.tag_records.push(record(
        "",
        "-5 dB",
        Some(StandardTag::ReplayGainTrackGain("-5 dB".to_string().into())),
    ));
    facts.tag_records.push(record(
        "",
        "line1\nline2\u{7}",
        Some(StandardTag::Comment("line1\nline2\u{7}".to_string().into())),
    ));
    facts.tag_records.push(record(
        "",
        "https://example.test",
        Some(StandardTag::Url("https://example.test".to_string().into())),
    ));
    facts.tag_records.push(record(
        "",
        "MP3",
        Some(StandardTag::Encoder("MP3".to_string().into())),
    ));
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
    finalize_facts(&mut facts);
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
    assert_eq!(
        find_row(&groups, "Sound", "Format").map(row_text),
        Some("FLAC, 24-bit")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Channels").map(row_text),
        Some("2 (stereo)")
    );
    assert_eq!(
        find_row(&groups, "File", "Encoder").map(row_text),
        Some("MP3")
    );
    assert_eq!(
        find_row(&groups, "File", "Picture").map(row_text),
        Some("Front cover, JPEG, 1000 × 1000, 240.0 KB")
    );
    let comment = find_row(&groups, "Comments and lyrics", "Comment").expect("comment row");
    assert_eq!(comment.value, "line1\nline2");
    assert!(comment.stands_below_its_label);
    assert_eq!(
        find_row(&groups, "Chapters", "0:03").map(row_text),
        Some("Intro")
    );
    assert_eq!(
        find_row(&groups, "Other tags", "MYTAG").map(row_text),
        Some("raw")
    );
    assert_eq!(
        find_row(&groups, "Other tags", "BLOB").map(row_text),
        Some("3 bytes")
    );
}

/// Sort tags go to Other tags with plain labels and moved tags find their sections.
#[test]
fn sort_and_moved_tags_find_their_sections() {
    let mut facts = empty_facts();
    facts.format_name = "FLAC".to_string();
    facts.tag_records.push(record(
        "TSOT",
        "Song",
        Some(StandardTag::SortTrackTitle("Song".to_string().into())),
    ));
    facts.tag_records.push(record(
        "",
        "2020-01-02",
        Some(StandardTag::EncodingDate("2020-01-02".to_string().into())),
    ));
    facts.tag_records.push(record(
        "",
        "2020-01-03",
        Some(StandardTag::TaggingDate("2020-01-03".to_string().into())),
    ));
    facts.tag_records.push(record(
        "",
        "Some Label",
        Some(StandardTag::Distributor("Some Label".to_string().into())),
    ));
    facts.tag_records.push(record(
        "",
        "Some Studio",
        Some(StandardTag::ProductionStudio(
            "Some Studio".to_string().into(),
        )),
    ));
    facts
        .tag_records
        .push(record("", "2", Some(StandardTag::PartNumber(2))));
    facts
        .tag_records
        .push(record("", "5", Some(StandardTag::PartTotal(5))));
    facts
        .tag_records
        .push(record("", "1", Some(StandardTag::VolumeNumber(1))));
    facts
        .tag_records
        .push(record("", "3", Some(StandardTag::VolumeTotal(3))));
    finalize_facts(&mut facts);
    let groups = ordered_groups(Some(&facts), &app());
    assert_eq!(
        find_row(&groups, "Other tags", "Sort title").map(row_text),
        Some("Song")
    );
    assert_eq!(
        find_row(&groups, "File", "Encoding date").map(row_text),
        Some("2020-01-02")
    );
    assert_eq!(
        find_row(&groups, "File", "Tagging date").map(row_text),
        Some("2020-01-03")
    );
    assert_eq!(
        find_row(&groups, "Release", "Distributor").map(row_text),
        Some("Some Label")
    );
    assert_eq!(
        find_row(&groups, "Release", "Production studio").map(row_text),
        Some("Some Studio")
    );
    assert_eq!(
        find_row(&groups, "Release", "Part").map(row_text),
        Some("2 of 5")
    );
    assert_eq!(
        find_row(&groups, "Release", "Volume").map(row_text),
        Some("1 of 3")
    );
}

/// A picture whose kind says only Other leaves the word out and keeps its format and size.
#[test]
fn other_picture_kind_is_left_out() {
    let mut facts = empty_facts();
    facts.pictures.push(PictureFacts {
        kind: "Other".to_string(),
        format: "PNG".to_string(),
        width: Some(600),
        height: Some(600),
        bytes: 2355,
    });
    finalize_facts(&mut facts);
    let groups = ordered_groups(Some(&facts), &app());
    assert_eq!(
        find_row(&groups, "File", "Picture").map(row_text),
        Some("PNG, 600 × 600, 2.3 KB")
    );
}
