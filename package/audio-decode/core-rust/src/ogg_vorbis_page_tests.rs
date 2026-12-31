//! Exercise page-level timing,
//! continued packets and malformed streams.
//! Repackage the player's compressed fixture packets with fresh CRCs.
//! This tests positions unavailable in the small original file.

use super::{
    Access,
    Cursor,
    MONO,
    Opened,
    drain,
    open,
    raw_packets,
};
use crate::ogg::page::{
    HEADER_BYTES,
    MAX_PAGE,
    checksum,
};
use crate::vorbis::Decoder;
use std::io::{
    Seek,
    SeekFrom,
};

// Ogg flags and segment terminator from RFC 3533 section 6.
const CONTINUED: u8 = 1;
const BEGIN: u8 = 2;
const END: u8 = 4;
const FULL: usize = u8::MAX as usize;

/// Serial and page sequence are independent of the packet bytes.
struct Stream {
    output: Vec<u8>,
    sequence: u32,
}

impl Stream {
    fn push(
        &mut self,
        flags: u8,
        granule: i64,
        laces: &[u8],
        bytes: &[u8],
    ) {
        let mut page = b"OggS\0".to_vec();
        page.push(flags);
        page.extend(granule.to_le_bytes());
        page.extend(1u32.to_le_bytes());
        page.extend(self.sequence.to_le_bytes());
        self.sequence += 1;
        let checksum_slot = page.len();
        page.extend(0u32.to_le_bytes());
        page.push(u8::try_from(laces.len()).expect("page segment count"));
        assert_eq!(page.len(), HEADER_BYTES);
        page.extend_from_slice(laces);
        page.extend_from_slice(bytes);
        let crc = checksum(&[&page]).to_le_bytes();
        page[checksum_slot..checksum_slot + crc.len()].copy_from_slice(&crc);
        self.output.extend(page);
    }

    fn whole(
        &mut self,
        flags: u8,
        granule: i64,
        packets: &[Vec<u8>],
    ) {
        let mut laces = Vec::new();
        for packet in packets {
            laces.extend(vec![u8::MAX; packet.len() / FULL]);
            laces.push((packet.len() % FULL) as u8);
        }
        self.push(flags, granule, &laces, &packets.concat());
    }

    /// Complete identification,
    /// then a comment followed by setup across two pages.
    fn headers(raw: &[Vec<u8>]) -> Self {
        let mut stream = Self {
            sequence: 0,
            output: Vec::new(),
        };
        stream.whole(BEGIN, 0, &raw[..1]);
        let comment = &raw[1];
        let setup = &raw[2];
        let mut fragment = comment.clone();
        fragment.extend_from_slice(&setup[..FULL]);
        let size = u8::try_from(comment.len()).expect("small fixture comment");
        stream.push(0, 0, &[size, u8::MAX], &fragment);
        stream.whole(CONTINUED, 0, &[setup[FULL..].to_vec()]);
        return stream;
    }
}

#[test]
fn second_packet_granule_can_crop_the_start_or_add_a_positive_offset() {
    let raw = raw_packets(MONO);
    let mut complete = open(Cursor::new(MONO), Access::Complete);
    let expected = drain(&mut complete);
    let mut decoder = Decoder::new(&raw[0], &raw[1], &raw[2]).expect("decoder");
    assert!(decoder.decode(&raw[3]).expect("primer").is_empty());
    let overlap = decoder.decode(&raw[4]).expect("overlap").len() as i64;
    for offset in [-(overlap / 2), overlap, 0] {
        let mut stream = Stream::headers(&raw);
        stream.whole(0, overlap + offset, &raw[3..5]);
        stream.whole(END, expected.len() as i64 + offset, &raw[5..]);
        let mut source = open(Cursor::new(stream.output), Access::Complete);
        let skip = (-offset).max(0) as usize;
        assert_eq!(drain(&mut source), expected[skip..]);
        source.seek_seconds(0.0).expect("crop-aware rewind");
        assert_eq!(drain(&mut source), expected[skip..]);
        let wanted = expected.len() - skip;
        assert_eq!(
            source.duration_secs(),
            wanted as f64 / f64::from(source.rate())
        );
    }
}

