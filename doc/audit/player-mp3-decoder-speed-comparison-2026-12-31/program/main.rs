//! Compares three MP3-family decoders in one run on one device:
//! Symphonia as the previous player used it,
//! the MP3 package at commit 8595c36979b,
//! and the MP3 package at main.
//! Prints numbers as text,
//! plays nothing,
//! and ends by itself.
//! Built for plain arm64 (ARMv8.0-A NEON) on Android 8.0 and later as well as x86-64.
#![allow(clippy::all, missing_docs)]

use std::path::Path;
use std::time::Duration;

const TARGET_TURN: Duration = Duration::from_millis(10);
const ROUNDS: usize = 27;

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Digest {
    len: u64,
    hash: u64,
}

impl Digest {
    fn empty() -> Self {
        return Self {
            len: 0,
            hash: FNV_OFFSET,
        };
    }

    fn word(
        &mut self,
        value: u64,
    ) {
        self.len += 1;
        for byte in value.to_le_bytes() {
            self.hash ^= u64::from(byte);
            self.hash = self.hash.wrapping_mul(FNV_PRIME);
        }
    }

    fn samples(
        &mut self,
        values: &[f32],
    ) {
        for &value in values {
            self.word(u64::from(value.to_bits()));
        }
    }
}

#[derive(Clone)]
struct GiSeed {
    part2_3_length: u16,
    big_values: u16,
    global_gain: u8,
    scalefac_compress: u16,
    window_switching: bool,
    short: bool,
    mixed_block: bool,
    table_select: [u8; 3],
    subblock_gain: [u8; 3],
    region0_count: u8,
    region1_count: u8,
    preflag: bool,
    scalefac_scale: bool,
    count1table_select: bool,
}

#[derive(Clone)]
struct SfSeed {
    long: [u8; 22],
    short: [[u8; 13]; 3],
}

struct PartSeed {
    long_main: Vec<u8>,
    short_main: Vec<u8>,
    long_gi: GiSeed,
    short_gi: GiSeed,
    sf: SfSeed,
    sf_right: SfSeed,
    coeffs: Vec<i32>,
    lines: Vec<f32>,
    time: Vec<f32>,
    time2: Vec<f32>,
    fifo: Vec<f32>,
    fifo2: Vec<f32>,
    blocks: Vec<f32>,
}

const HEADER_LONG_MONO: [u8; 4] = [0xff, 0xfb, 0x90, 0xc4];
const HEADER_JOINT_MS: [u8; 4] = [0xff, 0xfb, 0x90, 0x4c];

#[derive(Clone, Copy)]
enum Op {
    Whole,
    First,
    Seek,
}

/// Symphonia as the previous player used it:
/// probe,
/// reader and decoder,
/// plus the seek helper.
mod symphonia_arm {
    use super::{
        Digest,
        Op,
    };
    use std::hint::black_box;
    use std::io::Cursor;
    use std::time::{
        Duration,
        Instant,
    };
    use symphonia::core::codecs::audio::{
        AudioDecoder,
        AudioDecoderOptions,
    };
    use symphonia::core::errors::Error;
    use symphonia::core::formats::{
        FormatReader,
        SeekMode,
        SeekTo,
        TrackType,
        probe::Hint,
    };
    use symphonia::core::io::MediaSourceStream;
    use symphonia::core::units::Timestamp;

    const PRE_ROLL_MILLISECONDS: u64 = 80;

