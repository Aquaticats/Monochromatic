//! Tests over small invented sound files:
//! FLAC,
//! WAV,
//! MP3 with three tag kinds,
//! MP4 and Matroska.

/// Import the public API under test.
use super::*;
/// Import the container file builders.
use crate::invented_container_builders::*;
/// Import the counted media source under test.
use crate::invented_file_builders::CountingSource;
/// Import the simple invented file builders.
use crate::invented_file_builders::*;
/// Import the cursor that holds the invented bytes.
use std::io::Cursor;
/// Import the byte counter and shared counter for the read-once test.
use std::sync::Arc;
/// Import the atomic counter orderings.
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// FLAC Vorbis comments,
/// picture and sound rows come from the invented file.
#[test]
fn flac_reads_vorbis_comments_picture_and_sound() {
    let comments: Vec<String> = vec![
        "TITLE=Flac Song".to_string(),
        "ARTIST=Flac Artist".to_string(),
        "ALBUM=Flac Album".to_string(),
        "ALBUMARTIST=Flac AA".to_string(),
        "TRACKNUMBER=4".to_string(),
        "TRACKTOTAL=12".to_string(),
        "DATE=2020-05-01".to_string(),
        "GENRE=Rock".to_string(),
        "CUSTOMTAG=Raw Value".to_string(),
        "ENCODER=Test Enc".to_string(),
    ];
    let file = flac_file(&comments, true);
    let facts = read_facts(Box::new(Cursor::new(file)), Some("flac")).expect("flac reads");
    let groups = ordered_groups(Some(&facts), &app_for_tests());
    assert_eq!(
        find_row(&groups, "", "Title").map(row_text),
        Some("Flac Song")
    );
    assert_eq!(
        find_row(&groups, "", "Track").map(row_text),
        Some("4 of 12")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Format").map(row_text),
        Some("FLAC, 16-bit")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Sample rate").map(row_text),
        Some("48,000 Hz")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Channels").map(row_text),
        Some("2 (stereo)")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Duration").map(row_text),
        Some("0:02")
    );
    assert_eq!(
        find_row(&groups, "File", "Encoder").map(row_text),
        Some("Test Enc")
    );
    assert_eq!(
        find_row(&groups, "File", "Picture").map(row_text),
        Some("Front cover, JPEG, 1000 × 1000, 0.3 KB")
    );
    assert_eq!(
        find_row(&groups, "Other tags", "CUSTOMTAG").map(row_text),
        Some("Raw Value")
    );
}

/// Track and disc pairs split into number and total under every spelling.
#[test]
fn alternate_pair_spellings_split_into_number_and_total() {
    let comments: Vec<String> = vec![
        "TRACK_NUMBER=4/12".to_string(),
        "DISC_NUMBER=1/2".to_string(),
    ];
    let file = flac_file(&comments, false);
    let facts = read_facts(Box::new(Cursor::new(file)), Some("flac")).expect("flac reads");
    let groups = ordered_groups(Some(&facts), &app_for_tests());
    assert_eq!(
        find_row(&groups, "", "Track").map(row_text),
        Some("4 of 12")
    );
    assert_eq!(find_row(&groups, "", "Disc").map(row_text), Some("1 of 2"));
    assert_eq!(
        find_row(&groups, "Other tags", "TRACK_NUMBER").map(row_text),
        None
    );
    assert_eq!(
        find_row(&groups, "Other tags", "DISC_NUMBER").map(row_text),
        None
    );
}

/// WAV RIFF INFO tags and PCM sound facts come from the invented file.
#[test]
fn wav_reads_riff_info_tags() {
    let file = wav_file(&[
        ("INAM", "Wav Song"),
        ("IART", "Wav Artist"),
        ("IPRD", "Wav Album"),
        ("IGNR", "Jazz"),
        ("ISFT", "Wav Enc"),
        ("ICMT", "Hello"),
    ]);
    let facts = read_facts(Box::new(Cursor::new(file)), Some("wav")).expect("wav reads");
    let groups = ordered_groups(Some(&facts), &app_for_tests());
    assert_eq!(
        find_row(&groups, "", "Title").map(row_text),
        Some("Wav Song")
    );
    assert_eq!(
        find_row(&groups, "", "Artist").map(row_text),
        Some("Wav Artist")
    );
    assert_eq!(
        find_row(&groups, "", "Album").map(row_text),
        Some("Wav Album")
    );
    assert_eq!(find_row(&groups, "", "Genre").map(row_text), Some("Jazz"));
    assert_eq!(
        find_row(&groups, "Sound", "Format").map(row_text),
        Some("WAV, 16-bit")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Sample rate").map(row_text),
        Some("44,100 Hz")
    );
    assert_eq!(
        find_row(&groups, "File", "Encoder").map(row_text),
        Some("Wav Enc")
    );
    assert_eq!(
        find_row(&groups, "Comments and lyrics", "Comment").map(row_text),
        Some("Hello")
    );
}

