//! Compares the MP3 decoder package as it stood at commit 8595c36979b (`old_decoder`)
//! with the copy at main (`new_decoder`).
//! Every round takes turns old,
//! candidate,
//! old,
//! candidate.
//! With `--self` the candidate arm also runs the old decoder,
//! measuring the spread of unchanged code.
//! Prints numbers as text,
//! plays nothing,
//! and ends by itself.
#![allow(clippy::all, missing_docs)]

use std::hint::black_box;
use std::path::Path;
use std::time::{
    Duration,
    Instant,
};

const TARGET_TURN: Duration = Duration::from_millis(10);
const ROUNDS: usize = 9;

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
const HEADER_JOINT_INTENSITY_AND_MS: [u8; 4] = [0xff, 0xfb, 0x90, 0x4d];

#[derive(Clone, Copy)]
enum Op {
    Whole,
    First,
    Seek,
}

macro_rules! decoder_arm {
    ($name:ident, $krate:ident) => {
        mod $name {
            use super::{
                Digest,
                GiSeed,
                HEADER_JOINT_INTENSITY_AND_MS,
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

            /// Which header grammar a sound file uses.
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
                return decoder.decode_frame(&header, &bytes[at..at + size]);
            }

            /// Run one file operation `passes` times and hash the last pass's samples.
            pub fn run_file(
                op: Op,
                bytes: &[u8],
                kind: Kind,
                passes: usize,
            ) -> (Duration, Digest) {
                let list = frames(bytes, kind);
                let index = list.len() / 2;
                let mut digest = Digest::empty();
                let start = Instant::now();
                for pass in 0..passes {
                    let last = pass + 1 == passes;
                    match op {
                        Op::Whole => match kind {
                            Kind::Mp3 => {
                                let mut decoder = Mp3Decode::new();
                                for &(at, size) in &list {
                                    let pcm = decode_mp3_frame(&mut decoder, bytes, at, size);
                                    black_box(&pcm);
                                    if last {
                                        digest.samples(&pcm);
                                    }
                                }
                            }
                            Kind::Layer12 => {
                                let mut decoder = Layer12Decode::new();
                                for &(at, size) in &list {
                                    let pcm = decode_layer12_frame(&mut decoder, bytes, at, size);
                                    black_box(&pcm);
                                    if last {
                                        digest.samples(&pcm);
                                    }
                                }
                            }
                        },
                        Op::First => {
                            if let Some(&(at, size)) = list.first() {
                                match kind {
                                    Kind::Mp3 => {
                                        let mut decoder = Mp3Decode::new();
                                        let pcm = decode_mp3_frame(&mut decoder, bytes, at, size);
                                        black_box(&pcm);
                                        if last {
                                            digest.samples(&pcm);
                                        }
                                    }
                                    Kind::Layer12 => {
                                        let mut decoder = Layer12Decode::new();
                                        let pcm = decode_layer12_frame(&mut decoder, bytes, at, size);
                                        black_box(&pcm);
                                        if last {
                                            digest.samples(&pcm);
                                        }
                                    }
                                }
                            }
                        }
                        Op::Seek => {
                            if !list.is_empty() {
                                match kind {
                                    Kind::Mp3 => {
                                        let mut decoder = Mp3Decode::new();
                                        let from = index.saturating_sub(2);
                                        let mut tail = Vec::new();
                                        for &(at, size) in &list[from..=index] {
                                            tail = decode_mp3_frame(&mut decoder, bytes, at, size);
                                        }
                                        black_box(&tail);
                                        if last {
                                            digest.samples(&tail);
                                        }
                                    }
                                    Kind::Layer12 => {
                                        let mut decoder = Layer12Decode::new();
                                        let (at, size) = list[index];
                                        let pcm = decode_layer12_frame(&mut decoder, bytes, at, size);
                                        black_box(&pcm);
                                        if last {
                                            digest.samples(&pcm);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                return (start.elapsed(), digest);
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

            /// Run one part case `passes` times and hash the last pass's output.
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
                            if pass + 1 == passes {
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
                            if pass + 1 == passes {
                                digest.samples(&out);
                            }
                        }
                    }
                    7..=9 => {
                        let header = FrameHeader::parse(match which {
                            7 | 8 => HEADER_JOINT_MS,
                            _ => HEADER_JOINT_INTENSITY_AND_MS,
                        })
                        .expect("header");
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
                                ^ u64::from(black_box(spectrum.lines[1][GRANULE_LINES - 1]).to_bits());
                            if pass + 1 == passes {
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
                            if pass + 1 == passes {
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
                            if pass + 1 == passes {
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
                            if pass + 1 == passes {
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
                                if pass + 1 == passes {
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
                                if pass + 1 == passes {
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
                            if pass + 1 == passes {
                                digest.samples(&pcm);
                            }
                        }
                    }
                    _ => unreachable!("part case"),
                }
                digest.word(acc);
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
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(|a, b| return a.partial_cmp(b).expect("finite"));
    let n = values.len();
    if n % 2 == 1 {
        return values[n / 2];
    }
    return (values[n / 2 - 1] + values[n / 2]) / 2.0;
}

fn arm_run(
    arm: usize,
    candidate_old: bool,
    op: Op,
    fixture: &Fixture,
    passes: usize,
    which: usize,
    seed: &PartSeed,
) -> (f64, Digest) {
    let run_candidate = arm % 2 == 1;
    let use_old = if run_candidate { candidate_old } else { true };
    return if !fixture.name.is_empty() {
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
        let result = if use_old {
            old_decoder::run_file(op, &fixture.bytes, kind_old, passes)
        } else {
            new_decoder::run_file(op, &fixture.bytes, kind_new, passes)
        };
        (result.0.as_secs_f64(), result.1)
    } else if use_old {
        let r = old_decoder::run_part(which, seed, passes);
        (r.0.as_secs_f64(), r.1)
    } else {
        let r = new_decoder::run_part(which, seed, passes);
        (r.0.as_secs_f64(), r.1)
    };
}

fn calibrate(
    op: Op,
    fixture: &Fixture,
    which: usize,
    seed: &PartSeed,
) -> usize {
    let mut passes = 1usize;
    let mut elapsed = 0.0f64;
    for _ in 0..4 {
        let (secs, _) = arm_run(0, false, op, fixture, passes, which, seed);
        elapsed = secs;
        if secs >= TARGET_TURN.as_secs_f64() || passes >= 100_000 {
            break;
        }
        let ratio = (TARGET_TURN.as_secs_f64() / secs.max(1e-9)).min(16.0);
        passes = ((passes as f64) * ratio).ceil() as usize;
    }
    let _ = elapsed;
    return passes.max(1);
}

fn report_case(
    name: &str,
    op: Op,
    fixture: &Fixture,
    which: usize,
    seed: &PartSeed,
    candidate_old: bool,
) {
    let passes = calibrate(op, fixture, which, seed);
    let digest_old = arm_run(0, candidate_old, op, fixture, 1, which, seed).1;
    let digest_new = arm_run(1, candidate_old, op, fixture, 1, which, seed).1;
    let same = digest_old == digest_new;
    let mut old_a: Vec<f64> = Vec::new();
    let mut old_b: Vec<f64> = Vec::new();
    let mut new_a: Vec<f64> = Vec::new();
    let mut new_b: Vec<f64> = Vec::new();
    for _ in 0..ROUNDS {
        let a = arm_run(0, candidate_old, op, fixture, passes, which, seed);
        let n1 = arm_run(1, candidate_old, op, fixture, passes, which, seed);
        let b = arm_run(2, candidate_old, op, fixture, passes, which, seed);
        let n2 = arm_run(3, candidate_old, op, fixture, passes, which, seed);
        old_a.push(a.0);
        new_a.push(n1.0);
        old_b.push(b.0);
        new_b.push(n2.0);
    }
    let mut all_old = Vec::new();
    all_old.extend_from_slice(&old_a);
    all_old.extend_from_slice(&old_b);
    let mut all_new = Vec::new();
    all_new.extend_from_slice(&new_a);
    all_new.extend_from_slice(&new_b);
    let old_median = median(&mut all_old);
    let new_median = median(&mut all_new);
    let mut a_median = old_a.clone();
    let mut b_median = old_b.clone();
    let mut na_median = new_a.clone();
    let mut nb_median = new_b.clone();
    let old1 = median(&mut a_median);
    let old2 = median(&mut b_median);
    let new1 = median(&mut na_median);
    let new2 = median(&mut nb_median);
    let spread = old1.max(old2) / old1.min(old2).max(1e-12);
    let ratio = new_median / old_median;
    let mut paired_min = f64::INFINITY;
    let mut paired_max = 0.0f64;
    for i in 0..ROUNDS {
        let old_t = (old_a[i] + old_b[i]) / 2.0;
        let new_t = (new_a[i] + new_b[i]) / 2.0;
        let p = new_t / old_t.max(1e-12);
        paired_min = paired_min.min(p);
        paired_max = paired_max.max(p);
    }
    let new_spread = new1.max(new2) / new1.min(new2).max(1e-12);
    let outcome = if same { "same-bits" } else { "DIFFERENT-BITS" };
    println!(
        "CASE\t{name}\t{outcome}\tpasses={passes}\told_ns={:.0}\tnew_ns={:.0}\tratio={ratio:.4}\told_spread={spread:.4}\tnew_arm_spread={new_spread:.4}\tpaired_min={paired_min:.4}\tpaired_max={paired_max:.4}\trounds={ROUNDS}",
        old_median * 1e9,
        new_median * 1e9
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
        if self_mode { "self" } else { "old-vs-new" },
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
        fixtures.push(Fixture {
            name,
            bytes,
            mp3,
        });
    }
    let empty = Fixture {
        name: String::new(),
        bytes: Vec::new(),
        mp3: false,
    };
    for fixture in &fixtures {
        for (op, label) in [(Op::Whole, "whole"), (Op::First, "first"), (Op::Seek, "seek")] {
            let name = format!("{} {label}", fixture.name);
            report_case(&name, op, fixture, 0, &seed, self_mode);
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
        report_case(name, Op::Whole, &empty, which, &seed, self_mode);
    }
}
