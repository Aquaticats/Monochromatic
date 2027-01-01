//! An output played by the test,
//! for each way an output goes away.
//! The points in time are handed in,
//! so nothing waits for the shared waits to pass.

use std::sync::{
    Arc,
    Mutex,
    mpsc,
};
use std::time::{
    Duration,
    Instant,
};

use ringbuf::traits::{
    Consumer,
    Observer,
};
use sound_output_recovery::{
    LentRing,
    RingHome,
    SETTLE_AFTER_LOSS,
    TELL_AFTER,
};

use crate::command::{
    Command,
    Update,
};
use crate::controller::Controller;
use crate::error::PlayerError;
use crate::peakcache::CacheHandle;
use monochromatic_sound_engine::{
    Flow,
    MeterSnapshot,
    OpenSoundOutput,
    OutputError,
    SoundOutput,
};

/// What the system's sound does,
/// as the test sets it,
/// and what was heard.
#[derive(Default)]
struct Room {
    /// How often an open stream was asked to rest.
    asked_to_rest: usize,
    /// Whether there is a device to open.
    device: bool,
    /// The stream that plays now:
    /// its borrowed ring and its lost flag.
    playing_on: Option<(LentRing, usize)>,
    /// How many streams were built.
    streams: usize,
    /// Streams up to this number are lost.
    lost_up_to: usize,
    /// How many times an output was asked for.
    asked: usize,
    /// While set,
    /// closing the output that holds the read end blocks until the test sends.
    slow_close: Option<mpsc::Receiver<()>>,
    /// Set for a test that holds a close back itself,
    /// so that the turns do not wait for it.
    close_is_held_back: bool,
    /// While set,
    /// asking for an output blocks until the test sends.
    hang: Option<mpsc::Receiver<()>>,
    /// How an open stream stands,
    /// as the test sets it;
    /// it takes samples unless said.
    stands: Option<Flow>,
    /// Whether the plug was just pulled,
    /// until the player asks.
    pulled: bool,
    /// Whether the old output's device is gone when asked right before the next open.
    old_output_gone: bool,
    /// Whether the output now open was told to play.
    playing: bool,
}

/// The output the test plays.
struct Speaker {
    /// The system it belongs to.
    room: Arc<Mutex<Room>>,
    /// The number of its stream,
    /// zero before one is built.
    stream: usize,
}

impl SoundOutput for Speaker {
    fn rest_when_quiet(&self) {
        self.room
            .lock()
            .expect("the room is not poisoned")
            .asked_to_rest += 1;
    }

    fn flow(&self) -> Flow {
        return self
            .room
            .lock()
            .expect("the room is not poisoned")
            .stands
            .unwrap_or(Flow::Flowing);
    }

    fn open(
        &mut self,
        ring: &RingHome,
        _rate: u32,
        _channels: u16,
        _capacity_frames: usize,
    ) -> Result<(), OutputError> {
        let mut room = self.room.lock().expect("the room is not poisoned");
        // Its own stream only: another output's stream is closed by that output.
        if room
            .playing_on
            .as_ref()
            .is_some_and(|(_, stream)| return *stream == self.stream)
        {
            room.playing_on = None;
        }
        let Some(lent) = LentRing::borrow(ring) else {
            return Err(OutputError::from(PlayerError::Audio(
                "the ring is away".to_string(),
            )));
        };
        room.streams += 1;
        self.stream = room.streams;
        room.playing_on = Some((lent, self.stream));
        return Ok(());
    }

    fn set_playing(
        &self,
        on: bool,
    ) {
        self.room.lock().expect("the room is not poisoned").playing = on;
    }

    fn set_draining(
        &self,
        _on: bool,
    ) {
    }

    fn meter_snapshot(&self) -> MeterSnapshot {
        return MeterSnapshot::default();
    }

    fn take_pulled_out(&mut self) -> bool {
        return std::mem::take(&mut self.room.lock().expect("the room is not poisoned").pulled);
    }

    fn old_output_gone_check(&self) -> Option<Box<dyn Fn() -> bool + Send>> {
        let room = Arc::clone(&self.room);
        return Some(Box::new(move || {
            return room
                .lock()
                .expect("the room is not poisoned")
                .old_output_gone;
        }));
    }

