//! Tests of the two message orders Windows can give when a headset is pulled:
//! a moved default first and the old device gone within the settling time,
//! the old device gone first,
//! and a default the person changed while the old device stays listed.

use std::time::{
    Duration,
    Instant,
};

use sound_output_recovery::SETTLE_AFTER_LOSS;

use super::Rig;

/// A player with a track playing on one output.
fn playing_rig(tag: &str) -> (Rig, Instant) {
    let mut rig = Rig::new(tag, true);
    let start = Instant::now();
    rig.start(start);
    rig.play();
    rig.told.lock().expect("the sink is not poisoned").clear();
    return (rig, start);
}

/// Whether the output now open was told to play.
fn output_is_playing(rig: &Rig) -> bool {
    return rig.room.lock().expect("the room is not poisoned").playing;
}

#[test]
fn a_new_default_then_the_headset_gone_within_the_settle_pauses_and_plays_no_sound() {
    let (mut rig, start) = playing_rig("order-default-first");
    // The moved default arrives first: the old device is still listed.
    rig.unplug(true);
    let lost_at = start + Duration::from_secs(60);
    rig.controller.tend_sound_output(lost_at);
    assert!(
        rig.controller.audio.is_playing(),
        "the move is not yet a pull"
    );
    assert_eq!(rig.told(), ["lost"]);
    // The headset goes within the settling time.
    rig.room
        .lock()
        .expect("the room is not poisoned")
        .old_output_gone = true;
    rig.answered(lost_at + SETTLE_AFTER_LOSS - Duration::from_millis(1));
    assert_eq!(rig.asked(), 1, "the settle time is left to pass");
    rig.answered(lost_at + SETTLE_AFTER_LOSS);
    assert!(!rig.controller.audio.is_playing(), "paused");
    assert_eq!(
        rig.asked(),
        1,
        "no new output is opened on the pulled headset"
    );
    // The next turn after the pause opens the other output paused, so it makes no sound.
    rig.answered(lost_at + SETTLE_AFTER_LOSS);
    assert_eq!(rig.asked(), 2);
    assert!(!rig.controller.audio.is_playing(), "stays paused");
    assert!(
        !output_is_playing(&rig),
        "the other output is not told to play"
    );
}

#[test]
fn the_headset_gone_then_a_new_default_pauses_at_once() {
    let (mut rig, start) = playing_rig("order-pull-first");
    rig.room.lock().expect("the room is not poisoned").pulled = true;
    rig.unplug(true);
    let lost_at = start + Duration::from_secs(60);
    rig.controller.tend_sound_output(lost_at);
    assert!(!rig.controller.audio.is_playing(), "paused");
    assert_eq!(rig.told(), Vec::<&str>::new());
    rig.answered(lost_at + SETTLE_AFTER_LOSS);
    assert!(!rig.controller.audio.is_playing(), "stays paused");
    assert!(
        !output_is_playing(&rig),
        "the other output is not told to play"
    );
}

#[test]
fn a_default_the_person_changed_goes_on_playing() {
    let (mut rig, start) = playing_rig("order-person-moved");
    rig.unplug(true);
    let lost_at = start + Duration::from_secs(60);
    rig.controller.tend_sound_output(lost_at);
    assert!(rig.controller.audio.is_playing(), "the music goes on");
    rig.answered(lost_at + SETTLE_AFTER_LOSS);
    assert!(rig.controller.audio.is_playing(), "still playing");
    assert!(output_is_playing(&rig), "the new default is told to play");
}
