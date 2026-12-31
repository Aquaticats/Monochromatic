// SPDX-License-Identifier: LGPL-3.0-or-later
//! File-level controls for raw AAC and MPEG audio. The synthetic recordings
//! use only the repository's generated PCM tones and a subband counter.
//! FFmpeg n9.1 created each *.aac by remuxing the matching *.aac.m4a
//! with -codec:a copy -f adts. The MP2 inputs use -codec:a mp2 with
//! -ar 44100 -ac 2 -b:a 192k on tone.wav and
//! -ar 32000 -ac 1 -b:a 96k on seek.wav.

/// Use the same public probe and seek API that both players call.
use super::{
    Codec,
    Playback,
    Probe,
    details,
};
/// What:
/// held inputs can split a header or packet and report a transient read failure.
/// Why:
/// verify resume and rewind behavior independently of a filesystem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Held = { input: Cursor, pause: number | null };
/// ```
use std::io::{
    self,
    Cursor,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// Stereo 48 kHz AAC-LC without container delay information.
const AAC: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.aac");
/// Variable-length AAC-LC packets extending past the first read buffer.
const AAC_MONO: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/seek.aac");
/// A synthetic Layer I subband counter.
/// The generator test documents every field.
const LAYER1: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/slope.mp1");
/// Stereo Layer II with alternating frame padding.
const LAYER2: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.mp2");
/// Mono Layer II with fixed-size frames.
const LAYER2_MONO: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/seek.mp2");
/// MPEG and AAC comparison tolerance used by the player's signed PCM controls.
const STEP: f32 = 1.0 / 32768.0;

/// Build a non-silent signal without a Layer I encoder by filling a single
/// subband with successive five-bit values,
/// wrapping at the field width.
#[test]
fn layer_one_control_is_the_generated_counter() {
    // MPEG version one, layer one, no CRC, 96 kbps, 48 kHz, mono.
    let header = [0xff, 0xff, 0x34, 0xc0];
    let size = (12 * 96000 / 48000) * 4;
    let mut generated = Vec::new();
    // Two seconds at 384 sample frames per packet.
    for frame in 0..(2 * 48000 / 384) {
        let mut packet = header.to_vec();
        // Allocate five-bit values in band zero and no values in the other 31.
        packet.push(0x40);
        packet.resize(header.len() + 32 / 2, 0);
        // Six scale bits, twelve samples, then six zero alignment bits.
        let mut values = 18_u128;
        for step in 0..12 {
            values = (values << 5) | ((frame * 12 + step) % 32) as u128;
        }
        let bytes = (values << 6).to_be_bytes();
        packet.extend_from_slice(&bytes[bytes.len() - 9..]);
        packet.resize(size, 0);
        generated.extend(packet);
    }
    assert!(generated == LAYER1);
}

/// Require the new transport reader and retain the stream after priming.
fn open<R: Read + Seek>(
    input: R,
    complete: bool,
) -> Box<Playback<R>> {
    let Probe::Ready(player) = Probe::open(input, complete).expect("packet probe") else {
        panic!("native audio packet reader declined the recording");
    };
    return player;
}

/// Collect playback from the current audible position through physical EOF.
fn rest<R: Read + Seek>(source: &mut Playback<R>) -> Vec<f32> {
    let mut samples = Vec::new();
    loop {
        let next = source.next_chunk().expect("playback");
        if next.is_empty() {
            return samples;
        }
        samples.extend(next);
    }
}

/// Independent sample values measured with FFmpeg n9.1 using -f f32le,
/// selecting mp1float and mp2float for MPEG audio.
#[test]
fn headers_samples_duration_and_held_playback_match_the_recordings() {
    for (bytes, codec, rate, channels, frames, peak, middle) in [
        (AAC, Codec::Adts, 48000, 2, 16384, 0.090959944, -0.08477974),
        (
            AAC_MONO,
            Codec::Adts,
            22050,
            1,
            27648,
            0.3906021,
            -0.014932111,
        ),
        (
            LAYER1,
            Codec::Layer1,
            48000,
            1,
            96000,
            0.052050777,
            0.012493398,
        ),
        (
            LAYER2,
            Codec::Layer2,
            44100,
            2,
            13824,
            0.08940105,
            0.07639822,
        ),
        (
            LAYER2_MONO,
            Codec::Layer2,
            32000,
            1,
            39168,
            0.5395602,
            0.30285597,
        ),
    ] {
        let input = Cursor::new(bytes);
        let mut player = open(input.clone(), true);
        let mut probe = input.clone();
        let metadata = details(&mut probe)
            .expect("details")
            .expect("recognized stream");
        assert_eq!(probe.position(), 0);
        assert_eq!(
            (metadata.codec, metadata.rate, metadata.channels),
            (codec, rate, channels)
        );
        assert_eq!(
            (player.codec(), player.rate(), player.channels()),
            (codec, rate, channels)
        );
        assert_eq!(player.duration_secs(), metadata.duration_secs);
        assert!((metadata.duration_secs * f64::from(rate) - frames as f64).abs() < 1.0);
        let output = rest(&mut player);
        let width = usize::from(channels);
        assert_eq!(output.len(), frames * width);
        assert!((output[frames / 2 * width] - middle).abs() <= STEP);
        let maximum = output.iter().copied().map(f32::abs).fold(0.0, f32::max);
        assert!((maximum - peak).abs() <= STEP);
        assert_eq!(player.duration_secs(), frames as f64 / f64::from(rate));
        let mut held = open(
            Held {
                input,
                pause: None,
            },
            false,
        );
        assert_eq!(held.duration_secs(), 0.0);
        assert!(rest(&mut held) == output);
        assert_eq!(held.duration_secs(), player.duration_secs());
        for target in [frames - 1, frames / 2, 1, frames, frames + 1, 0] {
            let seconds = target as f64 / f64::from(rate);
            player.seek_seconds(seconds).expect("complete seek");
            held.seek_seconds(seconds).expect("held seek");
            let new = player.next_chunk().expect("seek result");
            assert_eq!(new, held.next_chunk().expect("held seek result"));
            assert_eq!(new.is_empty(), target >= frames);
            let start = target.min(frames) * width;
            assert!(
                new.iter()
                    .zip(&output[start..start + new.len()])
                    .all(|(a, b)| return (a - b).abs() <= STEP)
            );
        }
        assert_eq!(
            player
                .seek_seconds(f64::NAN)
                .expect_err("invalid target")
                .kind(),
            ErrorKind::InvalidInput
        );
    }
}

/// What:
/// read a few bytes at once and fail once at a selected position.
/// Why:
/// a paused drive can interrupt either the fixed fields or the payload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = file.read(Math.min(3, request));
/// ```
struct Held<'a> {
    input: Cursor<&'a [u8]>,
    pause: Option<u64>,
}

