//! Tests of what counts as pulled out;
//! the points in time are handed in.

use super::{
    OutputWatch,
    Plugged,
    SETTLE_BEFORE_VERDICT,
    Verdict,
};
use std::time::Instant;

/// The numbers of the made-up sound system.
const PLAYER: u32 = 1;
const HEADPHONE_SINK: u32 = 2;
const SPEAKER_SINK: u32 = 3;
const CARD: u32 = 4;
const SESSION: u32 = 5;
const LINK: u32 = 6;
const PLACE: u32 = 0;

/// A stream playing into a sink of its own that no device holds,
/// beside another sink.
fn into_a_lone_sink() -> OutputWatch {
    let mut watch = OutputWatch::default();
    watch.session_is(SESSION);
    watch.sink_is(HEADPHONE_SINK, None, None);
    watch.sink_is(SPEAKER_SINK, None, None);
    watch.linked(LINK, PLAYER, HEADPHONE_SINK);
    watch.own_node_is(PLAYER);
    return watch;
}

/// A stream playing into a card's sink,
/// on its route `headphones`,
/// with nothing plugged in since the start.
fn into_a_card(start: Instant) -> OutputWatch {
    let mut watch = OutputWatch::default();
    watch.session_is(SESSION);
    watch.device_is(CARD);
    watch.sink_is(HEADPHONE_SINK, Some(CARD), None);
    watch.sink_is(HEADPHONE_SINK, None, Some(PLACE));
    watch.route_listed(CARD, "headphones", Plugged::Yes, start);
    watch.route_listed(CARD, "speakers", Plugged::Unknown, start);
    watch.route_in_use(CARD, PLACE, "headphones");
    watch.own_node_is(PLAYER);
    watch.linked(LINK, PLAYER, HEADPHONE_SINK);
    return watch;
}

/// The verdict once the system had its time.
fn settled(
    watch: &mut OutputWatch,
    since: Instant,
) -> Option<Verdict> {
    assert_eq!(
        watch.verdict(since + SETTLE_BEFORE_VERDICT / 2),
        None,
        "too early for a verdict"
    );
    return watch.verdict(since + SETTLE_BEFORE_VERDICT);
}

#[test]
fn a_sink_that_goes_while_it_plays_was_pulled_out() {
    let now = Instant::now();
    let mut watch = into_a_lone_sink();
    watch.removed(HEADPHONE_SINK, now);
    // The link goes and the session manager links the stream to the other sink.
    watch.removed(LINK, now);
    watch.linked(LINK + 1, PLAYER, SPEAKER_SINK);
    assert!(watch.in_doubt(), "silent from the moment the sink went");
    assert_eq!(settled(&mut watch, now), Some(Verdict::PulledOut));
    assert_eq!(
        watch.verdict(now + SETTLE_BEFORE_VERDICT * 2),
        None,
        "a verdict is given once"
    );
}

#[test]
fn a_stream_moved_by_a_person_raises_no_doubt_when_the_old_sink_goes_later() {
    let now = Instant::now();
    let mut watch = into_a_lone_sink();
    watch.removed(LINK, now);
    watch.linked(LINK + 1, PLAYER, SPEAKER_SINK);
    watch.removed(HEADPHONE_SINK, now);
    assert!(!watch.in_doubt());
}

#[test]
fn a_new_sink_and_the_loss_of_an_unused_one_raise_no_doubt() {
    let now = Instant::now();
    let mut watch = into_a_lone_sink();
    watch.sink_is(SPEAKER_SINK + 1, None, None);
    watch.removed(SPEAKER_SINK, now);
    assert!(!watch.in_doubt());
}

#[test]
fn a_session_manager_that_goes_with_the_sinks_is_a_restart() {
    let now = Instant::now();
    let mut later = into_a_lone_sink();
    later.removed(HEADPHONE_SINK, now);
    later.removed(SESSION, now);
    assert_eq!(settled(&mut later, now), Some(Verdict::StillThere));
    let mut first = into_a_lone_sink();
    first.removed(SESSION, now);
    first.removed(HEADPHONE_SINK, now);
    assert_eq!(settled(&mut first, now), Some(Verdict::StillThere));
    let mut anew = into_a_lone_sink();
    anew.removed(HEADPHONE_SINK, now);
    anew.removed(SESSION, now);
    anew.session_is(SESSION + 10);
    assert_eq!(settled(&mut anew, now), Some(Verdict::StillThere));
}

