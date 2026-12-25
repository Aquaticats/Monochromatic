//! The mapping of presses to requests.

use std::time::Duration;

use playwire::Event;
use playwire::Repeat;

use super::request_for;
use crate::what_the_app_says_and_hears::NowPlaying;
use crate::what_the_app_says_and_hears::Request;

const DURATION: Duration = Duration::from_secs(200);
const POSITION: Duration = Duration::from_secs(50);

fn last(duration: Option<Duration>) -> NowPlaying {
    return NowPlaying {
        track_number: 1,
        title: "Title".to_string(),
        artist_line: String::new(),
        duration,
        position: POSITION,
        playing: true,
    };
}

#[test]
fn each_button_is_its_request() {
    let pairs = [
        (Event::Play, Request::Play),
        (Event::Pause, Request::Pause),
        (Event::PlayPause, Request::PlayPause),
        (Event::Stop, Request::Stop),
        (Event::Next, Request::Next),
        (Event::Previous, Request::Previous),
        (Event::Raise, Request::Raise),
        (Event::Quit, Request::Quit),
    ];
    for (event, request) in pairs {
        assert_eq!(request_for(&event, &last(None)), Some(request));
    }
}

#[test]
fn a_seek_to_a_place_in_the_track_is_passed_on_and_one_past_its_end_is_dropped() {
    let known = last(Some(DURATION));
    assert_eq!(
        request_for(&Event::SeekTo(DURATION), &known),
        Some(Request::SeekTo(DURATION))
    );
    assert_eq!(
        request_for(&Event::SeekTo(DURATION + Duration::from_millis(1)), &known),
        None
    );
}

#[test]
fn a_relative_seek_starts_from_the_last_published_position() {
    let known = last(Some(DURATION));
    let step = Duration::from_secs(10);
    assert_eq!(
        request_for(&Event::SeekBy(step.as_secs_f64()), &known),
        Some(Request::SeekTo(POSITION + step))
    );
    assert_eq!(
        request_for(&Event::SeekBy(-step.as_secs_f64()), &known),
        Some(Request::SeekTo(POSITION - step))
    );
}

#[test]
fn a_relative_seek_before_the_start_goes_to_the_start() {
    let far = -(POSITION + Duration::from_secs(1)).as_secs_f64();
    assert_eq!(
        request_for(&Event::SeekBy(far), &last(Some(DURATION))),
        Some(Request::SeekTo(Duration::ZERO))
    );
}

#[test]
fn a_relative_seek_past_the_end_is_the_next_track_and_one_to_the_end_is_not() {
    let known = last(Some(DURATION));
    let to_the_end = (DURATION - POSITION).as_secs_f64();
    assert_eq!(
        request_for(&Event::SeekBy(to_the_end), &known),
        Some(Request::SeekTo(DURATION))
    );
    assert_eq!(
        request_for(&Event::SeekBy(to_the_end + 1.0), &known),
        Some(Request::Next)
    );
}

#[test]
fn nothing_is_sought_in_a_track_of_unknown_length_or_by_no_number() {
    assert_eq!(request_for(&Event::SeekTo(POSITION), &last(None)), None);
    assert_eq!(request_for(&Event::SeekBy(1.0), &last(None)), None);
    assert_eq!(
        request_for(&Event::SeekBy(f64::NAN), &last(Some(DURATION))),
        None
    );
}

#[test]
fn what_the_app_does_not_offer_asks_nothing() {
    let events = [
        Event::SetVolume(0.5),
        Event::SetShuffle(true),
        Event::SetRepeat(Repeat::All),
        Event::GoTo("1".to_string()),
        Event::OpenUri("file:///x".to_string()),
    ];
    for event in events {
        assert_eq!(request_for(&event, &last(Some(DURATION))), None);
    }
}
