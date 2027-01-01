//! The engine as Kotlin drives it:
//! its handle,
//! its worker thread and the stand-in output.
//! It shows that each call reaches the worker and that what is heard follows.

use std::os::fd::AsRawFd;
use std::sync::{
    Arc,
    Condvar,
    Mutex,
    atomic::{
        AtomicBool,
        AtomicUsize,
        Ordering,
    },
};
use std::time::{
    Duration,
    Instant,
};

use super::{
    Engine,
    NextLoad,
};
use crate::engine_worker::test_output::{
    FakeSpeaker,
    TRACK_RATE,
    wav_track,
};
use monochromatic_file_read_ahead::{
    Drive,
    PIECE_BYTES,
    Stamp,
};
use monochromatic_waiting_in_tests::wait_for;

// The pause between two looks.
const LOOK: Duration = Duration::from_millis(2);
// The first and the second part of the test track, told apart by their sign.
const FIRST: i16 = i16::MAX / 2 + 1;
const SECOND: i16 = -FIRST;

// The first sample of the next block that has sound, as a device asking over and over would hear it.
fn next_sound(
    speaker: &FakeSpeaker,
    wanted: impl Fn(f32) -> bool,
) -> f32 {
    return wait_for("the wanted sound", || {
        return speaker
            .pull(4)?
            .first()
            .copied()
            .filter(|sample| return *sample != 0.0 && wanted(*sample));
    });
}

/// A descriptor without random access must reach playback without calling
/// read_at.
/// An idle provider must release the worker for the next file or quit.
#[test]
fn provider_descriptors_play_and_do_not_hold_the_worker_on_replacement_or_quit() {
    use monochromatic_waiting_in_tests::returns_while_held;
    use std::io::{
        Read,
        Write,
    };
    use std::os::unix::net::UnixStream;

    let speaker = FakeSpeaker::default();
    let mut engine = Engine::spawn_with_output(speaker.clone()).expect("worker");
    let mut wav = wav_track(&vec![FIRST; TRACK_RATE as usize]);
    let mut bytes = Vec::new();
    wav.read_to_end(&mut bytes).expect("wave data");
    let (stream, mut sender) = UnixStream::pair().expect("provider");
    engine
        .load_with_token(0, stream.as_raw_fd(), true, 1.0)
        .expect("play pipe");
    drop(stream);
    sender.write_all(&bytes).expect("provider audio");
    drop(sender);
    assert_eq!(next_sound(&speaker, |_| return true), 0.5);
    assert!(!engine.playing_is_whole());

    let (idle, waiting) = UnixStream::pair().expect("idle provider");
    engine
        .load_with_token(0, idle.as_raw_fd(), true, 1.0)
        .expect("idle stream");
    let file = wav_track(&vec![SECOND; TRACK_RATE as usize]);
    returns_while_held(
        "the idle provider stalled the replacement",
        move || {
            drop(waiting);
        },
        || {
            engine
                .load_with_token(0, file.as_raw_fd(), true, 1.0)
                .expect("replace stream");
            assert_eq!(next_sound(&speaker, |sample| return sample < 0.0), -0.5);
        },
    );

    let (last, quiet) = UnixStream::pair().expect("last provider");
    engine
        .load_with_token(0, last.as_raw_fd(), true, 1.0)
        .expect("load before quit");
    returns_while_held(
        "the idle provider stalled shutdown",
        move || {
            drop(quiet);
        },
        || {
            drop(engine);
        },
    );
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

    engine
        .load_with_token(0, track.as_raw_fd(), true, 0.5)
        .expect("the load is queued");
    let at_start = next_sound(&speaker, |_| return true);
    assert_eq!(at_start, 0.25);
    assert!(engine.is_playing());
    assert!(engine.play_when_ready());
    assert_eq!(engine.duration_sec(), 2.0);
    assert!(engine.position_sec() > 0.0);

    engine.pause();
    let paused_at = engine.position_sec();
    wait_for("the stream to rest", || {
        return speaker.is_resting().then_some(());
    });
    assert_eq!(speaker.pull(4), None, "a paused stream takes no callback");
    assert_eq!(engine.position_sec(), paused_at);
    assert!(!engine.is_playing());
    assert!(!engine.play_when_ready());
    engine.play();
    assert_eq!(next_sound(&speaker, |_| return true), 0.25);

    engine.set_volume(0.5);
    // The volume glides down within a hundredth of a second and then stays exactly there.
    next_sound(&speaker, |sample| return sample == 0.125);
    engine.set_normalization_gain(0.25);
    // Only the positive first part of the track counts: the negative second part is below this too.
    next_sound(&speaker, |sample| return sample > 0.0 && sample < 0.125);

    // Sought while paused, so only the seek can move the position and no playing on reaches the second part.
    engine.pause();
    engine.seek_to(1.5);
    wait_for("the new position", || {
        return (engine.position_sec() == 1.5).then_some(());
    });
    engine.play();
    next_sound(&speaker, |sample| return sample < 0.0);

    wait_for("the end of the track", || {
        speaker.pull(second);
        return engine.is_ended().then_some(());
    });
    assert!(!engine.is_playing());

    assert_eq!(engine.failed_load(), 0);
    let nothing = std::fs::File::open("/dev/null").expect("an empty file");
    engine
        .load_with_token(0, nothing.as_raw_fd(), true, 1.0)
        .expect("the load is queued");
    wait_for("the failed load", || {
        return (engine.failed_load() == 2).then_some(());
    });
    assert!(!engine.is_playing());
}

