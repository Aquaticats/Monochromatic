//! Ogg Opus framing and timing with deliberately constructed pages.
//! Player fixtures in ogg_fixture_tests.rs independently check the page checksum.

use super::{
    OpusHeader,
    OpusReader,
    Packet,
    page,
};
use crate::opus::RATE;
use std::io::{
    self,
    Cursor,
    ErrorKind,
    Read,
};

#[path = "ogg_chain_tests.rs"]
mod chain;
#[path = "ogg_seek_tests.rs"]
mod seek;

// RFC 3533 section 6 flag bits in the synthetic pages.
const BEGIN: u8 = 2;
const END: u8 = 4;
const CONTINUE: u8 = 1;
const SERIAL: u32 = 47;
const FIRST_AUDIO: u32 = 2;
// Fixed byte offsets from RFC 3533 section 6.
const VERSION_BYTE: usize = 4;
const SERIAL_BYTE: usize = 14;
const CRC_BYTE: usize = 22;
// RFC 7845 section 5.2, a vendor length and a comment count both equal to zero.
const TAGS: &[u8] = b"OpusTags\0\0\0\0\0\0\0\0";
// A single 20 ms frame in RFC 6716 configuration 31 with the CELT silence flag.
const SILENCE: &[u8] = &[0xf8, 0xff, 0xfe];
const DURATION: u32 = RATE / 50;

/// Write a page from the fixed Ogg fields,
/// a segment table and a body.
/// The checksum covers a zero value in the checksum slot.
fn make_page(
    flags: u8,
    position: i64,
    sequence: u32,
    laces: &[u8],
    body: &[u8],
) -> Vec<u8> {
    assert_eq!(
        laces.iter().map(|&n| return usize::from(n)).sum::<usize>(),
        body.len()
    );
    let mut bytes = b"OggS\0".to_vec();
    bytes.push(flags);
    bytes.extend(position.to_le_bytes());
    bytes.extend(SERIAL.to_le_bytes());
    bytes.extend(sequence.to_le_bytes());
    bytes.extend(0u32.to_le_bytes());
    bytes.push(u8::try_from(laces.len()).expect("one page"));
    bytes.extend_from_slice(laces);
    bytes.extend_from_slice(body);
    update_checksum(&mut bytes);
    return bytes;
}

/// Recompute the checksum after changing one field so no unrelated guard rejects it.
fn update_checksum(bytes: &mut [u8]) {
    let field = CRC_BYTE..CRC_BYTE + size_of::<u32>();
    bytes[field.clone()].fill(0);
    let crc = page::checksum(&[bytes]).to_le_bytes();
    bytes[field].copy_from_slice(&crc);
}

/// One Ogg segment.
/// A full segment will continue onto the following page.
fn one(
    flags: u8,
    position: i64,
    sequence: u32,
    body: &[u8],
) -> Vec<u8> {
    let size = u8::try_from(body.len()).expect("short packet");
    return make_page(flags, position, sequence, &[size], body);
}

fn id_packet(skip: u16) -> Vec<u8> {
    // Version one, stereo, original rate unspecified, output gain minus one dB.
    let mut payload = b"OpusHead\x01\x02".to_vec();
    payload.extend(skip.to_le_bytes());
    payload.extend(0u32.to_le_bytes());
    payload.extend((-256i16).to_le_bytes());
    payload.push(0);
    return payload;
}

fn identification(skip: u16) -> Vec<u8> {
    return one(BEGIN, 0, 0, &id_packet(skip));
}

fn headers(skip: u16) -> Vec<u8> {
    let mut data = identification(skip);
    data.extend(one(0, 0, 1, TAGS));
    return data;
}

fn packet<R: Read>(reader: &mut OpusReader<R>) -> Packet {
    return reader.next_packet().expect("valid stream").expect("packet");
}

fn bad_audio(pages: &[u8]) {
    let mut data = headers(0);
    data.extend_from_slice(pages);
    let mut reader = OpusReader::open(data.as_slice()).expect("valid headers");
    let error = reader
        .next_packet()
        .expect_err("bad audio must not be returned");
    assert_eq!(error.kind(), ErrorKind::InvalidData);
    assert!(reader.next_packet().expect("terminal error").is_none());
}