    pub struct Previous<'a> {
        reader: Box<dyn FormatReader + 'a>,
        decoder: Box<dyn AudioDecoder>,
        track: u32,
        rate: u32,
        start: i64,
        end: Option<i64>,
    }

    impl<'a> Previous<'a> {
        pub fn open(bytes: &'a [u8]) -> Self {
            let stream =
                MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
            let reader = symphonia::default::get_probe()
                .probe(&Hint::new(), stream, Default::default(), Default::default())
                .expect("audio probe");
            let track = reader
                .first_track_known_codec(TrackType::Audio)
                .expect("audio track");
            let params = track
                .codec_params
                .as_ref()
                .and_then(|value| return value.audio())
                .expect("codec parameters");
            let rate = params.sample_rate.expect("audio clock");
            let base = track.time_base.expect("audio timebase");
            assert_eq!((base.numer.get(), base.denom.get()), (1, rate));
            let decoder = symphonia::default::get_codecs()
                .make_audio_decoder(params, &AudioDecoderOptions::default())
                .expect("previous audio decoder");
            let start = track.start_ts.get();
            let end = track
                .duration
                .map(|duration| return start + duration.get() as i64);
            let mut source = Self {
                track: track.id,
                reader,
                decoder,
                rate,
                start,
                end,
            };
            assert!(!source.next(None).is_empty());
            return source;
        }

        fn seek_to_frame(
            &mut self,
            frame: i64,
        ) -> Result<i64, Error> {
            let landed = self.reader.seek(
                SeekMode::Accurate,
                SeekTo::Timestamp {
                    ts: Timestamp::new(frame),
                    track_id: self.track,
                },
            )?;
            return Ok(landed.actual_ts.get());
        }

        fn next(
            &mut self,
            mut place: Option<i64>,
        ) -> Vec<f32> {
            while let Some(packet) = self.reader.next_packet().expect("previous audio packet") {
                if packet.track_id != self.track {
                    continue;
                }
                let start = packet.pts.get() + packet.trim_start.get() as i64;
                let decoded = match self.decoder.decode(&packet) {
                    Ok(decoded) => decoded,
                    Err(Error::DecodeError(_) | Error::IoError(_)) => continue,
                    Err(error) => panic!("previous audio decode: {error}"),
                };
                let channels = decoded.spec().channels().count();
                let mut samples = Vec::new();
                decoded.copy_to_vec_interleaved(&mut samples);
                if let Some(target) = place {
                    let frames = samples.len().checked_div(channels).unwrap_or(0);
                    let before = usize::try_from(target.saturating_sub(start)).unwrap_or(0);
                    if before >= frames {
                        samples.clear();
                        continue;
                    }
                    place = None;
                    samples.drain(..before * channels);
                }
                if !samples.is_empty() {
                    return samples;
                }
            }
            return Vec::new();
        }

        pub fn seek(
            &mut self,
            seconds: f64,
        ) -> Vec<f32> {
            let target = (seconds * f64::from(self.rate)).round() as i64;
            let mut step = i64::try_from(
                u64::from(self.rate) * PRE_ROLL_MILLISECONDS / 1000,
            )
            .unwrap_or(i64::MAX)
            .max(1);
            let reachable = match self.end {
                Some(end) => target.min(end),
                None => target,
            };
            let mut asked = reachable.saturating_sub(step).max(self.start);
            loop {
                match self.seek_to_frame(asked) {
                    Ok(landed) => {
                        if landed <= target || asked <= self.start {
                            break;
                        }
                    }
                    Err(failure) => {
                        if asked <= self.start {
                            panic!("previous seek: {failure}");
                        }
                    }
                }
                step = step.saturating_mul(2);
                asked = asked.saturating_sub(step).max(self.start);
            }
            self.decoder.reset();
            return self.next(Some(target));
        }
    }

    pub fn decode(
        bytes: &[u8],
        first: bool,
    ) -> Vec<f32> {
        let media = MediaSourceStream::new(Box::new(Cursor::new(bytes)), Default::default());
        let mut reader = symphonia::default::get_probe()
            .probe(&Hint::new(), media, Default::default(), Default::default())
            .expect("reference container");
        let track = reader
            .first_track_known_codec(TrackType::Audio)
            .expect("reference audio");
        let id = track.id;
        let params = track
            .codec_params
            .as_ref()
            .and_then(|params| return params.audio())
            .expect("reference codec");
        let mut decoder = symphonia::default::get_codecs()
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .expect("reference decoder");
        let mut output = Vec::new();
        while let Some(packet) = reader.next_packet().expect("reference packet") {
            if packet.track_id != id {
                continue;
            }
            let mut chunk: Vec<f32> = Vec::new();
            decoder
                .decode(&packet)
                .expect("reference PCM")
                .copy_to_vec_interleaved(&mut chunk);
            if first && !chunk.is_empty() {
                return chunk;
            }
            output.extend(chunk);
        }
        return output;
    }

    pub fn run_file(
        op: Op,
        bytes: &[u8],
        target_seconds: f64,
        passes: usize,
        digest_wanted: bool,
    ) -> (Duration, Digest) {
        let mut total = Duration::ZERO;
        let mut digest = Digest::empty();
        let mut last_samples = Vec::new();
        for _pass in 0..passes {
            let samples = match op {
                Op::Whole => {
                    let start = Instant::now();
                    let samples = decode(black_box(bytes), false);
                    total += start.elapsed();
                    samples
                }
                Op::First => {
                    let start = Instant::now();
                    let samples = decode(black_box(bytes), true);
                    total += start.elapsed();
                    samples
                }
                Op::Seek => {
                    let mut previous = Previous::open(black_box(bytes));
                    let start = Instant::now();
                    let samples = previous.seek(target_seconds);
                    total += start.elapsed();
                    samples
                }
            };
            black_box(&samples);
            last_samples = samples;
        }
        if digest_wanted {
            digest.samples(&last_samples);
        }
        return (total, digest);
    }
}