/// MP3 ID3v2,
/// ID3v1 and APE tags all read and duplicate values stand once.
#[test]
fn mp3_reads_id3v2_id3v1_and_ape() {
    let mut file = id3v2_file(&[
        ("TIT2", "Mp3 Song"),
        ("TPE1", "Mp3 Artist"),
        ("TPE2", "Mp3 AA"),
        ("TRCK", "4/12"),
        ("TYER", "2020"),
        ("TCON", "Pop"),
    ]);
    file.extend_from_slice(&mp3_frames());
    file.extend_from_slice(&ape_tag(&[
        ("CUSTOM_APE", "Ape Value"),
        ("ReplayGain_Track_Gain", "-6.0 dB"),
    ]));
    file.extend_from_slice(&id3v1_tag(
        "Mp3 Song Cut",
        "Mp3 Artist Cut",
        "Mp3 Album",
        "2020",
        4,
    ));
    let facts = read_facts(Box::new(Cursor::new(file)), Some("mp3")).expect("mp3 reads");
    let groups = ordered_groups(Some(&facts), &app_for_tests());
    assert_eq!(
        find_row(&groups, "", "Title").map(row_text),
        Some("Mp3 Song")
    );
    assert_eq!(
        find_row(&groups, "", "Artist").map(row_text),
        Some("Mp3 Artist")
    );
    assert_eq!(
        find_row(&groups, "", "Album").map(row_text),
        Some("Mp3 Album")
    );
    assert_eq!(
        find_row(&groups, "", "Track").map(row_text),
        Some("4 of 12")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Format").map(row_text),
        Some("MP3")
    );
    assert_eq!(
        find_row(
            &groups,
            "Levels written in the file",
            "ReplayGain track gain"
        )
        .map(row_text),
        Some("-6.0 dB")
    );
    assert_eq!(
        find_row(&groups, "Other tags", "CUSTOM_APE").map(row_text),
        Some("Ape Value")
    );
}

/// MP4 iTunes metadata reads through the invented atom tree.
#[test]
fn mp4_reads_itunes_tags() {
    let facts = read_facts(Box::new(Cursor::new(mp4_file())), Some("mp4")).expect("mp4 reads");
    let groups = ordered_groups(Some(&facts), &app_for_tests());
    assert_eq!(
        find_row(&groups, "", "Title").map(row_text),
        Some("Mp4 Song")
    );
    assert_eq!(
        find_row(&groups, "", "Artist").map(row_text),
        Some("Mp4 Artist")
    );
    assert_eq!(
        find_row(&groups, "", "Album").map(row_text),
        Some("Mp4 Album")
    );
    assert_eq!(
        find_row(&groups, "", "Track").map(row_text),
        Some("4 of 12")
    );
    assert_eq!(
        find_row(&groups, "", "Date").map(row_text),
        Some("2021-02-03")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Format").map(row_text),
        Some("MP4")
    );
}

/// Matroska SimpleTag metadata reads through the invented EBML tree.
#[test]
fn mkv_reads_matroska_tags() {
    let facts = read_facts(Box::new(Cursor::new(mkv_file())), Some("mkv")).expect("mkv reads");
    let groups = ordered_groups(Some(&facts), &app_for_tests());
    assert_eq!(
        find_row(&groups, "", "Title").map(row_text),
        Some("Mkv Song")
    );
    assert_eq!(
        find_row(&groups, "", "Artist").map(row_text),
        Some("Mkv Artist")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Format").map(row_text),
        Some("PCM in Matroska, 16-bit")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Duration").map(row_text),
        Some("0:05")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Sample rate").map(row_text),
        Some("48,000 Hz")
    );
    assert_eq!(
        find_row(&groups, "Sound", "Channels").map(row_text),
        Some("2 (stereo)")
    );
}