#[test]
fn late_seeks_retain_the_continued_packet_prefix_and_its_predecessor() {
    let raw = raw_packets(MONO);
    let mut decoder = Decoder::new(&raw[0], &raw[1], &raw[2]).expect("decoder");
    let mut stream = Stream::headers(&raw);
    // The first long block follows two short packets.
    let mut time = 0i64;
    for packet in &raw[3..6] {
        time += decoder.decode(packet).expect("intro").len() as i64;
    }
    stream.whole(0, time, &raw[3..6]);
    // The chosen fixture packets use full-length neighbors. The padded packet
    // crosses every page boundary and the next packet is wholly on its page.
    let mut split = raw[6].clone();
    split.resize(FULL + 1, 0);
    let whole = &raw[7];
    let frames = decoder.max_frames_per_packet() as i64;
    let whole_size = u8::try_from(whole.len()).expect("short compressed packet");
    stream.push(0, -1, &[u8::MAX], &split[..FULL]);
    // Fill enough bytes for several bisections even after reserving two full pages.
    let pages = 16 * MAX_PAGE / (split.len() + whole.len());
    for index in 0..pages {
        let mut bytes = vec![split[FULL]];
        bytes.extend_from_slice(whole);
        time += 2 * frames;
        if index + 1 == pages {
            stream.push(CONTINUED | END, time, &[1, whole_size], &bytes);
        } else {
            bytes.extend_from_slice(&split[..FULL]);
            stream.push(CONTINUED, time, &[1, whole_size, u8::MAX], &bytes);
        }
    }
    let data = stream.output;
    let mut verify = open(Cursor::new(&data), Access::Complete);
    let expected = drain(&mut verify);
    assert_eq!(expected.len(), time as usize);
    let mut seek = open(Cursor::new(&data), Access::Complete);
    for frame in [time - 2 * frames + 1, time * 3 / 4, time / 3] {
        let before = seek.pages.bytes_read;
        seek.seek_seconds(frame as f64 / f64::from(seek.rate()))
            .expect("jump");
        let chunk = seek.next_chunk().expect("after jump");
        assert!(!chunk.is_empty());
        assert_eq!(
            chunk,
            expected[frame as usize..frame as usize + chunk.len()]
        );
        assert!(seek.pages.bytes_read - before < data.len() as u64 / 2);
    }
}

#[test]
fn a_bad_late_header_chain_or_page_returns_the_input_at_its_original_offset() {
    let raw = raw_packets(MONO);
    let mut bad_header = raw.clone();
    bad_header[1][0] = 0;
    let mut malformed = Stream::headers(&bad_header).output;
    malformed.extend(MONO);
    let mut broken_crc = MONO.to_vec();
    *broken_crc.last_mut().expect("audio data") ^= 1;
    let chained = [MONO, &MONO[..MONO.len() - 1]].concat();
    let mut missing = Stream::headers(&raw);
    missing.whole(END, 0, &raw[3..4]);
    for bytes in [malformed, broken_crc, chained, missing.output] {
        let prefix = b"prefix";
        let mut input = Cursor::new([prefix.as_slice(), &bytes].concat());
        input
            .seek(SeekFrom::Start(prefix.len() as u64))
            .expect("prefix");
        let Opened::Other(returned) = Opened::open(input, Access::Complete).expect("probe") else {
            panic!("unsupported Ogg input was claimed");
        };
        assert_eq!(returned.position(), prefix.len() as u64);
    }
}

#[test]
fn file_details_checks_vorbis_identification_and_header_positions() {
    let packets = raw_packets(MONO);
    let mut identification = packets[0].clone();
    // Recompute the CRC in each case. All failures originate in the packet data.
    for field in [7, 11, 12, 29] {
        let mut broken = packets.clone();
        // Vorbis I section 4.2.2. Version, channels, rate and framing flag.
        match field {
            7 => broken[0][field] = 1,
            12 => broken[0][field..field + 4].fill(0),
            _ => broken[0][field] = 0,
        }
        let malformed = Stream::headers(&broken);
        assert!(crate::ogg::Description::read(&mut Cursor::new(malformed.output)).is_err());
    }
    identification.pop();
    let mut short = Stream {
        output: Vec::new(),
        sequence: 0,
    };
    short.whole(BEGIN, 0, &[identification]);
    short.whole(0, 0, &packets[1..3]);
    assert!(crate::ogg::Description::read(&mut Cursor::new(short.output)).is_err());

    let mut invalid_time = Stream {
        output: Vec::new(),
        sequence: 0,
    };
    invalid_time.whole(BEGIN, 0, &packets[..1]);
    invalid_time.whole(0, 1, &packets[1..3]);
    assert!(crate::ogg::Description::read(&mut Cursor::new(invalid_time.output)).is_err());
}