impl Read for Held<'_> {
    fn read(
        &mut self,
        output: &mut [u8],
    ) -> io::Result<usize> {
        let position = self.input.position();
        if self.pause == Some(position) {
            self.pause = None;
            return Err(ErrorKind::WouldBlock.into());
        }
        let remaining = self
            .pause
            .map_or(3, |stop| return stop.saturating_sub(position) as usize);
        let n = output.len().min(3).min(remaining);
        return self.input.read(&mut output[..n]);
    }
}

impl Seek for Held<'_> {
    fn seek(
        &mut self,
        target: SeekFrom,
    ) -> io::Result<u64> {
        assert!(
            !matches!(target, SeekFrom::End(_)),
            "held transport attempted to read the tail"
        );
        return self.input.seek(target);
    }
}

#[test]
fn partial_header_and_body_reads_resume_at_the_same_packet() {
    let size = rusty_aac_decoder::parse_adts(AAC)
        .expect("header")
        .frame_length;
    let reference = rest(&mut open(Cursor::new(AAC), true));
    for position in [size + 1, size + 5, size + 24] {
        let mut source = open(
            Held {
                input: Cursor::new(AAC),
                pause: Some(position as u64),
            },
            false,
        );
        let mut samples = source.next_chunk().expect("primed");
        assert_eq!(
            source.next_chunk().expect_err("interrupted").kind(),
            ErrorKind::WouldBlock
        );
        samples.extend(rest(&mut source));
        assert!(samples == reference);
    }
}

#[test]
fn crc_prefix_id3_between_frames_and_embedded_origin_preserve_aac_samples() {
    let tag = b"ID3\x04\x00\x00\x00\x00\x00\x00";
    let header = rusty_aac_decoder::parse_adts(AAC).expect("first ADTS packet");
    let length = header.frame_length + 2;
    let mut prefix = AAC[..header.header_len].to_vec();
    // Add the optional checksum field and adjust the thirteen-bit frame size.
    prefix[1] &= !1;
    prefix[3] = (prefix[3] & !3) | ((length >> 11) as u8);
    prefix[4] = (length >> 3) as u8;
    prefix[5] = (prefix[5] & 31) | ((length & 7) << 5) as u8;
    let before = b"container";
    let mut source = before.to_vec();
    source.extend_from_slice(tag);
    source.extend(prefix);
    source.extend_from_slice(&[0, 0]);
    source.extend_from_slice(&AAC[header.header_len..header.frame_length]);
    source.extend_from_slice(tag);
    source.extend_from_slice(&AAC[header.frame_length..]);
    source.extend_from_slice(b"TAG");
    source.extend_from_slice(&[0; 125]);
    let mut input = Cursor::new(source);
    input.set_position(before.len() as u64);
    assert_eq!(
        details(&mut input).expect("probe").expect("layout").rate,
        48000
    );
    assert_eq!(input.position(), before.len() as u64);
    let mut player = open(input, true);
    player
        .seek_seconds(-1.0)
        .expect("seek before primed delivery");
    assert!(rest(&mut player) == rest(&mut open(Cursor::new(AAC), true)));
}

#[test]
fn reserved_headers_incomplete_packets_and_unknown_layouts_rewind() {
    let mut multiple = AAC.to_vec();
    multiple[6] |= 1;
    let mut short = AAC.to_vec();
    short[3] &= !3;
    short[4] = 0;
    short[5] = 0;
    let mut escape = AAC.to_vec();
    escape[2] &= !1;
    escape[3] &= 0x3f;
    for bytes in [
        b"fLaC".as_slice(),
        b"ID3",
        b"\xff\xff\xff\xff",
        &AAC[..12],
        &multiple,
        &short,
        &escape,
    ] {
        let mut input = Cursor::new(bytes);
        assert!(details(&mut input).expect("unrecognized").is_none());
        let Probe::Other(original) = Probe::open(input, true).expect("decline") else {
            panic!("unexpected claim");
        };
        assert_eq!(original.position(), 0);
    }
    let mut damaged = open(Cursor::new(&LAYER2[..LAYER2.len() - 1]), true);
    while let Ok(block) = damaged.next_chunk() {
        assert!(!block.is_empty(), "truncated packet was treated as EOF");
    }
    let mut input = LAYER1[..96].to_vec();
    input.extend_from_slice(LAYER2);
    let mut changed = open(Cursor::new(input), true);
    assert!(!changed.next_chunk().expect("first packet").is_empty());
    assert_eq!(
        changed.next_chunk().expect_err("different layer").kind(),
        ErrorKind::InvalidData
    );
}

#[path = "elementary_aac_tests.rs"]
mod aac_history;