#[test]
fn headers_and_audio_survive_fragmented_reads_and_an_exact_segment_boundary() {
    // Make the comment count cross the first boundary and the comment value cross the next.
    let mut tags = b"OpusTags".to_vec();
    let segment = usize::from(u8::MAX);
    let vendor = segment - tags.len() - size_of::<u32>() - 1;
    tags.extend((vendor as u32).to_le_bytes());
    tags.extend(vec![b'x'; vendor]);
    tags.extend(1u32.to_le_bytes());
    tags.extend((segment as u32).to_le_bytes());
    tags.extend(vec![b'y'; segment]);
    let mut data = identification(0);
    data.extend(one(0, -1, 1, &tags[..segment]));
    data.extend(one(CONTINUE, -1, 2, &tags[segment..segment * 2]));
    data.extend(one(CONTINUE, 0, 3, &tags[segment * 2..]));
    let header_size = data.len();
    // The packet occupies exactly 255 bytes. The final zero segment is on the next page.
    let mut audio = vec![0; segment];
    audio[0] = SILENCE[0];
    data.extend(one(0, -1, 4, &audio));
    data.extend(one(CONTINUE | END, i64::from(DURATION), 5, &[]));
    let stream_size = data.len();
    data.extend(b"trailing data");
    let mut reader = OpusReader::open(ShortReads(&data)).expect("complete headers");
    assert_eq!(
        reader.header(),
        &OpusHeader {
            channels: 2,
            pre_skip: 0,
            input_rate: 0,
            output_gain_q8: -256,
        }
    );
    assert_eq!(reader.bytes_read(), header_size as u64);
    let decoded = packet(&mut reader);
    assert_eq!(decoded.data, audio);
    assert_eq!(decoded.decoded_frames, DURATION);
    assert_eq!(reader.bytes_read(), stream_size as u64);
    assert!(reader.next_packet().expect("end").is_none());
    assert_eq!(reader.get_ref().0, b"trailing data");
}

/// Return one byte per call so a successful parse cannot depend on full reads.
struct ShortReads<'a>(&'a [u8]);

impl Read for ShortReads<'_> {
    fn read(
        &mut self,
        output: &mut [u8],
    ) -> io::Result<usize> {
        let amount = output.len().min(1);
        return self.0.read(&mut output[..amount]);
    }
}

#[test]
fn pre_skip_can_cross_pages_and_final_padding_can_cover_whole_packets() {
    let skip = DURATION + DURATION / 2;
    let mut data = headers(skip as u16);
    let base = i64::from(RATE);
    data.extend(one(0, base + i64::from(DURATION), FIRST_AUDIO, SILENCE));
    let end = base + i64::from(DURATION + DURATION * 3 / 4);
    data.extend(make_page(
        END,
        end,
        FIRST_AUDIO + 1,
        &[SILENCE.len() as u8; 2],
        &SILENCE.repeat(2),
    ));
    let mut reader = OpusReader::open(data.as_slice()).expect("headers");
    let first = packet(&mut reader);
    let middle = packet(&mut reader);
    let last = packet(&mut reader);
    assert_eq!(first.trim_start, DURATION);
    assert_eq!(first.start_frame, base as u64);
    assert_eq!(middle.start_frame, first.start_frame);
    assert_eq!(middle.trim_start, DURATION / 2);
    assert_eq!(middle.trim_end, DURATION / 4);
    assert_eq!(
        last.start_frame,
        first.start_frame + u64::from(DURATION / 4)
    );
    assert_eq!(last.trim_end, DURATION);
}

#[test]
fn rejects_bad_header_flags_versions_checksum_and_identification_data() {
    // Use a fully valid payload and second page. Each change isolates one rejection.
    let complete = id_packet(0);
    let with_tags = |mut bytes: Vec<u8>| {
        bytes.extend(one(0, 0, 1, TAGS));
        return bytes;
    };
    assert!(OpusReader::open(with_tags(identification(0)).as_slice()).is_ok());
    for flags in [0, BEGIN | CONTINUE, BEGIN | END, BEGIN | 0x80] {
        let bytes = with_tags(one(flags, 0, 0, &complete));
        assert!(OpusReader::open(bytes.as_slice()).is_err());
    }
    for index in [0, VERSION_BYTE, CRC_BYTE] {
        let mut first = identification(0);
        first[index] ^= 1;
        if index != CRC_BYTE {
            update_checksum(&mut first);
        }
        assert!(OpusReader::open(with_tags(first).as_slice()).is_err());
    }
    let incomplete = vec![0; usize::from(u8::MAX)];
    for bytes in [
        make_page(BEGIN, 0, 0, &[], &[]),
        one(BEGIN, -1, 0, &incomplete),
        one(BEGIN, 1, 0, &complete),
        one(BEGIN, 0, 0, b"bad ID"),
        make_page(BEGIN, 0, 0, &[1, 1], b"ab"),
    ] {
        assert!(OpusReader::open(with_tags(bytes).as_slice()).is_err());
    }
    // A valid family-one two-channel mapping needs a different channel routing API.
    let multichannel = b"OpusHead\x01\x02\0\0\0\0\0\0\0\0\x01\x01\x01\x00\x01";
    let error = OpusHeader::parse(multichannel).expect_err("unsupported mapping");
    assert_eq!(error.kind(), ErrorKind::Unsupported);
}