    fn is_lost(&self) -> bool {
        // Before a stream is built there is nothing to lose.
        return self.stream != 0
            && self.stream
                <= self
                    .room
                    .lock()
                    .expect("the room is not poisoned")
                    .lost_up_to;
    }
}

impl Drop for Speaker {
    fn drop(&mut self) {
        let slow = {
            let mut room = self.room.lock().expect("the room is not poisoned");
            match room.playing_on.as_ref() {
                Some((_, stream)) if *stream == self.stream => room.slow_close.take(),
                _ => None,
            }
        };
        if let Some(gate) = slow {
            gate.recv().ok();
        }
        let mut room = self.room.lock().expect("the room is not poisoned");
        if room
            .playing_on
            .as_ref()
            .is_some_and(|(_, stream)| return *stream == self.stream)
        {
            room.playing_on = None;
            room.playing = false;
        }
    }
}

/// A controller with one track,
/// the room it plays into,
/// and what the window was told.
struct Rig {
    controller: Controller,
    room: Arc<Mutex<Room>>,
    told: Arc<Mutex<Vec<&'static str>>>,
    root: std::path::PathBuf,
}

impl Drop for Rig {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.root).ok();
    }
}

impl Rig {
    /// The track is loaded;
    /// nothing plays yet.
    fn new(
        tag: &str,
        device: bool,
    ) -> Rig {
        let nanos: u128 = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| return elapsed.as_nanos());
        let root = crate::test_scratch::scratch_root().join(format!(
            "music-player-lost-{}-{nanos}-{tag}",
            std::process::id()
        ));
        std::fs::create_dir_all(&root).expect("the folder is created");
        std::fs::copy("fixture/tone.flac", root.join("1.flac")).expect("the fixture is copied");
        let told: Arc<Mutex<Vec<&'static str>>> = Arc::default();
        let sink = Arc::clone(&told);
        let mut controller = Controller::new(
            Box::new(move |update| {
                let text = match update {
                    Update::AudioOutputLost => "lost",
                    Update::AudioOutputBack => "back",
                    Update::AudioUnavailable {
                        ..
                    } => "notification",
                    Update::PlayUnheard => "answer",
                    _ => return,
                };
                sink.lock().expect("the sink is not poisoned").push(text);
            }),
            None,
            CacheHandle::open_degraded(),
        );
        controller.handle_command(Command::OpenRoot {
            root: root.clone(),
            select: None,
            play: false,
        });
        let room: Arc<Mutex<Room>> = Arc::default();
        room.lock().expect("the room is not poisoned").device = device;
        return Rig {
            controller,
            room,
            told,
            root,
        };
    }

    /// What it takes to open an output into this room.
    fn opener(&self) -> OpenSoundOutput {
        let room = Arc::clone(&self.room);
        return Arc::new(move |_worker| {
            let hang = {
                let mut held = room.lock().expect("the room is not poisoned");
                held.asked += 1;
                held.hang.take()
            };
            if let Some(gate) = hang {
                gate.recv().ok();
            }
            if !room.lock().expect("the room is not poisoned").device {
                return Err(OutputError::from(PlayerError::Audio(
                    "no device".to_string(),
                )));
            }
            return Ok(Box::new(Speaker {
                room: Arc::clone(&room),
                stream: 0,
            }) as Box<dyn SoundOutput>);
        });
    }

    /// Look for the first output.
    fn start(
        &mut self,
        now: Instant,
    ) {
        let open = self.opener();
        self.controller
            .find_sound_output(open, std::thread::current(), now);
        self.answered(now);
    }

    /// One turn at `now`,
    /// then further turns until no attempt is running.
    fn answered(
        &mut self,
        now: Instant,
    ) {
        self.wait_for_the_close();
        self.controller.tend_sound_output(now);
        let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
        while self.controller.keeper.is_opening() {
            assert!(Instant::now() < deadline, "the attempt answers");
            std::thread::sleep(Duration::from_millis(1));
            self.controller.tend_sound_output(now);
        }
    }

    /// Waits for a lost output that is closing on its thread:
    /// the points in time are handed in,
    /// so the thread gets no time of its own between two turns.
    fn wait_for_the_close(&self) {
        if self.controller.keeper.output().is_some() {
            return;
        }
        let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
        loop {
            let room = self.room.lock().expect("the room is not poisoned");
            let closing = room
                .playing_on
                .as_ref()
                .is_some_and(|(_, stream)| return *stream <= room.lost_up_to);
            if !closing || room.close_is_held_back {
                return;
            }
            drop(room);
            assert!(Instant::now() < deadline, "the lost output closes");
            std::thread::sleep(Duration::from_millis(1));
        }
    }

    /// Play,
    /// and decode until the ring holds sound.
    fn play(&mut self) {
        if !self.controller.audio.is_playing() {
            self.controller.handle_command(Command::Play);
        }
        let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
        while self.controller.pump_audio()
            || self.controller.unheard_frames_for_current_track() == 0
        {
            assert!(Instant::now() < deadline, "the track decodes");
        }
    }

    /// The device takes this many samples.
    fn hear(
        &self,
        samples: usize,
    ) -> Vec<f32> {
        let mut room = self.room.lock().expect("the room is not poisoned");
        let (lent, _) = room.playing_on.as_mut().expect("a stream plays");
        let ring = lent
            .consumer
            .as_mut()
            .expect("the stream holds the read end");
        assert!(ring.occupied_len() >= samples, "the ring holds them");
        let mut heard = vec![0.0; samples];
        assert_eq!(ring.pop_slice(&mut heard), samples);
        return heard;
    }

    /// The device goes,
    /// or the server restarts:
    /// the stream takes nothing more.
    fn unplug(
        &self,
        there_is_another: bool,
    ) {
        let mut room = self.room.lock().expect("the room is not poisoned");
        room.lost_up_to = room.streams;
        room.device = there_is_another;
    }

    fn told(&self) -> Vec<&'static str> {
        return self.told.lock().expect("the sink is not poisoned").clone();
    }

    /// The stream pauses by itself,
    /// or goes on.
    fn stands(
        &self,
        flow: Flow,
    ) {
        self.room.lock().expect("the room is not poisoned").stands = Some(flow);
    }

    fn streams(&self) -> usize {
        return self.room.lock().expect("the room is not poisoned").streams;
    }

    fn set_device(&self) {
        self.room.lock().expect("the room is not poisoned").device = true;
    }

    fn asked(&self) -> usize {
        return self.room.lock().expect("the room is not poisoned").asked;
    }
}

