//! A seek starts at exactly the place asked for,
//! and a file that gives no sound is an error.
//!
//! The ground truth is the file decoded from its start:
//! after a seek the source must give the same samples as that,
//! from the place on.

use super::*;

// The committed noise tracks: the file, and how far a sample may differ from the sequential decode.
// Lossless formats differ not at all;
// a lossy decoder that started in the middle differs a little for a moment.
const TRACKS: &[(&str, f32)] = &[
    ("seek.wav", 0.0),
    ("seek.flac", 0.0),
    ("seek.alac.m4a", 0.0),
    ("seek.mp3", 0.001),
    ("seek.aac.m4a", 0.001),
    ("seek.ogg", 0.001),
    ("seek.opus", 0.1),
    ("offset.opus", 0.1),
];

// Places in seconds: the start, inside the first packet, mid-file, near the end and past it.
const PLACES: &[f64] = &[0.0, 0.0003, 0.05, 0.3, 0.7312, 1.19, 5.0];

// Opens a committed track.
fn track(name: &str) -> Box<dyn Source> {
    let path = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../desktop-app/fixture"
    ))
    .join(name);
    return open(&path).expect("the committed track opens");
}

// Every sample from where the source stands to its end.
fn rest(source: &mut dyn Source) -> Vec<f32> {
    let mut samples = Vec::new();
    loop {
        let chunk = source.next_chunk().expect("the track decodes");
        if chunk.is_empty() {
            return samples;
        }
        samples.extend(chunk);
    }
}