macro_rules! decoder_arm {
    ($name:ident, $krate:ident) => {
        mod $name {
            use super::{
                Digest,
                GiSeed,
                HEADER_JOINT_MS,
                HEADER_LONG_MONO,
                Op,
                PartSeed,
                SfSeed,
            };
            use $krate::decode::TransformState;
            use $krate::decode::antialias;
            use $krate::decode::huffman::decode_dequant_long;
            use $krate::decode::imdct;
            use $krate::decode::scalefactors::ScaleFactors;
            use $krate::decode::stereo;
            use $krate::frame::{
                BlockType,
                GRANULE_LINES,
                GranuleSideInfo,
                GranuleSpectrum,
            };
            use $krate::header::FrameHeader;
            use $krate::layer12::{
                Layer12Decode,
                Layer12Header,
            };
            use $krate::Mp3Decode;
            use std::hint::black_box;
            use std::time::{
                Duration,
                Instant,
            };

            #[derive(Clone, Copy, PartialEq, Eq)]
            pub enum Kind {
                Mp3,
                Layer12,
            }

            fn frames(
                bytes: &[u8],
                kind: Kind,
            ) -> Vec<(usize, usize)> {
                let mut at = 0usize;
                if bytes.len() >= 10 && bytes.starts_with(b"ID3") {
                    at = 10
                        + ((usize::from(bytes[6] & 0x7f) << 21)
                            | (usize::from(bytes[7] & 0x7f) << 14)
                            | (usize::from(bytes[8] & 0x7f) << 7)
                            | usize::from(bytes[9] & 0x7f));
                }
                let mut out = Vec::new();
                while at + 4 <= bytes.len() {
                    if bytes[at] != 0xff || bytes[at + 1] & 0xe0 != 0xe0 {
                        at += 1;
                        continue;
                    }
                    let fourth = [bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]];
                    match kind {
                        Kind::Mp3 => {
                            let Ok(header) = FrameHeader::parse(fourth) else {
                                at += 1;
                                continue;
                            };
                            let size = header.frame_size();
                            let start = 4 + if header.crc_protected { 2 } else { 0 };
                            if size <= start + header.side_info_len() || at + size > bytes.len() {
                                at += 1;
                                continue;
                            }
                            out.push((at, size));
                            at += size;
                        }
                        Kind::Layer12 => {
                            let Ok(header) = Layer12Header::parse(fourth) else {
                                at += 1;
                                continue;
                            };
                            let Some(size) = header.frame_size() else {
                                at += 1;
                                continue;
                            };
                            if size <= 6 || at + size > bytes.len() {
                                at += 1;
                                continue;
                            }
                            out.push((at, size));
                            at += size;
                        }
                    }
                }
                return out;
            }

            /// The first complete frame only,
            /// without scanning the rest of the file.
            fn first_frame(
                bytes: &[u8],
                kind: Kind,
            ) -> Option<(usize, usize)> {
                let mut at = 0usize;
                if bytes.len() >= 10 && bytes.starts_with(b"ID3") {
                    at = 10
                        + ((usize::from(bytes[6] & 0x7f) << 21)
                            | (usize::from(bytes[7] & 0x7f) << 14)
                            | (usize::from(bytes[8] & 0x7f) << 7)
                            | usize::from(bytes[9] & 0x7f));
                }
                while at + 4 <= bytes.len() {
                    if bytes[at] != 0xff || bytes[at + 1] & 0xe0 != 0xe0 {
                        at += 1;
                        continue;
                    }
                    let fourth = [bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]];
                    match kind {
                        Kind::Mp3 => {
                            let Ok(header) = FrameHeader::parse(fourth) else {
                                at += 1;
                                continue;
                            };
                            let size = header.frame_size();
                            let start = 4 + if header.crc_protected { 2 } else { 0 };
                            if size <= start + header.side_info_len() || at + size > bytes.len() {
                                at += 1;
                                continue;
                            }
                            return Some((at, size));
                        }
                        Kind::Layer12 => {
                            let Ok(header) = Layer12Header::parse(fourth) else {
                                at += 1;
                                continue;
                            };
                            let Some(size) = header.frame_size() else {
                                at += 1;
                                continue;
                            };
                            if size <= 6 || at + size > bytes.len() {
                                at += 1;
                                continue;
                            }
                            return Some((at, size));
                        }
                    }
                }
                return None;
            }

            /// Seconds of the file's middle and its frame count,
            /// used to ask every arm for the same place.
            pub fn midpoint_seconds(
                bytes: &[u8],
                kind: Kind,
            ) -> f64 {
                let list = frames(bytes, kind);
                if list.is_empty() {
                    return 0.0;
                }
                let (at, _) = list[0];
                let Ok(fourth) = bytes[at..at + 4].try_into() else {
                    return 0.0;
                };
                let (rate, samples_per_frame) = match kind {
                    Kind::Mp3 => match FrameHeader::parse(fourth) {
                        Ok(header) => (
                            header.sample_rate,
                            header.version.samples_per_frame() as u64,
                        ),
                        Err(_) => (44100, 1152),
                    },
                    Kind::Layer12 => match Layer12Header::parse(fourth) {
                        Ok(header) => (
                            header.sample_rate,
                            header.samples_per_frame() as u64,
                        ),
                        Err(_) => (44100, 1152),
                    },
                };
                let total = list.len() as u64 * samples_per_frame;
                return (total / 2) as f64 / f64::from(rate);
            }

            fn decode_mp3_frame(
                decoder: &mut Mp3Decode,
                bytes: &[u8],
                at: usize,
                size: usize,
            ) -> Vec<f32> {
                let Ok(fourth) = bytes[at..at + 4].try_into() else {
                    return Vec::new();
                };
                let Ok(header) = FrameHeader::parse(fourth) else {
                    return Vec::new();
                };
                let start = 4 + if header.crc_protected { 2 } else { 0 };
                let side_len = header.side_info_len();
                if at + start + side_len > at + size {
                    return Vec::new();
                }
                let side = &bytes[at + start..at + start + side_len];
                let main = &bytes[at + start + side_len..at + size];
                return decoder.decode_frame(&header, side, main).unwrap_or_default();
            }

            fn decode_layer12_frame(
                decoder: &mut Layer12Decode,
                bytes: &[u8],
                at: usize,
                size: usize,
            ) -> Vec<f32> {
                let Ok(fourth) = bytes[at..at + 4].try_into() else {
                    return Vec::new();
                };
                let Ok(header) = Layer12Header::parse(fourth) else {
                    return Vec::new();
                };
                return decoder
                    .try_decode_frame(&header, &bytes[at..at + size])
                    .unwrap_or_default();
            }

            /// Run one file operation `passes` times and hash the last pass's samples.
            pub fn run_file(
                op: Op,
                bytes: &[u8],
                kind: Kind,
                passes: usize,
                digest_wanted: bool,
            ) -> (Duration, Digest) {
                let mut total = Duration::ZERO;
                let mut digest = Digest::empty();
                let list = match op {
                    Op::Seek => frames(bytes, kind),
                    _ => Vec::new(),
                };
                let index = list.len() / 2;
                for _pass in 0..passes {
                    match op {
                        Op::Whole => {
                            let start = Instant::now();
                            let list = frames(black_box(bytes), kind);
                            match kind {
                                Kind::Mp3 => {
                                    let mut decoder = Mp3Decode::new();
                                    for &(at, size) in &list {
                                        let pcm =
                                            decode_mp3_frame(&mut decoder, bytes, at, size);
                                        black_box(&pcm);
                                    }
                                }
                                Kind::Layer12 => {
                                    let mut decoder = Layer12Decode::new();
                                    for &(at, size) in &list {
                                        let pcm =
                                            decode_layer12_frame(&mut decoder, bytes, at, size);
                                        black_box(&pcm);
                                    }
                                }
                            }
                            total += start.elapsed();
                        }
                        Op::First => {
                            let start = Instant::now();
                            let pcm = if let Some((at, size)) = first_frame(black_box(bytes), kind) {
                                match kind {
                                    Kind::Mp3 => {
                                        let mut decoder = Mp3Decode::new();
                                        decode_mp3_frame(&mut decoder, bytes, at, size)
                                    }
                                    Kind::Layer12 => {
                                        let mut decoder = Layer12Decode::new();
                                        decode_layer12_frame(&mut decoder, bytes, at, size)
                                    }
                                }
                            } else {
                                Vec::new()
                            };
                            black_box(&pcm);
                            total += start.elapsed();
                        }
                        Op::Seek => {
                            let from = index.saturating_sub(2);
                            let mut tail = Vec::new();
                            match kind {
                                Kind::Mp3 => {
                                    let mut decoder = Mp3Decode::new();
                                    let start = Instant::now();
                                    for &(at, size) in &list[from..=index.min(list.len() - 1)] {
                                        tail = decode_mp3_frame(&mut decoder, bytes, at, size);
                                    }
                                    total += start.elapsed();
                                }
                                Kind::Layer12 => {
                                    let mut decoder = Layer12Decode::new();
                                    let start = Instant::now();
                                    if !list.is_empty() {
                                        let (at, size) = list[index];
                                        tail = decode_layer12_frame(&mut decoder, bytes, at, size);
                                    }
                                    total += start.elapsed();
                                }
                            }
                            black_box(&tail);
                        }
                    }
                }
                if digest_wanted {
                    digest = match op {
                        Op::Whole => hash_whole(bytes, kind),
                        Op::First => hash_first(bytes, kind),
                        Op::Seek => hash_seek(bytes, kind, &list, index),
                    };
                }
                return (total, digest);
            }

            fn hash_first(
                bytes: &[u8],
                kind: Kind,
            ) -> Digest {
                let mut digest = Digest::empty();
                if let Some((at, size)) = first_frame(bytes, kind) {
                    let pcm = match kind {
                        Kind::Mp3 => {
                            let mut decoder = Mp3Decode::new();
                            decode_mp3_frame(&mut decoder, bytes, at, size)
                        }
                        Kind::Layer12 => {
                            let mut decoder = Layer12Decode::new();
                            decode_layer12_frame(&mut decoder, bytes, at, size)
                        }
                    };
                    digest.samples(&pcm);
                }
                return digest;
            }

            fn hash_seek(
                bytes: &[u8],
                kind: Kind,
                list: &[(usize, usize)],
                index: usize,
            ) -> Digest {
                let mut digest = Digest::empty();
                if list.is_empty() {
                    return digest;
                }
                let from = index.saturating_sub(2);
                match kind {
                    Kind::Mp3 => {
                        let mut decoder = Mp3Decode::new();
                        let mut tail = Vec::new();
                        for &(at, size) in &list[from..=index] {
                            tail = decode_mp3_frame(&mut decoder, bytes, at, size);
                        }
                        digest.samples(&tail);
                    }
                    Kind::Layer12 => {
                        let mut decoder = Layer12Decode::new();
                        let (at, size) = list[index];
                        let pcm = decode_layer12_frame(&mut decoder, bytes, at, size);
                        digest.samples(&pcm);
                    }
                }
                return digest;
            }

            fn hash_whole(
                bytes: &[u8],
                kind: Kind,
            ) -> Digest {
                let mut digest = Digest::empty();
                let list = frames(bytes, kind);
                match kind {
                    Kind::Mp3 => {
                        let mut decoder = Mp3Decode::new();
                        for &(at, size) in &list {
                            let pcm = decode_mp3_frame(&mut decoder, bytes, at, size);
                            digest.samples(&pcm);
                        }
                    }
                    Kind::Layer12 => {
                        let mut decoder = Layer12Decode::new();
                        for &(at, size) in &list {
                            let pcm = decode_layer12_frame(&mut decoder, bytes, at, size);
                            digest.samples(&pcm);
                        }
                    }
                }
                return digest;
            }

            fn side_info(seed: &GiSeed) -> GranuleSideInfo {
                return GranuleSideInfo {
                    part2_3_length: seed.part2_3_length,
                    big_values: seed.big_values,
                    global_gain: seed.global_gain,
                    scalefac_compress: seed.scalefac_compress,
                    window_switching: seed.window_switching,
                    block_type: if seed.short {
                        BlockType::Short
                    } else {
                        BlockType::Long
                    },
                    mixed_block: seed.mixed_block,
                    table_select: seed.table_select,
                    subblock_gain: seed.subblock_gain,
                    region0_count: seed.region0_count,
                    region1_count: seed.region1_count,
                    preflag: seed.preflag,
                    scalefac_scale: seed.scalefac_scale,
                    count1table_select: seed.count1table_select,
                };
            }

            fn scalefactors(seed: &SfSeed) -> ScaleFactors {
                let mut sf = ScaleFactors::default();
                sf.long = seed.long;
                sf.short = seed.short;
                return sf;
            }

            fn spectrum_of(seed: &PartSeed) -> GranuleSpectrum {
                let (left, right) = seed.lines.split_at(GRANULE_LINES);
                let mut spectrum = GranuleSpectrum::default();
                spectrum.lines[0].copy_from_slice(left);
                spectrum.lines[1].copy_from_slice(right);
                return spectrum;
            }

            /// Cases 0..20:
            /// 0 huffman long,
            /// 1 huffman short,
            /// 2 short runs,
            /// 3 requantize long,
            /// 4 requantize short,
            /// 5 requantize coded long,
            /// 6 short,
            /// 7 stereo ms long,
            /// 8 ms short,
            /// 9 intensity both,
            /// 10 antialias long,
            /// 11 imdct long,
            /// 12 imdct short,
            /// 13 granule_to_pcm stereo long,
            /// 14 short,
            /// 15 mono,
            /// 16 twins,
            /// 17 polyphase mono,
            /// 18 polyphase stereo,
            /// 19 layer1 synthesis.
            pub fn run_part(
                which: usize,
                seed: &PartSeed,
                passes: usize,
                digest_wanted: bool,
            ) -> (Duration, Digest) {
                let mut digest = Digest::empty();
                let mut acc = 0u64;
                let start = Instant::now();
                match which {
                    0 | 1 => {
                        let header = FrameHeader::parse(HEADER_LONG_MONO).expect("header");
                        let data: &[u8] = if which == 0 {
                            &seed.long_main
                        } else {
                            &seed.short_main
                        };
                        let seed_gi = if which == 0 {
                            &seed.long_gi
                        } else {
                            &seed.short_gi
                        };
                        let gi = side_info(seed_gi);
                        let sf = scalefactors(&seed.sf);
                        let end = (data.len() * 8 - 16).max(64);
                        let mut out = [0f32; GRANULE_LINES];
                        for pass in 0..passes {
                            let mut bit_pos = 0usize;
                            if which == 0 {
                                let nz = decode_dequant_long(
                                    data,
                                    &mut bit_pos,
                                    end,
                                    &header,
                                    &gi,
                                    &sf,
                                    &mut out,
                                );
                                acc = acc.wrapping_add(nz as u64);
                            } else {
                                let (_nz, top) = $krate::bench_parts::part_huffman_short(
                                    data, &mut bit_pos, end, &header, &gi, &sf, &mut out,
                                );
                                acc = acc.wrapping_add(top as u64);
                            }
                            acc ^= u64::from(black_box(out[0]).to_bits());
                            if digest_wanted && pass + 1 == passes {
                                digest.samples(&out);
                            }
                        }
                    }
                    2 => {
                        let header = FrameHeader::parse(HEADER_LONG_MONO).expect("header");
                        let gi = side_info(&seed.short_gi);
                        let sf = scalefactors(&seed.sf);
                        for _ in 0..passes {
                            let count = $krate::bench_parts::part_short_runs(&header, &gi, &sf);
                            acc = acc.wrapping_add(black_box(count) as u64);
                        }
                    }
                    3..=6 => {
                        let header = FrameHeader::parse(HEADER_LONG_MONO).expect("header");
                        let (seed_gi, short) = if which == 3 || which == 5 {
                            (&seed.long_gi, false)
                        } else {
                            (&seed.short_gi, true)
                        };
                        let gi = side_info(seed_gi);
                        let sf = scalefactors(&seed.sf);
                        let coeffs: &[i32; GRANULE_LINES] =
                            seed.coeffs.as_slice().try_into().expect("576 coefficients");
                        let mut out = [0f32; GRANULE_LINES];
                        let nz = if short { GRANULE_LINES } else { 400 };
                        for pass in 0..passes {
                            if which == 3 || which == 4 {
                                $krate::bench_parts::part_requantize_apply(
                                    &header, &gi, &sf, coeffs, nz, &mut out,
                                );
                            } else {
                                let top = $krate::bench_parts::part_requantize_apply_coded(
                                    &header, &gi, &sf, coeffs, nz, &mut out,
                                );
                                acc = acc.wrapping_add(top as u64);
                            }
                            acc ^= u64::from(black_box(out[0]).to_bits());
                            if digest_wanted && pass + 1 == passes {
                                digest.samples(&out);
                            }
                        }
                    }
                    7..=9 => {
                        let header = FrameHeader::parse(HEADER_JOINT_MS).expect("header");
                        let seed_gi = if which == 8 {
                            &seed.short_gi
                        } else {
                            &seed.long_gi
                        };
                        let gi = [side_info(seed_gi), side_info(seed_gi)];
                        let sf_right = scalefactors(&seed.sf_right);
                        for pass in 0..passes {
                            let mut spectrum = spectrum_of(seed);
                            stereo::process(&header, &gi, &sf_right, &mut spectrum);
                            acc ^= u64::from(black_box(spectrum.lines[0][0]).to_bits())
                                ^ u64::from(
                                    black_box(spectrum.lines[1][GRANULE_LINES - 1]).to_bits(),
                                );
                            if digest_wanted && pass + 1 == passes {
                                digest.samples(&spectrum.lines[0]);
                                digest.samples(&spectrum.lines[1]);
                            }
                        }
                    }
                    10 => {
                        let gi = side_info(&seed.long_gi);
                        let mut lines = [0f32; GRANULE_LINES];
                        for pass in 0..passes {
                            lines.copy_from_slice(&seed.lines[..GRANULE_LINES]);
                            antialias::reduce(&gi, &mut lines);
                            acc ^= u64::from(black_box(lines[0]).to_bits());
                            if digest_wanted && pass + 1 == passes {
                                digest.samples(&lines);
                            }
                        }
                    }
                    11 | 12 => {
                        let short = which == 12;
                        let seed_gi = if short {
                            &seed.short_gi
                        } else {
                            &seed.long_gi
                        };
                        let gi = side_info(seed_gi);
                        let mut lines = [0f32; GRANULE_LINES];
                        let mut overlap = [0f32; GRANULE_LINES];
                        for pass in 0..passes {
                            lines.copy_from_slice(&seed.lines[..GRANULE_LINES]);
                            let out = imdct::hybrid(&gi, &lines, &mut overlap);
                            acc ^= u64::from(black_box(out[0]).to_bits());
                            if digest_wanted && pass + 1 == passes {
                                digest.samples(&out);
                            }
                        }
                    }
                    13..=16 => {
                        let short = which == 14;
                        let seed_gi = if short {
                            &seed.short_gi
                        } else {
                            &seed.long_gi
                        };
                        let mut state = TransformState::new();
                        let gi = [side_info(seed_gi), side_info(seed_gi)];
                        let channels = if which == 15 { 1 } else { 2 };
                        let mut pcm: Vec<f32> = Vec::new();
                        for pass in 0..passes {
                            let mut spectrum = spectrum_of(seed);
                            if which == 16 {
                                spectrum.lines[1] = spectrum.lines[0];
                            }
                            pcm.clear();
                            state.granule_to_pcm::<true>(&gi, &mut spectrum, channels, &mut pcm);
                            acc = acc.wrapping_add(black_box(pcm[0]).to_bits() as u64);
                            if digest_wanted && pass + 1 == passes {
                                digest.samples(&pcm);
                            }
                        }
                    }
                    17 | 18 => {
                        let time: &[f32; GRANULE_LINES] =
                            seed.time.as_slice().try_into().expect("576 time samples");
                        let time2: &[f32; GRANULE_LINES] =
                            seed.time2.as_slice().try_into().expect("576 time samples");
                        let mut fifo = [0f32; 1024];
                        fifo.copy_from_slice(&seed.fifo);
                        let mut fifo2 = [0f32; 1024];
                        fifo2.copy_from_slice(&seed.fifo2);
                        let mut head = 0usize;
                        let mut pcm_mono = [0f32; GRANULE_LINES];
                        let mut pcm_stereo = [0f32; 2 * GRANULE_LINES];
                        for pass in 0..passes {
                            if which == 17 {
                                $krate::bench_parts::part_polyphase_mono(
                                    time, &mut fifo, head, &mut pcm_mono,
                                );
                                acc ^= u64::from(black_box(pcm_mono[0]).to_bits());
                                if digest_wanted && pass + 1 == passes {
                                    digest.samples(&pcm_mono);
                                }
                            } else {
                                $krate::bench_parts::part_polyphase_stereo(
                                    [time, time2],
                                    [&mut fifo, &mut fifo2],
                                    head,
                                    &mut pcm_stereo,
                                );
                                acc ^= u64::from(black_box(pcm_stereo[0]).to_bits());
                                if digest_wanted && pass + 1 == passes {
                                    digest.samples(&pcm_stereo);
                                }
                            }
                            head = $krate::bench_parts::part_head_after(head);
                        }
                    }
                    19 => {
                        let mut blocks = [[0f32; 32]; 12];
                        for (row, chunk) in blocks.iter_mut().zip(seed.blocks.chunks_exact(32)) {
                            row.copy_from_slice(chunk);
                        }
                        let mut fifo = [0f32; 1024];
                        fifo.copy_from_slice(&seed.fifo);
                        let mut head = 0usize;
                        let mut pcm = vec![0f32; 12 * 32 * 2];
                        for pass in 0..passes {
                            $krate::bench_parts::part_layer1(
                                &blocks, &mut fifo, &mut head, &mut pcm, 2,
                            );
                            acc ^= u64::from(black_box(pcm[0]).to_bits());
                            if digest_wanted && pass + 1 == passes {
                                digest.samples(&pcm);
                            }
                        }
                    }
                    _ => unreachable!("part case"),
                }
                if digest_wanted {
                    digest.word(acc);
                }
                return (start.elapsed(), digest);
            }
        }
    };
}

