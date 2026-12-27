//! Tests that a song whose drive never answers holds back neither a newer wish nor the playing one.

use crate::command::{
    Command,
    Update,
};
use crate::controller::Controller;
use crate::engine::Engine;
use crate::hung_file_reads::HungFileRead;
use crate::peakcache::CacheHandle;
use crate::row_activation::RowActivation;
use crate::time_limits_for_tests::A_HANG;
use monochromatic_file_read_ahead::PIECE_BYTES;
use ringbuf::HeapRb;
use ringbuf::traits::{
    Consumer,
    Split,
};
use std::path::{
    Path,
    PathBuf,
};
use std::sync::mpsc;
use std::time::{
    Duration,
    Instant,
};

/// Waits for `done`,
/// giving up only after `A_HANG`,
/// and says what it waited for.
fn until(
    what: &str,
    mut done: impl FnMut() -> bool,
) {
    let end = Instant::now() + A_HANG;
    while !done() {
        assert!(Instant::now() < end, "waited too long for {what}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Copies a fixture into a fresh scratch folder.
fn copy_fixture(
    folder: &Path,
    name: &str,
    fixture: &str,
) -> PathBuf {
    let target = folder.join(name);
    let source = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixture")
        .join(fixture);
    std::fs::copy(source, &target).expect("copy fixture");
    return target;
}

/// The engine,
/// its updates and the two songs of one test.
struct Rig {
    /// The running engine.
    engine: Engine,
    /// Every update the engine sent.
    updates: mpsc::Receiver<Update>,
    /// The folder with the two songs.
    folder: PathBuf,
    /// The second song that answers.
    second: PathBuf,
    /// Names shown as playing.
    now_playing: Vec<String>,
    /// Whether a given-up song was reported broken.
    reported_broken: bool,
}

impl Rig {
    /// Start a player with a hung first song and a good second one.
    fn hung_first(tag: &str) -> (Rig, HungFileRead) {
        crate::session::disposable_session_path();
        let folder = crate::test_scratch::scratch_root()
            .join(format!("mp-never-answers-{}-{tag}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("scratch folder");
        let first = copy_fixture(&folder, "a-hung.flac", "tone.flac");
        let second = copy_fixture(&folder, "b-good.wav", "tone.wav");
        let hung = HungFileRead::hang(&first);
        let (updates_out, updates) = mpsc::channel();
        let engine = Engine::spawn_with_cache_and_audio(
            move |update| {
                let _ = updates_out.send(update);
            },
            CacheHandle::open_degraded(),
            |_worker| {
                return Err(crate::error::PlayerError::Audio(
                    "no device in this test".to_string(),
                ));
            },
        );
        engine.send(Command::OpenRoot {
            root: folder.clone(),
            select: Some(first.clone()),
            play: true,
        });
        return (
            Rig {
                engine,
                updates,
                folder,
                second,
                now_playing: Vec::new(),
                reported_broken: false,
            },
            hung,
        );
    }

    /// Take note of what an update says.
    fn observe(
        &mut self,
        update: &Update,
    ) {
        match update {
            Update::NowPlaying {
                name,
                ..
            } => self.now_playing.push(name.clone()),
            Update::Unplayable(_) | Update::TapUnplayable(_) => self.reported_broken = true,
            _ => {}
        }
    }

    /// Throw away every update seen so far.
    fn drain(&mut self) {
        while let Ok(update) = self.updates.try_recv() {
            self.observe(&update);
        }
    }

    /// Wait for an update that fits,
    /// taking note of every update before it,
    /// for at most `A_HANG`.
    fn wait_for(
        &mut self,
        mut fits: impl FnMut(&Update) -> bool,
    ) -> Update {
        let end = Instant::now() + A_HANG;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            let update = self
                .updates
                .recv_timeout(left)
                .expect("the player answered in time");
            self.observe(&update);
            if fits(&update) {
                return update;
            }
        }
    }
}

impl Drop for Rig {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.folder).ok();
    }
}

#[test]
fn a_second_song_asked_for_while_the_first_hangs_plays_soon() {
    let (mut rig, hung) = Rig::hung_first("second");
    until("the first read reaches the drive", || {
        return hung.arrivals() >= 1;
    });
    rig.drain();
    rig.engine.send(Command::PressRow {
        row: 1,
        path: rig.second.clone(),
        activation: RowActivation::SelectAndPlay,
    });
    let playing = rig.wait_for(|update| {
        return matches!(update, Update::NowPlaying { name, .. } if name.ends_with("b-good.wav"));
    });
    assert!(matches!(playing, Update::NowPlaying { .. }));
    let started = rig.wait_for(|update| return matches!(update, Update::Playing(true)));
    assert!(matches!(started, Update::Playing(true)));
    // The second song played while the first song's read still waited on the drive.
    assert!(
        hung.waiting() >= 1,
        "the first read was answered before the second song played"
    );
    assert!(
        !rig.reported_broken,
        "the given-up song was not reported broken"
    );
}

#[test]
fn pause_and_quit_are_answered_while_a_song_hangs() {
    let (mut rig, hung) = Rig::hung_first("pause");
    until("the first read reaches the drive", || {
        return hung.arrivals() >= 1;
    });
    rig.drain();
    rig.engine.send(Command::Pause);
    let paused = rig.wait_for(|update| return matches!(update, Update::Playing(false)));
    assert!(matches!(paused, Update::Playing(false)));
    assert!(
        hung.waiting() >= 1,
        "the first read was answered before Pause was"
    );
    assert!(
        !rig.reported_broken,
        "the waiting song was reported broken while Pause was answered"
    );

    rig.engine.quit();
    rig.drain();
    assert!(
        hung.waiting() >= 1,
        "the first read was answered before the quit returned"
    );
    assert!(
        !rig.reported_broken,
        "the waiting song was reported broken by the quit"
    );
}

#[test]
fn a_hung_song_that_arrives_late_is_ignored() {
    let (mut rig, hung) = Rig::hung_first("late");
    until("the first read reaches the drive", || {
        return hung.arrivals() >= 1;
    });
    rig.drain();
    rig.engine.send(Command::PressRow {
        row: 1,
        path: rig.second.clone(),
        activation: RowActivation::SelectAndPlay,
    });
    rig.wait_for(|update| {
        return matches!(update, Update::NowPlaying { name, .. } if name.ends_with("b-good.wav"));
    });
    rig.wait_for(|update| return matches!(update, Update::Playing(true)));
    assert!(
        hung.waiting() >= 1,
        "the first read was answered before the second song played"
    );
    hung.release();
    until("the released read answers", || return hung.waiting() == 0);
    std::thread::sleep(Duration::from_millis(300));
    rig.drain();
    assert!(
        !rig.now_playing
            .iter()
            .any(|name| return name.ends_with("a-hung.flac")),
        "the late song was played: {:?}",
        rig.now_playing
    );
    assert!(
        !rig.reported_broken,
        "the given-up song was not reported broken"
    );
}

#[test]
fn a_slow_song_alone_still_plays() {
    let (mut rig, hung) = Rig::hung_first("slow");
    until("the first read reaches the drive", || {
        return hung.arrivals() >= 1;
    });
    rig.drain();
    until("the engine waits for the drive", || {
        return rig.engine.wait_kind_in_a_test() == Some(false);
    });
    hung.release();
    let played = rig.wait_for(|update| {
        return matches!(update, Update::NowPlaying { name, .. } if name.ends_with("a-hung.flac"));
    });
    assert!(matches!(played, Update::NowPlaying { .. }));
    assert!(!rig.reported_broken);
}

#[test]
fn a_silent_song_is_told_in_the_windows_notice() {
    let (mut rig, hung) = Rig::hung_first("notice");
    until("the first read reaches the drive", || {
        return hung.arrivals() >= 1;
    });
    let expected = rig
        .folder
        .file_name()
        .expect("folder name")
        .to_string_lossy()
        .into_owned();
    let told = rig.wait_for(|update| {
        return matches!(update, Update::DriveNotAnswering { .. });
    });
    assert!(
        matches!(told, Update::DriveNotAnswering { ref name } if *name == expected),
        "the notice names the folder of the waiting song"
    );
}

#[test]
fn a_hang_while_the_next_song_is_staged_leaves_the_playing_one_alone() {
    crate::session::disposable_session_path();
    let folder = crate::test_scratch::scratch_root()
        .join(format!("mp-never-answers-{}-stage", std::process::id()));
    std::fs::create_dir_all(&folder).expect("scratch folder");
    let first = copy_fixture(&folder, "01-a.wav", "tone.wav");
    let second = copy_fixture(&folder, "02-b.wav", "tone.wav");
    let hung = HungFileRead::hang(&second);
    let (updates_out, updates) = mpsc::channel();
    let mut controller = Controller::new(
        Box::new(move |update| {
            let _ = updates_out.send(update);
        }),
        None,
        CacheHandle::open_degraded(),
    );
    controller.scan_root_into_queue(folder.clone());
    let at = controller
        .queue
        .position_of_path(&first)
        .expect("first song in list");
    controller.queue.play_index(at);
    assert!(controller.load_current(), "the first song loads");
    until("the playing song is held whole", || {
        return controller.read_ahead.held()[0]
            .as_ref()
            .is_some_and(|(_, file)| return file.is_whole());
    });
    let spec = controller.audio.spec().expect("a loaded spec");
    let (producer, _consumer) =
        HeapRb::<f32>::new(spec.rate as usize * usize::from(spec.channels)).split();
    controller.audio.set_producer(Some(producer));
    controller.set_playing(true);
    controller.fetch_next_ahead();
    until("the next read reaches the drive", || {
        return hung.arrivals() >= 1;
    });
    assert!(
        hung.waiting() >= 1,
        "the next read was answered before the first song reached its end"
    );
    let mut guard = 0;
    while !controller.waiting_for_next {
        controller.pump_audio();
        guard += 1;
        assert!(
            guard < 1000,
            "the decoder reaches the end of the first song"
        );
    }
    assert!(
        hung.waiting() >= 1,
        "the next read was answered before the first song's end was handled"
    );
    assert_eq!(controller.queue.current_path(), Some(&first));
    assert!(controller.source.is_some(), "the playing decoder stays");
    assert!(
        !controller.clock.is_draining(),
        "the ring is not drained yet"
    );
    let queued = controller.audio.queued_frames();
    assert!(queued > 0, "the ring still holds sound");
    assert!(!controller.pump_audio(), "waiting does not spin");
    assert_eq!(controller.audio.queued_frames(), queued);
    assert!(!controller.clock.is_draining());
    for update in updates.try_iter() {
        assert!(
            !matches!(update, Update::Unplayable(_) | Update::TapUnplayable(_)),
            "the hung next song was not reported broken"
        );
    }
    hung.release();
    drop(controller);
    std::fs::remove_dir_all(&folder).ok();
}

/// Waits for `done` without sleeping,
/// giving up only after `A_HANG`.
fn until_yielding(
    what: &str,
    mut done: impl FnMut() -> bool,
) {
    let end = Instant::now() + A_HANG;
    while !done() {
        assert!(Instant::now() < end, "waited too long for {what}");
        std::thread::yield_now();
    }
}

/// Writes a 16-bit stereo WAV of `seconds` of silence.
fn write_silent_wav(
    path: &Path,
    seconds: u32,
) {
    let data: u32 = 44_100 * 4 * seconds;
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    for field in [16_u32, 0x0002_0001, 44_100, 176_400, 0x0010_0004] {
        bytes.extend_from_slice(&field.to_le_bytes());
    }
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data.to_le_bytes());
    bytes.resize(bytes.len() + data as usize, 0);
    std::fs::write(path, bytes).expect("write wav");
}

/// Writes an MP3 of at least `least` bytes,
/// the fixture's frames again and again.
/// A move in an MP3 reads every frame on its way,
/// so one over a missing piece waits for the drive.
fn write_long_mp3(
    path: &Path,
    least: usize,
) {
    let fixture = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("fixture")
            .join("seek.mp3"),
    )
    .expect("read the fixture");
    // An ID3v2 tag is ten bytes and as many more as its last byte says, as long as those are fewer than 128.
    let tag = 10 + usize::from(fixture[9]);
    let sync: [u8; 2] = [fixture[tag], fixture[tag + 1]];
    // The first frame holds no sound but the number of frames of the short fixture, so it is left out.
    let second = fixture[tag + sync.len()..]
        .windows(sync.len())
        .position(|pair| return pair == sync)
        .expect("a second frame")
        + tag
        + sync.len();
    let mut bytes: Vec<u8> = Vec::new();
    while bytes.len() < least {
        bytes.extend_from_slice(&fixture[second..]);
    }
    std::fs::write(path, bytes).expect("write mp3");
}