/// An odd number of samples,
/// so a tone that repeats does not hide a skip.
const HEARD_FIRST: usize = 1_999;
/// Enough after the gap to tell where the sound goes on.
const HEARD_AFTER: usize = 3_001;

#[test]
fn a_lost_output_goes_on_with_the_next_sample_and_the_position_stays() {
    let mut steady = Rig::new("steady", true);
    let start = Instant::now();
    steady.start(start);
    steady.play();
    let whole = steady.hear(HEARD_FIRST + HEARD_AFTER);

    let mut rig = Rig::new("lost", true);
    rig.start(start);
    rig.play();
    let mut heard = rig.hear(HEARD_FIRST);
    let position = rig.controller.audible_secs();
    rig.told.lock().expect("the sink is not poisoned").clear();
    rig.unplug(true);
    let lost_at = start + Duration::from_secs(60);
    rig.controller.tend_sound_output(lost_at);
    assert_eq!(
        rig.told(),
        ["lost"],
        "the line says it; nothing is posted yet"
    );
    rig.answered(lost_at + SETTLE_AFTER_LOSS - Duration::from_millis(1));
    assert_eq!(rig.asked(), 1, "the settle time is left to pass");
    assert_eq!(rig.controller.audible_secs(), position);
    rig.answered(lost_at + SETTLE_AFTER_LOSS);
    assert_eq!(rig.told(), ["lost", "back"]);
    assert_eq!(rig.controller.audible_secs(), position);
    heard.extend(rig.hear(HEARD_AFTER));
    assert!(heard == whole, "not a sample is skipped or heard twice");
}

