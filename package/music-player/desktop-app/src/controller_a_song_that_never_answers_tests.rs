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
use ringbuf::HeapRb;
use ringbuf::traits::Split;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::mpsc;
use std::time::{
    Duration,
    Instant,
};

/// Waits for `done` with a limit and says what it waited for.
fn until(
    what: &str,
    limit: Duration,
    mut done: impl FnMut() -> bool,
) {
    let end = Instant::now() + limit;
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
    /// The first song whose reads do not answer.
    first: PathBuf,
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
                first,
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
    /// taking note of every update before it.
    fn wait_for(
        &mut self,
        limit: Duration,
        mut fits: impl FnMut(&Update) -> bool,
    ) -> Update {
        let end = Instant::now() + limit;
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
    until(
        "the first read reaches the drive",
        Duration::from_secs(5),
        || return hung.arrivals() >= 1,
    );
    rig.drain();
    let began = Instant::now();
    rig.engine.send(Command::PressRow {
        row: 1,
        path: rig.second.clone(),
        activation: RowActivation::SelectAndPlay,
    });
    let playing = rig.wait_for(Duration::from_secs(2), |update| {
        return matches!(update, Update::NowPlaying { name, .. } if name.ends_with("b-good.wav"));
    });
    assert!(matches!(playing, Update::NowPlaying { .. }));
    let started = rig.wait_for(Duration::from_secs(2), |update| {
        return matches!(update, Update::Playing(true));
    });
    assert!(matches!(started, Update::Playing(true)));
    assert!(
        began.elapsed() < Duration::from_secs(1),
        "the second song took {:?}",
        began.elapsed()
    );
    assert!(
        !rig.reported_broken,
        "the given-up song was not reported broken"
    );
}

#[test]
fn pause_and_quit_are_answered_while_a_song_hangs() {
    let (mut rig, hung) = Rig::hung_first("pause");
    until(
        "the first read reaches the drive",
        Duration::from_secs(5),
        || return hung.arrivals() >= 1,
    );
    rig.drain();
    let began = Instant::now();
    rig.engine.send(Command::Pause);
    let paused = rig.wait_for(Duration::from_secs(2), |update| {
        return matches!(update, Update::Playing(false));
    });
    assert!(matches!(paused, Update::Playing(false)));
    assert!(
        began.elapsed() < Duration::from_secs(1),
        "Pause took {:?}",
        began.elapsed()
    );

    let began = Instant::now();
    rig.engine.quit();
    assert!(
        began.elapsed() < Duration::from_secs(2),
        "Quit took {:?}",
        began.elapsed()
    );
}

#[test]
fn a_hung_song_that_arrives_late_is_ignored() {
    let (mut rig, hung) = Rig::hung_first("late");
    until(
        "the first read reaches the drive",
        Duration::from_secs(5),
        || return hung.arrivals() >= 1,
    );
    rig.drain();
    rig.engine.send(Command::PressRow {
        row: 1,
        path: rig.second.clone(),
        activation: RowActivation::SelectAndPlay,
    });
    rig.wait_for(Duration::from_secs(2), |update| {
        return matches!(update, Update::NowPlaying { name, .. } if name.ends_with("b-good.wav"));
    });
    rig.wait_for(Duration::from_secs(2), |update| {
        return matches!(update, Update::Playing(true));
    });
    hung.release();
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
    until(
        "the first read reaches the drive",
        Duration::from_secs(5),
        || return hung.arrivals() >= 1,
    );
    rig.drain();
    std::thread::sleep(Duration::from_millis(300));
    hung.release();
    let played = rig.wait_for(Duration::from_secs(5), |update| {
        return matches!(update, Update::NowPlaying { name, .. } if name.ends_with("a-hung.flac"));
    });
    assert!(matches!(played, Update::NowPlaying { .. }));
    assert!(!rig.reported_broken);
}

#[test]
fn a_silent_song_is_told_in_the_windows_notice() {
    let (mut rig, hung) = Rig::hung_first("notice");
    until(
        "the first read reaches the drive",
        Duration::from_secs(5),
        || return hung.arrivals() >= 1,
    );
    let expected = rig
        .folder
        .file_name()
        .expect("folder name")
        .to_string_lossy()
        .into_owned();
    let told = rig.wait_for(Duration::from_secs(4), |update| {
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
    let first = copy_fixture(&folder, "a.wav", "tone.wav");
    let second = copy_fixture(&folder, "b.wav", "tone.wav");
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
    until(
        "the playing song is held whole",
        Duration::from_secs(5),
        || {
            return controller.read_ahead.held()[0]
                .as_ref()
                .is_some_and(|(_, file)| return file.is_whole());
        },
    );
    let spec = controller.audio.spec().expect("a loaded spec");
    let (producer, _consumer) =
        HeapRb::<f32>::new(spec.rate as usize * usize::from(spec.channels)).split();
    controller.audio.set_producer(Some(producer));
    controller.set_playing(true);
    let began = Instant::now();
    controller.fetch_next_ahead();
    assert!(
        began.elapsed() < Duration::from_secs(1),
        "fetching the next song answered"
    );
    until(
        "the next read reaches the drive",
        Duration::from_secs(5),
        || return hung.arrivals() >= 1,
    );
    let before = controller.audio.queued_frames();
    let began = Instant::now();
    let staged = controller.stage_next_track();
    assert!(!staged, "a next song that does not answer is not staged");
    assert!(
        began.elapsed() < Duration::from_secs(1),
        "staging took {:?}",
        began.elapsed()
    );
    assert_eq!(controller.queue.current_path(), Some(&first));
    assert!(controller.source.is_some(), "the playing decoder stays");
    let pumped = controller.pump_audio();
    assert!(
        pumped || controller.audio.queued_frames() > before,
        "the playing song goes on"
    );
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
