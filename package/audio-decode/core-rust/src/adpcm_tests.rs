// SPDX-License-Identifier: LGPL-3.0-or-later
//! Exercise both forms of IMA block packing and the Microsoft ADPCM predictors.

/// Include playback priming,
/// whole-second conversion and packet-size accounting.
use super::super::{
    WaveProbe,
    adpcm,
};
/// Reuse the same chunk builders and application fixture as the PCM tests.
use super::{
    ADPCM,
    Cursor,
    WaveReader,
};
/// Reuse the WAVEFORMATEX test builders and assert read errors by category.
use super::{
    ErrorKind,
    decode,
    prefix,
    wave,
};

/// Compare integer predictor output without masking sign or rounding errors.
fn signed(samples: &[f32]) -> Vec<i16> {
    return samples
        .iter()
        .map(|s| return (*s * 32768.0) as i16)
        .collect();
}

#[test]
fn three_bit_label_with_four_bit_geometry_matches_previous_player() {
    // The recording has fourteen complete stereo blocks of 1,017 frames.
    // Its fact chunk declares 13,230 frames. The old player emits every block.
    let WaveProbe::Ready(mut player) = WaveProbe::open(Cursor::new(ADPCM), true).expect("probe")
    else {
        panic!("expected native WAVE ADPCM");
    };
    let frames = 1017;
    let block_bytes = 1024;
    assert_eq!(player.reader().frames(), 14 * frames);
    assert_eq!(player.reader().bits_per_sample(), 4);
    assert_eq!(
        player.reader().bit_rate_bps(),
        block_bytes * 8 * 44100 / frames
    );
    assert_eq!(player.largest_packet_bytes(), block_bytes);
    let mut samples = Vec::new();
    for _ in 0..14 {
        let block = player.next_chunk().expect("complete IMA block");
        assert_eq!(block.len(), 2 * frames as usize);
        samples.extend(block);
    }
    assert!(player.next_chunk().expect("end").is_empty());
    assert_eq!(
        signed(&samples[..12]),
        [0, 0, 13, 13, 43, 43, 106, 106, 242, 242, 536, 536]
    );
    player
        .seek_seconds((frames + 1) as f64 / 44100.0)
        .expect("frame within block");
    assert_eq!(
        player.next_chunk().expect("suffix"),
        samples[2 * (frames as usize + 1)..4 * frames as usize]
    );
    let mut reader = WaveReader::open(Cursor::new(ADPCM)).expect("frame requests");
    assert_eq!(reader.read_frames(3).expect("prefix"), samples[..6]);
    assert_eq!(reader.read_frames(1).expect("next frame"), samples[6..8]);
    reader
        .seek_to_frame(frames - 1)
        .expect("last frame of block");
    let end = frames as usize * 2;
    assert_eq!(
        reader.read_frames(2).expect("boundary"),
        samples[end - 2..end]
    );
    assert_eq!(
        reader.read_frames(2).expect("next block"),
        samples[end..end + 4]
    );
}

/// WAVEFORMATEX stores bytes per encoded block,
/// then frames per decoded block.
fn extension(
    tag: u16,
    channels: u16,
    bits: u16,
    block: u16,
    frames: u16,
) -> Vec<u8> {
    let mut format = prefix(tag, bits, channels);
    format[12..14].copy_from_slice(&block.to_le_bytes());
    let mut extra = frames.to_le_bytes().to_vec();
    if tag == adpcm::MICROSOFT {
        // Microsoft ADPCM predictor coefficients specified by the WAVE format.
        extra.extend_from_slice(&(COEFFICIENTS.len() as u16).to_le_bytes());
        for (a, b) in COEFFICIENTS {
            extra.extend_from_slice(&a.to_le_bytes());
            extra.extend_from_slice(&b.to_le_bytes());
        }
    }
    format.extend_from_slice(&(extra.len() as u16).to_le_bytes());
    format.extend_from_slice(&extra);
    return format;
}

/// Microsoft ADPCM standard coefficients with a shared denominator of 256.
const COEFFICIENTS: [(i16, i16); 7] = [
    (256, 0),
    (512, -256),
    (0, 0),
    (192, 64),
    (240, 0),
    (460, -208),
    (392, -232),
];