decoder_arm!(old_decoder, old_decoder);
decoder_arm!(new_decoder, new_decoder);

fn make_seed() -> PartSeed {
    let mut state = 0x1234_5678_9abc_def0u64;
    let mut next = || -> f32 {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        return (state as f64 / u64::MAX as f64) as f32 - 0.5;
    };
    let long_gi = GiSeed {
        part2_3_length: 160,
        big_values: 120,
        global_gain: 210,
        scalefac_compress: 0,
        window_switching: false,
        short: false,
        mixed_block: false,
        table_select: [1, 2, 3],
        subblock_gain: [0, 0, 0],
        region0_count: 7,
        region1_count: 8,
        preflag: false,
        scalefac_scale: false,
        count1table_select: false,
    };
    let short_gi = GiSeed {
        part2_3_length: 160,
        big_values: 60,
        global_gain: 210,
        scalefac_compress: 0,
        window_switching: true,
        short: true,
        mixed_block: false,
        table_select: [1, 2, 3],
        subblock_gain: [1, 2, 3],
        region0_count: 7,
        region1_count: 8,
        preflag: false,
        scalefac_scale: false,
        count1table_select: false,
    };
    let mut sf = SfSeed {
        long: [0u8; 22],
        short: [[0u8; 13]; 3],
    };
    for (i, slot) in sf.long.iter_mut().enumerate() {
        *slot = (i % 5) as u8;
    }
    let mut sf_right = sf.clone();
    sf_right.long[3] = 6;
    sf_right.long[9] = 1;
    sf_right.short[1][4] = 2;
    let coeffs: Vec<i32> = (0..576)
        .map(|i| return ((i % 11) as i32 - 5) * (1 + (i % 3) as i32))
        .collect();
    let lines: Vec<f32> = (0..2 * 576).map(|_| return next() * 0.5).collect();
    let time: Vec<f32> = (0..576).map(|_| return next() * 0.5).collect();
    let time2: Vec<f32> = (0..576).map(|_| return next() * 0.5).collect();
    let fifo: Vec<f32> = (0..1024).map(|_| return next() * 0.1).collect();
    let fifo2: Vec<f32> = (0..1024).map(|_| return next() * 0.1).collect();
    let blocks: Vec<f32> = (0..12 * 32).map(|_| return next() * 0.5).collect();
    let long_main: Vec<u8> = (0..1200).map(|i| return (i * 37 + 11) as u8).collect();
    let short_main: Vec<u8> = (0..1200).map(|i| return (i * 53 + 7) as u8).collect();
    return PartSeed {
        long_main,
        short_main,
        long_gi,
        short_gi,
        sf,
        sf_right,
        coeffs,
        lines,
        time,
        time2,
        fifo,
        fifo2,
        blocks,
    };
}