// Every format, every place: the first sample heard is the one at the place.
#[test]
fn a_seek_starts_at_the_place_asked_for() {
    let mut wrong: Vec<String> = Vec::new();
    for &(name, tolerance) in TRACKS {
        let mut source = track(name);
        let spec = source.spec();
        let channels = usize::from(spec.channels);
        let whole = rest(source.as_mut());
        // Seeking backwards on the same source, after it reached its end.
        for &place in PLACES {
            if let Err(error) = source.seek(place) {
                wrong.push(format!("{name} at {place}: {error}"));
                continue;
            }
            let heard = rest(source.as_mut());
            let skipped =
                ((place * f64::from(spec.rate)).round() as usize).saturating_mul(channels);
            let expected = &whole[skipped.min(whole.len())..];
            if heard.len() != expected.len() {
                wrong.push(format!(
                    "{name} at {place}: {} samples instead of {}",
                    heard.len(),
                    expected.len()
                ));
                continue;
            }
            let worst = heard
                .iter()
                .zip(expected)
                .map(|(one, other)| return (one - other).abs())
                .fold(0.0_f32, f32::max);
            if worst > tolerance {
                wrong.push(format!("{name} at {place}: a sample differs by {worst}"));
            }
            // The control: one frame later is told apart, so this comparison can see a wrong place.
            // `offset.opus` is a tone, where neighbouring frames are alike, so it is left out.
            let later = &whole[(skipped + channels).min(whole.len())..];
            if name != "offset.opus"
                && !later.is_empty()
                && !heard
                    .iter()
                    .zip(later)
                    .any(|(one, other)| return (one - other).abs() > tolerance)
            {
                wrong.push(format!(
                    "{name} at {place}: one frame later is not told apart"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// A seek into the sound heard last, or just past it, gives the same as the sequential decode too.
#[test]
fn a_seek_near_the_sound_heard_last_starts_at_the_place() {
    for &(name, tolerance) in TRACKS {
        let mut source = track(name);
        let spec = source.spec();
        let channels = usize::from(spec.channels);
        let whole = rest(source.as_mut());
        let mut seeker = track(name);
        seeker.seek(0.3).expect("a seek to the middle");
        let heard = seeker.next_chunk().expect("a chunk").len() / channels;
        let from = (0.3 * f64::from(spec.rate)).round() as usize;
        // Inside the chunk just heard, then a little past what comes after it.
        for place in [from + heard / 2, from + heard + 40] {
            seeker
                .seek(place as f64 / f64::from(spec.rate))
                .expect("a seek nearby");
            let chunk = seeker.next_chunk().expect("a chunk after the seek");
            let expected = &whole[(place * channels).min(whole.len())..];
            assert!(
                chunk.len() <= expected.len(),
                "{name} at frame {place}: too much sound"
            );
            assert!(
                chunk
                    .iter()
                    .zip(expected)
                    .all(|(one, other)| return (one - other).abs() <= tolerance),
                "{name} at frame {place}"
            );
        }
    }
}

// One tick of a Matroska track in frames at `rate`, from its own time base.
fn frames_per_tick(
    name: &str,
    rate: u32,
) -> usize {
    let path = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../desktop-app/fixture"
    ))
    .join(name);
    let file = std::fs::File::open(&path).expect("the fixture opens for its time base");
    let stream = symphonia::core::io::MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = symphonia::core::formats::probe::Hint::new();
    if let Some(extension) = path.extension().and_then(std::ffi::OsStr::to_str) {
        hint.with_extension(extension);
    }
    let format = symphonia::default::get_probe()
        .probe(
            &hint,
            stream,
            symphonia::core::formats::FormatOptions::default(),
            symphonia::core::meta::MetadataOptions::default(),
        )
        .expect("the fixture probes for its time base");
    let track = format
        .first_track_known_codec(symphonia::core::formats::TrackType::Audio)
        .expect("the fixture has an audio track");
    let time_base = track.time_base.expect("Matroska has a time base");
    let frames =
        i64::from(rate) * i64::from(time_base.numer.get()) / i64::from(time_base.denom.get());
    return usize::try_from(frames.max(1)).expect("a tick covers frames");
}

// A song resumed before any sound was played seeks from the right second 0:
// Ogg Opus and an M4A with a lead-in are exact to the sample; WebM is known to its tick.
#[test]
fn a_song_resumed_before_a_sound_was_played_keeps_the_place() {
    for (name, tolerance, ticked) in [
        ("seek.opus", 0.1, false),
        ("seek.webm", 0.1, true),
        ("seek.aac.m4a", 0.001, false),
    ] {
        let mut whole_source = track(name);
        let spec = whole_source.spec();
        let channels = usize::from(spec.channels);
        let whole = rest(whole_source.as_mut());
        let mut source = track(name);
        source
            .seek(0.3)
            .expect("a seek to the middle right after opening");
        let _ = source.next_chunk().expect("a chunk after the middle seek");
        source.seek(1.0).expect("a seek to one second");
        let heard = rest(source.as_mut());
        let skipped = ((1.0 * f64::from(spec.rate)).round() as usize).saturating_mul(channels);
        let expected = &whole[skipped.min(whole.len())..];
        if ticked {
            let tick_samples = frames_per_tick(name, spec.rate) * channels;
            assert!(
                heard.len().abs_diff(expected.len()) <= tick_samples,
                "{name}: resumed length {} against {}, a tick is {tick_samples} samples",
                heard.len(),
                expected.len()
            );
            let overlap = heard.len().min(expected.len());
            let heard_tail = &heard[heard.len() - overlap..];
            let expected_tail = &expected[expected.len() - overlap..];
            let worst = heard_tail
                .iter()
                .zip(expected_tail)
                .map(|(one, other)| return (one - other).abs())
                .fold(0.0_f32, f32::max);
            assert!(
                worst <= tolerance,
                "{name}: a resumed sample at one second differs by {worst}"
            );
        } else {
            assert_eq!(heard.len(), expected.len(), "{name}: resumed length");
            let worst = heard
                .iter()
                .zip(expected)
                .map(|(one, other)| return (one - other).abs())
                .fold(0.0_f32, f32::max);
            assert!(
                worst <= tolerance,
                "{name}: a resumed sample at one second differs by {worst}"
            );
        }
    }
}

// A WAV file at 8000 Hz mono with the given 16-bit samples.
fn wav(samples: &[i16]) -> Vec<u8> {
    let data = u32::try_from(samples.len() * 2).expect("a short test file");
    let mut bytes = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    for field in [16_u32, 0x0001_0001, 8000, 16000, 0x0010_0002] {
        bytes.extend_from_slice(&field.to_le_bytes());
    }
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data.to_le_bytes());
    for sample in samples {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    return bytes;
}

// MP3 frames (MPEG-1 layer III, 128 kbit/s, 44100 Hz: 417 bytes each) whose insides are all ones,
// which no decoder can read.
fn unreadable_mp3_frames(count: usize) -> Vec<u8> {
    let mut bytes = Vec::new();
    for _ in 0..count {
        bytes.extend_from_slice(&[0xFF, 0xFB, 0x90, 0x64]);
        bytes.extend(std::iter::repeat_n(0xFF_u8, 413));
    }
    return bytes;
}

// Writes bytes to a file under the build folder and opens it.
fn opened(
    name: &str,
    bytes: &[u8],
) -> Result<Box<dyn Source>, PlayerError> {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/test-tracks");
    std::fs::create_dir_all(&folder).expect("a folder for test tracks");
    let path = folder.join(name);
    std::fs::write(&path, bytes).expect("the test track is written");
    return open(&path);
}

// A file with packets of which none can be decoded, and a file without any sound, cannot be played.
#[test]
fn a_file_that_gives_no_sound_is_an_error() {
    let unreadable = opened("unreadable.mp3", &unreadable_mp3_frames(8));
    assert!(unreadable.is_err(), "a file of unreadable frames opened");
    let empty = opened("no-samples.wav", &wav(&[]));
    assert!(empty.is_err(), "a file without samples opened");
}

// An Opus file of which every frame lies within the pre-skip gives no sound either.
#[test]
fn an_opus_file_without_sound_is_an_error() {
    let path = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../desktop-app/fixture"
    ))
    .join("nosound.opus");
    assert!(open(&path).is_err(), "an Opus file without sound opened");
}

// A seek before anything was read, and a seek back after the reader moved on, both start at their place.
#[test]
fn a_seek_does_not_hand_out_sound_of_another_place() {
    for &(name, tolerance) in TRACKS {
        let mut reference = track(name);
        let spec = reference.spec();
        let channels = usize::from(spec.channels);
        let whole = rest(reference.as_mut());
        let rate = f64::from(spec.rate);
        let mut source = track(name);
        // Seconds to seek to, and whether to read from there.
        // All the rest is compared, because a source that had not moved its reader would go on somewhere else.
        let mut reads = 0;
        for (place, read) in [(0.3, true), (0.6, false), (0.3, true)] {
            source.seek(place).expect("a seek");
            if !read {
                continue;
            }
            let heard = if place == 0.3 && reads > 0 {
                rest(source.as_mut())
            } else {
                source.next_chunk().expect("a chunk after the seek")
            };
            reads += 1;
            let from = (((place * rate).round() as usize) * channels).min(whole.len());
            let expected = &whole[from..];
            assert!(
                heard.len() <= expected.len()
                    && heard
                        .iter()
                        .zip(expected)
                        .all(|(one, other)| return (one - other).abs() <= tolerance),
                "{name} at {place}"
            );
        }
    }
}

// Silence is sound, and a file with some unreadable packets plays on.
#[test]
fn silence_and_a_partly_damaged_file_play() {
    let mut silent = opened("silence.wav", &wav(&[0; 800])).expect("silence is a track");
    assert_eq!(rest(silent.as_mut()).len(), 800);
    let fixture = std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../desktop-app/fixture"
    ))
    .join("seek.mp3");
    let mut bytes = std::fs::read(fixture).expect("the committed track");
    let middle = bytes.len() / 2;
    bytes[middle..middle + 600].fill(0xFF);
    let mut damaged = opened("partly-damaged.mp3", &bytes).expect("a partly damaged track opens");
    assert!(rest(damaged.as_mut()).len() > 10_000);
}

