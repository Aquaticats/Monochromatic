//! Compare WAVE ADPCM startup,
//! continuous playback and the first samples at a seek.
//! Integer predictor results must match the previous player exactly.

/// Both WAVE ADPCM and MPEG audio use a one-tick-per-frame seek clock.
/// The shared checks cover full sample comparison and rotating old-player controls.
use crate::mp3_speed_tests::{
    time,
    verify,
};

/// Construct a Microsoft ADPCM file with a full second of alternating signed residuals.
/// Start each channel with a distinct delta and use each standard predictor in turn.
fn microsoft(channels: u16) -> Vec<u8> {
    // WAVE_FORMAT_ADPCM, four-bit codes, seven bytes of state per channel per block.
    const TAG: u16 = 2;
    const BITS: u16 = 4;
    const BLOCK: u16 = 1024;
    const RATE: u32 = 32_000;
    const CODEBOOK: [(i16, i16); 7] = [
        (256, 0),
        (512, -256),
        (0, 0),
        (192, 64),
        (240, 0),
        (460, -208),
        (392, -232),
    ];
    let frames = (BLOCK - 7 * channels) * 2 / channels + 2;
    let blocks = RATE.div_ceil(u32::from(frames));
    let mut data = Vec::new();
    for index in 0..blocks {
        let mut block = vec![index as u8 % CODEBOOK.len() as u8; usize::from(channels)];
        for channel in 1..=channels {
            block.extend_from_slice(&(16 * channel).to_le_bytes());
        }
        // Two previous samples per channel, in reverse chronological order.
        block.resize(usize::from(7 * channels), 0);
        let codes = [0x12, 0x43, 0xcd, 0xfe, 0x21, 0x32, 0xee, 0xef];
        let remaining = usize::from(BLOCK) - block.len();
        block.extend(codes.into_iter().cycle().take(remaining));
        data.extend(block);
    }
    let mut format = TAG.to_le_bytes().to_vec();
    format.extend_from_slice(&channels.to_le_bytes());
    format.extend_from_slice(&RATE.to_le_bytes());
    let bytes_per_second = RATE * u32::from(BLOCK) / u32::from(frames);
    format.extend_from_slice(&bytes_per_second.to_le_bytes());
    format.extend_from_slice(&BLOCK.to_le_bytes());
    format.extend_from_slice(&BITS.to_le_bytes());
    let coefficients = CODEBOOK.len() as u16;
    let extra = 4 + 4 * coefficients;
    format.extend_from_slice(&extra.to_le_bytes());
    format.extend_from_slice(&frames.to_le_bytes());
    format.extend_from_slice(&coefficients.to_le_bytes());
    for (a, b) in CODEBOOK {
        format.extend_from_slice(&a.to_le_bytes());
        format.extend_from_slice(&b.to_le_bytes());
    }
    let mut body = b"WAVEfmt ".to_vec();
    body.extend_from_slice(&(format.len() as u32).to_le_bytes());
    body.extend_from_slice(&format);
    body.extend_from_slice(b"data");
    body.extend_from_slice(&(data.len() as u32).to_le_bytes());
    body.extend_from_slice(&data);
    let mut file = b"RIFF".to_vec();
    file.extend_from_slice(&(body.len() as u32).to_le_bytes());
    file.extend(body);
    return file;
}

/// The sample check covers the stored fixture and both generated channel layouts.
#[test]
fn adpcm_matches_the_previous_samples() {
    verify(
        "invented-ima-adpcm-3bits.wav",
        include_bytes!("../../../music-player/desktop-app/fixture/invented-ima-adpcm-3bits.wav"),
    );
    verify("microsoft-mono.wav", &microsoft(1));
    verify("microsoft-stereo.wav", &microsoft(2));
}

/// The speed check covers the stored fixture and both generated channel layouts.
#[test]
fn adpcm_start_playback_and_seek_meet_the_previous_cost() {
    let mut failures = Vec::new();
    time(
        "invented-ima-adpcm-3bits.wav",
        include_bytes!("../../../music-player/desktop-app/fixture/invented-ima-adpcm-3bits.wav"),
        &mut failures,
    );
    time("microsoft-mono.wav", &microsoft(1), &mut failures);
    time("microsoft-stereo.wav", &microsoft(2), &mut failures);
    assert!(
        failures.is_empty(),
        "ADPCM speed checks failed {failures:?}"
    );
}