#[derive(Clone)]
struct Fixture {
    name: String,
    bytes: Vec<u8>,
    mp3: bool,
    target_seconds: f64,
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(|a, b| return a.partial_cmp(b).expect("finite"));
    let n = values.len();
    if n % 2 == 1 {
        return values[n / 2];
    }
    return (values[n / 2 - 1] + values[n / 2]) / 2.0;
}

/// Arm 0 is Symphonia,
/// arm 1 is the old package,
/// arm 2 is main.
fn arm_run_file(
    arm: usize,
    self_mode: bool,
    op: Op,
    fixture: &Fixture,
    passes: usize,
    digest_wanted: bool,
) -> (f64, Digest) {
    if arm == 0 {
        let r = symphonia_arm::run_file(
            op,
            &fixture.bytes,
            fixture.target_seconds,
            passes,
            digest_wanted,
        );
        return (r.0.as_secs_f64(), r.1);
    }
    let kind_old = if fixture.mp3 {
        old_decoder::Kind::Mp3
    } else {
        old_decoder::Kind::Layer12
    };
    let kind_new = if fixture.mp3 {
        new_decoder::Kind::Mp3
    } else {
        new_decoder::Kind::Layer12
    };
    let use_old = arm == 1 || self_mode;
    let r = if use_old {
        old_decoder::run_file(op, &fixture.bytes, kind_old, passes, digest_wanted)
    } else {
        new_decoder::run_file(op, &fixture.bytes, kind_new, passes, digest_wanted)
    };
    return (r.0.as_secs_f64(), r.1);
}

