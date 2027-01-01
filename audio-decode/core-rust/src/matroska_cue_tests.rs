// SPDX-License-Identifier: LGPL-3.0-or-later
//! Prove that audio block cues,
//! rejected codec layouts and bounded probes affect real reads.

/// The search budget applies to all parsed bytes including headers of an unknown-sized Cluster.
use super::super::seeking::WINDOW;
/// Build the same one-byte field lengths and Opus silence as the other EBML tests.
use super::{
    Cursor,
    ErrorKind,
    OpusReader,
    RATE,
    SILENCE,
    TRACK,
    cluster,
    element,
    group,
    packet,
    recording,
};

/// Identify the first byte of the Segment payload in a fixture built by recording().
fn segment_base(header: &[u8]) -> usize {
    let tracks = [0x16, 0x54, 0xae, 0x6b];
    return header
        .windows(tracks.len())
        .position(|id| return id == tracks)
        .expect("Tracks");
}

#[test]
fn compressed_encrypted_or_dependent_audio_tracks_stay_with_the_general_reader() {
    // ContentEncodings indicates compression or encryption. CodecDecodeAll=0
    // means a standalone decoder cannot decode all of this track's packets.
    for field in [element(&[0x6d, 0x80], &[]), element(&[0xaa], &[0])] {
        let mut bytes = recording(None, &[]);
        let tracks_size = segment_base(&bytes) + size_of::<u32>();
        let entry_size = tracks_size + 2;
        bytes[tracks_size] += field.len() as u8;
        bytes[entry_size] += field.len() as u8;
        bytes.extend(field);
        bytes.extend(cluster(0));
        bytes.extend(group(0));
        let Err((source, error)) = OpusReader::try_open(Cursor::new(&bytes)) else {
            panic!("unsupported Matroska track claimed as Opus");
        };
        assert_eq!(source.into_inner(), &bytes);
        assert_eq!(error.kind(), ErrorKind::Unsupported);
    }
}

/// A one-track cue with one-byte positions,
/// relative to their distinct parent origins.
fn cue(
    time: u8,
    cluster_offset: usize,
    relative: usize,
) -> Vec<u8> {
    let mut positions = element(&[0xf7], &[1]);
    positions.extend(element(
        &[0xf1],
        &[u8::try_from(cluster_offset).expect("cluster offset")],
    ));
    positions.extend(element(
        &[0xf0],
        &[u8::try_from(relative).expect("relative offset")],
    ));
    let mut point = element(&[0xb3], &[time]);
    point.extend(element(&[0xb7], &positions));
    return element(&[0x1c, 0x53, 0xbb, 0x6b], &element(&[0xbb], &point));
}

#[test]
fn audio_cue_jumps_inside_a_cluster_without_scanning_the_skipped_blocks() {
    let mut bytes = recording(None, &[]);
    let mut body = element(&[0xe7], &[0]);
    // One simple 20 ms Opus packet per block. The last block has its own cue.
    let target_ms = 200;
    let mut relative = 0;
    for time in (0..=target_ms).step_by(20) {
        relative = body.len();
        let mut block = vec![TRACK, 0, time, 0];
        block.extend_from_slice(SILENCE);
        body.extend(element(&[0xa3], &block));
    }
    let start = bytes.len() - segment_base(&bytes) + cue(target_ms, 0, relative).len();
    bytes.extend(cue(target_ms, start, relative));
    bytes.extend(element(&[0x1f, 0x43, 0xb6, 0x75], &body));
    let mut reader = OpusReader::open(Cursor::new(bytes)).expect("indexed track");
    let before = reader.bytes_read();
    let frame = u64::from(target_ms) * u64::from(RATE) / 1000;
    reader.seek_to_frame(frame).expect("indexed seek");
    assert_eq!(packet(&mut reader).start_frame, frame);
    assert!(reader.bytes_read() - before < body.len() as u64);
}

#[test]
fn oversized_uncued_search_returns_without_draining_or_losing_the_source() {
    let mut blocks = cluster(0);
    blocks.extend(group(0));
    // Empty Void elements each cost one ID byte and a length byte.
    let padding = element(&[0xec], &[]);
    blocks.extend(padding.repeat(WINDOW as usize));
    let mut reader = OpusReader::open(Cursor::new(recording(None, &blocks))).expect("open track");
    let before = reader.bytes_read();
    assert_eq!(
        reader.duration_frames().expect("no reliable duration"),
        None
    );
    assert!(reader.bytes_read() - before <= WINDOW);
    assert_eq!(packet(&mut reader).data, SILENCE);
}
