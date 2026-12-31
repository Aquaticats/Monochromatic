//! Exercise the real WAVE route through the player decoder.

/// A held reader temporarily hides seekability to keep Symphonia away from the footer.
/// A WAVE probe must still use it without consuming that first seekability check.
#[test]
fn held_wave_uses_the_shared_reader_and_reports_its_packet_bound() {
    let path = crate::test_fixture::fixture("tone.wav");
    let mut player = crate::read_ahead::ReadAhead::default();
    let held = player.play(&path);
    let mut source = crate::decode::open_heard(&path, held).expect("held PCM file");
    // FFmpeg's PCM packet size rounds one tenth of a second down to a power of two.
    let spec = source.spec();
    let frames = 1_usize << (spec.rate / 10).ilog2();
    let samples = frames * usize::from(spec.channels);
    assert_eq!(
        source.largest_packet_bytes(),
        (samples * size_of::<i16>()) as u64
    );
    assert_eq!(
        source.next_chunk().expect("first WAVE packet").len(),
        samples
    );
    source.seek(spec.duration_secs).expect("end of track");
    assert!(source.next_chunk().expect("clean EOF").is_empty());
}

/// Force the held source even when the small fixture has already arrived in memory.
/// A seek beyond the end must preserve the noise history used by the next seek.
#[test]
fn complete_and_held_mp4_match_after_seeking_past_the_end() {
    use crate::decode::{
        Source,
        open,
    };
    use std::io::Cursor;
    fn remaining(input: &mut dyn Source) -> Vec<f32> {
        let mut all = Vec::new();
        loop {
            let chunk = input.next_chunk().expect("decoded audio");
            if chunk.is_empty() {
                return all;
            }
            all.extend(chunk);
        }
    }
    for file in [
        "tone.aac.m4a",
        "tone-cover.m4a",
        "seek.aac.m4a",
        "seek.alac.m4a",
        "tone.alac.m4a",
        "tone-opus.mp4",
        "tone-short-2.5.mp4",
        "tone.he-aac.m4a",
        "ticks.he-aac-v2.m4a",
    ] {
        let path = crate::test_fixture::fixture(file);
        let data = std::fs::read(&path).expect("test song");
        let hidden = Box::new(Cursor::new(data));
        let mut previous = crate::decode::open_from::open_prepared(
            &path,
            hidden,
            monochromatic_audio_decode::playback::Access::Held,
            None,
        )
        .expect("held");
        let mut current = open(&path).expect("seekable MP4");
        let duration = current.spec().duration_secs;
        for position in [
            None,
            Some(duration + 1.0),
            Some(0.1),
            Some(0.0),
            Some(duration / 2.0),
        ] {
            if let Some(seconds) = position {
                current.seek(seconds).expect("shared seek");
                previous.seek(seconds).expect("held source seek");
            }
            let shared = remaining(current.as_mut());
            let reference = remaining(previous.as_mut());
            assert_eq!(shared.len(), reference.len(), "{file} at {position:?}");
            let different = shared
                .iter()
                .zip(&reference)
                .position(|(a, b)| return a != b);
            assert_eq!(
                different, None,
                "{file} at {position:?}: first different sample"
            );
        }
    }
}
