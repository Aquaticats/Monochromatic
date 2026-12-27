//! Tests of the app's own volume on the samples that leave the controller:
//! full volume is bit for bit unchanged,
//! zero volume is only zeros while the place goes on,
//! the first sample after a start has the kept volume,
//! and a song's level,
//! the crossing to the next song and a measurement stay the same at every percentage.

// What:     `use super::*;`. Bring the parent controller methods and its types into scope.
// Why:      Tests call the controller's pump and read its audio state.
use super::*;

// What:     `use std::path::PathBuf;`. The owned scratch folder path.
// Why:      The helper returns the folder it made.
use std::path::PathBuf;

// What:     `use ringbuf::traits::{Consumer, Split};`. The ring's read end and split.
// Why:      The tests build the ring and take samples the way the output does.
use ringbuf::traits::{
    Consumer,
    Split,
};

// What:     `use crate::command::Command;`. The engine command that sets the volume.
// Why:      The tests send the same command the Settings slider sends.
use crate::command::Command;

// What:     `use crate::peakcache::CacheHandle;`. The cache handle `Controller::new` takes.
// Why:      Tests use a throwaway cache under the test scratch folder.
use crate::peakcache::CacheHandle;

// What:     `use crate::pump_sound_for_tests::pump_all;`. The loop that waits for a reading thread.
// Why:      The next song is read ahead on a thread of its own.
use crate::pump_sound_for_tests::pump_all;

// What:     `use truepeak_core::app_volume::gain_of_app_volume;`. The shared gain rule.
// Why:      Tests derive the expected sample from the named rule instead of typing its numbers.
use truepeak_core::app_volume::gain_of_app_volume;

// What:     `const RATE: u32 = 8_000;`. The test stream's rate.
// Why:      A small rate keeps the ring and the sample counts short.
const RATE: u32 = 8_000;

// What:     `const TRACK_SECONDS: u32 = 1;`. Length of the constant test track.
// Why:      One second is one ring of samples.
const TRACK_SECONDS: u32 = 1;

