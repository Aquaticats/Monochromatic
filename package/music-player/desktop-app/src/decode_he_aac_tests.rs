//! HE-AAC opens through the same source as a user's Play,
//! Seek and peak analysis.

use std::path::Path;

use super::open;

/// A synthesized 44.1 kHz stereo tone,
/// 43 HE-AAC frames,
/// quiet at first then louder after 0.75 s.
/// Installed FFmpeg is optional.
/// The unavailable case must leave an ordinary,
/// reportable decoder error.
#[test]
fn he_aac_plays_seeks_and_measures_through_the_desktop_source() {
    let path = Path::new("fixture/tone.he-aac.m4a");
    let result = open(path);
    if super::he_aac::installed_ffmpeg().is_none() {
        assert!(matches!(
            result,
            Err(super::PlayerError::Decode(super::Error::Unsupported(_)))
        ));
        return;
    }
    let mut source = result.expect("FFmpeg can read the HE-AAC fixture");
    assert!(source.prefers_sequential_analysis());
    let spec = source.spec();
    assert_eq!((spec.rate, spec.channels), (44_100, 2));
    let frames = 43 * 2048;
    let channels = usize::from(spec.channels);
    let rate = f64::from(spec.rate);
    assert!((spec.duration_secs * rate - frames as f64).abs() < 1.0);
    let mut samples = Vec::new();
    loop {
        let chunk = source.next_chunk().expect("read the HE-AAC stream");
        if chunk.is_empty() {
            break;
        }
        assert_eq!(chunk.len() % channels, 0);
        assert!(chunk.iter().all(|sample| return sample.is_finite()));
        samples.extend(chunk);
    }
    assert_eq!(samples.len(), frames * channels);
    assert!(source.next_chunk().expect("second EOF").is_empty());
    let first_second = usize::try_from(spec.rate).expect("rate") * channels;
    let peak = |values: &[f32]| {
        return values
            .iter()
            .map(|sample| return sample.abs())
            .fold(0.0_f32, f32::max);
    };
    let loud = peak(&samples[first_second..]);
    let quiet = peak(&samples[..first_second / 2]);
    assert!(quiet > 0.0 && loud > quiet);
    source.seek(1.0).expect("seek to the louder section");
    let mut remaining = Vec::new();
    loop {
        let chunk = source.next_chunk().expect("read the seeked stream");
        if chunk.is_empty() {
            break;
        }
        remaining.extend(chunk);
    }
    assert_eq!(remaining.len(), samples.len() - first_second);
    assert!(peak(&remaining) > quiet);
    source.seek(0.0).expect("seek back after EOF");
    assert!(!source.next_chunk().expect("read the beginning").is_empty());
    assert!(
        source.seek(f64::NAN).is_err(),
        "a bad seek cannot start a decoder"
    );
    source.seek(spec.duration_secs).expect("seek to the end");
    assert!(source.next_chunk().expect("end of track").is_empty());
    source
        .seek(-1.0)
        .expect("a negative position seeks to the start");
    assert!(!source.next_chunk().expect("reopened").is_empty());
    drop(source);
    let decision = crate::truepeak::resolve_full(path).expect("background peak measurement");
    assert!(decision.measured_peak.is_finite() && decision.measured_peak >= loud);
    let current = crate::truepeak::resolve_current(path).expect("now-playing peak measurement");
    assert!(current.measured_peak.is_finite() && current.measured_peak > 0.0);
}