/// A Matroska track that reached its end seeks to its start again.
#[test]
fn matroska_tracks_seek_again_after_their_end() {
    for name in ["seek.mka", "seek.webm"] {
        let mut source = track(name);
        let _ = rest(source.as_mut());
        source
            .seek(0.0)
            .expect("a Matroska track seeks back after its end");
        assert!(
            !source.next_chunk().expect("the track decodes").is_empty(),
            "{name} plays again from its start"
        );
    }
}

/// A Matroska AAC seek that passes a later cue lands on the tone at the place.
#[test]
fn a_matroska_aac_seek_after_a_later_cue_lands_at_the_place() {
    let mut source = track("cues-aac.mka");
    let rate = f64::from(source.spec().rate);
    source.seek(3.004).expect("the tone file seeks");
    let target = (0.4 * rate) as usize;
    let mut samples: Vec<f32> = Vec::new();
    while samples.len() < target {
        let chunk = source.next_chunk().expect("the tone file decodes");
        if chunk.is_empty() {
            break;
        }
        samples.extend(chunk);
    }
    let crossings = samples
        .windows(2)
        .filter(|pair| return (pair[0] <= 0.0) != (pair[1] <= 0.0))
        .count();
    let hz = crossings as f64 * rate / samples.len() as f64 / 2.0;
    assert!(
        (1730.0..1790.0).contains(&hz),
        "the seek to 3.004 s landed at {hz:.1} Hz instead of 1760 Hz"
    );
}