fn arm_run_part(
    arm: usize,
    self_mode: bool,
    which: usize,
    seed: &PartSeed,
    passes: usize,
    digest_wanted: bool,
) -> (f64, Digest) {
    let use_old = arm == 1 || self_mode;
    let r = if use_old {
        old_decoder::run_part(which, seed, passes, digest_wanted)
    } else {
        new_decoder::run_part(which, seed, passes, digest_wanted)
    };
    return (r.0.as_secs_f64(), r.1);
}

fn calibrate_file(
    op: Op,
    fixture: &Fixture,
) -> usize {
    let mut passes = 1usize;
    for _ in 0..4 {
        let (secs, _) = arm_run_file(1, false, op, fixture, passes, false);
        if secs >= TARGET_TURN.as_secs_f64() || passes >= 100_000 {
            break;
        }
        let ratio = (TARGET_TURN.as_secs_f64() / secs.max(1e-9)).min(16.0);
        passes = ((passes as f64) * ratio).ceil() as usize;
    }
    return passes.max(1);
}

fn calibrate_part(
    which: usize,
    seed: &PartSeed,
) -> usize {
    let mut passes = 1usize;
    for _ in 0..4 {
        let (secs, _) = arm_run_part(1, false, which, seed, passes, false);
        if secs >= TARGET_TURN.as_secs_f64() || passes >= 100_000 {
            break;
        }
        let ratio = (TARGET_TURN.as_secs_f64() / secs.max(1e-9)).min(16.0);
        passes = ((passes as f64) * ratio).ceil() as usize;
    }
    return passes.max(1);
}

