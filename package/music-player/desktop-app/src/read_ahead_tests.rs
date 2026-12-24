//! The held files of the desktop player,
//! over the committed fixtures.

/// Everything of the module under test.
use super::*;
/// The player and the parts a turn of it needs.
use crate::controller::Controller;
use crate::decode::AudioSpec;
use crate::error::PlayerError;
use crate::peakcache::CacheHandle;
use ringbuf::HeapRb;
use ringbuf::traits::{
    Producer,
    Split,
};
use std::sync::Arc;
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use monochromatic_file_read_ahead::Readiness;
/// The two openings compared.
use crate::decode::{
    Source,
    open,
    open_heard,
};
/// Moments and spans of time,
/// for waiting with an end.
use std::time::{
    Duration,
    Instant,
};

/// Waits until `done` answers true;
/// a test that would hang fails instead.
fn until(done: &mut dyn FnMut() -> bool) {
    let end = Instant::now() + Duration::from_secs(20);
    while !done() {
        assert!(Instant::now() < end, "waited too long");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// A committed fixture.
fn fixture(name: &str) -> PathBuf {
    return Path::new("fixture").join(name);
}

/// A copy of a fixture that a test may replace or remove.
fn copy(
    name: &str,
    tag: &str,
) -> PathBuf {
    let folder = crate::test_scratch::scratch_root().join(format!("mp-read-ahead-{}-{tag}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("scratch folder");
    let target = folder.join(name);
    std::fs::copy(fixture(name), &target).expect("copy the fixture");
    return target;
}

/// All sound of a source from where it stands,
/// and how it ended:
/// a file and its held copy must end alike,
/// also when they end with an error.
fn drain(source: &mut Box<dyn Source>) -> (Vec<f32>, Option<String>) {
    let mut all = Vec::new();
    loop {
        match source.next_chunk() {
            Ok(chunk) if chunk.is_empty() => return (all, None),
            Ok(chunk) => all.extend(chunk),
            Err(error) => return (all, Some(error.to_string())),
        }
    }
}

#[test]
fn every_fixture_sounds_the_same_from_memory_as_from_the_file() {
    let mut compared = 0;
    for entry in std::fs::read_dir("fixture").expect("fixtures") {
        let path = entry.expect("entry").path();
        // A copy, so that no other test's held file is joined.
        let name = path.file_name().expect("name").to_string_lossy().into_owned();
        let own = copy(&name, "same");
        let from_file = open(&own);
        let mut player = ReadAhead::default();
        let held = player.play(&own);
        let from_memory = open_heard(&own, held);
        let (mut file, mut memory) = match (from_file, from_memory) {
            (Ok(file), Ok(memory)) => (file, memory),
            (Err(file), Err(memory)) => {
                assert_eq!(file.to_string(), memory.to_string(), "{name}: the same refusal");
                continue;
            }
            (file, memory) => panic!("{name}: {:?} from the file, {:?} from memory", file.is_ok(), memory.is_ok()),
        };
        let expected = drain(&mut file);
        assert!(expected == drain(&mut memory), "{name}: from the start differs, the file ended with {:?}", expected.1);
        for secs in [0.5, 0.1, 1.5, 0.0] {
            let sought = file.seek(secs).is_ok();
            assert_eq!(sought, memory.seek(secs).is_ok(), "{name}: seek to {secs}");
            if sought {
                assert!(drain(&mut file) == drain(&mut memory), "{name}: after a seek to {secs}");
            }
        }
        compared += 1;
    }
    assert!(compared > 10, "compared {compared} fixtures");
}

#[test]
fn the_next_track_is_whole_before_it_is_asked_for_and_needs_no_drive_then() {
    let first = copy("tone.flac", "next");
    let second = copy("tone.mp3", "next");
    let mut player = ReadAhead::default();
    let playing = player.play(&first);
    until(&mut || return playing.is_whole());
    player.fetch_next(&second);
    let [_, next] = player.held();
    let (path, file) = next.expect("the next track is held");
    assert_eq!(path, second);
    until(&mut || return file.is_whole());
    std::fs::remove_file(&second).expect("take the file away");
    let held = player.play(&second);
    let mut source = open_heard(&second, held).expect("from memory alone");
    assert!(!drain(&mut source).0.is_empty());
    assert_eq!(source.readiness(), monochromatic_file_read_ahead::Readiness::Ready);
}

#[test]
fn nothing_is_fetched_while_the_playing_file_is_not_whole() {
    let second = copy("tone.mp3", "not-whole");
    let mut player = ReadAhead::default();
    // A file that does not open is never whole.
    let playing = player.play(&second.with_extension("gone"));
    until(&mut || return playing.is_spent());
    player.fetch_next(&second);
    let [_, next] = player.held();
    assert!(next.is_none());
}

#[test]
fn a_replaced_file_is_read_anew() {
    let path = copy("tone.wav", "replaced");
    let mut player = ReadAhead::default();
    let before = player.play(&path);
    until(&mut || return before.is_whole());
    let mut bytes = std::fs::read(&path).expect("read");
    bytes.extend_from_slice(&[0, 0, 0, 0]);
    std::fs::write(&path, &bytes).expect("replace");
    assert!(join(&path).is_none(), "the old bytes are not joined");
    let after = player.play(&path);
    until(&mut || return after.is_whole());
    assert_eq!(after.held_bytes(), bytes.len());
}

/// A decoder that says how ready it is and counts how often sound is asked of it.
struct Saying {
    /// What it answers.
    readiness: Readiness,
    /// How often `next_chunk` was called.
    asked: Arc<AtomicUsize>,
}

impl Source for Saying {
    fn readiness(&self) -> Readiness {
        return self.readiness;
    }

    fn spec(&self) -> AudioSpec {
        return AudioSpec { rate: 48_000, channels: 2, duration_secs: 1.0 };
    }

    fn next_chunk(&mut self) -> Result<Vec<f32>, PlayerError> {
        self.asked.fetch_add(1, Ordering::Relaxed);
        return Ok(vec![0.0; 2]);
    }

    fn seek(
        &mut self,
        _secs: f64,
    ) -> Result<(), PlayerError> {
        return Ok(());
    }
}

/// How often one turn of the player asks a decoder of this readiness for sound,
/// with `queued` samples still waiting to be heard.
fn asked_in_one_turn(
    readiness: Readiness,
    queued: usize,
) -> usize {
    let asked = Arc::new(AtomicUsize::new(0));
    let mut controller = Controller::new(Box::new(|_| {}), None, CacheHandle::open_degraded());
    let (mut producer, _consumer) = HeapRb::<f32>::new(64).split();
    for _ in 0..queued {
        producer.try_push(0.0).expect("room in the ring");
    }
    controller.producer = Some(producer);
    controller.spec = Some(AudioSpec { rate: 48_000, channels: 2, duration_secs: 1.0 });
    controller.source = Some(Box::new(Saying { readiness, asked: Arc::clone(&asked) }));
    controller.playing = true;
    let _pumped = controller.pump_audio();
    return asked.load(Ordering::Relaxed);
}

#[test]
fn the_player_does_not_ask_for_sound_it_would_have_to_wait_for() {
    assert_eq!(asked_in_one_turn(Readiness::Ready, 0), 1);
    assert_eq!(asked_in_one_turn(Readiness::Waiting, 0), 0, "bytes still coming");
    assert_eq!(asked_in_one_turn(Readiness::Waiting, 8), 0, "bytes still coming");
    assert_eq!(asked_in_one_turn(Readiness::Failing, 8), 0, "what is decoded plays first");
    assert_eq!(asked_in_one_turn(Readiness::Failing, 0), 1, "then the track ends as it does today");
}

#[test]
fn the_player_holds_the_playing_track_and_fetches_the_next_and_lets_both_go() {
    let first = copy("tone.flac", "controller");
    let folder = first.parent().expect("folder").to_path_buf();
    let second = copy("tone.wav", "controller");
    let mut controller = Controller::new(Box::new(|_| {}), None, CacheHandle::open_degraded());
    controller.scan_root_into_queue(folder);
    assert!(controller.load_current());
    let [playing, _] = controller.read_ahead.held();
    let (path, file) = playing.expect("the playing track is held");
    assert_eq!(path, first);
    until(&mut || return file.is_whole());
    let _changed = controller.tick_playback();
    let [_, next] = controller.read_ahead.held();
    assert_eq!(next.expect("the next track is fetched").0, second);
    controller.unload_track();
    let [heard_after, next_after] = controller.read_ahead.held();
    assert!(heard_after.is_none() && next_after.is_none());
}

#[test]
fn a_measurement_finds_the_held_bytes() {
    let path = copy("seek.mp3", "measure");
    let mut player = ReadAhead::default();
    let held = player.play(&path);
    until(&mut || return held.is_whole());
    let expected = crate::truepeak::resolve_current(&path).expect("estimate");
    // Without the file on the drive both measurements still answer: they use the held bytes.
    std::fs::remove_file(&path).expect("take the file away");
    assert_eq!(crate::truepeak::resolve_current(&path).expect("estimate").gain, expected.gain);
    assert!(crate::truepeak::resolve_full(&path).is_ok());
    player.clear();
    drop(held);
    assert!(join(&path).is_none(), "nobody holds it any more");
}

/// Repeat one:
/// the track that follows is the one that plays.
#[test]
fn a_track_on_repeat_is_held_once_and_stays_the_listed_one() {
    let path = copy("tone.flac", "repeat");
    let other = copy("tone.wav", "repeat");
    let mut player = ReadAhead::default();
    let playing = player.play(&path);
    until(&mut || return playing.is_whole());
    // Fetched for the list before repeat was chosen.
    player.fetch_next(&other);
    let staged = player.keep_next(&path);
    let [_, next] = player.held();
    assert!(next.is_none(), "nothing else follows, and no second copy is kept");
    let again = player.play(&path);
    let listed = join(&path).expect("the file that is heard is listed");
    // Letting one go lets all go when they are one.
    listed.let_go();
    assert!(playing.is_spent() && staged.is_spent() && again.is_spent(), "one held copy");
}

/// The change from the end of a repeated track to its beginning:
/// the decoder of the next round reads the bytes that are already there.
#[test]
fn a_track_on_repeat_is_staged_over_the_held_bytes_and_is_ready_at_once() {
    let path = copy("tone.flac", "repeat-seam");
    let mut controller = Controller::new(Box::new(|_| {}), None, CacheHandle::open_degraded());
    controller.scan_root_into_queue(path.parent().expect("folder").to_path_buf());
    controller.handle_command(crate::command::Command::SetPlaybackMode(crate::command::PlaybackMode::Repeat));
    assert!(controller.load_current());
    let (_, playing) = controller.read_ahead.held()[0].clone().expect("the track is held");
    until(&mut || return playing.is_whole());
    let spec = controller.spec.expect("a loaded track");
    let (producer, _consumer) = HeapRb::<f32>::new(spec.rate as usize * usize::from(spec.channels)).split();
    controller.producer = Some(producer);
    assert!(controller.stage_next_track(), "the track follows itself in the same stream");
    let staged = controller.source.as_ref().expect("the staged decoder");
    assert_eq!(staged.readiness(), Readiness::Ready, "nothing is waited for at the seam");
    assert!(controller.read_ahead.held()[1].is_none(), "no second copy");
    playing.let_go();
    assert!(join(&path).is_none(), "the listed file is the one that plays");
}

/// An eject waits for the files that are counted open,
/// and nothing may be opened once it has begun:
/// the reading ahead goes through the same count and refusal as every other reader.
/// The next track's reading can start at any moment,
/// so a file it opened without them is open when the system is told that none is.
#[test]
fn the_reading_ahead_opens_nothing_while_its_drive_is_leaving() {
    let path: PathBuf = copy("seek.flac", "leaving");
    crate::sweep_gate::SweepGate::shared().set_drive_leaving(true);
    let held: HeldFile = start(&path, 1 << 20);
    let read: std::io::Result<usize> = std::io::Read::read(&mut held.reader(), &mut [0_u8; 16]);
    crate::sweep_gate::SweepGate::shared().set_drive_leaving(false);
    assert!(read.is_err(), "the file was opened and read: {read:?}");
}