/// Every container seeks again after its end.
#[test]
fn a_track_seeks_again_after_its_end() {
    for name in [
        "seek.flac",
        "seek.opus",
        "seek.mka",
        "seek.webm",
        "seek.aac.m4a",
        "seek.alac.m4a",
    ] {
        let mut source = track(name);
        let _ = rest(source.as_mut());
        source.seek(0.0).expect("the track seeks after its end");
        assert!(
            !source.next_chunk().expect("the track decodes").is_empty(),
            "{name} plays again from its start"
        );
    }
}

/// Each place in both halves of the 16 s two-tone Matroska AAC file sounds its tone.
#[test]
fn every_place_in_halves_aac_lands_on_its_tone() {
    let places = [
        (1.0, 440.0),
        (2.5, 440.0),
        (4.5, 440.0),
        (7.5, 440.0),
        (8.004, 1760.0),
        (8.5, 1760.0),
        (10.5, 1760.0),
        (12.5, 1760.0),
        (14.5, 1760.0),
    ];
    let mut bad: Vec<String> = Vec::new();
    let mut in_order = track("halves-aac.mka");
    let rate = f64::from(in_order.spec().rate);
    let mut whole: Vec<f32> = Vec::new();
    loop {
        let chunk = in_order
            .next_chunk()
            .expect("the tone file decodes in order");
        if chunk.is_empty() {
            break;
        }
        whole.extend(chunk);
    }
    for (place, expected) in places {
        let mut source = track("halves-aac.mka");
        source.seek(place).expect("the tone file seeks");
        let target = (0.4 * rate) as usize;
        let mut samples: Vec<f32> = Vec::new();
        while samples.len() < target {
            let chunk = source.next_chunk().expect("the tone file decodes");
            if chunk.is_empty() {
                break;
            }
            samples.extend(chunk);
        }
        let crossings = samples
            .windows(2)
            .filter(|pair| return (pair[0] <= 0.0) != (pair[1] <= 0.0))
            .count();
        let hz = crossings as f64 * rate / samples.len() as f64 / 2.0;
        let start = (place * rate) as usize;
        let in_order_window = &whole[start.min(whole.len())..(start + target).min(whole.len())];
        let in_order_crossings = in_order_window
            .windows(2)
            .filter(|pair| return (pair[0] <= 0.0) != (pair[1] <= 0.0))
            .count();
        let in_order_hz = if in_order_window.is_empty() {
            0.0
        } else {
            in_order_crossings as f64 * rate / in_order_window.len() as f64 / 2.0
        };
        if (hz - expected).abs() > 30.0 {
            bad.push(format!(
                "at {place} s: {hz:.1} Hz instead of {expected:.0} Hz (in order: {in_order_hz:.1} Hz)"
            ));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("; "));
}