#[test]
fn an_output_that_stays_away_is_posted_once_and_comes_back_by_itself() {
    let mut rig = Rig::new("away", true);
    let start = Instant::now();
    rig.start(start);
    rig.play();
    rig.told.lock().expect("the sink is not poisoned").clear();
    rig.unplug(false);
    let mut now = start + Duration::from_secs(60);
    rig.controller.tend_sound_output(now);
    let end = now + TELL_AFTER * 4;
    while now < end {
        now += Duration::from_millis(100);
        rig.answered(now);
    }
    assert_eq!(rig.told(), ["lost", "notification"]);
    rig.set_device();
    rig.answered(now + TELL_AFTER);
    assert_eq!(rig.told(), ["lost", "notification", "back"]);
}

#[test]
fn a_press_tries_at_once_and_its_failure_is_answered_in_the_window() {
    let mut rig = Rig::new("press", true);
    let start = Instant::now();
    rig.start(start);
    rig.play();
    rig.told.lock().expect("the sink is not poisoned").clear();
    rig.unplug(false);
    let lost_at = Instant::now();
    rig.controller.tend_sound_output(lost_at);
    let refused_at = lost_at + SETTLE_AFTER_LOSS;
    rig.answered(refused_at);
    let asked = rig.asked();
    rig.answered(refused_at);
    assert_eq!(rig.asked(), asked, "the next attempt waits");
    rig.controller.handle_command(Command::Play);
    rig.answered(Instant::now().max(refused_at));
    assert_eq!(rig.asked(), asked + 1, "a press does not");
    rig.answered(refused_at + TELL_AFTER * 2);
    assert_eq!(rig.told(), ["lost", "answer"]);
}

#[test]
fn a_player_started_without_an_output_says_so_and_finds_one_while_paused() {
    let mut rig = Rig::new("start", false);
    let start = Instant::now();
    rig.start(start);
    assert_eq!(rig.told(), ["notification"]);
    rig.answered(start + Duration::from_secs(1));
    rig.set_device();
    rig.answered(start + Duration::from_secs(60));
    assert_eq!(rig.told(), ["notification", "back"]);
    rig.play();
    assert!(!rig.hear(HEARD_FIRST).is_empty());
}

#[test]
fn an_attempt_that_hangs_holds_nothing() {
    let mut rig = Rig::new("hang", true);
    let start = Instant::now();
    rig.start(start);
    rig.play();
    let first = rig.hear(HEARD_FIRST);
    rig.told.lock().expect("the sink is not poisoned").clear();
    let (release, hang) = mpsc::channel::<()>();
    rig.room.lock().expect("the room is not poisoned").hang = Some(hang);
    rig.unplug(true);
    let lost_at = start + Duration::from_secs(60);
    rig.controller.tend_sound_output(lost_at);
    // These turns return although the attempt they started does not.
    rig.controller
        .tend_sound_output(lost_at + SETTLE_AFTER_LOSS);
    rig.controller.handle_command(Command::Seek(0.0));
    rig.controller.tend_sound_output(lost_at + TELL_AFTER);
    assert_eq!(
        rig.told(),
        ["lost", "answer"],
        "the seek asked, so the window answers"
    );
    release.send(()).expect("the attempt waits");
    rig.answered(lost_at + TELL_AFTER);
    assert_eq!(rig.told(), ["lost", "answer", "back"]);
    // The seek made a new ring while the output was opening: the output plays that one,
    // from the start of the track, not what was left in the ring before it.
    rig.play();
    assert!(
        rig.hear(HEARD_FIRST) == first,
        "the output plays the ring of the seek"
    );
}

#[test]
fn every_look_lets_the_open_output_rest() {
    let mut rig = Rig::new("rests", true);
    let start = Instant::now();
    rig.start(start);
    rig.play();
    rig.controller.handle_command(Command::Pause);
    let before = rig
        .room
        .lock()
        .expect("the room is not poisoned")
        .asked_to_rest;
    rig.controller
        .tend_sound_output(start + Duration::from_secs(1));
    rig.controller
        .tend_sound_output(start + Duration::from_secs(2));
    assert_eq!(
        rig.room
            .lock()
            .expect("the room is not poisoned")
            .asked_to_rest,
        before + 2
    );
}