/// A residual of either sign with magnitude one leaves the minimum delta at 16.
/// Check every same and mixed predictor pair using the unoptimized recurrence.
#[test]
fn stereo_predictors_match_independent_fixed_point_recurrences() {
    let format = extension(adpcm::MICROSOFT, 2, 4, 16, 4);
    for (left, &(a, b)) in COEFFICIENTS.iter().enumerate() {
        for (right, &(c, d)) in COEFFICIENTS.iter().enumerate() {
            let mut block = vec![left as u8, right as u8];
            let mut expected = vec![343_i16, -29, -951, 735];
            for value in [16, 16, expected[2], expected[3], expected[0], expected[1]] {
                block.extend_from_slice(&value.to_le_bytes());
            }
            for (index, delta) in [16, -16].into_iter().enumerate() {
                block.push(if delta > 0 { 0x1f } else { 0xf1 });
                for (channel, x, y, residual) in [(0, a, b, delta), (1, c, d, -delta)] {
                    let previous = index * 2 + channel;
                    let value = i32::from(x) * i32::from(expected[previous + 2])
                        + i32::from(y) * i32::from(expected[previous]);
                    expected.push((value / 256 + residual) as i16);
                }
            }
            assert_eq!(signed(&decode(&format, &block)), expected);
        }
    }
}

#[test]
fn genuine_three_bit_ima_interleaves_words_across_byte_boundaries() {
    // Left codes cycle 0 through 7, right 7 through 0. Each 32-code group
    // crosses two word boundaries. FFmpeg's adpcm_ima_wav decoder provides the control.
    let mut left = 0_u128;
    let mut right = 0_u128;
    for index in 0..32 {
        let code = (index % 8) as u128;
        left |= code << (3 * index);
        right |= (7 - code) << (3 * index);
    }
    for channels in [1, 2] {
        let mut payload = (-1000_i16).to_le_bytes().to_vec();
        payload.extend_from_slice(&[20, 0]);
        if channels == 2 {
            payload.extend_from_slice(&300_i16.to_le_bytes());
            payload.extend_from_slice(&[20, 0]);
        }
        for word in 0..3 {
            let offset = 4 * word;
            payload.extend_from_slice(&left.to_le_bytes()[offset..offset + 4]);
            if channels == 2 {
                payload.extend_from_slice(&right.to_le_bytes()[offset..offset + 4]);
            }
        }
        let format = extension(adpcm::IMA, channels, 3, payload.len() as u16, 33);
        let file = wave(&[(b"fmt ", &format), (b"data", &payload)]);
        let mut reader = WaveReader::open(Cursor::new(file)).expect("packed IMA");
        assert_eq!(reader.bits_per_sample(), 3);
        let samples = signed(&reader.read_frames(33).expect("three-bit codes"));
        let left_samples: Vec<_> = samples
            .iter()
            .step_by(usize::from(channels))
            .copied()
            .collect();
        assert_eq!(left_samples.len(), 33);
        assert_eq!(
            left_samples[..8],
            [-1000, -988, -955, -904, -826, -839, -876, -932]
        );
        assert_eq!(left_samples[32], -1098);
        if channels == 2 {
            let right_samples: Vec<_> = samples.iter().skip(1).step_by(2).copied().collect();
            assert_eq!(right_samples[..8], [300, 213, 138, 89, 74, 169, 251, 305]);
            assert_eq!(right_samples[32], 422);
        }
    }
}

#[test]
fn microsoft_initial_samples_residual_order_and_delta_match_ffmpeg() {
    // The first bytes and decoded values are from ffmpeg adpcm_ms, 32 kHz,
    // signed little-endian input starting with 6213, -2629, 1144, 3519.
    let mono = [
        0, 16, 0, 0xbb, 0xf5, 0x45, 0x18, 0x77, 0x87, 0x6b, 0x02, 0xf1,
    ];
    let format = extension(adpcm::MICROSOFT, 1, 4, mono.len() as u16, 12);
    assert_eq!(
        signed(&decode(&format, &mono)),
        [
            6213, -2629, -2517, -2251, -2979, -1068, 2856, -3684, -3684, 68, -1617, -104
        ]
    );
    let stereo = [
        0, 0, 16, 0, 16, 0, 0x78, 4, 0xbf, 0x0d, 0x45, 0x18, 0xbb, 0xf5, 0x81, 0x78, 0x88, 0xc8,
    ];
    let both = extension(adpcm::MICROSOFT, 2, 4, stereo.len() as u16, 6);
    assert_eq!(
        signed(&decode(&both, &stereo)),
        [
            6213, -2629, 1144, 3519, 1016, 3535, 1352, 3407, 432, 3023, -948, 1871
        ]
    );
}