/// An engine without sound that plays `song`,
/// and its updates after that was said.
fn engine_playing(song: &Path) -> (Engine, mpsc::Receiver<Update>) {
    let (updates_out, updates) = mpsc::channel();
    let engine = Engine::spawn_with_cache_and_audio(
        move |update| {
            let _ = updates_out.send(update);
        },
        CacheHandle::open_degraded(),
        |_worker| {
            return Err(crate::error::PlayerError::Audio(
                "no device in this test".to_string(),
            ));
        },
    );
    engine.send(Command::OpenRoot {
        root: song.parent().expect("a folder").to_path_buf(),
        select: Some(song.to_path_buf()),
        play: true,
    });
    until("the song plays", || {
        return std::iter::from_fn(|| return updates.try_recv().ok()).any(|update| {
            return matches!(update, Update::NowPlaying { .. });
        });
    });
    return (engine, updates);
}

/// Presses Pause and holds it to being answered while the drive still gives nothing.
fn pause_is_answered_at_once(
    engine: &Engine,
    updates: &mpsc::Receiver<Update>,
    hung: &HungFileRead,
) {
    engine.send(Command::Pause);
    let end = Instant::now() + A_HANG;
    loop {
        let left = end.saturating_duration_since(Instant::now());
        let answered = updates.recv_timeout(left).expect("Pause is answered");
        if matches!(answered, Update::Playing(false)) {
            break;
        }
    }
    assert!(
        hung.waiting() >= 1,
        "the read was answered before Pause was"
    );
}