#[test]
fn a_paused_player_is_not_told_of_a_loss() {
    let mut rig = Rig::new("paused", true);
    let start = Instant::now();
    rig.start(start);
    // A stream is built for a loaded track; then the person pauses.
    rig.play();
    rig.controller.handle_command(Command::Pause);
    rig.told.lock().expect("the sink is not poisoned").clear();
    rig.unplug(false);
    let lost_at = start + Duration::from_secs(60);
    rig.controller.tend_sound_output(lost_at);
    rig.answered(lost_at + SETTLE_AFTER_LOSS);
    rig.answered(lost_at + TELL_AFTER * 2);
    assert_eq!(rig.told(), ["lost"]);
}

#[test]
fn a_stream_that_waits_is_told_as_no_output_and_nothing_is_opened_for_it() {
    let mut rig = Rig::new("waits", true);
    let start = Instant::now();
    rig.start(start);
    rig.play();
    rig.told.lock().expect("the sink is not poisoned").clear();
    let (asked, streams, position) = (rig.asked(), rig.streams(), rig.controller.audible_secs());
    rig.stands(Flow::Waiting);
    let waits_at = start + Duration::from_secs(60);
    rig.answered(waits_at);
    assert_eq!(rig.told(), ["lost"], "the line says it at once");
    rig.answered(waits_at + TELL_AFTER - Duration::from_millis(1));
    assert_eq!(rig.told(), ["lost"]);
    rig.answered(waits_at + TELL_AFTER);
    rig.answered(waits_at + TELL_AFTER * 4);
    assert_eq!(rig.told(), ["lost", "notification"]);
    assert_eq!(
        (rig.asked(), rig.streams()),
        (asked, streams),
        "it goes on by itself"
    );
    assert_eq!(rig.controller.audible_secs(), position);
    rig.stands(Flow::Flowing);
    rig.answered(waits_at + TELL_AFTER * 5);
    assert_eq!(rig.told(), ["lost", "notification", "back"]);
}

#[test]
fn a_stream_that_waits_while_paused_is_told_only_once_play_is_pressed() {
    let mut rig = Rig::new("waits-paused", true);
    let start = Instant::now();
    rig.start(start);
    // A stream is built for a loaded track; then the person pauses.
    rig.play();
    rig.controller.handle_command(Command::Pause);
    rig.told.lock().expect("the sink is not poisoned").clear();
    rig.stands(Flow::Waiting);
    rig.answered(start + TELL_AFTER * 4);
    assert_eq!(
        rig.told(),
        Vec::<&str>::new(),
        "nothing is to play, {}",
        rig.controller.audio.is_playing()
    );
    rig.controller.handle_command(Command::Play);
    rig.answered(Instant::now() + TELL_AFTER * 2);
    assert_eq!(rig.told(), ["lost", "answer"]);
}

#[test]
fn an_output_that_is_lost_before_it_takes_a_sample_is_still_told_about() {
    let mut rig = Rig::new("flaps", true);
    let start = Instant::now();
    rig.start(start);
    rig.play();
    rig.told.lock().expect("the sink is not poisoned").clear();
    // A server with no sink: every new stream is refused a moment after it was built.
    rig.stands(Flow::Starting);
    rig.unplug(true);
    let mut now = start + Duration::from_secs(60);
    rig.controller.tend_sound_output(now);
    let end = now + TELL_AFTER * 4;
    while now < end {
        now += Duration::from_millis(100);
        rig.answered(now);
        rig.unplug(true);
    }
    assert_eq!(rig.told(), ["lost", "notification"]);
}

#[test]
fn a_paused_player_asks_seldom_up_to_once_a_minute_and_a_press_asks_at_once() {
    let mut rig = Rig::new("seldom", false);
    let start = Instant::now();
    rig.start(start);
    let mut now = start;
    let mut after_five_minutes = 0;
    while now < start + Duration::from_secs(600) {
        now += Duration::from_millis(500);
        rig.answered(now);
        if now == start + Duration::from_secs(300) {
            after_five_minutes = rig.asked();
        }
    }
    let in_the_next_five = rig.asked() - after_five_minutes;
    assert!(
        (4..=5).contains(&in_the_next_five),
        "once a minute, not {in_the_next_five} times in five"
    );
    let asked = rig.asked();
    rig.controller.handle_command(Command::Play);
    // The press hands in the real time, which is when its attempt is due.
    rig.answered(Instant::now());
    assert_eq!(rig.asked(), asked + 1, "a press asks at once");
}

