use super::*;
use crate::header::MpegVersion;

fn joint(
    ms: bool,
    is: bool,
) -> FrameHeader {
    return FrameHeader {
        version: MpegVersion::V1,
        crc_protected: false,
        bitrate_kbps: 128,
        sample_rate: 44100,
        padding: false,
        channel_mode: ChannelMode::JointStereo {
            ms_stereo: ms,
            intensity_stereo: is,
        },
        copyright: false,
        original: true,
        emphasis: 0,
    };
}

#[test]
fn ms_stereo_rotation() {
    let mut spec = GranuleSpectrum::default();
    spec.lines[0][0] = 1.0; // M
    spec.lines[1][0] = 1.0; // S
    process(
        &joint(true, false),
        &[GranuleSideInfo::default(), GranuleSideInfo::default()],
        &ScaleFactors::default(),
        &mut spec,
    );
    // L = (1+1)/√2 = √2, R = (1-1)/√2 = 0.
    assert!((spec.lines[0][0] - 2f32.sqrt()).abs() < 1e-6);
    assert!(spec.lines[1][0].abs() < 1e-6);
}

/// MPEG-1 intensity:
/// the bound is the highest band with a non-zero RIGHT line;
/// bands above it are panned from the left channel by the right channel's
/// scalefactor,
/// and bands at/below it get M/S when it is on.
#[test]
fn intensity_pans_above_the_bound_and_ms_below() {
    let mut spec = GranuleSpectrum::default();
    // Band 0 (lines 0..4 at 44.1 kHz): right non-zero -> the bound, M/S applies.
    spec.lines[0][0] = 1.0;
    spec.lines[1][0] = 1.0;
    // Band 5 (lines 20..24): right all zero, is_pos 6 -> all to the left.
    spec.lines[0][20] = 2.0;
    // Band 10 (lines 52..62): is_pos 0 -> all to the right (tan 0 = 0).
    spec.lines[0][52] = 3.0;
    // Band 12 (lines 80..90): is_pos 7 is illegal -> not intensity, left as is.
    spec.lines[0][80] = 4.0;
    let mut sf = ScaleFactors::default();
    sf.long[5] = 6;
    sf.long[10] = 0;
    sf.long[12] = 7;
    for b in [1, 2, 3, 4, 6, 7, 8, 9, 11, 13, 14, 15, 16, 17, 18, 19, 20] {
        sf.long[b] = 3;
    }
    process(
        &joint(true, true),
        &[GranuleSideInfo::default(), GranuleSideInfo::default()],
        &sf,
        &mut spec,
    );
    assert!(
        (spec.lines[0][0] - 2f32.sqrt()).abs() < 1e-6,
        "M/S below the bound"
    );
    assert!(spec.lines[1][0].abs() < 1e-6);
    assert_eq!(
        (spec.lines[0][20], spec.lines[1][20]),
        (2.0, 0.0),
        "is_pos 6: left only"
    );
    assert!(
        spec.lines[0][52].abs() < 1e-6 && (spec.lines[1][52] - 3.0).abs() < 1e-6,
        "is_pos 0: right only"
    );
    // Illegal position: M/S of (4, 0) since M/S is on.
    assert!((spec.lines[0][80] - 4.0 * INV_SQRT2).abs() < 1e-6);
    assert!((spec.lines[1][80] - 4.0 * INV_SQRT2).abs() < 1e-6);
}

#[test]
fn plain_stereo_is_untouched() {
    let mut spec = GranuleSpectrum::default();
    spec.lines[0][0] = 0.7;
    spec.lines[1][0] = 0.3;
    let mut h = joint(true, false);
    h.channel_mode = ChannelMode::Stereo;
    process(
        &h,
        &[GranuleSideInfo::default(), GranuleSideInfo::default()],
        &ScaleFactors::default(),
        &mut spec,
    );
    assert_eq!(spec.lines[0][0], 0.7);
    assert_eq!(spec.lines[1][0], 0.3);
}
