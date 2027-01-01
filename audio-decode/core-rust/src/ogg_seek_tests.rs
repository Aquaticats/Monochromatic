//! Validate page bisection against linear packet reads,
//! including held partial files.
//! Synthetic audio here exercises framing only.
//! The fixture tests use the C decoder.

use super::{
    BEGIN,
    CONTINUE,
    DURATION,
    END,
    FIRST_AUDIO,
    SERIAL_BYTE,
    SILENCE,
    headers,
    make_page,
    one,
    packet,
    update_checksum,
};
use crate::ogg::{
    OpusReader,
    Packet,
    page::MAX_PAGE,
};
use std::io::{
    self,
    Cursor,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// Start above zero and discard every frame of the first packet and half of the next.
/// Each later packet starts on the preceding page and ends on the current page.
/// Vary the packet size to defeat an estimator that assumes a constant bit rate.
fn continued_file(count: u32) -> Vec<u8> {
    let mut data = headers((DURATION + DURATION / 2) as u16);
    let offset = 3 * DURATION;
    let mut previous_tail = SILENCE.to_vec();
    for number in 0..count {
        let final_page = number + 1 == count;
        let end_trim = if final_page { DURATION / 4 } else { 0 };
        let granule = offset + DURATION * (number + 1) - end_trim;
        let mut laces = vec![previous_tail.len() as u8];
        let mut body = std::mem::take(&mut previous_tail);
        if !final_page {
            // A code-zero Opus frame can have up to 1,275 bytes after its TOC.
            let segments = 1 + (number % 4) as usize;
            laces.extend(vec![u8::MAX; segments]);
            let mut prefix = vec![0; segments * usize::from(u8::MAX)];
            prefix[0] = SILENCE[0];
            prefix[1..5].copy_from_slice(&number.to_le_bytes());
            body.extend(prefix);
            previous_tail.push(number as u8);
        }
        let mut flags = if number == 0 { 0 } else { CONTINUE };
        if final_page {
            flags |= END;
        }
        data.extend(make_page(
            flags,
            i64::from(granule),
            FIRST_AUDIO + number,
            &laces,
            &body,
        ));
    }
    return data;
}

/// Read the same complete packet range without repositioning.
fn linear(data: &[u8]) -> Vec<Packet> {
    let mut reader = OpusReader::open(data).expect("headers");
    let mut packets = Vec::new();
    while let Some(next) = reader.next_packet().expect("complete data") {
        packets.push(next);
    }
    return packets;
}

#[test]
fn seeking_continued_packets_preserves_offsets_durations_trims_and_byte_ranges() {
    // A single seek near the end must read less than half of this file.
    let count = 4096;
    let data = continued_file(count);
    let expected = linear(&data);
    let duration = u64::from(DURATION * count - DURATION * 7 / 4);
    let mut reader = OpusReader::open(Cursor::new(&data)).expect("headers");
    let at_open = reader.bytes_read();
    assert_eq!(reader.known_duration_frames(), None);
    assert_eq!(reader.duration_frames().expect("duration"), Some(duration));
    // The first completed page plus the tail window are independent of the file length.
    assert!(reader.bytes_read() - at_open <= (MAX_PAGE * 2) as u64);
    let after_probe = reader.bytes_read();
    assert_eq!(reader.duration_frames().expect("cached"), Some(duration));
    assert_eq!(reader.bytes_read(), after_probe);
    assert_eq!(packet(&mut reader), expected[0]);
    let began = reader.bytes_read();
    reader.seek_to_frame(duration - 1).expect("near end");
    assert_eq!(packet(&mut reader), *expected.last().expect("final packet"));
    assert!(reader.bytes_read() - began < data.len() as u64 / 2);
    // Relative zero includes the fully trimmed history the decoder needs.
    reader.seek_to_frame(0).expect("rewind");
    assert_eq!(packet(&mut reader), expected[0]);
    assert_eq!(expected[0].trim_start, DURATION);
    for target in [duration / 2, 1, duration / 3, duration / 7, u64::MAX] {
        reader.seek_to_frame(target).expect("weighted seek");
        let wanted = target.min(duration - 1) + expected[0].start_frame;
        let at = expected.partition_point(|p| return p.start_frame <= wanted) - 1;
        assert_eq!(packet(&mut reader), expected[at]);
        if let Some(next) = expected.get(at + 1) {
            assert_eq!(packet(&mut reader), *next);
        } else {
            assert!(reader.next_packet().expect("EOS").is_none());
        }
    }
}

#[test]
fn a_chain_longer_than_the_tail_window_keeps_seeks_inside_the_first_recording() {
    // Give both sides of the join enough bytes for independent bisection probes.
    // Each non-final page of continued_file has at least one full segment.
    let count = (2 * MAX_PAGE).div_ceil(usize::from(u8::MAX)) as u32 + 1;
    let first = continued_file(count);
    let expected = linear(&first);
    let next = include_bytes!("../../../music-player/desktop-app/fixture/seek.ogg");
    let suffix = next.repeat(first.len().div_ceil(next.len()));
    let joined = [first.as_slice(), &suffix].concat();
    let mut reader = OpusReader::open(Cursor::new(joined)).expect("headers");
    let duration = u64::from(DURATION * count - DURATION * 7 / 4);
    assert_eq!(
        reader.duration_frames().expect("first duration"),
        Some(duration)
    );
    assert_eq!(reader.verified_end, Some(first.len() as u64));
    assert_eq!(packet(&mut reader), expected[0]);
    reader.seek_to_frame(duration - 1).expect("final packet");
    assert_eq!(packet(&mut reader), *expected.last().expect("end"));
    assert!(
        reader
            .next_packet()
            .expect("first recording ended")
            .is_none()
    );
    reader.seek_to_frame(0).expect("rewind");
    assert_eq!(packet(&mut reader), expected[0]);
}

#[test]
fn failed_probe_and_successful_reader_both_give_back_the_source() {
    let other = b"this is not an Ogg stream";
    let Err((recovered, error)) = OpusReader::try_open(Cursor::new(other)) else {
        panic!("unexpected Ogg input");
    };
    assert_eq!(error.kind(), ErrorKind::UnexpectedEof);
    assert_eq!(recovered.into_inner(), other);
    let prefix = b"non-audio prefix";
    let mut data = prefix.to_vec();
    data.extend(continued_file(4));
    let mut source = Cursor::new(data.as_slice());
    source.set_position(prefix.len() as u64);
    let mut reader = OpusReader::try_open(source).expect("embedded stream");
    let first = packet(&mut reader);
    let duration = reader.duration_frames().expect("duration");
    assert_eq!(duration, Some(u64::from(DURATION * 9 / 4)));
    reader.seek_to_frame(0).expect("rewind inside source");
    assert_eq!(packet(&mut reader), first);
    assert_eq!(reader.into_inner().into_inner(), data);
}

/// A held file whose logical length exceeds the available prefix.
/// Any query at the far end is visible through the counters.
struct Held {
    input: Cursor<Vec<u8>>,
    tail_seeks: usize,
}

impl Read for Held {
    fn read(
        &mut self,
        bytes: &mut [u8],
    ) -> io::Result<usize> {
        if self.input.position() >= self.input.get_ref().len() as u64 {
            return Err(io::Error::from(ErrorKind::WouldBlock));
        }
        return self.input.read(bytes);
    }
}

impl Seek for Held {
    fn seek(
        &mut self,
        position: SeekFrom,
    ) -> io::Result<u64> {
        if let SeekFrom::End(_) = position {
            self.tail_seeks += 1;
            return Err(io::Error::from(ErrorKind::WouldBlock));
        }
        return self.input.seek(position);
    }
}

#[test]
fn held_prefix_opens_rewinds_and_seeks_locally_without_consulting_the_tail() {
    let mut bytes = headers(0);
    let before_audio = bytes.len() as u64;
    let two_packets = SILENCE.repeat(2);
    bytes.extend(make_page(
        0,
        i64::from(DURATION * 2),
        FIRST_AUDIO,
        &[SILENCE.len() as u8; 2],
        &two_packets,
    ));
    let held = Held {
        input: Cursor::new(bytes),
        tail_seeks: 0,
    };
    let mut reader = OpusReader::open(held).expect("only reads headers");
    assert_eq!(reader.bytes_read(), before_audio);
    assert_eq!(reader.known_duration_frames(), None);
    reader
        .seek_to_frame(u64::from(DURATION))
        .expect("second packet");
    assert_eq!(packet(&mut reader).start_frame, u64::from(DURATION));
    reader.seek_to_frame(1).expect("back into first packet");
    assert_eq!(packet(&mut reader).start_frame, 0);
    reader.seek_to_frame(0).expect("rewind");
    assert_eq!(packet(&mut reader).start_frame, 0);
    assert_eq!(packet(&mut reader).start_frame, u64::from(DURATION));
    assert_eq!(reader.known_duration_frames(), None);
    let error = reader.next_packet().expect_err("beyond held bytes");
    assert_eq!(error.kind(), ErrorKind::WouldBlock);
    assert_eq!(reader.get_ref().tail_seeks, 0);
}

#[test]
fn duration_rejects_unfinished_chains_and_serial_changes_and_preserves_the_next_packet() {
    let mut data = headers(0);
    let end = i64::from(DURATION);
    data.extend(one(0, end, FIRST_AUDIO, SILENCE));
    let mut last = one(END, end * 2, FIRST_AUDIO + 1, SILENCE);
    let mut partial = OpusReader::open(Cursor::new(&data)).expect("headers");
    assert_eq!(partial.duration_frames().expect("partial"), None);
    assert_eq!(packet(&mut partial).data, SILENCE);
    last[SERIAL_BYTE] ^= 1;
    update_checksum(&mut last);
    let mut foreign = data.clone();
    foreign.extend_from_slice(&last);
    let mut interleaved = OpusReader::open(Cursor::new(foreign)).expect("headers");
    let error = interleaved.duration_frames().expect_err("mixed streams");
    assert_eq!(error.kind(), ErrorKind::Unsupported);
    assert_eq!(packet(&mut interleaved).data, SILENCE);
    // A second stream can start even when the first one fits on one page.
    let mut chained = headers(0);
    chained.extend(one(END, end, FIRST_AUDIO, SILENCE));
    chained.extend(one(BEGIN, 0, 0, b"another stream"));
    let mut reader = OpusReader::open(Cursor::new(chained)).expect("headers");
    let trailing = reader.duration_frames().expect_err("trailing stream");
    assert_eq!(trailing.kind(), ErrorKind::Unsupported);
}
