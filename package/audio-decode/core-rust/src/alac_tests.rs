//! Construct packet fields directly so no encoder or system codec is required.
//! The real player files cover compressed mono and stereo,
//! packet independence,
//! and a final packet shorter than the configured length.

use super::{
    DATA,
    Decoder,
    END,
    FILL,
    LOW_FREQUENCY,
    MONO,
    PAIR,
};
use crate::mp4::Reader;
use std::io::{
    Cursor,
    ErrorKind,
};

#[path = "alac_prediction_tests.rs"]
mod prediction;

/// Typical history settings from Apple's ALACSpecificConfig documentation.
fn cookie(
    depth: u8,
    channels: u8,
    frames: u32,
) -> Vec<u8> {
    let mut result = frames.to_be_bytes().to_vec();
    result.extend([0, depth, 40, 10, 14, channels]);
    result.extend([0; 10]);
    result.extend(48_000u32.to_be_bytes());
    return result;
}

/// One packet written left to right.
/// The last storage byte is padded with zero bits.
#[derive(Default, Clone)]
struct Packet {
    data: Vec<u8>,
    bit: u32,
}

impl Packet {
    fn put(
        &mut self,
        width: u32,
        value: u32,
    ) {
        for shift in (0..width).rev() {
            if self.bit == 0 {
                self.data.push(0);
            }
            let part = ((value >> shift) & 1) as u8;
            *self.data.last_mut().expect("storage byte") |= part << (u8::BITS - 1 - self.bit);
            self.bit = (self.bit + 1) % u8::BITS;
        }
    }

    fn audio(
        &mut self,
        tag: u32,
        raw: bool,
        low_bytes: u32,
        partial: Option<u32>,
    ) {
        self.put(3, tag);
        self.put(4, 0);
        self.put(12, 0);
        self.put(1, u32::from(partial.is_some()));
        self.put(2, low_bytes);
        self.put(1, u32::from(raw));
        if let Some(frames) = partial {
            self.put(32, frames);
        }
    }

    fn finish(mut self) -> Vec<u8> {
        self.put(3, END);
        return self.data;
    }
}

#[test]
fn accepts_apple_cookie_full_atom_and_legacy_terminator() {
    let config = cookie(24, 2, 4096);
    let mut atom = b"\0\0\0\x24alac\0\0\0\0".to_vec();
    atom.extend_from_slice(&config);
    let mut legacy = b"\0\0\0\x0cfrmaalac".to_vec();
    legacy.extend_from_slice(&atom);
    legacy.extend_from_slice(b"\0\0\0\x08\0\0\0\0");
    let mut explicit = config.clone();
    // ALACChannelLayoutInfo stereo tag, followed by its reserved words.
    explicit.extend_from_slice(b"\0\0\0\x18chan\0\0\0\0\0\x65\0\x02");
    explicit.extend([0; 8]);
    for bytes in [&config, &atom, &legacy, &explicit] {
        let decoder = Decoder::open(bytes).expect("Apple cookie");
        assert_eq!(decoder.channels(), 2);
        assert_eq!(decoder.rate(), 48_000);
    }
    atom[3] = 0;
    assert!(Decoder::open(&atom).is_err());
    *explicit.last_mut().expect("reserved") = 1;
    assert!(Decoder::open(&explicit).is_err());
    for end in 0..config.len() {
        assert!(Decoder::open(&config[..end]).is_err());
    }
    for bad in [
        cookie(8, 2, 1),
        cookie(16, 0, 1),
        cookie(16, 9, 1),
        cookie(16, 2, 0),
        cookie(16, 2, u32::MAX),
    ] {
        assert!(Decoder::open(&bad).is_err());
    }
    let mut invalid = config.clone();
    invalid[4] = 1;
    assert!(Decoder::open(&invalid).is_err());
    invalid[4] = 0;
    invalid[20..].fill(0);
    assert!(Decoder::open(&invalid).is_err());
}

#[test]
fn uncompressed_stereo_preserves_every_depth_and_rejects_truncated_packets() {
    for depth in [16, 20, 24, 32] {
        let mut decoder = Decoder::open(&cookie(depth, 2, 4096)).expect("decoder");
        let mut packet = Packet::default();
        packet.audio(PAIR, true, 0, Some(2));
        let sign = 1u32 << (depth - 1);
        for value in [sign, sign - 1, u32::MAX, 1] {
            packet.put(u32::from(depth), value);
        }
        let bytes = packet.finish();
        assert_eq!(
            decoder
                .packet_frames(&bytes)
                .expect("partial audio element"),
            2
        );
        for end in 0..bytes.len() {
            assert!(decoder.decode(&bytes[..end]).is_err());
        }
        let unit = 1.0 / sign as f32;
        assert_eq!(
            decoder.decode(&bytes).expect("raw stereo"),
            [-1.0, 1.0 - unit, -unit, unit]
        );
    }
}