#[test]
fn a_device_that_goes_with_its_sink_was_pulled_out() {
    let now = Instant::now();
    let mut watch = into_a_card(now);
    watch.removed(HEADPHONE_SINK, now);
    watch.removed(CARD, now);
    assert_eq!(settled(&mut watch, now), Some(Verdict::PulledOut));
}

#[test]
fn a_device_that_stays_with_the_route_plugged_only_changed_its_profile() {
    let now = Instant::now();
    let mut watch = into_a_card(now);
    watch.removed(HEADPHONE_SINK, now);
    assert_eq!(settled(&mut watch, now), Some(Verdict::StillThere));
}

#[test]
fn a_screen_that_goes_empties_its_route_and_its_sink() {
    let now = Instant::now();
    let mut watch = into_a_card(now);
    watch.removed(HEADPHONE_SINK, now);
    watch.route_listed(CARD, "headphones", Plugged::No, now);
    assert_eq!(settled(&mut watch, now), Some(Verdict::PulledOut));
}

#[test]
fn a_plug_pulled_from_the_jack_empties_the_route_that_played() {
    let now = Instant::now();
    let mut watch = into_a_card(now);
    watch.route_listed(CARD, "headphones", Plugged::No, now);
    // The session manager turns the card to the speakers.
    watch.route_in_use(CARD, PLACE, "speakers");
    assert!(watch.in_doubt());
    assert_eq!(settled(&mut watch, now), Some(Verdict::PulledOut));
}

#[test]
fn a_route_in_use_that_is_already_empty_is_not_taken_for_the_one_that_played() {
    let now = Instant::now();
    let mut watch = into_a_card(now);
    watch.route_listed(CARD, "line", Plugged::No, now);
    watch.route_in_use(CARD, PLACE, "line");
    watch.route_listed(CARD, "headphones", Plugged::No, now);
    assert!(watch.in_doubt());
}

#[test]
fn headphones_plugged_in_empty_the_speakers_in_either_order_without_a_pause() {
    let start = Instant::now();
    let now = start + SETTLE_BEFORE_VERDICT * 4;
    for plug_first in [true, false] {
        let mut watch = into_a_card(start);
        watch.route_listed(CARD, "headphones", Plugged::No, start);
        assert_eq!(settled(&mut watch, start), Some(Verdict::PulledOut));
        watch.route_listed(CARD, "speakers", Plugged::Unknown, start);
        watch.route_in_use(CARD, PLACE, "speakers");
        if plug_first {
            watch.route_listed(CARD, "headphones", Plugged::Yes, now);
            watch.route_listed(CARD, "speakers", Plugged::No, now);
        } else {
            watch.route_listed(CARD, "speakers", Plugged::No, now);
            watch.route_listed(CARD, "headphones", Plugged::Yes, now);
        }
        assert!(!watch.in_doubt(), "plug first: {plug_first}");
    }
}

#[test]
fn a_route_nobody_played_on_raises_no_doubt() {
    let now = Instant::now();
    let mut watch = into_a_card(now);
    watch.route_listed(CARD, "line", Plugged::Yes, now);
    watch.route_listed(CARD, "line", Plugged::No, now);
    watch.route_listed(CARD + 1, "headphones", Plugged::Yes, now);
    watch.route_listed(CARD + 1, "headphones", Plugged::No, now);
    assert!(!watch.in_doubt());
}

#[test]
fn a_sink_given_up_for_a_new_plug_raises_no_doubt_and_no_silence() {
    let start = Instant::now();
    let now = start + SETTLE_BEFORE_VERDICT * 4;
    let mut watch = into_a_card(start);
    watch.route_listed(CARD, "screen", Plugged::No, start);
    watch.route_listed(CARD, "screen", Plugged::Yes, now);
    watch.removed(HEADPHONE_SINK, now);
    assert!(!watch.in_doubt());
}

#[test]
fn a_stream_playing_to_a_sink_again_forgets_the_old_doubt() {
    let now = Instant::now();
    let mut watch = into_a_card(now);
    watch.route_listed(CARD, "headphones", Plugged::No, now);
    assert!(watch.in_doubt());
    watch.forget_doubt();
    assert!(!watch.in_doubt());
    assert_eq!(watch.verdict(now + SETTLE_BEFORE_VERDICT * 2), None);
}
