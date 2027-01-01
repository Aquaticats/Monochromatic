//! Complete and partial MP3 playback against MPEG-1,
//! MPEG-2 and MPEG-2.5 recordings.
//! FFmpeg n9.1 produced the PCM controls with `-map 0:a:0 -f f32le`.
//! Frame byte addresses come from FFprobe `-show_packets`.

/// What:
/// keep the native playback type when opening each recording.
/// Why:
/// passing through to another format decoder must fail a native playback test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Playback, Probe } from "./mp3";
/// ```
use super::{
    Playback,
    Probe,
};
/// What:
/// a cursor over immutable files and an interruptible wrapper simulate the two player sources.
/// Why:
/// storage failures,
/// short chunks and unsupported inputs have different handling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from "node:fs/promises";
/// ```
use std::io::{
    self,
    Cursor,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// Stereo MPEG-1 with LAME-compatible delay and padding from the Info metadata.
const TONE: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.mp3");
/// Mono MPEG-2 with a fully trimmed first packet and alternating packet sizes.
const SEEK: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/seek.mp3");
/// Mono MPEG-2.5 with several packets of bit-reservoir history at the midpoint.
/// The input was Python's `random.Random(20261231).randbytes(8000 * 12 * 2)` on stdin.
/// FFmpeg n9.1 encoded it with
/// `-f s16le -ar 8000 -ac 1 -i pipe:0 -af volume=0.25 -c:a libmp3lame -b:a 8k seek-8khz.mp3`.
const LOW_RATE: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/seek-8khz.mp3");
/// The first audio frame starts after the 45-byte ID3 tag and 192-byte Info frame.
const TAG_END: usize = 45;
/// Byte position of packet zero from the independent demuxer.
const AUDIO: usize = TAG_END + 192;
/// This recording uses 128 kbit/s,
/// 48 kHz and unpadded MPEG-1 frames.
const PACKET_BYTES: usize = 384;
/// MPEG-1 Layer III delivers two granules.
const MPEG1_SAMPLES: usize = 2 * rusty_mp3::frame::GRANULE_LINES;
/// One signed 16-bit sample step,
/// matching the sidecar's comparison with the previous decoder.
const TOLERANCE: f32 = 1.0 / 32768.0;

/// Select native MP3 explicitly with either the complete or held source policy.
fn open<R: Read + Seek>(
    input: R,
    complete: bool,
) -> Box<Playback<R>> {
    let Probe::Ready(player) = Probe::open(input, complete).expect("probe") else {
        panic!("native MP3 reader declined a playable recording");
    };
    return player;
}

/// Collect every audible interleaved sample through EOF.
fn rest<R: Read + Seek>(player: &mut Playback<R>) -> Vec<f32> {
    let mut output = Vec::new();
    loop {
        let chunk = player.next_chunk().expect("MP3 packet");
        if chunk.is_empty() {
            return output;
        }
        output.extend(chunk);
    }
}

/// Compare PCM positions as well as counts.
/// Losing a packet can preserve a plausible peak.
#[test]
fn gapless_lengths_and_reference_samples_match_the_mpeg_versions() {
    for (bytes, rate, channels, count, first, last, peak) in [
        (TONE, 48_000, 2, 14_400, 0.002177, -0.004592961, 0.084048115),
        (
            LOW_RATE,
            8_000,
            1,
            96_529,
            0.008186077,
            -0.12865837,
            0.5409198,
        ),
        (
            SEEK,
            22_050,
            1,
            26_989,
            -0.006094926,
            -0.0549055,
            0.42794037,
        ),
    ] {
        let mut source = open(Cursor::new(bytes), true);
        assert_eq!(source.rate(), rate);
        assert_eq!(source.channels(), channels);
        assert_eq!(source.duration_secs(), count as f64 / f64::from(rate));
        assert!(source.largest_packet_bytes() >= PACKET_BYTES as u64);
        let samples = rest(&mut source);
        assert_eq!(samples.len(), count * usize::from(channels));
        assert!(samples.iter().all(|x| return x.is_finite()));
        assert!((samples[0] - first).abs() <= TOLERANCE);
        assert!((samples[samples.len() - 1] - last).abs() <= TOLERANCE);
        assert!(
            (samples.iter().copied().map(f32::abs).fold(0.0, f32::max) - peak).abs() <= TOLERANCE
        );
        assert!(source.next_chunk().expect("repeat EOF").is_empty());
    }
}

/// Repeated seeks,
/// including a seek before the primed first block is consumed,
/// must recover the same bit reservoir and overlap as sequential decoding.
#[test]
fn all_seeked_samples_equal_the_corresponding_sequential_suffix() {
    for bytes in [TONE, SEEK, LOW_RATE] {
        let reference = rest(&mut open(Cursor::new(bytes), true));
        for complete in [false, true] {
            let mut source = open(Cursor::new(bytes), complete);
            let rate = f64::from(source.rate());
            let channels = usize::from(source.channels());
            // Inside the primed block, past EOF, before the start and across multiple frames.
            for seconds in [
                1.0 / rate,
                2.0 / rate,
                0.05,
                0.3,
                0.7312,
                1.19,
                3.0,
                (reference.len() / channels / 2) as f64 / rate,
                source.duration_secs(),
                5.0,
                -1.0,
                0.0,
            ] {
                source.seek_seconds(seconds).expect("MP3 seek");
                let offset =
                    ((seconds * rate).round() as usize).min(reference.len() / channels) * channels;
                assert!(
                    rest(&mut source) == reference[offset..],
                    "{rate} Hz at {seconds}"
                );
            }
        }
    }
}

/// A seek at the 8 kHz recording's midpoint needs references more than one packet back.
/// The earlier seek returned a sample error of 0.31005967 relative to continuous playback.
#[test]
fn low_rate_seek_recovers_the_original_main_data_before_filter_warmup() {
    let mut source = open(Cursor::new(LOW_RATE), true);
    let midpoint = 96_529_usize / 2;
    source
        .seek_seconds(midpoint as f64 / f64::from(source.rate()))
        .expect("low rate seek");
    let audible = source.next_chunk().expect("first block after seek");
    // FFmpeg n9.1 f32le samples starting at physical PCM frame 48264.
    let expected = [-0.35109976, 0.022716194, 0.06324489, -0.06562334];
    assert!(audible.len() >= expected.len());
    for (actual, control) in audible.iter().zip(expected) {
        assert!((actual - control).abs() < TOLERANCE);
    }
}

/// A cursor that counts every positioning call,
/// including queries for the current offset.
struct CountSeeks {
    /// The actual recording remains immutable.
    bytes: Cursor<&'static [u8]>,
    /// Compare this count immediately after open with the count after the first forward seek.
    calls: usize,
}

/// Let the player use ordinary complete-file buffering.
impl Read for CountSeeks {
    /// Preserve the underlying cursor's exact short-read behavior.
    fn read(
        &mut self,
        output: &mut [u8],
    ) -> io::Result<usize> {
        return self.bytes.read(output);
    }
}

/// Track reader movement independently from decoding and sample-count assertions.
impl Seek for CountSeeks {
    /// Count both relative and absolute seeks in the underlying source.
    fn seek(
        &mut self,
        position: SeekFrom,
    ) -> io::Result<u64> {
        self.calls += 1;
        return self.bytes.seek(position);
    }
}

/// Non-finite seek times must be reported instead of saturating to frame zero or the end.
#[test]
fn non_finite_seek_times_are_rejected_with_invalid_input() {
    let mut source = open(Cursor::new(TONE), true);
    for seconds in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            source
                .seek_seconds(seconds)
                .expect_err("non-finite time")
                .kind(),
            ErrorKind::InvalidInput
        );
    }
    assert!(
        !source
            .next_chunk()
            .expect("playback after refused seek")
            .is_empty()
    );
}