#[test]
fn a_disconnected_output_is_opened_again_and_a_refused_one_at_the_next_play() {
    let speaker = FakeSpeaker::default();
    let mut engine = Engine::spawn_with_output(speaker.clone()).expect("the worker thread starts");
    let track = wav_track(&[FIRST; 64]);
    engine
        .load_with_token(0, track.as_raw_fd(), false, 1.0)
        .expect("the load is queued");
    wait_for("the first output", || {
        return (speaker.opened().len() == 1).then_some(());
    });
    speaker.disconnect();
    wait_for("the second output", || {
        return (speaker.opened().len() == 2).then_some(());
    });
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
    wait_for("the third output", || {
        return (speaker.opened().len() == 3).then_some(());
    });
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
    engine
        .load_with_token(0, first.as_raw_fd(), false, 1.0)
        .expect("the load is queued");
    wait_for("the worker inside the first opening", || {
        return speaker.is_opening().then_some(());
    });
    // The worker is busy, so it reaches the second load only after the pause.
    engine
        .load_with_token(0, second.as_raw_fd(), true, 1.0)
        .expect("the load is queued");
    engine.pause();
    speaker.release_openings();
    wait_for("both loads", || {
        return (speaker.opened().len() == 2 && !speaker.is_opening()).then_some(());
    });
    // The quit of the engine is behind the loads in the queue; a look at the open output is enough here.
    wait_for("an open resting output", || {
        return speaker.is_resting().then_some(());
    });
    assert_eq!(
        speaker.pull(4),
        None,
        "a paused load leaves the stream resting"
    );
    assert!(!engine.is_playing());
    assert!(!engine.play_when_ready());
}

