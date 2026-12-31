//! The tests of one granule's trip from transform state to PCM.
//!
//! What:
//!     Three oracle tests compare the fast transform state against the straightforward per-channel functions:
//!     one alternates mono and stereo granules to check that the two synthesis rings stay aligned,
//!     one varies the height of a granule's silent top through every window shape and checks that skipping the silent tail
//!     leaves the PCM bit-identical,
//!     and one checks the watermark claim that the spectrum stays +0.0 above `touched_lines` for every stereo mode.
//!     Example:
//!     the first test's channel counts read 2,
//!     1,
//!     2,
//!     1,
//!     1,
//!     1,
//!     2,
//!     2,
//!     1,
//!     1,
//!     2,
//!     so it crosses from stereo to mono and back several times while its PCM must match the unoptimized path sample for
//!     sample.
//! Why:
//!     The transform state has three optimizations that are easy to break:
//!     ring alignment across channel-count changes,
//!     skipping silent subband tails,
//!     and reusing one spectrum buffer with a dirty watermark.
//!     Each test pins one of them to an independently computed answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The three test cases below compare fast state methods with the direct per-channel functions.
//! ```

    use crate::frame::{
        BlockType,
        GRANULE_LINES,
        GranuleSideInfo,
        GranuleSpectrum,
    };
    use crate::header::FrameHeader;
    use super::{
        TransformState,
        antialias,
        entropy_stage::touched_lines,
        imdct,
        scalefactors,
        stereo,
        synthesis,
    };

/// Streams that change channel count leave the two synthesis rings at different heads;
/// the PCM must be what rings rotated back to 0 after every granule give.
#[test]
fn channel_count_changes_keep_both_synthesis_rings_aligned() {
    let mut st = 0x1F12_3BB5u32;
    let mut state = TransformState::new();
    let (mut overlap, mut fifo) = ([[0f32; GRANULE_LINES]; 2], [[0f32; 1024]; 2]);
    let gi = [GranuleSideInfo::default(), GranuleSideInfo::default()];
    let counts = [2, 1, 2, 1, 1, 1, 2, 2, 1, 1, 2];
    let granules = if cfg!(miri) { 3 } else { counts.len() };
    for (g, channels) in counts.into_iter().take(granules).enumerate() {
        let mut spectrum = GranuleSpectrum::default();
        for x in spectrum.lines[..channels].as_flattened_mut() {
            st ^= st << 13;
            st ^= st >> 17;
            st ^= st << 5;
            *x = (st >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
        }
        let mut want = vec![0f32; GRANULE_LINES * channels];
        for ch in 0..channels {
            let mut lines = spectrum.lines[ch];
            antialias::reduce(&gi[ch], &mut lines);
            let time = imdct::hybrid(&gi[ch], &lines, &mut overlap[ch]);
            let pcm = synthesis::polyphase(&time, &mut fifo[ch]);
            for (n, x) in pcm.into_iter().enumerate() {
                want[n * channels + ch] = x;
            }
        }
        let mut got = Vec::new();
        state.granule_to_pcm::<false>(&gi, &mut spectrum, channels, &mut got);
        let bits = |v: &[f32]| return v.iter().map(|x| return x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&got), bits(&want), "granule {g}, {channels} channels");
    }
}

/// Granules whose spectra end at every height,
/// in every window and in one or two channels,
/// alike or not:
/// skipping their silent tops must not show in the PCM.
#[test]
fn silent_tops_of_any_height_give_the_same_samples() {
    let mut st = 0x2545_F491u32;
    let mut next = || {
        st ^= st << 13;
        st ^= st >> 17;
        st ^= st << 5;
        return st;
    };
    let mut state = TransformState::new();
    let (mut overlap, mut fifo) = ([[0f32; GRANULE_LINES]; 2], [[0f32; 1024]; 2]);
    for g in 0..if cfg!(miri) { 4 } else { 600 } {
        let window = |r: u32| {
            return GranuleSideInfo {
                window_switching: r & 4 != 0,
                block_type: match r & 3 {
                    _ if r & 4 == 0 => BlockType::Long,
                    0 => BlockType::Start,
                    1 => BlockType::Stop,
                    _ => BlockType::Short,
                },
                mixed_block: r & 0b1100 == 0b1100,
                ..Default::default()
            };
        };
        let mut gi = [window(next() >> 8), window(next() >> 8)];
        let channels = if next() >> 28 == 0 { 1 } else { 2 };
        let mut spectrum = GranuleSpectrum::default();
        for lines in &mut spectrum.lines[..channels] {
            let r = next() >> 8;
            let top = r as usize % if r & 1 == 0 { 600 } else { 60 };
            for x in lines.iter_mut().take(if r & 0b1110 == 0 { 0 } else { top }) {
                let sample = next();
                *x = if sample >> 30 == 0 {
                    -0.0
                } else {
                    (sample >> 8) as f32 / (1u32 << 24) as f32 - 0.5
                };
            }
        }
        if g / 16 % 3 == 1 {
            gi[1] = gi[0].clone();
            spectrum.lines[1] = spectrum.lines[0];
        }
        let mut want = vec![0f32; GRANULE_LINES * channels];
        for ch in 0..channels {
            let mut lines = spectrum.lines[ch];
            antialias::reduce(&gi[ch], &mut lines);
            let time = imdct::hybrid(&gi[ch], &lines, &mut overlap[ch]);
            let pcm = synthesis::polyphase(&time, &mut fifo[ch]);
            for (n, x) in pcm.into_iter().enumerate() {
                want[n * channels + ch] = x;
            }
        }
        let mut got = Vec::new();
        state.granule_to_pcm::<false>(&gi, &mut spectrum, channels, &mut got);
        let bits = |v: &[f32]| return v.iter().map(|x| return x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&got), bits(&want), "granule {g}, {channels} channels");
    }
}

/// The claim `touched_lines` rests on:
/// whatever a granule codes,
/// its spectrum is +0.0 (not -0.0) from the watermark up once the transform is done,
/// for every stereo mode.
#[test]
fn spectrum_is_zero_above_the_watermark() {
    use crate::frame::ChannelMode;
    let mut st = 0x3C6E_F372u32;
    for nz in (0..=GRANULE_LINES).step_by(if cfg!(miri) { 190 } else { 2 }) {
        for mode in 0..4u8 {
            let mut spectrum = GranuleSpectrum::default();
            for ch in 0..2 {
                for x in &mut spectrum.lines[ch][..nz >> (ch * (nz & 3))] {
                    st ^= st << 13;
                    st ^= st >> 17;
                    st ^= st << 5;
                    *x = (st >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
                }
            }
            let mut header = FrameHeader::parse([0xFF, 0xFB, 0x90, 0x40])
                .expect("fixture MPEG-1 Layer III header");
            header.channel_mode = ChannelMode::JointStereo {
                ms_stereo: mode & 1 != 0,
                intensity_stereo: mode & 2 != 0,
            };
            let gi = [GranuleSideInfo::default(), GranuleSideInfo::default()];
            let sf = scalefactors::ScaleFactors::default();
            stereo::process(&header, &gi, &sf, &mut spectrum);
            for lines in &mut spectrum.lines {
                antialias::reduce(&gi[0], lines);
                let clean = lines[touched_lines(nz)..]
                    .iter()
                    .all(|x| return x.to_bits() == 0);
                assert!(clean, "nz {nz}, mode {mode}");
            }
        }
    }
}