/// A forward seek immediately after opening retains the input's current lookahead.
#[test]
fn forward_seek_from_the_primed_block_does_not_rewind_the_input() {
    let mut source = open(
        CountSeeks {
            bytes: Cursor::new(LOW_RATE),
            calls: 0,
        },
        true,
    );
    let initial = source.input.get_ref().calls;
    source
        .seek_seconds(6.033)
        .expect("seek into buffered packets");
    assert!(!source.next_chunk().expect("midpoint block").is_empty());
    assert_eq!(source.input.get_ref().calls, initial);
    // A backward seek must move the underlying cursor and is the positive counter control.
    source.seek_seconds(0.0).expect("seek backwards");
    assert!(source.input.get_ref().calls > initial);
}

/// An optional LAME checksum protects the delay and padding fields.
/// An invalid checksum must not remove samples on the basis of damaged fields.
#[test]
fn lame_tag_crc_controls_the_audible_interval() {
    let mut recording = TONE.to_vec();
    let encoder = recording
        .windows(4)
        .position(|value| return value == b"Lavc")
        .expect("fixture encoder");
    recording[encoder..encoder + 4].copy_from_slice(b"LAME");
    // CRC-16/ARC over the frame prefix through the music CRC after changing Lavc to LAME.
    // This value was computed independently with the reflected polynomial 0xa001.
    let checksum = encoder + 34;
    recording[checksum..checksum + 2].copy_from_slice(&0xe648_u16.to_be_bytes());
    let valid = rest(&mut open(Cursor::new(&recording), true));
    assert!(valid == rest(&mut open(Cursor::new(TONE), true)));
    recording[checksum] ^= 1;
    let untrimmed = rest(&mut open(Cursor::new(&recording), true));
    assert!(untrimmed == rest(&mut open(Cursor::new(&TONE[AUDIO..]), true)));
    assert!(untrimmed.len() > valid.len());
}