/// WebM SimpleTag metadata and header facts read through the invented EBML tree.
#[test]
fn webm_reads_format_length_channels_and_tags() {
    for ending in ["webm", "WEBM", "WebM"] {
        let facts =
            read_facts(Box::new(Cursor::new(webm_file())), Some(ending)).expect("webm reads");
        let groups = ordered_groups(Some(&facts), &app_for_tests());
        assert_eq!(
            find_row(&groups, "", "Title").map(row_text),
            Some("Webm Song")
        );
        assert_eq!(
            find_row(&groups, "", "Artist").map(row_text),
            Some("Mkv Artist")
        );
        assert_eq!(
            find_row(&groups, "Sound", "Format").map(row_text),
            Some("PCM in WebM, 16-bit"),
            "ending {ending}"
        );
        assert_eq!(
            find_row(&groups, "Sound", "Duration").map(row_text),
            Some("0:05")
        );
        assert_eq!(
            find_row(&groups, "Sound", "Sample rate").map(row_text),
            Some("48,000 Hz")
        );
        assert_eq!(
            find_row(&groups, "Sound", "Channels").map(row_text),
            Some("2 (stereo)")
        );
    }
}

/// A film whose sound track's rate its header fixes shows that rate under Sound and no whole-file rate.
#[test]
fn a_film_with_pcm_sound_shows_the_sounds_own_bit_rate() {
    let facts = read_facts(
        Box::new(Cursor::new(mkv_film_file("A_PCM/INT/LIT"))),
        Some("mkv"),
    )
    .expect("the film reads");
    assert!(facts.has_moving_picture);
    let groups = ordered_groups(Some(&facts), &app_for_tests());
    assert_eq!(
        find_row(&groups, "Sound", "Bit rate").map(row_text),
        Some("1,536 kbps")
    );
    assert_eq!(
        find_row(&groups, "File", "Bit rate with the picture").map(row_text),
        None
    );
}

/// A film whose sound track's rate is not in the header shows the whole file's rate under File only.
#[test]
fn a_film_with_compressed_sound_shows_the_whole_files_bit_rate_under_file() {
    let facts = read_facts(Box::new(Cursor::new(mkv_film_file("A_AAC"))), Some("mkv"))
        .expect("the film reads");
    assert!(facts.has_moving_picture);
    let mut app = app_for_tests();
    app.size_bytes = Some(1_000_000);
    app.duration_secs = Some(100.0);
    let groups = ordered_groups(Some(&facts), &app);
    assert_eq!(
        find_row(&groups, "Sound", "Bit rate").map(row_text),
        Some("Unknown")
    );
    assert_eq!(
        find_row(&groups, "File", "Bit rate with the picture").map(row_text),
        Some("80 kbps")
    );
}

/// Reading a header reads far less than a large file on disk.
#[test]
fn a_header_read_does_not_read_the_whole_file() {
    let mut file = flac_file(&["TITLE=Large".to_string()], false);
    let original_len = file.len();
    file.extend_from_slice(&vec![0u8; 500_000]);
    let counter = Arc::new(AtomicUsize::new(0));
    let source = CountingSource {
        inner: Cursor::new(file),
        read_bytes: Arc::clone(&counter),
        seek_count: Arc::new(AtomicUsize::new(0)),
    };
    let facts = read_facts(Box::new(source), Some("flac")).expect("flac reads");
    let read = counter.load(Ordering::Relaxed);
    assert!(read < original_len + 4096, "read {read} bytes");
    assert!(!facts.prepared.recording.is_empty());
}

/// A tag text over the kept limit is left out and the rest of the file still reads.
#[test]
fn a_very_long_tag_is_left_out() {
    let long_value = format!("COMMENT={}", "x".repeat(300_000));
    let file = flac_file(&[long_value, "TITLE=Still Here".to_string()], false);
    let facts = read_facts(Box::new(Cursor::new(file)), Some("flac")).expect("flac reads");
    let groups = ordered_groups(Some(&facts), &app_for_tests());
    assert_eq!(
        find_row(&groups, "", "Title").map(row_text),
        Some("Still Here")
    );
    assert_eq!(
        find_row(&groups, "Comments and lyrics", "Comment").map(row_text),
        None
    );
}

