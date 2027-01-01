use super::*;
use crate::frame::ChannelMode;
use crate::header::MpegVersion;

fn hdr() -> FrameHeader {
    return FrameHeader {
        version: MpegVersion::V1,
        crc_protected: false,
        bitrate_kbps: 128,
        sample_rate: 44100,
        padding: false,
        channel_mode: ChannelMode::Mono,
        copyright: false,
        original: true,
        emphasis: 0,
    };
}

#[test]
fn long_block_power_law_and_sign() {
    // global_gain 210 → gain 0, scalefac 0, no preflag → scale = 2^0 = 1, so
    // xr = sign(is)·|is|^(4/3).
    let gi = GranuleSideInfo {
        global_gain: 210,
        ..Default::default()
    };
    let sf = ScaleFactors::default();
    let mut coeffs = [0i32; GRANULE_LINES];
    coeffs[0] = 3;
    coeffs[1] = -2;
    coeffs[2] = 1;
    let mut out = [0f32; GRANULE_LINES];
    apply(&hdr(), &gi, &sf, &coeffs, 3, &mut out);
    assert!((out[0] - 3f32.powf(4.0 / 3.0)).abs() < 1e-4);
    assert!((out[1] + 2f32.powf(4.0 / 3.0)).abs() < 1e-4);
    assert!((out[2] - 1.0).abs() < 1e-4);
}

#[test]
fn scalefactor_halves_the_step() {
    // scalefac 2 on band 0, scalefac_scale 0 (×0.5) → B = 0.5·2 = 1 → ÷2.
    let gi = GranuleSideInfo {
        global_gain: 210,
        ..Default::default()
    };
    let mut sf = ScaleFactors::default();
    sf.long[0] = 2;
    let mut coeffs = [0i32; GRANULE_LINES];
    coeffs[0] = 1;
    let mut out = [0f32; GRANULE_LINES];
    apply(&hdr(), &gi, &sf, &coeffs, 1, &mut out);
    assert!((out[0] - 0.5).abs() < 1e-4, "1^(4/3)·2^-1 = 0.5");
}

/// D11 gate:
/// the table scale is BIT-identical to the per-band `powf` it
/// replaced,
/// over every global gain,
/// subblock gain,
/// scalefactor byte,
/// pretab
/// and `scalefac_scale` (in range and through the fallback).
#[test]
#[cfg_attr(miri, ignore = "exhaustive: millions of powf calls")]
fn band_scale_matches_powf_exactly() {
    use crate::dmath::Det;
    for global_gain in 0..=255i32 {
        for sub in 0..=7i32 {
            let gain = global_gain - 210 - 8 * sub;
            for sf in 0..=255i32 {
                for pre in 0..=3i32 {
                    for scalefac_scale in [false, true] {
                        let sf_mult = if scalefac_scale { 1.0f64 } else { 0.5 };
                        let exp =
                            0.25 * f64::from(gain) - sf_mult * (f64::from(sf) + f64::from(pre));
                        let want = 2f64.dpowf(exp);
                        let got = band_scale(gain, scalefac_scale, sf + pre);
                        assert_eq!(
                            got.to_bits(),
                            want.to_bits(),
                            "gain {gain} sf {sf} pre {pre}"
                        );
                    }
                }
            }
        }
    }
}
