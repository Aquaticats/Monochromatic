//! Boundary controls for container-independent metadata.
//! The generated frames follow the ID3v2.2,
//! ID3v2.3 and ID3v2.4 layouts.
//! All file data is invented and no app library is touched.

use crate::{
    AudioFileFacts,
    id3v2,
    invented_file_builders,
    tags::{
        self,
        MAX_TAG_RECORDS,
    },
    vorbis_comments,
    wave_info::TAG_BYTES_LIMIT,
};
use flate2::{
    Compression,
    write::ZlibEncoder,
};
use std::{
    io::{
        Cursor,
        Write,
    },
    time::Instant,
};

/// ID3v2 tags carry four size bytes with seven value bits per byte.
fn safe(len: usize) -> [u8; 4] {
    return std::array::from_fn(|i| return ((len >> ((3 - i) * 7)) & 127) as u8);
}

fn frame(
    v: u8,
    id: &[u8],
    flags: u8,
    data: &[u8],
) -> Vec<u8> {
    let mut body = id.to_vec();
    let size = (data.len() as u32).to_be_bytes();
    match v {
        2 => body.extend_from_slice(&size[1..]),
        3 => body.extend_from_slice(&size),
        4 => body.extend_from_slice(&safe(data.len())),
        _ => unreachable!(),
    }
    if v != 2 {
        body.extend_from_slice(&[0, flags]);
    }
    body.extend_from_slice(data);
    return body;
}

fn tag(
    version: u8,
    flags: u8,
    body: &[u8],
) -> Vec<u8> {
    let mut result = b"ID3".to_vec();
    result.extend_from_slice(&[version, 0, flags]);
    result.extend_from_slice(&safe(body.len()));
    result.extend_from_slice(body);
    return result;
}

fn parse(bytes: &[u8]) -> AudioFileFacts {
    let mut facts = AudioFileFacts::default();
    let start = Instant::now();
    id3v2::read(&mut Cursor::new(bytes), &mut facts).expect("tag");
    eprintln!("Read {} bytes of ID3 in {:?}", bytes.len(), start.elapsed());
    return facts;
}

#[test]
fn id3_lengths_encodings_and_picture_links_do_not_consume_the_next_frame() {
    let short = tag(2, 0, &frame(2, b"TT2", 0, b"\0Short"));
    assert_eq!(parse(&short).tag_records[0].raw_text, "Short");
    let payload = [1, 0xff, 0xfe, b'A', 0, b'B', 0, 0, 0];
    let old = tag(3, 0, &frame(3, b"TIT2", 0, &payload));
    assert_eq!(parse(&old).tag_records[0].raw_text, "AB");
    let name = frame(4, b"TXXX", 0, b"\x03TITLE\0From custom text");
    let unsynced = frame(4, b"TPE1", 2, &[0, 0xff, 0, 0xe1]);
    let link = frame(4, b"APIC", 0, b"\0-->\0\x03\0file:///not-read");
    let encrypted = frame(4, b"TALB", 4, b"\0Hidden");
    let big_endian = frame(4, b"TCON", 0, &[2, 0, b'1', 0, b'3']);
    let modern = tag(
        4,
        0,
        &[name, unsynced, link, encrypted, big_endian].concat(),
    );
    let read = parse(&modern);
    assert!(read.pictures.is_empty());
    let values = read
        .tag_records
        .iter()
        .map(|tag| return tag.raw_text.as_str())
        .collect::<Vec<_>>();
    assert_eq!(values, ["From custom text", "ÿá", "Pop"]);
    for end in 0..modern.len() {
        let mut truncated = AudioFileFacts::default();
        let status = id3v2::read(&mut Cursor::new(&modern[..end]), &mut truncated);
        assert!(status.is_err() || truncated.tag_records.is_empty());
    }
}

fn compressed(payload: &[u8]) -> Vec<u8> {
    let mut stream = ZlibEncoder::new(Vec::new(), Compression::fast());
    stream.write_all(payload).expect("test compression");
    let mut data = safe(payload.len()).to_vec();
    data.extend(stream.finish().expect("finished tag stream"));
    return frame(4, b"TIT2", 9, &data);
}

#[test]
fn an_inflated_text_larger_than_the_budget_cannot_displace_the_next_tag() {
    let rejected = compressed(&vec![b'X'; TAG_BYTES_LIMIT + 1]);
    let accepted = compressed(b"\x03Good");
    let read = parse(&tag(4, 0, &[rejected, accepted].concat()));
    assert_eq!(read.tag_records.len(), 1);
    assert_eq!(read.tag_records[0].raw_text, "Good");
}