#[test]
fn an_output_that_stays_away_is_told_and_a_play_tries_it_without_waiting() {
    let speaker = FakeSpeaker::default();
    let mut engine = Engine::spawn_with_output(speaker.clone()).expect("the worker thread starts");
    let track = wav_track(&[FIRST; 64]);
    engine
        .load_with_token(0, track.as_raw_fd(), true, 1.0)
        .expect("the load is queued");
    wait_for("the first output", || {
        return (speaker.opened().len() == 1).then_some(());
    });
    speaker.refuse_openings();
    speaker.disconnect();
    // The report comes some seconds after the loss, and by then the wait between attempts is at its longest.
    wait_for("the report", || {
        return (engine.output_failures() == 1).then_some(());
    });
    engine.pause();
    speaker.accept_openings();
    // Hold the opening so the attempt Play begins can be told from a later retry.
    speaker.hold_openings();
    let marker: f32 = 0.123_456;
    engine.play();
    engine.set_normalization_gain(marker);
    wait_for("the opening the play began", || {
        return speaker.is_opening().then_some(());
    });
    // The command queued behind Play has not been handled while the opening blocks.
    // A Play that began no attempt of its own would take the marker first and retry later.
    assert_ne!(
        engine.control.norm.norm_gain(),
        marker,
        "the play began no opening of its own"
    );
    assert_eq!(speaker.opened().len(), 1, "the output is still the old one");
    speaker.release_openings();
    wait_for("the second output", || {
        return (speaker.opened().len() == 2).then_some(());
    });
    wait_for("the gain queued after the play", || {
        return (engine.control.norm.norm_gain() == marker).then_some(());
    });
}

