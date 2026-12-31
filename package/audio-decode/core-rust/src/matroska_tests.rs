// SPDX-License-Identifier: LGPL-3.0-or-later
//! Small EBML documents exercise unknown lengths,
//! timestamp changes,
//! lacing and corruption.

/// Use the same Matroska reader and packet API as the player.
use super::{
    OpusReader,
    Packet,
};
/// Convert time assertions using the decoder's clock.
use crate::opus::RATE;
/// A seekable memory source lets each case control the exact bytes at a boundary.
use std::io::{
    Cursor,
    ErrorKind,
};

/// RFC 6716 CELT silence,
/// one 20 ms frame in each packet.
const SILENCE: &[u8] = &[0xf8, 0xff, 0xfe];
/// Number of frames in the silence packet.
const SAMPLES: u32 = RATE / 50;
/// A one-byte integer carrying the first track number.
const TRACK: u8 = 0x81;
/// The fixed-lacing flag in a Block or SimpleBlock.
const FIXED: u8 = 0x04;
/// The EBML unknown-size marker with its shortest width.
const UNKNOWN: u8 = u8::MAX;

/// What:
///     Construct short test elements using a one-byte EBML length.
/// Why:
///     Keep the test layout independent of the reader's variable-integer code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const field = [...id, 0x80 | data.length, ...data];
/// ```
fn element(
    id: &[u8],
    data: &[u8],
) -> Vec<u8> {
    assert!(data.len() < 0x7f);
    return [id, &[0x80 | data.len() as u8], data].concat();
}

/// A mono Opus track with zero pre-skip and an optional Matroska CodecDelay.
fn recording(
    delay: Option<u64>,
    clusters: &[u8],
) -> Vec<u8> {
    let doc_type = element(&[0x42, 0x82], b"webm");
    let mut file = element(&[0x1a, 0x45, 0xdf, 0xa3], &doc_type);
    file.extend_from_slice(&[0x18, 0x53, 0x80, 0x67, UNKNOWN]);
    let identity = b"OpusHead\x01\x01\x00\x00\x80\xbb\x00\x00\x00\x00\x00";
    let mut track = element(&[0xd7], &[1]);
    track.extend(element(&[0x83], &[2]));
    track.extend(element(&[0x86], b"A_OPUS"));
    track.extend(element(&[0x63, 0xa2], identity));
    if let Some(duration) = delay {
        track.extend(element(&[0x56, 0xaa], &duration.to_be_bytes()));
    }
    let entry = element(&[0xae], &track);
    file.extend(element(&[0x16, 0x54, 0xae, 0x6b], &entry));
    file.extend_from_slice(clusters);
    return file;
}

/// A following Cluster ends an open-ended Cluster without an explicit length.
fn cluster(time: u8) -> Vec<u8> {
    let mut bytes = vec![0x1f, 0x43, 0xb6, 0x75, UNKNOWN];
    bytes.extend(element(&[0xe7], &[time]));
    return bytes;
}

/// A pair of equal Opus packets in a single fixed-size lace with signed padding.
fn group(padding_ns: i32) -> Vec<u8> {
    let mut lace = vec![TRACK, 0, 0, FIXED, 1];
    lace.extend_from_slice(SILENCE);
    lace.extend_from_slice(SILENCE);
    let mut members = element(&[0xa1], &lace);
    members.extend(element(&[0x75, 0xa2], &padding_ns.to_be_bytes()));
    return element(&[0xa0], &members);
}

/// Assert that a test stream returns another complete packet.
fn packet(reader: &mut OpusReader<Cursor<Vec<u8>>>) -> Packet {
    return reader.next_packet().expect("valid block").expect("packet");
}

#[test]
fn signed_relative_time_and_cluster_gaps_survive_a_laced_block() {
    let mut bytes = cluster(0);
    bytes.extend(group(0));
    bytes.extend(cluster(100));
    let mut block = vec![TRACK];
    block.extend_from_slice(&(-10_i16).to_be_bytes());
    block.push(0);
    block.extend_from_slice(SILENCE);
    bytes.extend(element(&[0xa3], &block));
    let mut reader = OpusReader::open(Cursor::new(recording(None, &bytes))).expect("tracks");
    assert_eq!(packet(&mut reader).start_frame, 0);
    assert_eq!(packet(&mut reader).start_frame, u64::from(SAMPLES));
    let from_cluster = packet(&mut reader);
    assert_eq!(
        from_cluster.start_frame,
        u64::from(RATE) * (100 - 10) / 1000
    );
    assert_eq!(from_cluster.data, SILENCE);
    assert!(reader.next_packet().expect("end").is_none());
}

#[test]
fn end_padding_and_initial_delay_can_each_span_multiple_packets() {
    // The first 20 ms packet and one quarter of the second amount to 25 ms.
    let nanos = 25_000_000;
    let mut padded = cluster(0);
    padded.extend(group(nanos));
    let mut end = OpusReader::open(Cursor::new(recording(None, &padded))).expect("header");
    assert_eq!(packet(&mut end).trim_end, SAMPLES / 4);
    let discarded = packet(&mut end);
    assert_eq!(discarded.trim_end, SAMPLES);
    assert_eq!(discarded.start_frame, u64::from(SAMPLES * 3 / 4));
    for (delay, padding) in [(Some(nanos as u64), 0), (None, -nanos)] {
        let mut start = cluster(0);
        start.extend(group(padding));
        let mut reader = OpusReader::open(Cursor::new(recording(delay, &start))).expect("tracks");
        assert_eq!(packet(&mut reader).trim_start, SAMPLES);
        let remaining = packet(&mut reader);
        assert_eq!(remaining.trim_start, SAMPLES / 4);
        assert_eq!(remaining.start_frame, 0);
    }
}

