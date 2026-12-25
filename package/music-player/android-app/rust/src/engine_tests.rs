//! The engine as Kotlin drives it:
//! its handle,
//! its worker thread and the stand-in output.
//! It shows that each call reaches the worker and that what is heard follows.

use std::os::fd::AsRawFd;
use std::time::{
    Duration,
    Instant,
};

use super::Engine;
use crate::engine_worker::test_output::{
    FakeSpeaker,
    TRACK_RATE,
    wav_track,
};

// How long a step may take before the test gives up on it; the worker answers within milliseconds,
// and the deadline only keeps a broken engine from hanging the run.
const DEADLINE: Duration = Duration::from_secs(30);
// The pause between two looks.
const LOOK: Duration = Duration::from_millis(2);
// The first and the second part of the test track, told apart by their sign.
const FIRST: i16 = i16::MAX / 2 + 1;
const SECOND: i16 = -FIRST;

// Looks until the answer is there.
fn wait_for<T>(
    what: &str,
    mut look: impl FnMut() -> Option<T>,
) -> T {
    let start = Instant::now();
    loop {
        if let Some(found) = look() {
            return found;
        }
        assert!(start.elapsed() < DEADLINE, "never saw {what}");
        std::thread::sleep(LOOK);
    }
}

// The first sample of the next block that has sound, as a device asking over and over would hear it.
fn next_sound(
    speaker: &FakeSpeaker,
    wanted: impl Fn(f32) -> bool,
) -> f32 {
    return wait_for("the wanted sound", || {
        return speaker.pull(4)?.first().copied().filter(|sample| return *sample != 0.0 && wanted(*sample));
    });
}

// Load, pause, resume, volume, gain, seek, end and a failed load, each through the handle's own calls.
#[test]
fn a_track_is_played_paused_sought_and_ended_through_the_engine() {
    let speaker = FakeSpeaker::default();
    let mut engine = Engine::spawn_with_output(speaker.clone()).expect("the worker thread starts");
    let second = TRACK_RATE as usize;
    let mut samples = vec![FIRST; second];
    samples.extend(vec![SECOND; second]);
    let track = wav_track(&samples);

    engine.load(track.as_raw_fd(), true, 0.5).expect("the load is queued");
    let at_start = next_sound(&speaker, |_| return true);
    assert_eq!(at_start, 0.25);
    assert!(engine.is_playing());
    assert!(engine.play_when_ready());
    assert_eq!(engine.duration_sec(), 2.0);
    assert!(engine.position_sec() > 0.0);

    engine.pause();
    let paused_at = engine.position_sec();
    assert_eq!(speaker.pull(4), Some(vec![0.0; 4]));
    assert_eq!(engine.position_sec(), paused_at);
    assert!(!engine.is_playing());
    assert!(!engine.play_when_ready());
    engine.play();
    assert_eq!(next_sound(&speaker, |_| return true), 0.25);

    engine.set_volume(0.5);
    assert_eq!(next_sound(&speaker, |_| return true), 0.125);
    engine.set_normalization_gain(0.25);
    // Only the positive first part of the track counts: the negative second part is below this too.
    next_sound(&speaker, |sample| return sample > 0.0 && sample < 0.125);

    // Sought while paused, so only the seek can move the position and no playing on reaches the second part.
    engine.pause();
    engine.seek_to(1.5);
    wait_for("the new position", || return (engine.position_sec() == 1.5).then_some(()));
    engine.play();
    next_sound(&speaker, |sample| return sample < 0.0);

    wait_for("the end of the track", || {
        speaker.pull(second);
        return engine.is_ended().then_some(());
    });
    assert!(!engine.is_playing());

    assert_eq!(engine.failed_load(), 0);
    let nothing = std::fs::File::open("/dev/null").expect("an empty file");
    engine.load(nothing.as_raw_fd(), true, 1.0).expect("the load is queued");
    wait_for("the failed load", || return (engine.failed_load() == 2).then_some(()));
    assert!(!engine.is_playing());
}

#[test]
fn a_disconnected_output_is_opened_again_and_a_refused_one_at_the_next_play() {
    let speaker = FakeSpeaker::default();
    let mut engine = Engine::spawn_with_output(speaker.clone()).expect("the worker thread starts");
    let track = wav_track(&[FIRST; 64]);
    engine.load(track.as_raw_fd(), false, 1.0).expect("the load is queued");
    wait_for("the first output", || return (speaker.opened().len() == 1).then_some(()));
    speaker.disconnect();
    wait_for("the second output", || return (speaker.opened().len() == 2).then_some(()));
    speaker.refuse_openings();
    speaker.disconnect();
    wait_for("the refused opening", || {
        engine.play();
        let refused = !engine.is_playing();
        engine.pause();
        return refused.then_some(());
    });
    speaker.accept_openings();
    engine.play();
    wait_for("the third output", || return (speaker.opened().len() == 3).then_some(()));
    assert_eq!(next_sound(&speaker, |_| return true), 0.5);
    assert!(engine.is_playing());
    assert_eq!(engine.failed_load(), 0);
    assert_eq!(engine.output_failures(), 0);
}