#[test]
fn mono_ima_decodes_low_nibble_first_and_restarts_after_unreadable_block() {
    // Both nibbles of 0xF7 have maximum magnitude and opposite signs.
    let format = extension(adpcm::IMA, 1, 4, 5, 3);
    let bytes = [0, 0, 89, 0, 0, 0, 0, 0, 0, 0xf7];
    let file = wave(&[(b"fmt ", &format), (b"data", &bytes)]);
    let mut reader = WaveReader::open(Cursor::new(file)).expect("valid geometry");
    for _ in 0..2 {
        let error = reader.read_frames(1).expect_err("step index");
        assert_eq!(error.kind(), ErrorKind::InvalidData);
    }
    reader.seek_to_frame(3).expect("next independent block");
    assert_eq!(
        signed(&reader.read_frames(3).expect("mono codes")),
        [0, 13, -17]
    );
    let microsoft = extension(adpcm::MICROSOFT, 1, 4, 7, 2);
    let malformed = wave(&[(b"fmt ", &microsoft), (b"data", &[7; 7])]);
    let mut ms = WaveReader::open(Cursor::new(malformed)).expect("complete preamble");
    assert_eq!(
        ms.read_frames(1).expect_err("predictor").kind(),
        ErrorKind::InvalidData
    );
}

#[test]
fn clipped_predictors_restart_at_the_saturated_sample_and_channels_stay_independent() {
    // Left predictor zero repeats the previous sample. Right predictor one
    // extrapolates it. Both overshoot full scale with the first residual.
    let mut block = vec![0, 1];
    for (left, right) in [(16_i16, 16_i16), (32766, -32766), (32766, -32766)] {
        block.extend_from_slice(&left.to_le_bytes());
        block.extend_from_slice(&right.to_le_bytes());
    }
    block.extend_from_slice(&[0x78, 0xf1]);
    let format = extension(adpcm::MICROSOFT, 2, 4, block.len() as u16, 4);
    // Gains after codes 7 and -8 are 38 and 48 respectively.
    assert_eq!(
        signed(&decode(&format, &block)),
        [32766, -32766, 32766, -32766, 32767, -32768, 32729, -32722]
    );
    let mono = extension(adpcm::IMA, 1, 4, 5, 3);
    // At the maximum step index both signs should saturate in succession.
    assert_eq!(
        signed(&decode(&mono, &[0, 0, 88, 0, 0xf7])),
        [0, 32767, -28671]
    );
}

#[test]
fn inconsistent_block_geometry_and_unknown_codebooks_rewind_for_another_reader() {
    let mut count = extension(adpcm::MICROSOFT, 1, 4, 8, 4);
    count[20] = 6;
    let mut coefficient = extension(adpcm::MICROSOFT, 1, 4, 8, 4);
    coefficient[22] ^= 1;
    let mut too_short = extension(adpcm::IMA, 1, 4, 8, 9);
    too_short[16] = 4;
    for format in [
        count,
        coefficient,
        too_short,
        prefix(adpcm::IMA, 4, 2),
        extension(adpcm::IMA, 3, 4, 12, 1),
        extension(adpcm::IMA, 1, 4, 0, 1),
        extension(adpcm::IMA, 2, 4, 4, 1),
        extension(adpcm::IMA, 1, 8, 8, 5),
        extension(adpcm::IMA, 1, 3, 8, 0),
        extension(adpcm::IMA, 1, 3, 8, 10),
        extension(adpcm::MICROSOFT, 1, 4, 6, 2),
        extension(adpcm::MICROSOFT, 1, 4, 8, 3),
    ] {
        let file = wave(&[(b"fmt ", &format), (b"data", &[0; 24])]);
        let WaveProbe::Other(source) =
            WaveProbe::open(Cursor::new(file.as_slice()), true).expect("decline")
        else {
            panic!("invalid ADPCM claimed: {format:?}");
        };
        assert_eq!(source.position(), 0);
    }
}