/// A move that has to read a piece the drive does not give waits for it,
/// and Pause ends that wait.
#[test]
fn a_hung_seek_is_ended_by_pause_and_the_engine_answers() {
    crate::session::disposable_session_path();
    let folder = crate::test_scratch::scratch_root()
        .join(format!("mp-never-answers-{}-seek", std::process::id()));
    std::fs::create_dir_all(&folder).expect("scratch folder");
    let song = folder.join("long.mp3");
    write_long_mp3(&song, 2 * PIECE_BYTES);
    let hung = HungFileRead::hang_from(&song, PIECE_BYTES as u64);
    let (engine, updates) = engine_playing(&song);
    // The first piece holds sixteen seconds of this song.
    engine.send(Command::Seek(25.0));
    until("the seek waits for the drive", || {
        return engine.wait_kind_in_a_test() == Some(true) && hung.waiting() >= 1;
    });
    let looks_end = Instant::now() + Duration::from_millis(100);
    while Instant::now() < looks_end {
        assert_eq!(
            engine.wait_kind_in_a_test(),
            Some(true),
            "the seek goes on waiting"
        );
        std::thread::sleep(Duration::from_millis(2));
    }
    pause_is_answered_at_once(&engine, &updates, &hung);
    hung.release();
    drop(engine);
    std::fs::remove_dir_all(&folder).ok();
}