/// A known-by-the-app value set for file tests.
fn app_for_tests() -> KnownByTheApp {
    return KnownByTheApp {
        size_bytes: None,
        modified: None,
        created: None,
        duration_secs: None,
        true_peak: "Not measured yet".to_string(),
        playback_level: "Not measured yet".to_string(),
    };
}

/// Finds one row among all groups by heading and label.
fn find_row<'a>(
    groups: &'a [FactGroup],
    heading: &str,
    label: &str,
) -> Option<&'a FactRow> {
    let mut group_index = 0;
    while group_index < groups.len() {
        let group = &groups[group_index];
        if group.heading == heading {
            let mut row_index = 0;
            while row_index < group.rows.len() {
                if group.rows[row_index].label == label {
                    return Some(&group.rows[row_index]);
                }
                row_index += 1;
            }
        }
        group_index += 1;
    }
    return None;
}

/// Borrows a row value for comparison in assertions.
fn row_text(row: &FactRow) -> &str {
    return row.value.as_str();
}

/// The size field of an APEv2 tag excludes the optional header.
/// Its two records agree on the length,
/// number of fields and presence of a header.
fn paired_ape_tag() -> Vec<u8> {
    let mut tag = ape_tag(&[("TITLE", "Front"), ("ARTIST", "Band")]);
    let record_size = 32;
    let footer = tag.len() - record_size;
    let has_header = 1_u32 << 31;
    let is_header = 1_u32 << 29;
    tag[footer + 20..footer + 24].copy_from_slice(&has_header.to_le_bytes());
    let mut header = tag[footer..].to_vec();
    header[20..24].copy_from_slice(&(has_header | is_header).to_le_bytes());
    header.extend(tag);
    return header;
}

#[test]
fn padding_keeps_leading_metadata_in_order_and_validates_both_ape_records() {
    let id3 = id3v2_file(&[("TALB", "Release")]);
    let file = [
        vec![0; 31],
        id3,
        paired_ape_tag(),
        vec![0; 9],
        wav_file(&[]),
    ]
    .concat();
    let facts = read_facts(Cursor::new(&file), None).expect("padded WAVE");
    let result = ordered_groups(Some(&facts), &app_for_tests());
    for (key, text) in [("Title", "Front"), ("Artist", "Band"), ("Album", "Release")] {
        assert_eq!(find_row(&result, "", key).map(row_text), Some(text));
    }
    let mut invalid = paired_ape_tag();
    invalid[16] ^= 1;
    invalid.extend(wav_file(&[]));
    assert!(read_facts(Cursor::new(invalid), None).is_none());
}

#[test]
fn external_footers_also_belong_to_non_mpeg_audio() {
    for (audio, album) in [
        (flac_file(&[], false), "Vintage"),
        (wav_file(&[]), "Vintage"),
        (mkv_file(), "Vintage"),
        // The in-file album takes priority over the ID3v1 fallback.
        (mp4_file(), "Mp4 Album"),
    ] {
        let bytes = [
            audio,
            paired_ape_tag(),
            id3v1_tag("Old", "", "Vintage", "1998", 2),
        ]
        .concat();
        let facts = read_facts(Cursor::new(bytes), None).expect("audio with footers");
        let groups = ordered_groups(Some(&facts), &app_for_tests());
        assert_eq!(find_row(&groups, "", "Album").map(row_text), Some(album));
        let title = find_row(&groups, "", "Title").map(row_text).expect("title");
        assert!(
            title.split("; ").any(|part| return part == "Front"),
            "{title}"
        );
        assert!(!title.contains("Old"));
    }
}

/// The byte pair is valid UTF-8 but is two characters in the footer.
/// The ASCII fast path must not change how Latin-1 bytes are interpreted.
#[test]
fn a_legacy_footer_keeps_latin_one_and_does_not_emit_empty_fields() {
    let mut footer = id3v1_tag("abc", "Singer", "", "", 3);
    footer[3..6].copy_from_slice(&[0xc3, 0xa9, 0]);
    let bytes = [flac_file(&[], false), footer].concat();
    let facts = read_facts(Cursor::new(bytes), None).expect("FLAC");
    let groups = ordered_groups(Some(&facts), &app_for_tests());
    assert_eq!(
        find_row(&groups, "", "Title").map(row_text),
        Some("\u{c3}\u{a9}")
    );
    assert_eq!(
        find_row(&groups, "", "Artist").map(row_text),
        Some("Singer")
    );
    assert_eq!(find_row(&groups, "", "Album").map(row_text), None);
}
