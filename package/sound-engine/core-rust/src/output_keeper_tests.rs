//! Tests of the output keeper that need no player:
//! a lost output,
//! a pulled-out plug,
//! a refused open and the paused retry rules.

use std::sync::{
    Arc,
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

use crate::MeterSnapshot;
use crate::output::{
    Flow,
    OpenSoundOutput,
    OutputError,
    SoundOutput,
};
use crate::output_keeper::OutputKeeper;
use crate::output_notice::{
    OutputNotice,
    PausedOutput,
};

/// What the fake output's shared state holds.
#[derive(Default)]
struct State {
    /// Whether the output reports itself lost.
    lost: bool,
    /// Whether the output reports a pulled plug once.
    pulled: bool,
    /// Whether the output reports a moved default whose new one is ready once.
    default_ready: bool,
    /// How the stream stands.
    flow: Option<Flow>,
}

/// An output the tests control through shared state.
struct FakeOutput {
    /// The state shared with the test.
    state: Arc<Mutex<State>>,
}

impl SoundOutput for FakeOutput {
    fn flow(&self) -> Flow {
        return self
            .state
            .lock()
            .expect("state")
            .flow
            .unwrap_or(Flow::Flowing);
    }

    fn open(
        &mut self,
        _ring: &sound_output_recovery::RingHome,
        _rate: u32,
        _channels: u16,
        _capacity_frames: usize,
    ) -> Result<(), OutputError> {
        return Ok(());
    }

    fn set_playing(
        &self,
        _on: bool,
    ) {
    }

    fn set_draining(
        &self,
        _on: bool,
    ) {
    }

    fn meter_snapshot(&self) -> MeterSnapshot {
        return MeterSnapshot::default();
    }

    fn is_lost(&self) -> bool {
        return self.state.lock().expect("state").lost;
    }

    fn take_pulled_out(&mut self) -> bool {
        let mut state = self.state.lock().expect("state");
        return std::mem::take(&mut state.pulled);
    }

    fn take_default_ready(&mut self) -> bool {
        let mut state = self.state.lock().expect("state");
        return std::mem::take(&mut state.default_ready);
    }
}

/// A fake output with a shared state the test keeps.
fn fake_output() -> (Box<dyn SoundOutput>, Arc<Mutex<State>>) {
    let state = Arc::new(Mutex::new(State::default()));
    let output = FakeOutput {
        state: Arc::clone(&state),
    };
    return (Box::new(output), state);
}

/// An opener that answers with a fake output each time and counts its calls.
fn opening_fake(
    calls: Arc<AtomicUsize>,
    refuse: Arc<AtomicBool>,
) -> OpenSoundOutput {
    return Arc::new(move |_worker| {
        calls.fetch_add(1, Ordering::AcqRel);
        if refuse.load(Ordering::Acquire) {
            return Err(OutputError::new("no device".to_string()));
        }
        let (output, _state) = fake_output();
        return Ok(output);
    });
}

/// Run turns at `now` until `done` or a deadline,
/// gathering the notices.
fn turn_until(
    keeper: &mut OutputKeeper,
    now: Instant,
    playing: bool,
    paused: PausedOutput,
    done: impl Fn(&[OutputNotice]) -> bool,
) -> Vec<OutputNotice> {
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut all = Vec::new();
    while !done(&all) {
        assert!(
            Instant::now() < deadline,
            "the keeper did not finish: {all:?}"
        );
        all.extend(keeper.tend_output(now, playing, false, paused));
        std::thread::sleep(Duration::from_millis(1));
    }
    return all;
}

#[test]
fn a_lost_output_is_told_and_a_new_one_is_adopted() {
    let (output, state) = fake_output();
    let mut keeper = OutputKeeper::new(Some(output));
    let calls = Arc::new(AtomicUsize::new(0));
    let now = Instant::now();
    keeper.start_finding(
        opening_fake(Arc::clone(&calls), Arc::new(AtomicBool::new(false))),
        std::thread::current(),
        now,
    );
    let first = turn_until(
        &mut keeper,
        now,
        true,
        PausedOutput::KeepTrying,
        |first_seen| {
            return first_seen
                .iter()
                .any(|notice| return *notice == OutputNotice::Back);
        },
    );
    assert!(first.contains(&OutputNotice::Back));
    assert!(keeper.output().is_some());
    state.lock().expect("state").lost = true;
    let notices = keeper.tend_output(
        now + Duration::from_secs(1),
        true,
        false,
        PausedOutput::KeepTrying,
    );
    assert!(notices.contains(&OutputNotice::Lost));
    assert!(keeper.output().is_none());
    let later = now + Duration::from_secs(1) + sound_output_recovery::SETTLE_AFTER_LOSS;
    let back = turn_until(
        &mut keeper,
        later,
        true,
        PausedOutput::KeepTrying,
        |second_seen| {
            return second_seen
                .iter()
                .any(|notice| return *notice == OutputNotice::Back);
        },
    );
    assert!(back.contains(&OutputNotice::Back));
    assert_eq!(calls.load(Ordering::Acquire), 1);
}

#[test]
fn a_pulled_out_output_asks_the_player_to_pause() {
    let (output, state) = fake_output();
    let mut keeper = OutputKeeper::new(Some(output));
    state.lock().expect("state").pulled = true;
    let notices = keeper.tend_output(Instant::now(), true, false, PausedOutput::KeepTrying);
    assert_eq!(notices, vec![OutputNotice::PauseForPulledOut]);
}

#[test]
fn a_refused_start_is_told_with_its_reason() {
    let mut keeper = OutputKeeper::new(None);
    let now = Instant::now();
    let calls = Arc::new(AtomicUsize::new(0));
    keeper.start_finding(
        opening_fake(Arc::clone(&calls), Arc::new(AtomicBool::new(true))),
        std::thread::current(),
        now,
    );
    let notices = turn_until(&mut keeper, now, true, PausedOutput::KeepTrying, |seen| {
        return seen
            .iter()
            .any(|notice| return matches!(notice, OutputNotice::Told { .. }));
    });
    assert!(notices.contains(&OutputNotice::Told {
        asked: false,
        reason: "no device".to_string(),
    }));
    assert_eq!(calls.load(Ordering::Acquire), 1);
}

#[test]
fn paused_try_once_waits_after_a_refusal_and_keep_trying_tries_again() {
    let mut keeper = OutputKeeper::new(None);
    let now = Instant::now();
    let calls = Arc::new(AtomicUsize::new(0));
    keeper.start_finding(
        opening_fake(Arc::clone(&calls), Arc::new(AtomicBool::new(true))),
        std::thread::current(),
        now,
    );
    turn_until(&mut keeper, now, false, PausedOutput::TryOnce, |seen| {
        return seen
            .iter()
            .any(|notice| return matches!(notice, OutputNotice::Told { .. }));
    });
    assert_eq!(calls.load(Ordering::Acquire), 1);
    let far = now + Duration::from_secs(3600);
    keeper.tend_output(far, false, false, PausedOutput::TryOnce);
    assert_eq!(calls.load(Ordering::Acquire), 1);
    keeper.tend_output(far, false, false, PausedOutput::KeepTrying);
    let deadline = Instant::now() + Duration::from_secs(10);
    while calls.load(Ordering::Acquire) < 2 {
        assert!(
            Instant::now() < deadline,
            "the second attempt did not start"
        );
        std::thread::sleep(Duration::from_millis(1));
    }
    return;
}

#[test]
fn an_output_without_an_opener_drops_the_ring_producer() {
    let (output, state) = fake_output();
    let mut keeper = OutputKeeper::new(Some(output));
    state.lock().expect("state").lost = true;
    let notices = keeper.tend_output(Instant::now(), true, false, PausedOutput::KeepTrying);
    assert_eq!(notices, vec![OutputNotice::RingProducerGone]);
    assert!(keeper.output().is_none());
}

#[test]
fn a_ready_default_is_tried_at_once_and_waits_begin_when_it_fails() {
    let (output, state) = fake_output();
    let mut keeper = OutputKeeper::new(Some(output));
    let calls = Arc::new(AtomicUsize::new(0));
    let refuse = Arc::new(AtomicBool::new(false));
    let now = Instant::now();
    keeper.start_finding(
        opening_fake(Arc::clone(&calls), Arc::clone(&refuse)),
        std::thread::current(),
        now,
    );
    let first = turn_until(&mut keeper, now, true, PausedOutput::KeepTrying, |seen| {
        return seen
            .iter()
            .any(|notice| return *notice == OutputNotice::Back);
    });
    assert!(first.contains(&OutputNotice::Back));
    assert_eq!(calls.load(Ordering::Acquire), 1);

    {
        let mut held = state.lock().expect("state");
        held.lost = true;
        held.default_ready = true;
    }
    let lost_at = now + Duration::from_secs(10);
    let notices = keeper.tend_output(lost_at, true, false, PausedOutput::KeepTrying);
    assert!(notices.contains(&OutputNotice::Lost));
    let back = turn_until(
        &mut keeper,
        lost_at,
        true,
        PausedOutput::KeepTrying,
        |seen| {
            return seen
                .iter()
                .any(|notice| return *notice == OutputNotice::Back);
        },
    );
    assert!(
        back.contains(&OutputNotice::Back),
        "the new default opens without the settle wait"
    );
    assert_eq!(calls.load(Ordering::Acquire), 2);

    refuse.store(true, Ordering::Release);
    {
        let mut held = state.lock().expect("state");
        held.lost = true;
        held.default_ready = true;
    }
    let failed_at = now + Duration::from_secs(20);
    let notices = keeper.tend_output(failed_at, true, false, PausedOutput::KeepTrying);
    assert!(notices.contains(&OutputNotice::Lost));
    let deadline = Instant::now() + Duration::from_secs(10);
    while keeper.is_opening() {
        assert!(
            Instant::now() < deadline,
            "the ready output was tried and refused"
        );
        keeper.tend_output(failed_at, true, false, PausedOutput::KeepTrying);
        std::thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(calls.load(Ordering::Acquire), 3);
    keeper.tend_output(
        failed_at + sound_output_recovery::FIRST_RETRY_WAIT - Duration::from_nanos(1),
        true,
        false,
        PausedOutput::KeepTrying,
    );
    assert_eq!(
        calls.load(Ordering::Acquire),
        3,
        "the waits begin after the refusal"
    );
    let next = failed_at + sound_output_recovery::FIRST_RETRY_WAIT;
    let deadline = Instant::now() + Duration::from_secs(10);
    while calls.load(Ordering::Acquire) < 4 {
        assert!(
            Instant::now() < deadline,
            "the first retry wait was honoured"
        );
        keeper.tend_output(next, true, false, PausedOutput::KeepTrying);
        std::thread::sleep(Duration::from_millis(1));
    }
}