/// A move in a WAV reads nothing,
/// so it is done at once also when the drive does not give the piece it goes to,
/// and the buttons answer while the sound waits for that piece.
#[test]
fn a_move_to_a_missing_piece_of_a_wav_is_done_at_once() {
    /// Where the move goes:
    /// into the sixth piece of the song.
    const TARGET_SECS: f64 = 4.0;
    crate::session::disposable_session_path();
    let folder = crate::test_scratch::scratch_root()
        .join(format!("mp-never-answers-{}-seek-wav", std::process::id()));
    std::fs::create_dir_all(&folder).expect("scratch folder");
    let song = folder.join("long.wav");
    write_silent_wav(&song, 6);
    let hung = HungFileRead::hang_from(&song, 3 * PIECE_BYTES as u64);
    let (engine, updates) = engine_playing(&song);
    // The drive waits at the piece the move goes to before the move is asked for.
    until("the drive holds the piece the move goes to", || {
        return hung.waiting() >= 1;
    });
    engine.send(Command::Seek(TARGET_SECS));
    let moved_end = Instant::now() + A_HANG;
    loop {
        let left = moved_end.saturating_duration_since(Instant::now());
        let update = updates.recv_timeout(left).expect("the song moved");
        if matches!(update, Update::Position(secs) if secs == TARGET_SECS) {
            break;
        }
    }
    assert!(
        hung.waiting() >= 1,
        "the drive was answered before the move was done"
    );
    pause_is_answered_at_once(&engine, &updates, &hung);
    hung.release();
    drop(engine);
    std::fs::remove_dir_all(&folder).ok();
}