/// Replacing only the Info packet with a VBRI count preserves every encoded audio packet.
#[test]
fn vbri_metadata_is_not_an_extra_block_of_silence() {
    let mut recording = TONE.to_vec();
    let offset = TAG_END + 4 + 32;
    recording[offset..AUDIO].fill(0);
    recording[offset..offset + 6].copy_from_slice(b"VBRI\x00\x01");
    let packets = ((TONE.len() - AUDIO) / PACKET_BYTES) as u32;
    recording[offset + 14..offset + 18].copy_from_slice(&packets.to_be_bytes());
    let mut source = open(Cursor::new(recording), false);
    let frames = packets as usize * MPEG1_SAMPLES;
    assert_eq!(
        source.duration_secs(),
        frames as f64 / f64::from(source.rate())
    );
    assert!(rest(&mut source) == rest(&mut open(Cursor::new(&TONE[AUDIO..]), false)));
}

/// A held file can return just a few bytes and then interrupt a partially filled packet.
struct Held<'a> {
    /// File offset and committed bytes.
    input: Cursor<&'a [u8]>,
    /// Raise WouldBlock once upon reaching this byte.
    interruption: Option<u64>,
}

/// Supply less than one MPEG header per call.
impl Read for Held<'_> {
    /// Stop exactly at the interruption so that a later retry must keep partial data.
    fn read(
        &mut self,
        out: &mut [u8],
    ) -> io::Result<usize> {
        let mut count = out.len().min(3);
        if let Some(stop) = self.interruption {
            if self.input.position() >= stop {
                self.interruption = None;
                return Err(io::Error::from(ErrorKind::WouldBlock));
            }
            count = count.min((stop - self.input.position()) as usize);
        }
        return self.input.read(&mut out[..count]);
    }
}

/// A ready piece can be addressed without fetching the file's end.
impl Seek for Held<'_> {
    /// Length queries would require loading an unavailable tail.
    fn seek(
        &mut self,
        position: SeekFrom,
    ) -> io::Result<u64> {
        assert!(!matches!(position, SeekFrom::End(_)), "held file tail read");
        return self.input.seek(position);
    }
}