// A track that fits in memory lets its file go: a card may leave, and the track plays on to its end. Until then,
// and only for a folder its file lies under, the engine says it still needs the file.
#[test]
fn a_track_in_memory_whole_needs_its_folder_no_more_and_plays_to_its_end() {
    let speaker = FakeSpeaker::default();
    let mut engine = Engine::spawn_with_output(speaker.clone()).expect("the worker thread starts");
    let track = wav_track(&vec![FIRST; TRACK_RATE as usize * 2]);
    let path = std::fs::read_link(format!("/proc/self/fd/{}", track.as_raw_fd()))
        .expect("the track is open");
    let folder = path.parent().expect("a folder").to_path_buf();
    assert!(!engine.needs_files_under(&folder), "nothing is loaded");

    engine
        .load_with_token(0, track.as_raw_fd(), true, 0.5)
        .expect("the load is queued");
    drop(track);
    next_sound(&speaker, |_| return true);
    wait_for("the file to be let go of", || {
        return (!engine.needs_files_under(&folder)).then_some(());
    });
    wait_for("the file to be closed", || {
        let open = std::fs::read_dir("/proc/self/fd").expect("the open files are listed");
        let held = open.flatten().any(|entry| {
            return std::fs::read_link(entry.path())
                .is_ok_and(|target| return target.starts_with(&folder));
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
    engine
        .load_with_token(0, track.as_raw_fd(), false, 1.0)
        .expect("the load is queued");
    wait_for("the worker inside the opening", || {
        return speaker.is_opening().then_some(());
    });
    engine.seek_to(1.5);
    // Read while the opening is held, then let it go so a failing assertion ends without a blocked worker drop.
    let reported_while_held = engine.position_sec();
    speaker.release_openings();
    assert_eq!(reported_while_held, 1.5);
    wait_for("the load taken", || {
        return (engine.handled_load() == 1).then_some(());
    });
    engine.play();
    next_sound(&speaker, |sample| return sample < 0.0);
}

/// A drive over a real file that counts the reads asked of it.
struct Counting {
    /// The file the bytes come from.
    file: std::fs::File,
    /// How many reads were asked for.
    reads: Arc<AtomicUsize>,
}

/// Reading the real file and counting.
impl Drive for Counting {
    /// Its size and time.
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        return self.file.stamp();
    }

    /// Some bytes and one more read counted.
    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        return self.file.read_at(offset, into);
    }
}

/// A drive that never answers a read until the test lets it go.
struct Hanging {
    /// Whether a read is waiting now.
    entered: Arc<AtomicBool>,
    /// Set when a read may come back.
    released: Arc<(Mutex<bool>, Condvar)>,
}

/// Waiting until the test lets it answer.
impl Drive for Hanging {
    /// A size far larger than any test track.
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        return Ok(Stamp {
            size: u64::from(u32::MAX),
            modified_nanos: 0,
        });
    }

    /// Waits for the test's word,
    /// then gives silence.
    fn read_at(
        &mut self,
        _offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        self.entered.store(true, Ordering::SeqCst);
        let (lock, signalled) = &*self.released;
        let mut open = lock.lock().expect("gate");
        let end = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
        while !*open && Instant::now() < end {
            let wait = Duration::from_millis(10).min(end.saturating_duration_since(Instant::now()));
            open = signalled.wait_timeout(open, wait).expect("gate").0;
        }
        if !*open {
            return Err(std::io::Error::other("the hanging drive was never let go"));
        }
        into.fill(0);
        return Ok(into.len());
    }
}

// The next track, read ahead while the playing one is whole, begins with no read of its drive.
#[test]
fn the_next_track_asks_the_drive_for_nothing_when_it_begins() {
    let speaker = FakeSpeaker::default();
    let mut engine = Engine::spawn_with_output(speaker.clone()).expect("the worker thread starts");
    engine.set_room_for_tests(64 * PIECE_BYTES);
    let first = wav_track(&[FIRST; TRACK_RATE as usize]);
    engine
        .load_with_token(1, first.as_raw_fd(), true, 1.0)
        .expect("the load is queued");
    wait_for("the playing track whole", || {
        return engine.playing_is_whole().then_some(());
    });
    let next = wav_track(&vec![SECOND; TRACK_RATE as usize]);
    let next_length = next.metadata().expect("its length").len();
    let reads = Arc::new(AtomicUsize::new(0));
    assert!(engine.hold_next_drive(
        2,
        Box::new(Counting {
            file: next,
            reads: Arc::clone(&reads),
        }),
        Some(next_length),
    ));
    wait_for("the next track whole", || {
        return engine.next_is_whole(2).then_some(());
    });
    let before = reads.load(Ordering::SeqCst);
    assert!(before > 0, "the next track was read from its drive");
    assert_eq!(engine.load_next(2, true, 1.0), NextLoad::Loaded);
    next_sound(&speaker, |sample| return sample < 0.0);
    assert_eq!(
        reads.load(Ordering::SeqCst),
        before,
        "the next track asked its drive for nothing when it began",
    );
    let [playing, next_held] = engine.held();
    assert_eq!(
        playing.expect("the next track holds the playing place").0,
        2
    );
    assert!(next_held.is_none(), "no next track remains held");
}

// A drive that hangs at the next track does not hold up the playing one.
#[test]
fn a_drive_that_hangs_at_the_next_track_does_not_hold_up_the_playing_one() {
    let speaker = FakeSpeaker::default();
    let mut engine = Engine::spawn_with_output(speaker.clone()).expect("the worker thread starts");
    engine.set_room_for_tests(64 * PIECE_BYTES);
    let playing = wav_track(&vec![FIRST; TRACK_RATE as usize]);
    engine
        .load_with_token(1, playing.as_raw_fd(), true, 0.5)
        .expect("the load is queued");
    wait_for("the playing track whole", || {
        return engine.playing_is_whole().then_some(());
    });
    let entered = Arc::new(AtomicBool::new(false));
    let released: Arc<(Mutex<bool>, Condvar)> = Arc::new((Mutex::new(false), Condvar::new()));
    assert!(engine.hold_next_drive(
        2,
        Box::new(Hanging {
            entered: Arc::clone(&entered),
            released: Arc::clone(&released),
        }),
        Some(4 * PIECE_BYTES as u64),
    ));
    let start = Instant::now();
    while !entered.load(Ordering::SeqCst) {
        assert!(
            start.elapsed() < monochromatic_waiting_in_tests::A_HANG,
            "the next track was never read from its drive"
        );
        std::thread::sleep(LOOK);
    }
    assert_eq!(next_sound(&speaker, |_| return true), 0.25);
    assert!(engine.is_playing());
    wait_for("the playing position to move", || {
        let _ = speaker.pull(1024);
        return (engine.position_sec() > 0.0).then_some(());
    });
    assert!(
        !engine.next_is_whole(2),
        "the hanging next track is not whole"
    );
    let (lock, signalled) = &*released;
    *lock.lock().expect("gate") = true;
    signalled.notify_all();
}