/// A newer wish sent before the engine begins opening it still wins.
#[test]
fn open_b_then_next_sent_together_plays_the_next_song() {
    crate::session::disposable_session_path();
    let folder = crate::test_scratch::scratch_root()
        .join(format!("mp-never-answers-{}-wishes", std::process::id()));
    std::fs::create_dir_all(&folder).expect("scratch folder");
    let b = copy_fixture(&folder, "01-b-hung.flac", "tone.flac");
    let c = copy_fixture(&folder, "02-c-good.wav", "tone.wav");
    let hung = HungFileRead::hang(&b);
    let (updates_out, updates) = mpsc::channel();
    let engine = Engine::spawn_with_cache_and_audio(
        move |update| {
            let _ = updates_out.send(update);
        },
        CacheHandle::open_degraded(),
        |_worker| {
            return Err(crate::error::PlayerError::Audio(
                "no device in this test".to_string(),
            ));
        },
    );
    engine.send(Command::OpenRoot {
        root: folder.clone(),
        select: None,
        play: false,
    });
    let mut told_notice = false;
    let end = Instant::now() + A_HANG;
    loop {
        let left = end.saturating_duration_since(Instant::now());
        let ready = updates.recv_timeout(left).expect("the list arrives");
        if matches!(ready, Update::Queue(_) | Update::Library(_)) {
            break;
        }
    }
    engine.send(Command::PressRow {
        row: 0,
        path: b.clone(),
        activation: RowActivation::SelectAndPlay,
    });
    engine.send(Command::Next);
    let plays_end = Instant::now() + A_HANG;
    loop {
        let left = plays_end.saturating_duration_since(Instant::now());
        let update = updates
            .recv_timeout(left)
            .expect("the next song plays after b hangs");
        if matches!(update, Update::DriveNotAnswering { .. }) {
            told_notice = true;
        }
        if matches!(update, Update::NowPlaying { ref name, .. } if name.ends_with("c-good.wav")) {
            break;
        }
    }
    assert!(
        hung.waiting() >= 1,
        "b's read was answered before the next song played"
    );
    assert!(
        !told_notice,
        "a newer wish waiting ends the wait without the notice"
    );
    assert!(c.exists());
    hung.release();
    drop(engine);
    std::fs::remove_dir_all(&folder).ok();
}

/// Writes a 16-bit mono WAV of 8 kHz with one constant sample value.
fn write_constant_wav(
    path: &Path,
    seconds: u32,
    sample: i16,
) {
    let data: u32 = 8_000 * 2 * seconds;
    let mut bytes: Vec<u8> = Vec::new();
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes());
    bytes.extend_from_slice(&8_000_u32.to_le_bytes());
    bytes.extend_from_slice(&16_000_u32.to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data.to_le_bytes());
    for _ in 0..8_000 * seconds {
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    std::fs::write(path, bytes).expect("write wav");
}