// What:     `fn temp_folder(tag: &str) -> PathBuf`. A fresh scratch folder for one test.
// Why:      Tests must never share cache or track files.
fn temp_folder(tag: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock is after the epoch")
        .as_nanos();
    let folder = crate::test_scratch::scratch_root().join(format!(
        "mp-app-volume-{}-{tag}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&folder).expect("the scratch folder is created");
    return folder;
}

// What:     `fn write_constant_wav(path: &Path, seconds: u32, amplitude: i16)`. A mono 16-bit WAV of one constant sample.
// Why:      A constant decoded sample makes the applied gain exact to read from one sample out of the ring.
fn write_constant_wav(
    path: &Path,
    seconds: u32,
    amplitude: i16,
) {
    let frames = RATE * seconds;
    let data_bytes = frames * 2;
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&RATE.to_le_bytes());
    bytes.extend_from_slice(&(RATE * 2).to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_bytes.to_le_bytes());
    for _ in 0..frames {
        bytes.extend_from_slice(&amplitude.to_le_bytes());
    }
    std::fs::write(path, bytes).expect("the test wav is writable");
}

// What:     `fn decoded_first_sample(path: &Path) -> f32`. The first sample the decoder gives.
// Why:      The reference level turns a played sample back into the gain applied to it.
fn decoded_first_sample(path: &Path) -> f32 {
    let mut source = crate::decode::open(path).expect("the test wav opens");
    let chunk = source.next_chunk().expect("the test wav decodes");
    assert!(!chunk.is_empty(), "the test wav holds audio");
    return chunk[0];
}

// What:     `fn consume(consumer: &mut ringbuf::HeapCons<f32>, samples: usize) -> Vec<f32>`. Pops up to `samples`.
// Why:      Only the consumer's read index says which frames were heard.
fn consume(
    consumer: &mut ringbuf::HeapCons<f32>,
    samples: usize,
) -> Vec<f32> {
    let mut taken: Vec<f32> = Vec::new();
    while taken.len() < samples {
        match consumer.try_pop() {
            Some(sample) => taken.push(sample),
            None => break,
        }
    }
    return taken;
}

// What:     `fn controller_with_track(dir: &Path, name: &str, gain: f32) -> (Controller, PathBuf)`.
// Why:      Each test starts one playing controller on a seeded constant track.
fn controller_with_track(
    dir: &Path,
    name: &str,
    gain: f32,
) -> (Controller, PathBuf) {
    let cache = CacheHandle::open_at(dir.join("peak-cache"));
    let path = dir.join(name);
    write_constant_wav(&path, TRACK_SECONDS, 16_384);
    cache.seed_gain_for_test(&path, gain);
    let mut controller: Controller = Controller::new(Box::new(|_| {}), None, cache);
    controller.queue.set_tracks(vec![path.clone()]);
    controller.queue.play_index(0);
    assert!(controller.load_current());
    return (controller, path);
}

#[test]
fn full_volume_leaves_every_sample_bit_for_bit_as_without_the_slider() {
    let dir = temp_folder("full-bit-exact");
    let (mut controller, path) = controller_with_track(&dir, "track.wav", 0.5);
    assert_eq!(controller.audio.app_volume_percent(), 100);
    controller.set_playing(true);
    let (producer, mut consumer) = ringbuf::HeapRb::<f32>::new(RATE as usize).split();
    controller.audio.set_producer(Some(producer));
    assert!(controller.pump_audio());
    let mut reference = crate::decode::open(&path).expect("the reference wav opens");
    let decoded = reference.next_chunk().expect("the reference wav decodes");
    let played = consume(&mut consumer, decoded.len());
    assert_eq!(played.len(), decoded.len(), "one whole chunk left the pump");
    for (index, sample) in played.iter().enumerate() {
        let expected = monochromatic_sound_engine::process_sample(decoded[index], 0.5);
        assert_eq!(
            sample.to_bits(),
            expected.to_bits(),
            "sample {index} at 100% was {sample}, without the slider it is {expected}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn zero_volume_leaves_only_zeros_while_the_place_goes_on() {
    let dir = temp_folder("zero-silence");
    let (mut controller, _path) = controller_with_track(&dir, "track.wav", 0.5);
    controller.handle_command(Command::SetAppVolume(0));
    assert_eq!(controller.audio.app_volume_percent(), 0);
    controller.set_playing(true);
    let (producer, mut consumer) = ringbuf::HeapRb::<f32>::new(RATE as usize).split();
    controller.audio.set_producer(Some(producer));
    pump_all(&mut controller);
    let before = controller.audible_secs();
    let taken = consume(&mut consumer, (RATE / 2) as usize);
    assert!(!taken.is_empty(), "the pump buffered half a second or more");
    for (index, sample) in taken.iter().enumerate() {
        assert_eq!(
            sample.to_bits(),
            0.0_f32.to_bits(),
            "sample {index} at 0% was {sample}, not positive zero"
        );
    }
    let after = controller.audible_secs();
    assert!(
        after > before,
        "the place goes on while silent: {before} to {after}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_first_sample_after_a_start_has_the_kept_volume() {
    let dir = temp_folder("kept-first-sample");
    crate::session::disposable_session_path();
    crate::session::Session {
        app_volume_percent: 40,
        ..crate::session::Session::default()
    }
    .save()
    .expect("the kept app volume is saved");
    let (mut controller, path) = controller_with_track(&dir, "track.wav", 0.5);
    assert_eq!(
        controller.audio.app_volume_percent(),
        40,
        "the controller loaded the kept volume before the first sound"
    );
    controller.set_playing(true);
    let (producer, mut consumer) = ringbuf::HeapRb::<f32>::new(RATE as usize).split();
    controller.audio.set_producer(Some(producer));
    assert!(controller.pump_audio());
    let first = consumer.try_pop().expect("the ring holds the first sample");
    let reference = decoded_first_sample(&path);
    let leveled = reference * 0.5_f32;
    let clamped = (leveled * 1.0_f32).clamp(-1.0, 1.0);
    let expected = clamped * gain_of_app_volume(40);
    assert!(
        (first - expected).abs() < 1e-6,
        "first sample at 40% was {first}, expected {expected}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_song_level_the_crossing_and_a_measurement_stay_the_same_at_every_percentage() {
    let measurements = [0_u8, 1, 23, 40, 100];
    let mut baseline: Option<(u32, u32, u32, u32, u64)> = None;
    for percent in measurements {
        let dir = temp_folder(&format!("same-{percent}"));
        let cache = CacheHandle::open_at(dir.join("peak-cache"));
        let first = dir.join("first.wav");
        let second = dir.join("second.wav");
        write_constant_wav(&first, TRACK_SECONDS, 16_384);
        write_constant_wav(&second, TRACK_SECONDS, 8_192);
        cache.seed_gain_for_test(&first, 0.5);
        cache.seed_gain_for_test(&second, 0.5);
        let mut controller: Controller = Controller::new(Box::new(|_| {}), None, cache);
        controller
            .queue
            .set_tracks(vec![first.clone(), second.clone()]);
        controller.queue.play_index(0);
        assert!(controller.load_current());
        controller.handle_command(Command::SetAppVolume(percent));
        controller.set_playing(true);
        let (producer, mut consumer) = ringbuf::HeapRb::<f32>::new(RATE as usize).split();
        controller.audio.set_producer(Some(producer));
        let mut first_sample: Option<f32> = None;
        let mut rounds = 0;
        while !controller.audio.has_staged() {
            pump_all(&mut controller);
            if controller.audio.has_staged() {
                break;
            }
            let taken = consume(&mut consumer, 1_000);
            if first_sample.is_none() {
                first_sample = taken.first().copied();
            }
            rounds += 1;
            assert!(rounds < 200, "the next song should stage at {percent}%");
        }
        if first_sample.is_none() {
            first_sample = consumer.try_pop();
        }
        let first_sample = first_sample.expect("a sample left the first song");
        let reference = decoded_first_sample(&first);
        let expected = (reference * 0.5_f32).clamp(-1.0, 1.0) * gain_of_app_volume(percent);
        assert!(
            (first_sample - expected).abs() < 1e-5,
            "at {percent}% the sample was {first_sample}, expected {expected}"
        );
        let song_gain = controller.audio.target_gain();
        assert_eq!(
            song_gain.to_bits(),
            0.5_f32.to_bits(),
            "the song's level stays its own at {percent}%"
        );
        assert_eq!(
            controller.audio.current_gain().to_bits(),
            0.5_f32.to_bits(),
            "the running song level stays its own at {percent}%"
        );
        let crossing = controller
            .audio
            .take_staged_crossing()
            .expect("the staged song crosses the boundary");
        assert_eq!(
            crossing.spec.rate, RATE,
            "the crossing keeps the next song's rate at {percent}%"
        );
        assert_eq!(
            crossing.spec.channels, 1,
            "the crossing keeps the next song's channels at {percent}%"
        );
        let measured = crate::truepeak::resolve_full(&first).expect("the fixture tone measures");
        let values = (
            crossing.song as u32,
            crossing.spec.rate,
            measured.measured_peak.to_bits(),
            measured.gain.to_bits(),
            measured.duration_secs.to_bits(),
        );
        if let Some(baseline) = baseline {
            assert_eq!(
                values, baseline,
                "the crossing and the measurement changed at {percent}%"
            );
        } else {
            baseline = Some(values);
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
