//! The held files of the desktop player,
//! over the committed fixtures.

/// Everything of the module under test.
use super::*;
/// The player and the parts a turn of it needs.
use crate::controller::Controller;
use crate::decode::AudioSpec;
/// The two openings compared.
use crate::decode::{
    Source,
    open,
    open_heard,
};
use crate::error::PlayerError;
use crate::peakcache::CacheHandle;
use monochromatic_file_read_ahead::Readiness;
use monochromatic_waiting_in_tests::wait_until;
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
/// Moments and spans of time,
/// for waiting with an end.
use std::time::{
    Duration,
    Instant,
};

/// A committed fixture.
fn fixture(name: &str) -> PathBuf {
    return crate::test_fixture::fixture(name);
}

/// A copy of a fixture that a test may replace or remove.
fn copy(
    name: &str,
    tag: &str,
) -> PathBuf {
    let folder = crate::test_scratch::scratch_root()
        .join(format!("mp-read-ahead-{}-{tag}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("scratch folder");
    let target = folder.join(name);
    std::fs::copy(fixture(name), &target).expect("copy the fixture");
    return target;
}

/// The names of the files in `folder`,
/// without the folders in it.
///
/// A run of the player that opens a folder makes its hidden cache folder there,
/// and the release's Windows job runs the player on `fixture` before the tests.
/// Copying that folder as if it were a song ends in "Access is denied" on Windows.
fn files_in(folder: &Path) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for found in std::fs::read_dir(folder).expect("fixtures") {
        let entry = found.expect("entry");
        // What:     `file_type()` asks what the entry is, and `?`-less `expect` ends the test when it cannot say.
        // Why:      Only a file can be copied and decoded; a folder is neither.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!entry.isFile()) continue;
        // ```
        if !entry.file_type().expect("kind of entry").is_file() {
            continue;
        }
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    return names;
}

/// A folder the player left among the songs is not taken for one.
#[test]
fn the_cache_folder_a_run_left_among_the_fixtures_is_no_fixture() {
    let folder = crate::test_scratch::scratch_root()
        .join(format!("mp-read-ahead-{}-listed", std::process::id()));
    std::fs::create_dir_all(folder.join(crate::music_folder_cache::CACHE_FOLDER_NAME))
        .expect("cache folder");
    std::fs::write(folder.join("song.wav"), b"x").expect("song");
    assert_eq!(files_in(&folder), ["song.wav"]);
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
    for name in files_in(&crate::test_fixture::fixture_folder()) {
        // A copy, so that no other test's held file is joined.
        let own = copy(&name, "same");
        let from_file = open(&own);
        let mut player = ReadAhead::default();
        let held = player.play(&own);
        let from_memory = open_heard(&own, held);
        let (mut file, mut memory) = match (from_file, from_memory) {
            (Ok(file), Ok(memory)) => (file, memory),
            (Err(file), Err(memory)) => {
                assert_eq!(
                    file.to_string(),
                    memory.to_string(),
                    "{name}: the same refusal"
                );
                continue;
            }
            (file, memory) => panic!(
                "{name}: {:?} from the file, {:?} from memory",
                file.is_ok(),
                memory.is_ok()
            ),
        };
        let expected = drain(&mut file);
        assert!(
            expected == drain(&mut memory),
            "{name}: from the start differs, the file ended with {:?}",
            expected.1
        );
        for secs in [0.5, 0.1, 1.5, 0.0] {
            let sought = file.seek(secs).is_ok();
            assert_eq!(sought, memory.seek(secs).is_ok(), "{name}: seek to {secs}");
            if sought {
                assert!(
                    drain(&mut file) == drain(&mut memory),
                    "{name}: after a seek to {secs}"
                );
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
    wait_until("the playing track is whole", || return playing.is_whole());
    player.fetch_next(&second);
    let [_, next] = player.held();
    let (path, file) = next.expect("the next track is held");
    assert_eq!(path, second);
    wait_until("the next track is whole", || return file.is_whole());
    std::fs::remove_file(&second).expect("take the file away");
    let held = player.play(&second);
    let mut source = open_heard(&second, held).expect("from memory alone");
    assert!(!drain(&mut source).0.is_empty());
    assert_eq!(
        source.readiness(),
        monochromatic_file_read_ahead::Readiness::Ready
    );
}

/// What:
///     A quit before the next track is fetched starts no read of that track.
/// Why:
///     the next song read ahead is another reading of the drive,
///     and none may start after the quit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const player = new ReadAhead();
/// const playing = player.play(first);
/// await playing.isWhole();
/// SweepGate.shared().close();
/// const counted = countedSoFar();
/// player.fetchNext(second);
/// await next.isSpent();
/// expect(countedSoFar()).toBe(counted);
/// ```
#[test]
fn a_quit_starts_no_next_song_read_ahead() {
    let control_playing = copy("tone.flac", "quit-read-ahead-control-playing");
    let control_next = copy("tone.wav", "quit-read-ahead-control-next");
    let mut control = ReadAhead::default();
    let playing_control = control.play(&control_playing);
    wait_until("the control playing track is whole", || {
        return playing_control.is_whole();
    });
    control.fetch_next(&control_next);
    let [_, next_control] = control.held();
    let (_path, control_file) = next_control.expect("the control holds its next track");
    wait_until("the control next track is whole", || {
        return control_file.is_whole();
    });
    let first = copy("tone.flac", "quit-read-ahead-playing");
    let second = copy("tone.mp3", "quit-read-ahead-next");
    let mut player = ReadAhead::default();
    let playing = player.play(&first);
    wait_until("the playing track is whole", || return playing.is_whole());
    // What: close the shared gate, the quit sign every drive read checks.
    // Why: the next track's opener and pieces must see it before touching the drive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // SweepGate.shared().close();
    // ```
    crate::sweep_gate::SweepGate::shared().close();
    let counted_before: u64 = crate::files_on_the_drive::counted_so_far();
    player.fetch_next(&second);
    let [_, next] = player.held();
    let (path, file) = next.expect("the next track is listed as held");
    assert_eq!(path, second);
    wait_until("the next track is spent", || return file.is_spent());
    assert!(!file.is_whole(), "a byte was read after the quit");
    assert_eq!(
        crate::files_on_the_drive::counted_so_far(),
        counted_before,
        "a file was opened after the quit"
    );
}

#[test]
fn nothing_is_fetched_while_the_playing_file_is_not_whole() {
    let second = copy("tone.mp3", "not-whole");
    let mut player = ReadAhead::default();
    // A file that does not open is never whole.
    let playing = player.play(&second.with_extension("gone"));
    wait_until("the playing track is spent", || return playing.is_spent());
    player.fetch_next(&second);
    let [_, next] = player.held();
    assert!(next.is_none());
}

#[test]
fn a_replaced_file_is_read_anew() {
    let path = copy("tone.wav", "replaced");
    let mut player = ReadAhead::default();
    let before = player.play(&path);
    wait_until("the replaced old file is whole", || {
        return before.is_whole();
    });
    let mut bytes = std::fs::read(&path).expect("read");
    bytes.extend_from_slice(&[0, 0, 0, 0]);
    std::fs::write(&path, &bytes).expect("replace");
    assert!(join(&path).is_none(), "the old bytes are not joined");
    let after = player.play(&path);
    wait_until("the replaced new file is whole", || return after.is_whole());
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
        return AudioSpec {
            rate: 48_000,
            channels: 2,
            duration_secs: 1.0,
        };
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
    controller.audio.set_producer(Some(producer));
    controller.audio.set_spec(AudioSpec {
        rate: 48_000,
        channels: 2,
        duration_secs: 1.0,
    });
    controller.source = Some(Box::new(Saying {
        readiness,
        asked: Arc::clone(&asked),
    }));
    controller.audio.set_playing(true);
    let _pumped = controller.pump_audio();
    return asked.load(Ordering::Relaxed);
}

#[test]
fn the_player_does_not_ask_for_sound_it_would_have_to_wait_for() {
    assert_eq!(asked_in_one_turn(Readiness::Ready, 0), 1);
    assert_eq!(
        asked_in_one_turn(Readiness::Waiting, 0),
        0,
        "bytes still coming"
    );
    assert_eq!(
        asked_in_one_turn(Readiness::Waiting, 8),
        0,
        "bytes still coming"
    );
    assert_eq!(
        asked_in_one_turn(Readiness::Failing, 8),
        0,
        "what is decoded plays first"
    );
    assert_eq!(
        asked_in_one_turn(Readiness::Failing, 0),
        1,
        "then the track ends as it does today"
    );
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
    wait_until("the next track is whole", || return file.is_whole());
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
    wait_until("the held file is whole", || return held.is_whole());
    let expected = crate::truepeak::resolve_current(&path).expect("estimate");
    // Without the file on the drive both measurements still answer: they use the held bytes.
    std::fs::remove_file(&path).expect("take the file away");
    assert_eq!(
        crate::truepeak::resolve_current(&path)
            .expect("estimate")
            .gain,
        expected.gain
    );
    assert!(crate::truepeak::resolve_full(&path).is_ok());
    player.clear();
    drop(held);
    assert!(join(&path).is_none(), "nobody holds it any more");
}

/// Repeat one:
/// the track that follows is the one that plays,
/// and the one that a press on Next reaches stays held beside it.
#[test]
fn a_track_on_repeat_is_held_once_and_stays_the_listed_one() {
    let path = copy("tone.flac", "repeat");
    let other = copy("tone.wav", "repeat");
    let mut player = ReadAhead::default();
    let playing = player.play(&path);
    wait_until("the playing track is whole", || return playing.is_whole());
    // The track that a press on Next reaches.
    player.fetch_next(&other);
    let staged = player.keep_next(&path);
    let [_, next] = player.held();
    assert_eq!(
        next.map(|(held_path, _)| return held_path),
        Some(other),
        "a repeat leaves it held"
    );
    let again = player.play(&path);
    let listed = join(&path).expect("the file that is heard is listed");
    // Letting one go lets all go when they are one.
    listed.let_go();
    assert!(
        playing.is_spent() && staged.is_spent() && again.is_spent(),
        "one held copy"
    );
}

/// The change from the end of a repeated track to its beginning:
/// the decoder of the next round reads the bytes that are already there.
#[test]
fn a_track_on_repeat_is_staged_over_the_held_bytes_and_is_ready_at_once() {
    let path = copy("tone.flac", "repeat-seam");
    let mut controller = Controller::new(Box::new(|_| {}), None, CacheHandle::open_degraded());
    controller.scan_root_into_queue(path.parent().expect("folder").to_path_buf());
    controller.handle_command(crate::command::Command::SetPlaybackMode(
        crate::command::PlaybackMode::Repeat,
    ));
    assert!(controller.load_current());
    let (_, playing) = controller.read_ahead.held()[0]
        .clone()
        .expect("the track is held");
    wait_until("the playing track is whole", || return playing.is_whole());
    let spec = controller.audio.spec().expect("a loaded track");
    let (producer, _consumer) =
        HeapRb::<f32>::new(spec.rate as usize * usize::from(spec.channels)).split();
    controller.audio.set_producer(Some(producer));
    assert!(
        controller.stage_next_track(),
        "the track follows itself in the same stream"
    );
    let staged = controller.source.as_ref().expect("the staged decoder");
    assert_eq!(
        staged.readiness(),
        Readiness::Ready,
        "nothing is waited for at the seam"
    );
    assert!(controller.read_ahead.held()[1].is_none(), "no second copy");
    playing.let_go();
    assert!(
        join(&path).is_none(),
        "the listed file is the one that plays"
    );
}

/// A drive that gives a WAV of silence,
/// holding back everything after its first pieces until the test lets it go.
struct HeldBack {
    /// The whole file.
    bytes: Vec<u8>,
    /// Set when the rest may arrive.
    released: Arc<std::sync::atomic::AtomicBool>,
}

/// Reading it.
impl monochromatic_file_read_ahead::Drive for HeldBack {
    /// Its size;
    /// the time does not matter.
    fn stamp(&mut self) -> std::io::Result<monochromatic_file_read_ahead::Stamp> {
        return Ok(monochromatic_file_read_ahead::Stamp {
            size: self.bytes.len() as u64,
            modified_nanos: 0,
        });
    }

    /// The first two pieces at once,
    /// the rest when released.
    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        let piece = monochromatic_file_read_ahead::PIECE_BYTES as u64;
        if offset >= 2 * piece {
            // A read that is never let go fails the test instead of hanging it.
            let end = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
            while !self.released.load(Ordering::Acquire) {
                if Instant::now() > end {
                    return Err(std::io::Error::other("the piece was never let go"));
                }
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        let from = (offset as usize).min(self.bytes.len());
        let count = into.len().min(self.bytes.len() - from);
        into[..count].copy_from_slice(&self.bytes[from..from + count]);
        return Ok(count);
    }
}

/// A 16-bit stereo WAV of silence holding `data` bytes of sound.
fn silent_wav(data: u32) -> Vec<u8> {
    let mut wav = Vec::new();
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    for field in [16_u32, 0x0002_0001, 44_100, 176_400, 0x0010_0004] {
        wav.extend_from_slice(&field.to_le_bytes());
    }
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data.to_le_bytes());
    wav.resize(wav.len() + data as usize, 0);
    return wav;
}

/// With two pieces held and the third slow,
/// the sound goes on well into the second piece:
/// it is not stopped as soon as the decoder reaches it.
#[test]
fn what_is_held_is_heard_while_the_next_piece_is_slow() {
    let piece = monochromatic_file_read_ahead::PIECE_BYTES;
    let released = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let drive = HeldBack {
        bytes: silent_wav(8 * piece as u32),
        released: released.clone(),
    };
    let held = monochromatic_file_read_ahead::HeldFile::start(
        Box::new(move || {
            return Ok(Box::new(drive) as Box<dyn monochromatic_file_read_ahead::Drive>);
        }),
        64 * piece,
        Box::new(|| return Box::new(())),
    );
    let mut source = open_heard(Path::new("slow.wav"), held.clone()).expect("open");
    wait_until("the held bytes reach two pieces", || {
        return held.held_bytes() == 2 * piece;
    });
    let mut heard_bytes = 0;
    while source.readiness() == Readiness::Ready {
        let chunk = source.next_chunk().expect("sound that is held");
        assert!(!chunk.is_empty(), "the file ended");
        // Two bytes of the file for each sample.
        heard_bytes += 2 * chunk.len();
    }
    released.store(true, Ordering::Release);
    assert!(
        heard_bytes >= piece + piece / 4,
        "only {heard_bytes} bytes of sound were given out of {} held",
        2 * piece,
    );
}

/// A drive that writes down where it was asked to read.
struct Recording {
    /// The whole file.
    bytes: Vec<u8>,
    /// Where each read began.
    asked: Arc<std::sync::Mutex<Vec<u64>>>,
}

/// Reading it.
impl monochromatic_file_read_ahead::Drive for Recording {
    /// Its size;
    /// the time does not matter.
    fn stamp(&mut self) -> std::io::Result<monochromatic_file_read_ahead::Stamp> {
        return Ok(monochromatic_file_read_ahead::Stamp {
            size: self.bytes.len() as u64,
            modified_nanos: 0,
        });
    }

    /// The bytes from there on,
    /// noted down.
    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        self.asked.lock().expect("asked").push(offset);
        let from = (offset as usize).min(self.bytes.len());
        let count = into.len().min(self.bytes.len() - from);
        into[..count].copy_from_slice(&self.bytes[from..from + count]);
        return Ok(count);
    }
}

/// Opening a song to hear it asks the drive for nothing near its end,
/// where only tags would be,
/// which the player never reads.
/// On a mount without a cache a look there costs two new requests before the first sound.
#[test]
fn opening_a_song_asks_the_drive_for_nothing_near_its_end() {
    let piece = monochromatic_file_read_ahead::PIECE_BYTES;
    for name in ["tone.wav", "tone.flac", "tone.mp3"] {
        // Padded far past what a start reads, so a look at the end is told apart from reading on.
        let mut bytes = std::fs::read(fixture(name)).expect("fixture");
        bytes.resize(16 * piece, 0);
        let asked = Arc::new(std::sync::Mutex::new(Vec::new()));
        let drive = Recording {
            bytes,
            asked: asked.clone(),
        };
        let held = monochromatic_file_read_ahead::HeldFile::start(
            Box::new(move || {
                return Ok(Box::new(drive) as Box<dyn monochromatic_file_read_ahead::Drive>);
            }),
            // The smallest room, so reading ahead stays near the start.
            0,
            Box::new(|| return Box::new(())),
        );
        let mut source = open_heard(Path::new(name), held).expect(name);
        assert!(
            !source.next_chunk().expect(name).is_empty(),
            "{name}: sound"
        );
        let far: Vec<u64> = asked
            .lock()
            .expect("asked")
            .iter()
            .copied()
            .filter(|at| return *at >= 8 * piece as u64)
            .collect();
        assert!(far.is_empty(), "{name}: read near the end at {far:?}");
    }
}

/// A sweep that comes to a song already held for playing measures it from memory:
/// it asks the drive for none of its bytes.
/// The file is taken away,
/// so any read of the drive would fail the measurement.
#[test]
fn a_sweep_that_comes_to_a_held_song_reads_it_from_memory() {
    let path = copy("tone.flac", "swept");
    let mut player = ReadAhead::default();
    let held = player.play(&path);
    wait_until("the held file is whole", || return held.is_whole());
    std::fs::remove_file(&path).expect("take the file away");
    let measured = crate::truepeak::resolve_full(&path).expect("measured from the held bytes");
    assert!(measured.measured_peak > 0.0);
}

/// A WAV of silence in ten channels of 64-bit numbers holding `data` bytes of sound.
/// Each frame spans eighty bytes,
/// so the last piece can end mid-frame.
fn wide_wav(data: u32) -> Vec<u8> {
    let mut wav = Vec::new();
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    // 16 bytes of format: floating point (3), 10 channels, 48000 frames a second, 80 bytes a frame, 64 bits.
    for field in [16_u32, 0x000A_0003, 48_000, 3_840_000, 0x0040_0050] {
        wav.extend_from_slice(&field.to_le_bytes());
    }
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data.to_le_bytes());
    wav.resize(wav.len() + data as usize, 0);
    return wav;
}

/// With a file whose decoder takes more than 64 KiB at once,
/// the player's thread still never waits in a read:
/// readiness says "waiting" before a chunk would need a piece that is not there.
#[test]
fn a_large_packet_is_not_asked_of_the_drive_on_the_players_thread() {
    let piece = monochromatic_file_read_ahead::PIECE_BYTES;
    let released = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let drive = HeldBack {
        bytes: wide_wav(16 * piece as u32),
        released: released.clone(),
    };
    let held = monochromatic_file_read_ahead::HeldFile::start(
        Box::new(move || {
            return Ok(Box::new(drive) as Box<dyn monochromatic_file_read_ahead::Drive>);
        }),
        64 * piece,
        Box::new(|| return Box::new(())),
    );
    let mut source = open_heard(Path::new("wide.wav"), held.clone()).expect("open");
    wait_until("the held bytes reach two pieces", || {
        return held.held_bytes() == 2 * piece;
    });
    while source.readiness() == Readiness::Ready {
        assert!(!source.next_chunk().expect("sound that is held").is_empty());
    }
    // The drive is still closed: the loop ended because readiness said wait, not because the drive answered.
    assert!(!released.load(Ordering::Acquire), "the drive stayed closed");
    assert_eq!(
        source.readiness(),
        Readiness::Waiting,
        "the player says it would wait for the next piece"
    );
    released.store(true, Ordering::Release);
}

/// A FLAC file states its largest packet in its header,
/// and the decoder over it answers that.
#[test]
fn a_flac_decoder_says_how_large_its_largest_packet_is() {
    let path = copy("tone.flac", "packet");
    let bytes = std::fs::read(&path).expect("read");
    // After `fLaC` and the block's own four bytes, bytes 7 to 9 of the stream info.
    let stated = u32::from_be_bytes([0, bytes[15], bytes[16], bytes[17]]);
    assert!(stated > 0, "the fixture states it");
    let mut player = ReadAhead::default();
    let source = open_heard(&path, player.play(&path)).expect("open");
    assert_eq!(source.largest_packet_bytes(), u64::from(stated));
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

/// While one track repeats,
/// a press on Next is the only way to another one:
/// that one is in memory,
/// and stays there from round to round.
#[test]
fn the_track_that_next_reaches_is_held_while_one_repeats() {
    let path = copy("tone.flac", "repeat-next");
    copy("tone.wav", "repeat-next");
    let mut controller = Controller::new(Box::new(|_| {}), None, CacheHandle::open_degraded());
    controller.scan_root_into_queue(path.parent().expect("folder").to_path_buf());
    controller.handle_command(crate::command::Command::SetPlaybackMode(
        crate::command::PlaybackMode::Repeat,
    ));
    assert!(controller.load_current());
    let (playing_path, playing) = controller.read_ahead.held()[0]
        .clone()
        .expect("the track is held");
    wait_until("the playing track is whole", || return playing.is_whole());
    controller.fetch_next_ahead();
    let (next_path, next) = controller.read_ahead.held()[1]
        .clone()
        .expect("the track that Next reaches is held");
    assert_ne!(next_path, playing_path);
    wait_until("the next track is whole", || return next.is_whole());
    let spec = controller.audio.spec().expect("a loaded track");
    let (producer, _consumer) =
        HeapRb::<f32>::new(spec.rate as usize * usize::from(spec.channels)).split();
    controller.audio.set_producer(Some(producer));
    assert!(
        controller.stage_next_track(),
        "the track follows itself in the same stream"
    );
    assert!(
        controller.read_ahead.holds_whole(&next_path),
        "the repeat leaves it held"
    );
}

/// A file shorter than two pieces is ready for staging once it is whole.
#[test]
fn a_file_shorter_than_two_pieces_is_ready_once_whole() {
    let path = copy("tone.wav", "small-ready");
    let mut player = ReadAhead::default();
    let held = player.play(&path);
    wait_until("the held file is whole", || return held.is_whole());
    assert_eq!(
        held.readiness(2 * monochromatic_file_read_ahead::PIECE_BYTES),
        Readiness::Ready
    );
}