/// The next song's pieces coming later still follow without a sample of silence.
#[test]
fn a_slow_next_song_follows_without_a_gap() {
    crate::session::disposable_session_path();
    let folder = crate::test_scratch::scratch_root()
        .join(format!("mp-never-answers-{}-gap", std::process::id()));
    std::fs::create_dir_all(&folder).expect("scratch folder");
    let first = folder.join("01-first.wav");
    let second = folder.join("02-second.wav");
    write_constant_wav(&first, 2, 8_000);
    write_constant_wav(&second, 1, 12_000);
    let hung = HungFileRead::hang(&second);
    let mut controller =
        Controller::new(Box::new(|_update| {}), None, CacheHandle::open_degraded());
    controller
        .queue
        .set_tracks(vec![first.clone(), second.clone()]);
    controller.queue.play_index(0);
    assert!(controller.load_current());
    until("the first song is held whole", || {
        return controller.read_ahead.held()[0]
            .as_ref()
            .is_some_and(|(_, file)| return file.is_whole());
    });
    controller.fetch_next_ahead();
    until("the next read reaches the drive", || {
        return hung.arrivals() >= 1;
    });
    let (producer, mut consumer) = HeapRb::<f32>::new(2 * 8_000).split();
    controller.audio.set_producer(Some(producer));
    controller.set_playing(true);
    let mut heard: Vec<f32> = Vec::new();
    let fill_end = Instant::now() + A_HANG;
    // Nothing is heard yet: a block of sound is about as long as what one turn would take,
    // so listening here would leave the ring almost empty at the song's end.
    while !controller.waiting_for_next {
        controller.pump_audio();
        assert!(Instant::now() < fill_end, "the first song reaches its end");
    }
    assert!(
        hung.waiting() >= 1,
        "the next read was answered before the first song reached its end"
    );
    let queued = controller.ring_queued_frames();
    assert!(
        queued >= 8_000,
        "a second of sound stays in the ring, got {queued} frames"
    );
    assert!(!controller.clock.is_draining(), "the ring is not drained");
    // Half of what the ring holds is heard while the drive is still silent.
    let mut half = [0.0_f32; 8_000];
    let heard_first = consumer.pop_slice(&mut half);
    heard.extend_from_slice(&half[..heard_first]);
    controller.pump_audio();
    assert!(!controller.clock.is_draining(), "the ring still plays on");
    hung.release();
    // The other half lasts a second in a player, and this test hears nothing of it before the next song is staged:
    // taking it as fast as a loop can would empty the ring before any drive could answer.
    let stage_end = Instant::now() + A_HANG;
    while !controller.audio.has_staged() {
        controller.pump_audio();
        std::thread::sleep(Duration::from_millis(1));
        assert!(Instant::now() < stage_end, "the next song is staged");
    }
    assert!(!controller.clock.is_draining());
    let heard_end = Instant::now() + A_HANG;
    while heard.len() < 24_000 {
        controller.pump_audio();
        let mut taken = [0.0_f32; 1_000];
        let given = consumer.pop_slice(&mut taken);
        heard.extend_from_slice(&taken[..given]);
        assert!(
            Instant::now() < heard_end,
            "all sound of both songs is heard"
        );
    }
    assert!(
        heard.iter().all(|sample| return *sample != 0.0),
        "not one sample of silence lies between the songs"
    );
    hung.release();
    drop(controller);
    std::fs::remove_dir_all(&folder).ok();
}

