//! The player's mono and stereo fixtures exercise two block sizes,
//! the long-to-short transition and a final page that requires padding removal.

use super::{
    Playback,
    packets,
};
use crate::ogg::page::Pages;
use crate::playback::{
    Access,
    Opened,
    Track,
};
use crate::vorbis::Decoder;
use std::io::{
    self,
    Cursor,
    Read,
    Seek,
    SeekFrom,
};

const MONO: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/seek.ogg");
const STEREO: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.ogg");

#[path = "ogg_vorbis_page_tests.rs"]
mod page_cases;

/// Exercise the public dispatch path so a silent fallback cannot pass.
fn open<R: Read + Seek>(
    input: R,
    access: Access,
) -> Box<Playback<R>> {
    let Opened::Ready(track) = Opened::open(input, access).expect("open") else {
        panic!("Vorbis was not recognized");
    };
    let Track::OggVorbis(playback) = *track else {
        panic!("dispatched to the wrong codec");
    };
    return playback;
}

/// Return all remaining audible samples,
/// across any page boundary.
fn drain<R: Read + Seek>(reader: &mut Playback<R>) -> Vec<f32> {
    let mut samples = Vec::new();
    loop {
        let chunk = reader.next_chunk().expect("decoded packet");
        if chunk.is_empty() {
            return samples;
        }
        samples.extend(chunk);
    }
}

/// Extract all header and audio packets without decoding or applying trims.
fn raw_packets(source: &[u8]) -> Vec<Vec<u8>> {
    let mut pages = Pages::new(source);
    let mut all = Vec::new();
    let mut carry = Vec::new();
    while !pages.input.is_empty() {
        let page = pages.next().expect("valid fixture page");
        all.extend(packets::assemble(&page, &mut carry).expect("packet framing"));
    }
    assert!(carry.is_empty());
    return all;
}

#[test]
fn every_packet_after_one_predecessor_reproduces_uninterrupted_audio() {
    let mut found_shrinking_window = false;
    for source in [MONO, STEREO] {
        let all = raw_packets(source);
        let [id, tags, setup, audio @ ..] = all.as_slice() else {
            panic!("mandatory headers");
        };
        let mut decoder = Decoder::new(id, tags, setup).expect("three valid headers");
        let width = decoder.channels();
        let mut uninterrupted = Vec::new();
        let mut previous = None;
        let mut longest = 0;
        for bytes in audio {
            let block = decoder.block_size(bytes).expect("mode");
            let frames = previous.map_or(0, |last| return (last + block) / 4);
            found_shrinking_window |= previous.is_some_and(|last| return last > block);
            let samples = decoder.decode(bytes).expect("continuous decode");
            assert_eq!(samples.len(), frames as usize * width);
            longest = longest.max(samples.len() / width);
            assert!(samples.iter().all(|value| return value.is_finite()));
            uninterrupted.push(samples);
            previous = Some(block);
        }
        // Both fixtures exercise consecutive long blocks.
        assert_eq!(longest, decoder.max_frames_per_packet());
        // Explicitly exercise every possible primer, including the long block
        // whose early tail belongs to a following short block.
        for (pair, wanted) in audio.windows(2).zip(&uninterrupted[1..]) {
            decoder.reset();
            assert!(decoder.decode(&pair[0]).expect("primer").is_empty());
            assert_eq!(decoder.decode(&pair[1]).expect("overlap"), *wanted);
        }
        // A flat, untrimmed stream must retain all samples from the independent
        // native packet split, even where a packet boundary moved.
        let mut synthesis = rusty_vorbis::decode::Decoder::new(id, tags, setup).expect("raw");
        let mut buffer = vec![0.0; width * synthesis.max_frames_per_packet()];
        let mut original = Vec::new();
        for packet in audio {
            let n = synthesis
                .decode_interleaved(packet, &mut buffer)
                .expect("raw");
            original.extend_from_slice(&buffer[..n * width]);
        }
        assert_eq!(uninterrupted.concat(), original);
    }
    assert!(
        found_shrinking_window,
        "the transition is part of this test"
    );
}

#[test]
fn malformed_header_or_audio_data_is_not_accepted_as_silence() {
    let all = raw_packets(MONO);
    let [id, tags, setup, ..] = all.as_slice() else {
        panic!("headers");
    };
    for missing in [
        Decoder::new(&[], tags, setup),
        Decoder::new(id, &[], setup),
        Decoder::new(id, tags, &[]),
    ] {
        assert!(missing.is_err());
    }
    // Channel count follows the packet signature and the version word.
    let mut unassigned = id.to_vec();
    unassigned[b"\x01vorbis".len() + size_of::<u32>()] = u8::MAX;
    assert!(matches!(
        Decoder::new(&unassigned, tags, setup),
        Err(error) if error.kind() == io::ErrorKind::Unsupported
    ));
    let mut decoder = Decoder::new(id, tags, setup).expect("decoder");
    assert!(decoder.block_size(&[]).is_err());
    assert!(decoder.decode(id).is_err());
    assert!(decoder.decode(&[]).is_err());
}