/// Do not scan past the primed first packet.
/// Preserve a later prefix if the drive interrupts.
#[test]
fn held_reads_survive_an_interruption_partway_through_a_packet() {
    let boundary = AUDIO + PACKET_BYTES;
    let reference = rest(&mut open(Cursor::new(TONE), true));
    let mut source = open(
        Held {
            input: Cursor::new(TONE),
            interruption: Some((boundary + 17) as u64),
        },
        false,
    );
    assert_eq!(source.input.get_ref().input.position(), boundary as u64);
    let first = source.next_chunk().expect("verified first packet");
    assert!(matches!(source.next_chunk(),Err(error) if error.kind()==ErrorKind::WouldBlock));
    assert!(rest(&mut source) == reference[first.len()..]);
    // An interruption during detection must propagate instead of trying another codec.
    let held = Held {
        input: Cursor::new(TONE),
        interruption: Some((AUDIO + 1) as u64),
    };
    assert!(matches!(Probe::open(held,false),Err(error) if error.kind()==ErrorKind::WouldBlock));
}

/// ID3 permits a footer and multiple consecutive headers.
/// Both are skipped relative to the origin.
#[test]
fn consecutive_id3v2_tags_and_footer_preserve_nonzero_origins() {
    let prefix = b"prefix";
    let mut input = prefix.to_vec();
    // An empty ID3v2.4 header with the footer flag, and its matching reversed signature.
    input.extend_from_slice(b"ID3\x04\0\x10\0\0\0\0");
    input.extend_from_slice(b"3DI\x04\0\x10\0\0\0\0");
    input.extend_from_slice(TONE);
    let mut cursor = Cursor::new(input);
    cursor.set_position(prefix.len() as u64);
    let mut source = open(cursor, true);
    let expected = rest(&mut open(Cursor::new(TONE), true));
    assert!(rest(&mut source) == expected);
    source
        .seek_seconds(0.0)
        .expect("rewind from the embedded offset");
    assert!(rest(&mut source) == expected);
}

/// A non-MP3 file can have ID3 metadata,
/// and an unrelated payload can contain sync bytes.
#[test]
fn fallback_rewinds_tags_reserved_headers_and_incomplete_first_frames() {
    // Real FLAC marker at the payload boundary, followed by an MP3 to catch over-scanning.
    let tagged = [&TONE[..TAG_END], b"fLaC", &TONE[AUDIO..]].concat();
    let invalid_size = b"ID3\x04\0\0\x80\0\0\0";
    let reserved = [0xff, 0xfb, 0xf0, 0];
    for bytes in [
        &tagged[..],
        &invalid_size[..],
        &reserved[..],
        &TONE[..AUDIO],
        &TONE[..AUDIO + 10],
    ] {
        let mut input = Cursor::new([b"prefix".as_slice(), bytes].concat());
        let origin = b"prefix".len() as u64;
        input.set_position(origin);
        let Probe::Other(returned) = Probe::open(input, true).expect("reversible probe") else {
            panic!("a nonplayable prefix was claimed");
        };
        assert_eq!(returned.position(), origin);
    }
}

/// Untagged data is not trimmed.
/// Its estimated duration is independent from physical EOF.
#[test]
fn untagged_frames_use_physical_end_and_support_late_seeks() {
    // Repeat complete raw audio packets to cross the sparse index's one-second interval.
    let repeats = 16;
    let raw = TONE[AUDIO..].repeat(repeats);
    let frames = raw.len() / PACKET_BYTES * MPEG1_SAMPLES;
    let mut source = open(Cursor::new(&raw), true);
    let rate = f64::from(source.rate());
    assert_eq!(source.duration_secs(), frames as f64 / rate);
    let samples = rest(&mut source);
    assert_eq!(samples.len(), frames * 2);
    let mut held = open(
        Held {
            input: Cursor::new(&raw),
            interruption: None,
        },
        false,
    );
    assert_eq!(held.duration_secs(), 0.0);
    for target in [frames - 1, frames / 2, frames + 1, 0] {
        held.seek_seconds(target as f64 / rate).expect("late seek");
        assert!(rest(&mut held) == samples[target.min(frames) * 2..]);
    }
}

