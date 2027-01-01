// SPDX-License-Identifier: LGPL-3.0-or-later
//! Check File details selection,
//! late tags,
//! nested chapters and byte bounds.

use super::{
    ATTACHMENTS,
    CHAPTERS,
    CLUSTER,
    EBML,
    INFO,
    SEEK_HEAD,
    SEGMENT,
    TAGS,
    TRACKS,
    read,
};
use crate::{
    invented_container_builders::{
        ebml,
        ebml_string,
        ebml_uint,
    },
    invented_file_builders::CountingSource,
};
use std::{
    io::Cursor,
    sync::{
        Arc,
        atomic::{
            AtomicUsize,
            Ordering,
        },
    },
};

/// Use an open-ended Segment because unfinished recordings can have no final size.
fn document(body: &[u8]) -> Vec<u8> {
    let mut result = ebml(&EBML.to_be_bytes(), &ebml_string(&[0x42, 0x82], "matroska"));
    result.extend_from_slice(&SEGMENT.to_be_bytes());
    result.push(u8::MAX);
    result.extend_from_slice(body);
    return result;
}

/// One floating-point track.
/// Its TrackUID is deliberately different from TrackNumber.
fn track(uid: u64) -> Vec<u8> {
    let audio = [
        ebml(&[0xb5], &24_000.0_f32.to_be_bytes()),
        ebml(&[0x78, 0xb5], &48_000.0_f64.to_be_bytes()),
        ebml_uint(&[0x62, 0x64], 32),
    ]
    .concat();
    let fields = [
        ebml_uint(&[0xd7], 1),
        ebml_uint(&[0x73, 0xc5], uid),
        ebml_uint(&[0x83], 2),
        ebml_string(&[0x86], "A_PCM/FLOAT/IEEE"),
        ebml(&[0xe1], &audio),
    ]
    .concat();
    return ebml(&TRACKS.to_be_bytes(), &ebml(&[0xae], &fields));
}

/// Place Targets last so the name cannot be committed until its scope is known.
fn tag(
    key: &str,
    value: &str,
    target: &[u8],
) -> Vec<u8> {
    let named = [
        ebml_string(&[0x45, 0xa3], key),
        ebml_string(&[0x44, 0x87], value),
    ]
    .concat();
    let fields = [ebml(&[0x67, 0xc8], &named), ebml(&[0x63, 0xc0], target)].concat();
    return ebml(&[0x73, 0x73], &fields);
}

/// A fixed-width SeekPosition keeps the table length independent of the final byte address.
fn index(position: u64) -> Vec<u8> {
    let seek = [
        ebml(&[0x53, 0xab], &TAGS.to_be_bytes()),
        ebml(&[0x53, 0xac], &position.to_be_bytes()),
    ]
    .concat();
    return ebml(&SEEK_HEAD.to_be_bytes(), &ebml(&[0x4d, 0xbb], &seek));
}

#[test]
fn an_indexed_audio_title_wins_without_loading_sound_or_pictures() {
    let uid = 75;
    let payload = vec![0; crate::tags::MAX_TAG_TEXT_BYTES];
    let cluster = ebml(&CLUSTER.to_be_bytes(), &payload);
    let attachment = [
        ebml(&[0x46, 0x5c], &payload),
        ebml_string(&[0x46, 0x6e], "Cover.PNG"),
    ]
    .concat();
    let files = ebml(
        &ATTACHMENTS.to_be_bytes(),
        &ebml(&[0x61, 0xa7], &attachment),
    );
    let info = ebml(
        &INFO.to_be_bytes(),
        &ebml_string(&[0x7b, 0xa9], "Info fallback"),
    );
    let before = [files, info, track(uid), cluster].concat();
    let position = (index(0).len() + before.len()) as u64;
    let chosen = ebml_uint(&[0x63, 0xc5], uid);
    let tags = [
        tag("TITLE", "Wrong track", &ebml_uint(&[0x63, 0xc5], uid + 1)),
        tag("TITLE", "Chosen recording", &chosen),
        tag("ARTIST", "Artist name", &chosen),
        tag("HANDLER_NAME", "SoundHandler", &chosen),
        tag("DURATION", "Stream duration", &chosen),
    ]
    .concat();
    let segment = [index(position), before, ebml(&TAGS.to_be_bytes(), &tags)].concat();
    let bytes = Arc::new(AtomicUsize::new(0));
    let mut source = CountingSource {
        inner: Cursor::new(document(&segment)),
        read_bytes: bytes.clone(),
        seek_count: Arc::new(AtomicUsize::new(0)),
    };
    let facts = read(&mut source, Some("mka")).expect("indexed Matroska");
    assert!(bytes.load(Ordering::Relaxed) < payload.len());
    let selected: Vec<_> = facts
        .tag_records
        .iter()
        .map(|tag| return tag.raw_text.as_str())
        .collect();
    assert_eq!(selected, ["Chosen recording", "Artist name"]);
    assert_eq!(facts.pictures.len(), 1);
    assert_eq!(facts.pictures[0].format, "PNG");
    assert_eq!(facts.pictures[0].bytes, payload.len());
    assert_eq!(facts.duration_secs, None);
    assert!(facts.float_bits);
    assert_eq!(facts.channels, Some(1));
    assert_eq!(facts.sample_rate, Some(48_000));
    assert_eq!(facts.sound_bit_rate_bps, Some(48_000 * 32));
}