/// Closing a dead device can take long,
/// and the read end of the ring comes home only once it is closed.
#[test]
fn a_lost_output_that_is_slow_to_close_lengthens_no_wait() {
    let mut rig = Rig::new("slow-close", true);
    let start = Instant::now();
    rig.start(start);
    rig.play();
    rig.told.lock().expect("the sink is not poisoned").clear();
    let (release, gate) = mpsc::channel::<()>();
    {
        let mut room = rig.room.lock().expect("the room is not poisoned");
        room.slow_close = Some(gate);
        room.close_is_held_back = true;
    }
    rig.unplug(true);
    let lost_at = start + Duration::from_secs(60);
    rig.controller.tend_sound_output(lost_at);
    // Turns while the output is still closing, past the settle time and short of the telling.
    let mut now = lost_at + SETTLE_AFTER_LOSS;
    while now < lost_at + TELL_AFTER - Duration::from_millis(100) {
        rig.answered(now);
        now += Duration::from_millis(100);
    }
    assert_eq!(rig.told(), ["lost"]);
    release.send(()).expect("the output is closing");
    let deadline = Instant::now() + monochromatic_waiting_in_tests::A_HANG;
    while rig
        .room
        .lock()
        .expect("the room is not poisoned")
        .playing_on
        .is_some()
    {
        assert!(Instant::now() < deadline, "the output closes");
        std::thread::sleep(Duration::from_millis(1));
    }
    // The first turn after the ring is home.
    rig.answered(now);
    assert_eq!(rig.told(), ["lost", "back"]);
}

#[test]
fn a_pulled_plug_pauses_and_play_goes_on_with_the_next_sample() {
    let mut steady = Rig::new("steady-pulled", true);
    let start = Instant::now();
    steady.start(start);
    steady.play();
    let whole = steady.hear(HEARD_FIRST + HEARD_AFTER);

    // The stream is moved by the system and lives on, or it ends with its device; both pause.
    for stream_ends in [false, true] {
        let mut rig = Rig::new(
            if stream_ends {
                "pulled-ends"
            } else {
                "pulled-lives"
            },
            true,
        );
        rig.start(start);
        rig.play();
        let mut heard = rig.hear(HEARD_FIRST);
        let position = rig.controller.audible_secs();
        rig.told.lock().expect("the sink is not poisoned").clear();
        rig.room.lock().expect("the room is not poisoned").pulled = true;
        if stream_ends {
            rig.unplug(true);
        }
        let pulled_at = start + Duration::from_secs(60);
        rig.controller.tend_sound_output(pulled_at);
        assert!(!rig.controller.audio.is_playing(), "paused");
        assert_eq!(rig.told(), Vec::<&str>::new(), "no line and no message");
        assert_eq!(rig.controller.audible_secs(), position, "the place stays");
        rig.answered(pulled_at + SETTLE_AFTER_LOSS);
        assert!(
            !rig.controller.audio.is_playing(),
            "an output that is there again does not start the music"
        );
        rig.play();
        heard.extend(rig.hear(HEARD_AFTER));
        assert!(heard == whole, "not a sample is skipped or heard twice");
    }
}

#[test]
fn a_paused_player_stays_paused_when_the_plug_is_pulled() {
    let mut rig = Rig::new("paused-pulled", true);
    let start = Instant::now();
    rig.start(start);
    rig.told.lock().expect("the sink is not poisoned").clear();
    rig.room.lock().expect("the room is not poisoned").pulled = true;
    rig.unplug(true);
    rig.controller
        .tend_sound_output(start + Duration::from_secs(60));
    assert!(!rig.controller.audio.is_playing());
    assert_eq!(rig.told(), Vec::<&str>::new());
}

/// Tests of the order Windows reports a moved default and a pulled headset.
#[path = "controller_lost_output_pull_order_tests.rs"]
mod pull_order;