fn report_file_case(
    name: &str,
    op: Op,
    fixture: &Fixture,
    self_mode: bool,
) {
    let passes = calibrate_file(op, fixture);
    let old_digest = arm_run_file(1, self_mode, op, fixture, 1, true).1;
    let new_digest = arm_run_file(2, self_mode, op, fixture, 1, true).1;
    let symphonia_digest = arm_run_file(0, self_mode, op, fixture, 1, true).1;
    let same = old_digest == new_digest;
    let mut symphonia: Vec<f64> = Vec::new();
    let mut old: Vec<f64> = Vec::new();
    let mut main: Vec<f64> = Vec::new();
    let mut symphonia_first: Vec<f64> = Vec::new();
    let mut symphonia_second: Vec<f64> = Vec::new();
    let mut old_first: Vec<f64> = Vec::new();
    let mut old_second: Vec<f64> = Vec::new();
    let base_order = [0usize, 1, 2, 2, 1, 0];
    for round in 0..ROUNDS {
        let mut symphonia_seen = 0usize;
        let mut old_seen = 0usize;
        let shift = round % base_order.len();
        for offset in 0..base_order.len() {
            let arm = base_order[(offset + shift) % base_order.len()];
            let (secs, _) = arm_run_file(arm, self_mode, op, fixture, passes, false);
            match arm {
                0 => {
                    symphonia.push(secs);
                    if symphonia_seen == 0 {
                        symphonia_first.push(secs);
                    } else {
                        symphonia_second.push(secs);
                    }
                    symphonia_seen += 1;
                }
                1 => {
                    old.push(secs);
                    if old_seen == 0 {
                        old_first.push(secs);
                    } else {
                        old_second.push(secs);
                    }
                    old_seen += 1;
                }
                _ => main.push(secs),
            }
        }
    }
    let mut symphonia_all = symphonia.clone();
    let mut old_all = old.clone();
    let mut main_all = main.clone();
    let symphonia_median = median(&mut symphonia_all);
    let old_median = median(&mut old_all);
    let main_median = median(&mut main_all);
    let mut sf = symphonia_first.clone();
    let mut ss = symphonia_second.clone();
    let mut of = old_first.clone();
    let mut os = old_second.clone();
    let symphonia_spread = median(&mut sf).max(median(&mut ss)) / median(&mut sf).min(median(&mut ss)).max(1e-12);
    let old_spread = median(&mut of).max(median(&mut os)) / median(&mut of).min(median(&mut os)).max(1e-12);
    let main_vs_symphonia = main_median / symphonia_median.max(1e-12);
    let old_vs_symphonia = old_median / symphonia_median.max(1e-12);
    let main_vs_old = main_median / old_median.max(1e-12);
    let verdict = if main_vs_symphonia <= 1.0 {
        "main<=symphonia"
    } else {
        "main>symphonia"
    };
    let outcome = if same { "same-bits" } else { "DIFFERENT-BITS" };
    println!(
        "CASE\t{name}\t{outcome}\t{verdict}\tpasses={passes}\tmain_vs_symphonia={main_vs_symphonia:.4}\told_vs_symphonia={old_vs_symphonia:.4}\tmain_vs_old={main_vs_old:.4}\tsymphonia_spread={symphonia_spread:.4}\told_spread={old_spread:.4}\tsymphonia_ns={:.0}\told_ns={:.0}\tmain_ns={:.0}\told_hash={:016x}\tmain_hash={:016x}\tsymphonia_len={}\trounds={ROUNDS}",
        symphonia_median * 1e9,
        old_median * 1e9,
        main_median * 1e9,
        old_digest.hash,
        new_digest.hash,
        symphonia_digest.len
    );
}