#[test]
fn chapter_display_and_targeted_titles_preserve_the_original_source_order() {
    let child_uid = 91;
    let child = [
        ebml_uint(&[0x73, 0xc4], child_uid),
        ebml_uint(&[0x91], 1_500_000_000),
    ]
    .concat();
    let parent = [
        ebml_uint(&[0x91], 0),
        ebml(&[0x80], &ebml_string(&[0x85], "Parent")),
        ebml(&[0xb6], &child),
    ]
    .concat();
    let chapters = ebml(
        &CHAPTERS.to_be_bytes(),
        &ebml(&[0x45, 0xb9], &ebml(&[0xb6], &parent)),
    );
    let chapter_tag = tag("TITLE", "Child", &ebml_uint(&[0x63, 0xc4], child_uid));
    let info = [
        ebml(&[0x44, 0x89], &1_000.0_f32.to_be_bytes()),
        ebml_uint(&[0x2a, 0xd7, 0xb1], 2_000_000),
        ebml_string(&[0x7b, 0xa9], "Info title"),
    ]
    .concat();
    let segment = [
        chapters,
        ebml(&TAGS.to_be_bytes(), &chapter_tag),
        ebml(&INFO.to_be_bytes(), &info),
        track(7),
    ]
    .concat();
    let facts = read(&mut Cursor::new(document(&segment)), None).expect("chapters");
    assert_eq!(facts.tag_records.len(), 1);
    assert_eq!(facts.tag_records[0].raw_text, "Info title");
    assert_eq!(facts.duration_secs, Some(2.0));
    assert_eq!(facts.chapters.len(), 2);
    assert_eq!(facts.chapters[0].title.as_deref(), Some("Parent"));
    assert_eq!(facts.chapters[1].title.as_deref(), Some("Child"));
    assert_eq!(facts.chapters[1].start_secs, 1.5);
}

#[test]
fn invalid_sizes_and_nonfinite_clocks_cannot_supply_file_details() {
    let tracks = track(12);
    let missing = ebml(&INFO.to_be_bytes(), &[]);
    for segment in [
        tracks.clone(),
        missing,
        [
            ebml(
                &INFO.to_be_bytes(),
                &ebml(&[0x44, 0x89], &f64::NAN.to_be_bytes()),
            ),
            tracks.clone(),
        ]
        .concat(),
        [ebml(&INFO.to_be_bytes(), &[0x44, 0x89, 0x88]), tracks].concat(),
    ] {
        assert!(read(&mut Cursor::new(document(&segment)), None).is_err());
    }
}

#[test]
fn flac_depth_can_come_from_codec_private_and_nested_tags_keep_scope() {
    let private = crate::invented_file_builders::flac_file(&[], false);
    let entry = [
        ebml_uint(&[0xd7], 1),
        ebml_uint(&[0x83], 2),
        ebml_string(&[0x86], "A_FLAC"),
        ebml(&[0x63, 0xa2], &private),
        ebml(&[0xe1], &ebml(&[0xb5], &48_000.0_f32.to_be_bytes())),
    ]
    .concat();
    let album = tag("TITLE", "Album name", &ebml_uint(&[0x68, 0xca], 50));
    let sort = ebml(
        &[0x67, 0xc8],
        &[
            ebml_string(&[0x45, 0xa3], "SORT_WITH"),
            ebml_string(&[0x44, 0x87], "Sort title"),
        ]
        .concat(),
    );
    let song = [
        ebml_string(&[0x45, 0xa3], "TITLE"),
        ebml_string(&[0x44, 0x87], "Song name"),
        sort,
    ]
    .concat();
    let tags = [
        ebml(&[0x63, 0xc0], &ebml_string(&[0x63, 0xca], "SONG")),
        ebml(&[0x67, 0xc8], &song),
    ]
    .concat();
    let body = [
        ebml(&INFO.to_be_bytes(), &[]),
        ebml(
            &TAGS.to_be_bytes(),
            &[album, ebml(&[0x73, 0x73], &tags)].concat(),
        ),
        ebml(&TRACKS.to_be_bytes(), &ebml(&[0xae], &entry)),
    ]
    .concat();
    let facts = read(&mut Cursor::new(document(&body)), None).expect("FLAC metadata");
    assert_eq!(facts.bits_per_sample, Some(16));
    assert_eq!(facts.sound_bit_rate_bps, None);
    let tags_found: Vec<_> = facts
        .tag_records
        .iter()
        .map(|record| return (record.raw_key.as_str(), record.raw_text.as_str()))
        .collect();
    assert!(tags_found.contains(&("TITLE", "Song name")));
    assert!(tags_found.contains(&("TSOT", "Sort title")));
    assert!(tags_found.contains(&("ALBUM", "Album name")));
}

#[test]
fn an_open_segment_recovers_its_info_after_a_damaged_prefix() {
    let title = "Recovered title";
    let info = ebml(&INFO.to_be_bytes(), &ebml_string(&[0x7b, 0xa9], title));
    // Reproduce the interrupted Segment prefix in the desktop player's repair test.
    let segment = [vec![0x0a; 134], info, track(7)].concat();
    let facts = read(&mut Cursor::new(document(&segment)), None).expect("recovered metadata");
    assert_eq!(facts.tag_records[0].raw_text, title);
}