#[test]
fn an_interleaved_stream_cannot_supply_the_next_page() {
    let mut audio = one(END, i64::from(DURATION), FIRST_AUDIO, SILENCE);
    audio[SERIAL_BYTE] ^= 1;
    update_checksum(&mut audio);
    let mut data = headers(0);
    data.extend(audio);
    let mut reader = OpusReader::open(data.as_slice()).expect("valid headers");
    let error = reader.next_packet().expect_err("different stream serial");
    assert_eq!(error.kind(), ErrorKind::Unsupported);
}

#[test]
fn tags_must_be_one_complete_header_with_bounded_vendor_and_comment_fields() {
    let mut huge_count = TAGS.to_vec();
    let count = huge_count.len() - size_of::<u32>();
    huge_count[count..].copy_from_slice(&u32::MAX.to_le_bytes());
    for bad in [
        one(0, 0, 1, b"wrong magic"),
        one(0, 0, 1, b"OpusTags"),
        one(0, 0, 1, b"OpusTags\xff\xff\xff\xff"),
        one(0, 0, 1, &huge_count),
        one(CONTINUE, 0, 1, TAGS),
        one(0, 0, 2, TAGS),
        make_page(0, 0, 1, &[TAGS.len() as u8, 0], TAGS),
    ] {
        let mut data = identification(0);
        data.extend(bad);
        assert!(OpusReader::open(data.as_slice()).is_err());
    }
}

#[test]
fn bad_packets_gaps_and_inconsistent_page_positions_fail_before_output() {
    let ticks = i64::from(DURATION);
    bad_audio(&one(END, ticks, FIRST_AUDIO, &[]));
    bad_audio(&one(END, ticks, FIRST_AUDIO, &[0xfb, 0]));
    bad_audio(&one(CONTINUE | END, ticks, FIRST_AUDIO, SILENCE));
    bad_audio(&one(END, ticks, FIRST_AUDIO + 1, SILENCE));
    bad_audio(&one(END, -1, FIRST_AUDIO, SILENCE));
    bad_audio(&one(0, ticks - 1, FIRST_AUDIO, SILENCE));
    let fragment = vec![0; usize::from(u8::MAX)];
    bad_audio(&one(END, -1, FIRST_AUDIO, &fragment));
    bad_audio(&one(0, ticks, FIRST_AUDIO, &fragment));
    let mut missing = one(0, -1, FIRST_AUDIO, &fragment);
    missing.extend(one(END, ticks, FIRST_AUDIO + 1, SILENCE));
    bad_audio(&missing);
    // An all-continuation page is larger than the RFC 7845 single-stream packet bound.
    let laces = [u8::MAX; u8::MAX as usize];
    let body = vec![0; laces.len() * usize::from(u8::MAX)];
    bad_audio(&make_page(0, -1, FIRST_AUDIO, &laces, &body));
    for end in [ticks - 1, ticks * 2 + 1] {
        let mut data = headers(0);
        data.extend(one(0, ticks, FIRST_AUDIO, SILENCE));
        data.extend(one(END, end, FIRST_AUDIO + 1, SILENCE));
        let mut reader = OpusReader::open(data.as_slice()).expect("headers");
        assert_eq!(packet(&mut reader).data, SILENCE);
        assert!(reader.next_packet().is_err());
    }
}

#[test]
fn truncated_audio_and_missing_end_marker_are_io_errors() {
    let prefix = headers(0);
    let page = one(END, i64::from(DURATION), FIRST_AUDIO, SILENCE);
    for end in 0..page.len() {
        let mut data = prefix.clone();
        data.extend_from_slice(&page[..end]);
        let mut reader = OpusReader::open(data.as_slice()).expect("headers");
        let error = reader.next_packet().expect_err("truncated");
        assert_eq!(error.kind(), ErrorKind::UnexpectedEof);
        assert_eq!(reader.bytes_read(), data.len() as u64);
    }
}

#[test]
fn file_details_joins_split_comments_without_requiring_the_final_audio_page() {
    let segment = usize::from(u8::MAX);
    let mut tags = TAGS.to_vec();
    tags.resize(segment + 1, 0);
    let first = one(0, -1, 1, &tags[..segment]);
    let last = one(CONTINUE, 0, 2, &tags[segment..]);
    let mut data = identification(0);
    data.extend_from_slice(&first);
    data.extend_from_slice(&last);
    let description = super::Description::read(&mut Cursor::new(&data)).expect("partial metadata");
    assert_eq!(description.frames, None);
    assert_eq!(description.comments(), &tags[b"OpusTags".len()..]);
    for malformed in [
        one(BEGIN, 0, 0, b"Unknown"),
        [identification(0), one(0, 0, 1, b"Not tags")].concat(),
        [identification(0), first, one(0, 0, 2, &tags[segment..])].concat(),
    ] {
        assert!(super::Description::read(&mut Cursor::new(malformed)).is_err());
    }
}

/// Check the playback policy separately from strict packet validation.
#[path = "ogg_opus_clock_tests.rs"]
mod playback_clock;
