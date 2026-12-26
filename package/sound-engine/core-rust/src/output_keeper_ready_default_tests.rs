//! Tests of a moved default whose new output is ready at once:
//! the first try goes without the settle wait,
//! and the waits begin when that try is refused.

use std::sync::{
    Arc,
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

use crate::output_keeper::OutputKeeper;
use crate::output_notice::{
    OutputNotice,
    PausedOutput,
};

use super::{
    fake_output,
    opening_fake,
    turn_until,
};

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
    let lost_notices = keeper.tend_output(lost_at, true, false, PausedOutput::KeepTrying);
    assert!(lost_notices.contains(&OutputNotice::Lost));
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
    let failed_notices = keeper.tend_output(failed_at, true, false, PausedOutput::KeepTrying);
    assert!(failed_notices.contains(&OutputNotice::Lost));
    let refusal_deadline = Instant::now() + Duration::from_secs(10);
    while keeper.is_opening() {
        assert!(
            Instant::now() < refusal_deadline,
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
    let retry_deadline = Instant::now() + Duration::from_secs(10);
    while calls.load(Ordering::Acquire) < 4 {
        assert!(
            Instant::now() < retry_deadline,
            "the first retry wait was honoured"
        );
        keeper.tend_output(next, true, false, PausedOutput::KeepTrying);
        std::thread::sleep(Duration::from_millis(1));
    }
}