#[test]
fn individual_channels_reach_the_player_in_speaker_order() {
    for expected in [
        &[1][..],
        &[1, 2],
        &[2, 3, 1],
        &[2, 3, 1, 4],
        &[2, 3, 1, 4, 5],
        &[2, 3, 1, 6, 4, 5],
        &[2, 3, 1, 7, 6, 4, 5],
        &[4, 5, 1, 8, 2, 3, 6, 7],
    ] {
        let channels = expected.len();
        let mut packet = Packet::default();
        for index in 1..=channels {
            let lfe = channels >= 6 && index == channels;
            packet.audio(if lfe { LOW_FREQUENCY } else { MONO }, true, 0, None);
            packet.put(16, index as u32);
        }
        let mut decoder = Decoder::open(&cookie(16, channels as u8, 1)).expect("layout");
        let samples = decoder.decode(&packet.finish()).expect("single channels");
        for (&value, &slot) in samples.iter().zip(expected) {
            assert_eq!(value * 32_768.0, slot as f32);
        }
    }
}

#[test]
fn skips_aligned_extended_data_and_fill_elements() {
    let mut packet = Packet::default();
    packet.put(3, DATA);
    packet.put(4, 0);
    packet.put(1, 1);
    packet.put(8, 255);
    packet.put(8, 1);
    for _ in 0..256 {
        packet.put(8, 0xa5);
    }
    packet.put(3, FILL);
    packet.put(4, 15);
    packet.put(8, 1);
    for _ in 0..15 {
        packet.put(8, 0x5a);
    }
    packet.audio(MONO, true, 0, None);
    packet.put(16, 0x4000);
    let mut decoder = Decoder::open(&cookie(16, 1, 1)).expect("decoder");
    let bytes = packet.finish();
    assert_eq!(
        decoder.packet_frames(&bytes).expect("metadata then audio"),
        1
    );
    assert_eq!(decoder.decode(&bytes).expect("metadata"), [0.5]);
}

#[test]
fn missing_extra_or_conflicting_channels_and_reserved_elements_are_errors() {
    let mut decoder = Decoder::open(&cookie(16, 2, 2)).expect("decoder");
    for frames in [0, 1, 3] {
        let mut packet = Packet::default();
        packet.audio(MONO, true, 0, Some(2));
        packet.put(32, 0);
        packet.audio(MONO, true, 0, Some(frames));
        packet.put(16, 0);
        assert!(decoder.decode(&packet.finish()).is_err());
    }
    let mut extra = Packet::default();
    extra.audio(MONO, true, 0, Some(1));
    extra.put(16, 0);
    assert!(decoder.decode(&extra.clone().finish()).is_err());
    extra.audio(PAIR, true, 0, Some(1));
    extra.put(32, 0);
    assert!(decoder.decode(&extra.finish()).is_err());
    let mut bad = Packet::default();
    bad.put(3, MONO);
    bad.put(4, 0);
    bad.put(12, 1);
    bad.put(4, 0);
    assert!(decoder.decode(&bad.finish()).is_err());
    for tag in [2, 5] {
        let mut reserved = Packet::default();
        reserved.put(3, tag);
        let error = decoder
            .decode(&reserved.finish())
            .expect_err("reserved tag");
        assert_eq!(error.kind(), ErrorKind::Unsupported);
    }
}

#[test]
fn player_packets_are_independent_and_the_partial_tail_has_the_exact_length() {
    let mono = include_bytes!("../../../music-player/desktop-app/fixture/seek.alac.m4a");
    let stereo = include_bytes!("../../../music-player/desktop-app/fixture/tone.alac.m4a");
    for (bytes, frames, rate, width) in [
        (mono.as_slice(), 26_460, 22_050, 1),
        (stereo.as_slice(), 14_400, 48_000, 2),
    ] {
        let mut reader = Reader::try_open(Cursor::new(bytes), bytes.len())
            .unwrap_or_else(|(_, error)| panic!("MP4: {error}"));
        let mut decoder = Decoder::open(&reader.description().config).expect("ALAC");
        assert_eq!(decoder.channels(), width);
        assert_eq!(decoder.rate(), rate);
        let mut packets = Vec::new();
        let mut heard = 0;
        while let Some(packet) = reader.next_packet().expect("packet") {
            let samples = decoder.decode(packet.bytes).expect("samples");
            heard += samples.len() / usize::from(width);
            packets.push((packet.bytes.to_vec(), samples));
        }
        assert_eq!(heard, frames);
        for (packet, expected) in packets.into_iter().rev() {
            assert!(decoder.decode(&packet[..packet.len() / 2]).is_err());
            assert_eq!(decoder.decode(&packet).expect("replay"), expected);
        }
    }
}