#[test]
fn chapters_keep_timestamps_and_avoid_recursive_chapter_interpretation() {
    let mut chapter = b"chapter\0".to_vec();
    chapter.extend_from_slice(&1500_u32.to_be_bytes());
    chapter.extend_from_slice(&[0xff; 12]);
    chapter.extend(frame(4, b"CHAP", 0, b"inner"));
    chapter.extend(frame(4, b"TIT2", 0, b"\x03Chapter title"));
    let read = parse(&tag(4, 0, &frame(4, b"CHAP", 0, &chapter)));
    assert_eq!(read.chapters.len(), 1);
    assert_eq!(read.chapters[0].start_secs, 1.5);
    assert_eq!(read.chapters[0].title.as_deref(), Some("Chapter title"));
}

#[test]
fn a_vorbis_chapter_may_be_named_before_its_time_and_bad_art_does_not_hide_text() {
    let fields = [
        "CHAPTER003NAME=Opening",
        "METADATA_BLOCK_PICTURE=!",
        "CHAPTER003=00:01:02.5",
        "TITLE=Progressive",
    ];
    let mut data = 0u32.to_le_bytes().to_vec();
    data.extend_from_slice(&(fields.len() as u32).to_le_bytes());
    for item in fields {
        data.extend_from_slice(&(item.len() as u32).to_le_bytes());
        data.extend_from_slice(item.as_bytes());
    }
    let mut facts = AudioFileFacts::default();
    vorbis_comments::read(&data, &mut facts);
    assert_eq!(facts.chapters[0].title.as_deref(), Some("Opening"));
    assert_eq!(facts.chapters[0].start_secs, 62.5);
    assert_eq!(facts.tag_records[0].raw_text, "Progressive");
    assert!(facts.pictures.is_empty());
    let mut small = AudioFileFacts::default();
    vorbis_comments::read(&data[..data.len() - 1], &mut small);
    assert_eq!(small.chapters.len(), 1);
    assert!(small.tag_records.is_empty());
}

#[test]
fn a_compound_tag_respects_the_overall_row_limit() {
    let mut records = Vec::new();
    for _ in 0..MAX_TAG_RECORDS - 1 {
        tags::add_text(&mut records, "TITLE", "test");
    }
    tags::add_text(&mut records, "TRACK", "2/3");
    assert_eq!(records.len(), MAX_TAG_RECORDS);
    assert_eq!(records.last().expect("final partial pair").raw_text, "2/3");
    tags::add_text(&mut records, "COMMENT", "over capacity");
    assert_eq!(records.len(), MAX_TAG_RECORDS);
    let invalid = vec![0xff; 64];
    assert!(crate::read_facts(Cursor::new(invalid), Some("mp3")).is_none());
    let with_bad_tag = invented_file_builders::id3v2_file(&[("TIT2", "No sound")]);
    assert!(crate::read_facts(Cursor::new(with_bad_tag), Some("mp3")).is_none());
}

/// Repeated expansion must spend the same allowance across adjacent tags
/// and chapter frames.
/// Reading uncompressed data can continue afterwards.
#[test]
fn inflated_bytes_are_bounded_across_tags_and_inside_chapters() {
    let full_block = vec![0; TAG_BYTES_LIMIT];
    let max_body = crate::reading::VISUAL_BYTES_LIMIT + TAG_BYTES_LIMIT;
    let mut empty = compressed(&full_block);
    // An unrecognised frame still costs all its decompressed bytes.
    empty[..4].copy_from_slice(b"XIGN");
    let count = max_body / full_block.len();
    let spent = tag(4, 0, &empty.repeat(count));
    let mut chapter = b"start\0".to_vec();
    chapter.extend_from_slice(&[0; 16]);
    chapter.extend(compressed(b"\x03Nested"));
    let rest = tag(
        4,
        0,
        &[
            frame(4, b"CHAP", 0, &chapter),
            compressed(b"\x03Too much"),
            frame(4, b"TIT2", 0, b"\x03Plain"),
        ]
        .concat(),
    );
    let room = parse(&rest);
    assert_eq!(room.chapters[0].title.as_deref(), Some("Nested"));
    assert_eq!(room.tag_records[0].raw_text, "Too much");
    let exhausted = parse(&[spent, rest].concat());
    assert_eq!(exhausted.chapters[0].title, None);
    // The unknown frames each contribute one raw field.
    assert_eq!(exhausted.tag_records.len(), count + 1);
    assert_eq!(exhausted.tag_records[count].raw_text, "Plain");
}