/// Next pressed a thousand times on an awake engine opens the asked song every time.
#[test]
fn a_thousand_next_presses_each_open_the_asked_song() {
    crate::session::disposable_session_path();
    let folder = crate::test_scratch::scratch_root()
        .join(format!("mp-never-answers-{}-nexts", std::process::id()));
    std::fs::create_dir_all(&folder).expect("scratch folder");
    let a = copy_fixture(&folder, "01-a.wav", "tone.wav");
    let b = copy_fixture(&folder, "02-b.wav", "tone.wav");
    let mut hung_a = HungFileRead::hang(&a);
    let mut hung_b = HungFileRead::hang(&b);
    let (updates_out, updates) = mpsc::channel();
    let engine = Engine::spawn_with_cache_and_audio(
        move |update| {
            let _ = updates_out.send(update);
        },
        CacheHandle::open_degraded(),
        |_worker| {
            return Err(crate::error::PlayerError::Audio(
                "no device in this test".to_string(),
            ));
        },
    );
    engine.send(Command::OpenRoot {
        root: folder.clone(),
        select: Some(a.clone()),
        play: true,
    });
    until_yielding("the first song opens", || {
        return hung_a.arrivals() >= 1;
    });
    hung_a.release();
    until_yielding("the first song plays", || {
        return std::iter::from_fn(|| return updates.try_recv().ok()).any(|update| {
            return matches!(update, Update::NowPlaying { ref name, .. } if name.ends_with("01-a.wav"));
        });
    });
    for round in 0..1000 {
        let next_name = if round % 2 == 0 {
            "02-b.wav"
        } else {
            "01-a.wav"
        };
        // Hang the song now playing again before Next, so the following prefetch meets a hung read.
        if round % 2 == 0 {
            drop(hung_a);
            hung_a = HungFileRead::hang(&a);
        } else {
            drop(hung_b);
            hung_b = HungFileRead::hang(&b);
        }
        let next_hung = if round % 2 == 0 { &hung_b } else { &hung_a };
        engine.send(Command::Next);
        until_yielding("the next song's read reaches the drive", || {
            return next_hung.arrivals() >= 1;
        });
        assert!(
            next_hung.waiting() >= 1,
            "round {round}: the next song's read was answered before it was let go"
        );
        next_hung.release();
        let end = Instant::now() + A_HANG;
        loop {
            let left = end.saturating_duration_since(Instant::now());
            let update = updates
                .recv_timeout(left)
                .expect("the asked song is opened");
            if let Update::NowPlaying {
                name,
                ..
            } = update
            {
                assert!(
                    name.ends_with(next_name),
                    "round {round}: opened {name}, asked {next_name}"
                );
                break;
            }
        }
    }
    hung_a.release();
    hung_b.release();
    drop(engine);
    std::fs::remove_dir_all(&folder).ok();
}

/// Pause or TogglePlay ends the opening of b,
/// b stays selected paused,
/// and Play opens it.
fn pause_ends_the_hung_opening(
    tag: &str,
    command: Command,
) {
    let (mut rig, hung) = Rig::hung_first(tag);
    until("the first read reaches the drive", || {
        return hung.arrivals() >= 1;
    });
    rig.drain();
    rig.engine.send(command);
    rig.wait_for(|update| return matches!(update, Update::Playing(false)));
    assert!(
        hung.waiting() >= 1,
        "the drive was answered before the pause was"
    );
    assert!(
        !rig.reported_broken,
        "the waiting song was reported broken while the pause was answered"
    );
    hung.release();
    until("the released read answers", || return hung.waiting() == 0);
    // A short check that nothing comes: the paused song must not start by itself.
    let quiet_end = Instant::now() + Duration::from_millis(300);
    loop {
        let left = quiet_end.saturating_duration_since(Instant::now());
        if left.is_zero() {
            break;
        }
        let Ok(update) = rig.updates.recv_timeout(left) else {
            break;
        };
        assert!(
            !matches!(update, Update::Playing(true)),
            "the paused song did not start by itself: Playing(true) came"
        );
        assert!(
            !matches!(update, Update::NowPlaying { .. }),
            "the paused song did not start by itself: NowPlaying came"
        );
    }
    rig.engine.send(Command::Play);
    rig.wait_for(|update| {
        return matches!(update, Update::NowPlaying { name, .. } if name.ends_with("a-hung.flac"));
    });
}

/// Pause ends the opening of b,
/// leaves b selected paused,
/// and Play opens it.
#[test]
fn pause_leaves_the_hung_song_selected_paused_and_play_opens_it() {
    pause_ends_the_hung_opening("pause-sel", Command::Pause);
}

/// TogglePlay ends the opening of b,
/// leaves b selected paused,
/// and Play opens it.
#[test]
fn toggle_play_leaves_the_hung_song_selected_paused_and_play_opens_it() {
    pause_ends_the_hung_opening("toggle", Command::TogglePlay);
}