#[test]
fn a_pause_given_while_a_load_is_still_waiting_is_not_overwritten_by_it() {
    let speaker = FakeSpeaker::default();
    let mut engine = Engine::spawn_with_output(speaker.clone()).expect("the worker thread starts");
    let first = wav_track(&[FIRST; 64]);
    let second = wav_track(&[SECOND; 64]);
    speaker.hold_openings();
    engine.load(first.as_raw_fd(), false, 1.0).expect("the load is queued");
    wait_for("the worker inside the first opening", || return speaker.is_opening().then_some(()));
    // The worker is busy, so it reaches the second load only after the pause.
    engine.load(second.as_raw_fd(), true, 1.0).expect("the load is queued");
    engine.pause();
    speaker.release_openings();
    wait_for("both loads", || return (speaker.opened().len() == 2 && !speaker.is_opening()).then_some(()));
    // The quit of the engine is behind the loads in the queue; a look at the block is enough here.
    let block = wait_for("an open output", || return speaker.pull(4));
    assert_eq!(block, vec![0.0; 4]);
    assert!(!engine.is_playing());
    assert!(!engine.play_when_ready());
}

#[test]
fn an_output_that_stays_away_is_told_and_a_play_tries_it_without_waiting() {
    let speaker = FakeSpeaker::default();
    let mut engine = Engine::spawn_with_output(speaker.clone()).expect("the worker thread starts");
    let track = wav_track(&[FIRST; 64]);
    engine.load(track.as_raw_fd(), true, 1.0).expect("the load is queued");
    wait_for("the first output", || return (speaker.opened().len() == 1).then_some(()));
    speaker.refuse_openings();
    speaker.disconnect();
    // The report comes some seconds after the loss, and by then the wait between attempts is at its longest.
    wait_for("the report", || return (engine.output_failures() == 1).then_some(()));
    engine.pause();
    speaker.accept_openings();
    let asked = Instant::now();
    engine.play();
    wait_for("the second output", || return (speaker.opened().len() == 2).then_some(()));
    // Well under the longest wait of 5 s, which the output would otherwise have sat out.
    assert!(asked.elapsed() < Duration::from_millis(2500), "waited {:?}", asked.elapsed());
}

// A track that fits in memory lets its file go: a card may leave, and the track plays on to its end. Until then,
// and only for a folder its file lies under, the engine says it still needs the file.
#[test]
fn a_track_in_memory_whole_needs_its_folder_no_more_and_plays_to_its_end() {
    let speaker = FakeSpeaker::default();
    let mut engine = Engine::spawn_with_output(speaker.clone()).expect("the worker thread starts");
    let track = wav_track(&vec![FIRST; TRACK_RATE as usize * 2]);
    let path = std::fs::read_link(format!("/proc/self/fd/{}", track.as_raw_fd())).expect("the track is open");
    let folder = path.parent().expect("a folder").to_path_buf();
    assert!(!engine.needs_files_under(&folder), "nothing is loaded");

    engine.load(track.as_raw_fd(), true, 0.5).expect("the load is queued");
    drop(track);
    next_sound(&speaker, |_| return true);
    wait_for("the file to be let go of", || {
        return (!engine.needs_files_under(&folder)).then_some(());
    });
    wait_for("the file to be closed", || {
        let open = std::fs::read_dir("/proc/self/fd").expect("the open files are listed");
        let held = open.flatten().any(|entry| {
            return std::fs::read_link(entry.path()).is_ok_and(|target| return target.starts_with(&folder));
        });
        return (!held).then_some(());
    });
    wait_for("the end of the track", || {
        let _ = speaker.pull(1024);
        return engine.is_ended().then_some(());
    });
}

// A restored track waits paused at its saved second: the worker reports the load taken before it applies the
// seek that follows it, and until the seek is applied the engine must still report the saved second.
#[test]
fn a_sought_second_is_reported_as_soon_as_it_is_asked_and_until_the_worker_applies_it() {
    let speaker = FakeSpeaker::default();
    let mut engine = Engine::spawn_with_output(speaker.clone()).expect("the worker thread starts");
    let second = TRACK_RATE as usize;
    let mut samples = vec![FIRST; second];
    samples.extend(vec![SECOND; second]);
    let track = wav_track(&samples);
    // The worker holds the output opening inside the load, so the load is not taken yet.
    speaker.hold_openings();
    engine.load(track.as_raw_fd(), false, 1.0).expect("the load is queued");
    wait_for("the worker inside the opening", || return speaker.is_opening().then_some(()));
    engine.seek_to(1.5);
    // Read while the opening is held, then let it go so a failing assertion ends without a blocked worker drop.
    let reported_while_held = engine.position_sec();
    speaker.release_openings();
    assert_eq!(reported_while_held, 1.5);
    wait_for("the load taken", || return (engine.handled_load() == 1).then_some(()));
    engine.play();
    next_sound(&speaker, |sample| return sample < 0.0);
}