fn report_part_case(
    name: &str,
    which: usize,
    seed: &PartSeed,
    self_mode: bool,
) {
    let passes = calibrate_part(which, seed);
    let old_digest = arm_run_part(1, self_mode, which, seed, 1, true).1;
    let new_digest = arm_run_part(2, self_mode, which, seed, 1, true).1;
    let same = old_digest == new_digest;
    let mut old: Vec<f64> = Vec::new();
    let mut main: Vec<f64> = Vec::new();
    let base_order = [1usize, 2, 2, 1];
    for round in 0..ROUNDS {
        let shift = round % base_order.len();
        for offset in 0..base_order.len() {
            let arm = base_order[(offset + shift) % base_order.len()];
            let (secs, _) = arm_run_part(arm, self_mode, which, seed, passes, false);
            if arm == 1 {
                old.push(secs);
            } else {
                main.push(secs);
            }
        }
    }
    let mut old_all = old.clone();
    let mut main_all = main.clone();
    let old_median = median(&mut old_all);
    let main_median = median(&mut main_all);
    let ratio = main_median / old_median.max(1e-12);
    let outcome = if same { "same-bits" } else { "DIFFERENT-BITS" };
    println!(
        "PART\t{name}\t{outcome}\tpasses={passes}\tmain_vs_old={ratio:.4}\told_ns={:.0}\tmain_ns={:.0}\told_hash={:016x}\tmain_hash={:016x}\trounds={ROUNDS}",
        old_median * 1e9,
        main_median * 1e9,
        old_digest.hash,
        new_digest.hash
    );
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut self_mode = false;
    let mut files = Vec::new();
    for arg in &args[1..] {
        if arg == "--self" {
            self_mode = true;
        } else if !arg.starts_with("--") {
            files.push(arg.clone());
        }
    }
    println!(
        "MODE\t{}\trounds={ROUNDS}\ttarget_turn_ms={}",
        if self_mode { "self" } else { "three-arm" },
        TARGET_TURN.as_millis()
    );
    let seed = make_seed();
    let mut fixtures: Vec<Fixture> = Vec::new();
    for path in files {
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) => {
                eprintln!("cannot read {path}: {error}");
                std::process::exit(1);
            }
        };
        let name = Path::new(&path)
            .file_name()
            .and_then(|n| return n.to_str())
            .unwrap_or(&path)
            .to_string();
        let mp3 = name.ends_with(".mp3");
        let kind_old = if mp3 {
            old_decoder::Kind::Mp3
        } else {
            old_decoder::Kind::Layer12
        };
        let target_seconds = old_decoder::midpoint_seconds(&bytes, kind_old);
        fixtures.push(Fixture {
            name,
            bytes,
            mp3,
            target_seconds,
        });
    }
    for fixture in &fixtures {
        for (op, label) in [
            (Op::Whole, "whole"),
            (Op::First, "first"),
            (Op::Seek, "seek"),
        ] {
            let name = format!("{} {label}", fixture.name);
            report_file_case(&name, op, fixture, self_mode);
        }
    }
    let part_names = [
        "huffman-long",
        "huffman-short",
        "short-runs",
        "requantize-long",
        "requantize-short",
        "requantize-coded-long",
        "requantize-coded-short",
        "stereo-ms-long",
        "stereo-ms-short",
        "stereo-intensity-both",
        "antialias-long",
        "imdct-long",
        "imdct-short",
        "granule-stereo-long",
        "granule-stereo-short",
        "granule-mono",
        "granule-twins",
        "polyphase-mono",
        "polyphase-stereo",
        "layer1-synthesis",
    ];
    for (which, name) in part_names.iter().enumerate() {
        report_part_case(name, which, &seed, self_mode);
    }
}
