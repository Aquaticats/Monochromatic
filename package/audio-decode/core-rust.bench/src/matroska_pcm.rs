//! Generate Matroska PCM outside the timed loop.
//! The eight-byte EBML length makes even the largest test cluster a direct append.
//! Use 48 kHz stereo and the variable-size packets observed after resampling to 96 kHz.

use super::{
    Case,
    measure,
};

const RATE: u32 = 48_000;
const CHANNELS: usize = 2;

fn element(
    id: &[u8],
    bytes: &[u8],
) -> Vec<u8> {
    let mut result = id.to_vec();
    let size = (1_u64 << 56) | bytes.len() as u64;
    result.extend_from_slice(&size.to_be_bytes());
    result.extend_from_slice(bytes);
    return result;
}

/// The packed sample points include both signs and every low byte.
fn payload(
    start: usize,
    frames: usize,
    bits: u8,
) -> Vec<u8> {
    let count = frames * CHANNELS;
    let mut bytes = Vec::with_capacity(count * usize::from(bits / 8));
    for sample in start * CHANNELS..start * CHANNELS + count {
        let value = sample as i16;
        let [low, high] = value.to_le_bytes();
        match bits {
            16 => bytes.extend_from_slice(&[low, high]),
            24 => bytes.extend_from_slice(&[high ^ low, low, high]),
            32 => bytes.extend_from_slice(&(f32::from(value) / -f32::from(i16::MIN)).to_le_bytes()),
            64 => bytes.extend_from_slice(&(f64::from(value) / -f64::from(i16::MIN)).to_le_bytes()),
            _ => unreachable!("test width"),
        }
    }
    return bytes;
}

/// RFC 9559 Info,
/// Tracks and a sequence of SimpleBlocks.
fn recording(
    codec: &str,
    bits: u8,
) -> (Vec<u8>, u32, usize) {
    // FFmpeg n9.1 resampling 44.1 kHz signed 16-bit stereo to 96 kHz f64
    // produced these first packet lengths in bytes (ffprobe packet.size).
    let (rate, sizes) = if bits == 64 {
        let stride = CHANNELS * size_of::<f64>();
        (
            96_000,
            [142_112, 142_672, 142_656]
                .map(|length| return length / stride)
                .to_vec(),
        )
    } else {
        (RATE, vec![RATE as usize / 50; 50])
    };
    let frames: usize = sizes.iter().sum();
    let duration = (frames as f64 * 1000.0 / f64::from(rate)).round();
    let header = element(
        &[0x1a, 0x45, 0xdf, 0xa3],
        &element(&[0x42, 0x82], b"matroska"),
    );
    let info = element(
        &[0x15, 0x49, 0xa9, 0x66],
        &element(&[0x44, 0x89], &duration.to_be_bytes()),
    );
    let audio = [
        element(&[0xb5], &f64::from(rate).to_be_bytes()),
        element(&[0x9f], &[CHANNELS as u8]),
        element(&[0x62, 0x64], &[bits]),
    ]
    .concat();
    let track = [
        element(&[0xd7], &[1]),
        element(&[0x73, 0xc5], &[1]),
        element(&[0x83], &[2]),
        element(&[0x86], codec.as_bytes()),
        element(&[0xe1], &audio),
    ]
    .concat();
    let tracks = element(&[0x16, 0x54, 0xae, 0x6b], &element(&[0xae], &track));
    let mut clusters = Vec::new();
    let mut data = element(&[0xe7], &[0]);
    let mut start = 0usize;
    let mut base = 0;
    for (index, count) in sizes.into_iter().enumerate() {
        let time = (start as f64 * 1000.0 / f64::from(rate)).round() as u16;
        if bits == 64 && index == 2 {
            // A cue-less jump to the last cluster must recover the variable sample
            // positions despite its millisecond timestamp.
            clusters.extend(element(&[0x1f, 0x43, 0xb6, 0x75], &data));
            base = time;
            data = element(&[0xe7], &base.to_be_bytes());
        }
        let mut block = vec![0x81];
        block.extend_from_slice(&(time - base).to_be_bytes());
        block.push(0x80);
        block.extend(payload(start, count, bits));
        data.extend(element(&[0xa3], &block));
        start += count;
    }
    clusters.extend(element(&[0x1f, 0x43, 0xb6, 0x75], &data));
    let segment = element(
        &[0x18, 0x53, 0x80, 0x67],
        &[info, tracks, clusters].concat(),
    );
    return ([header, segment].concat(), rate, frames);
}

#[test]
fn matroska_pcm_matches_the_original_samples_and_cost() {
    let mut failures = Vec::new();
    for (name, codec, bits) in [
        ("signed16.mka", "A_PCM/INT/LIT", 16),
        ("signed24.mka", "A_PCM/INT/LIT", 24),
        ("float32.mka", "A_PCM/FLOAT/IEEE", 32),
        ("float64-variable.mka", "A_PCM/FLOAT/IEEE", 64),
    ] {
        let (bytes, rate, frames) = recording(codec, bits);
        measure(
            Case {
                name,
                bytes: &bytes,
                rate,
                channels: CHANNELS,
                frames,
                leading: 0,
                trailing: 0,
                lossless: true,
            },
            &mut failures,
        );
    }
    assert!(failures.is_empty(), "Matroska PCM costs {failures:?}");
}