#[test]
fn both_file_lengths_and_every_seek_suffix_match_the_original_playback() {
    // The terminal page granules in the two player fixtures are the audible counts.
    for (data, rate, channels, frames) in [(MONO, 22_050, 1, 26_460), (STEREO, 48_000, 2, 14_400)] {
        let mut reader = open(Cursor::new(data), Access::Complete);
        assert_eq!(reader.rate(), rate);
        assert_eq!(reader.channels(), channels);
        assert_eq!(reader.duration_secs(), frames as f64 / f64::from(rate));
        assert!(reader.largest_packet_bytes() > 0);
        let samples = drain(&mut reader);
        assert_eq!(samples.len(), frames * usize::from(channels));
        assert!(samples.iter().any(|&s| return s != 0.0));
        for frame in [frames - 1, 1, frames / 2, frames, frames * 2, 0] {
            reader
                .seek_seconds(frame as f64 / f64::from(rate))
                .expect("seek");
            let offset = frame.min(frames) * usize::from(channels);
            assert_eq!(drain(&mut reader), samples[offset..]);
        }
        reader.seek_seconds(-1.0).expect("clamp");
        assert_eq!(drain(&mut reader), samples);
        assert!(reader.seek_seconds(f64::NAN).is_err());
    }
}

/// A held source knows the logical length,
/// but the final page has not arrived.
struct Held {
    source: Cursor<&'static [u8]>,
    available: u64,
    tail_queries: usize,
}

impl Read for Held {
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> io::Result<usize> {
        let left = self.available.saturating_sub(self.source.position());
        if left == 0 {
            return Err(io::Error::from(io::ErrorKind::WouldBlock));
        }
        let bytes = (left as usize).min(buffer.len());
        return self.source.read(&mut buffer[..bytes]);
    }
}

impl Seek for Held {
    fn seek(
        &mut self,
        position: SeekFrom,
    ) -> io::Result<u64> {
        if let SeekFrom::End(_) = position {
            self.tail_queries += 1;
        }
        return self.source.seek(position);
    }
}

#[test]
fn a_partial_page_can_be_retried_without_dropping_audio_or_querying_the_tail() {
    let mut complete = open(Cursor::new(MONO), Access::Complete);
    let boundary = complete.next_byte;
    let wanted = drain(&mut complete);
    let held = Held {
        source: Cursor::new(MONO),
        // Interrupt the final page inside its fixed header.
        available: boundary + 1,
        tail_queries: 0,
    };
    let mut reader = open(held, Access::Held);
    assert_eq!(reader.duration_secs(), 0.0);
    assert_eq!(reader.pages.input.source.position(), boundary);
    reader.seek_seconds(0.0).expect("held rewind");
    let mut prefix = Vec::new();
    loop {
        match reader.next_chunk() {
            Ok(data) => {
                assert!(!data.is_empty());
                prefix.extend(data);
            }
            Err(error) => {
                assert_eq!(error.kind(), io::ErrorKind::WouldBlock);
                break;
            }
        }
    }
    assert!(!prefix.is_empty() && prefix.len() < wanted.len());
    assert_eq!(reader.pages.input.source.position(), boundary);
    reader.pages.input.available = MONO.len() as u64;
    prefix.extend(drain(&mut reader));
    assert_eq!(prefix, wanted);
    assert_eq!(reader.duration_secs(), complete.duration_secs());
    assert_eq!(reader.pages.input.tail_queries, 0);
}

#[test]
fn file_details_stops_comments_before_the_setup_packet() {
    for (bytes, channels, rate, frames) in [(MONO, 1, 22_050, 26_460), (STEREO, 2, 48_000, 14_400)]
    {
        let description =
            crate::ogg::Description::read(&mut Cursor::new(bytes)).expect("Vorbis metadata");
        assert_eq!(description.codec, "Vorbis");
        assert_eq!(description.rate, rate);
        assert_eq!(description.channels, channels);
        assert_eq!(description.frames, Some(frames));
        let packets = raw_packets(bytes);
        let marker = b"\x03vorbis";
        assert_eq!(description.comments(), &packets[1][marker.len()..]);
    }
}