/// MPEG frames whose entire body is 0xff have invalid side information.
/// A corrupt region in the middle of a recording must not erase its later sound.
#[test]
fn a_damaged_prefix_cannot_claim_audio_but_later_frames_can_resynchronize() {
    let mut bad = TONE[AUDIO..AUDIO + PACKET_BYTES].to_vec();
    bad[4..].fill(0xff);
    assert!(matches!(
        Probe::open(Cursor::new(bad.repeat(8)), true),
        Ok(Probe::Other(_))
    ));
    let mut damaged = SEEK.to_vec();
    let middle = damaged.len() / 2;
    damaged[middle..middle + 600].fill(0xff);
    let mut source = open(Cursor::new(damaged), true);
    let output = rest(&mut source);
    assert!(output.len() > 10_000);
    assert!(output.iter().all(|x| return x.is_finite()));
}

/// Timing metadata is available without decoding any audio or changing the seek cursor.
#[test]
fn file_details_restore_the_input_and_match_tagged_and_untagged_playback() {
    for bytes in [TONE, SEEK, LOW_RATE, &TONE[AUDIO..]] {
        let source = open(Cursor::new(bytes), true);
        let prefix = b"embedded";
        let mut probe = Cursor::new([prefix.as_slice(), bytes].concat());
        probe.set_position(prefix.len() as u64);
        let details = super::details(&mut probe)
            .expect("read details")
            .expect("MP3 header");
        assert_eq!(probe.position(), prefix.len() as u64);
        assert_eq!(details.rate, source.rate());
        assert_eq!(details.channels, source.channels());
        assert_eq!(details.duration_secs, source.duration_secs());
    }
    for bytes in [b"fLaC".as_slice(), b"ID3", &TONE[..AUDIO - 1]] {
        let mut probe = Cursor::new(bytes);
        assert!(super::details(&mut probe).expect("not MP3").is_none());
        assert_eq!(probe.position(), 0);
    }
}

/// Containers can combine multiple MPEG frames in one packet and trim in output samples.
#[test]
fn packet_decoder_preserves_every_layer_across_combinations_and_seeks() {
    let layer1 = include_bytes!("../../../music-player/desktop-app/fixture/slope.mp1");
    let layer2 = include_bytes!("../../../music-player/desktop-app/fixture/seek.mp2");
    for (bytes, size, samples, rate, channels) in [
        (layer1.as_slice(), 96, 384, 48000, 1),
        (layer2.as_slice(), 432, 1152, 32000, 1),
        (&TONE[AUDIO..], PACKET_BYTES, MPEG1_SAMPLES, 48000, 2),
    ] {
        let mut decoder = super::PacketDecoder::from_packet(bytes).expect("first header");
        assert_eq!((decoder.rate(), decoder.channels()), (rate, channels));
        let packet = &bytes[..3 * size];
        let width = usize::from(channels);
        assert_eq!(decoder.frames(packet).expect("clock"), (3 * samples) as u64);
        let reference = decoder.decode(packet, 0, 0).expect("combined audio");
        assert_eq!(reference.len(), 3 * samples * width);
        assert!(reference.iter().any(|sample| return *sample != 0.0));
        decoder.reset();
        assert!(
            decoder
                .decode(&packet[..size], u64::MAX, 0)
                .expect("history")
                .is_empty()
        );
        let trimmed = decoder.decode(&packet[size..], 1, 2).expect("packet trims");
        assert!(trimmed == reference[(samples + 1) * width..reference.len() - 2 * width]);
        let mut other = super::PacketDecoder::new(rate, channels).expect("container shape");
        assert!(other.decode(packet, 0, 0).expect("declared") == reference);
        assert!(other.frames(&packet[..packet.len() - 1]).is_err());
        assert!(other.decode(&packet[..size - 1], 0, 0).is_err());
        assert!(
            super::PacketDecoder::new(rate + 1, channels)
                .expect("clock")
                .frames(packet)
                .is_err()
        );
    }
    assert!(super::PacketDecoder::new(0, 1).is_err());
    assert!(super::PacketDecoder::new(48000, 6).is_err());
    assert!(super::PacketDecoder::from_packet(&[]).is_err());
    assert!(super::PacketDecoder::from_packet(b"RIFF").is_err());
    let mut decoder = super::PacketDecoder::from_packet(layer1).expect("Layer I");
    assert!(decoder.decode(layer2, 0, 0).is_err());
}