#[test]
fn malformed_block_and_oversized_audio_fail_before_yielding_a_packet() {
    let mut broken = group(0);
    broken.pop();
    let excessive = group(i32::MAX);
    // A body claiming a full megabyte of un-laced data cannot be a valid Opus packet.
    let oversized = vec![0xa3, 0x30, 0, 0, TRACK, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
    for tail in [broken, excessive, oversized, vec![0xa3, UNKNOWN], vec![0]] {
        let mut bytes = cluster(0);
        bytes.extend(tail);
        let mut reader = OpusReader::open(Cursor::new(recording(None, &bytes))).expect("tracks");
        let error = reader.next_packet().expect_err("malformed audio");
        assert!(matches!(
            error.kind(),
            ErrorKind::InvalidData | ErrorKind::UnexpectedEof
        ));
        assert!(reader.next_packet().expect("terminal error").is_none());
    }
}

#[test]
fn child_sizes_cannot_escape_their_parent_even_when_the_file_continues() {
    let mut bytes = recording(None, &cluster(0));
    // Shorten the EBML header by one byte. The DocType now crosses its parent.
    bytes[4] -= 1;
    let Err(error) = OpusReader::open(Cursor::new(bytes)) else {
        panic!("escaped EBML header");
    };
    assert_eq!(error.kind(), ErrorKind::InvalidData);
}

/// Reader ownership,
/// duration probes and exact seeking across clusters and packet laces.
#[path = "matroska_seek_tests.rs"]
mod seeking;

/// Cue offsets,
/// unsupported track features and duration bounds.
#[path = "matroska_cue_tests.rs"]
mod cue_tests;

#[test]
fn metadata_cursor_uses_absolute_positions_and_rejects_stale_ranges() {
    let payload = element(&[0x9f], &[2]);
    let prefix = b"prefix";
    let mut source = Cursor::new([prefix.as_slice(), &payload].concat());
    source.set_position(prefix.len() as u64);
    let mut input = super::elements::Input::open(source).expect("metadata input");
    let first = input.position();
    assert_eq!(first, prefix.len() as u64);
    let field = input.next(None).expect("header").expect("field");
    assert_eq!(field.id, 0x9f);
    let end = field.limit().expect("size");
    assert!(input.integer(first, false).is_err());
    assert_eq!(input.integer(end, false).expect("channels"), 2);
    input.jump(first).expect("rewind");
    input.skip(end).expect("skip");
    assert!(input.next(None).expect("EOF").is_none());
}

#[test]
fn missing_track_number_is_a_diagnostic_but_incomplete_input_rewinds() {
    use crate::playback::{
        Access,
        Opened,
    };
    let mut file = recording(None, &cluster(0));
    let number = file
        .windows(3)
        .position(|field| return field == [0xd7, 0x81, 1])
        .expect("TrackNumber");
    // Replacing the field with an equal-sized Void keeps the parent sizes valid.
    file[number] = 0xec;
    let Err(error) = Opened::open(Cursor::new(file), Access::Complete) else {
        panic!("missing TrackNumber lost its diagnostic");
    };
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert_eq!(error.to_string(), "Audio TrackEntry has no track number");
    let truncated = recording(None, &[]);
    let Opened::Other(source) =
        Opened::open(Cursor::new(&truncated), Access::Complete).expect("probe")
    else {
        panic!("incomplete input was claimed");
    };
    assert_eq!(source.position(), 0);
}

#[test]
fn unknown_segment_junk_resynchronizes_once_without_accepting_nested_ids() {
    let mut packet_data = cluster(0);
    packet_data.extend(group(0));
    let valid = recording(None, &packet_data);
    let start = valid
        .windows(4)
        .position(|id| return id == [0x16, 0x54, 0xae, 0x6b])
        .expect("Tracks");
    let mut source = valid[..start].to_vec();
    // Same prefix as the desktop's damaged-file control.
    source.extend(std::iter::repeat_n(0x0a, 134));
    source.extend(element(&[0x83], &[2]));
    source.extend_from_slice(&valid[start..]);
    let mut reader = OpusReader::open(Cursor::new(source)).expect("recovered tracks");
    assert_eq!(packet(&mut reader).data, SILENCE);
    reader
        .seek_to_frame(u64::from(SAMPLES))
        .expect("seek after recovery");
    assert_eq!(packet(&mut reader).start_frame, u64::from(SAMPLES));
    let mut too_far = valid[..start].to_vec();
    too_far.extend(std::iter::repeat_n(
        0x0a,
        super::resync::RESYNC_MAX_BYTES as usize,
    ));
    too_far.extend_from_slice(&valid[start..]);
    assert!(OpusReader::open(Cursor::new(too_far)).is_err());
}
