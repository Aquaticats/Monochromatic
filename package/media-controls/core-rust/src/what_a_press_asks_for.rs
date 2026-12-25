//! Which request a press in the system's controls stands for.

/// Imports the type of a length of time.
/// What:
///     `Duration` is the standard library's length of time,
/// never negative.
/// Why:
///     Positions are spans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `number` of milliseconds.
/// ```
use std::time::Duration;

/// Imports the events of the media controls library.
/// What:
///     `playwire` is a small library that speaks the media controls of Linux,
///     Windows and macOS behind one set of types.
/// `Event` is its "the person pressed something".
/// Why:
///     This file turns each event into a request of this crate,
/// so no app names `playwire`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MediaSessionAction } from 'lib.dom';
/// ```
use playwire::Event;

/// Imports the record of one publication.
/// What:
///     What the app published last.
/// Why:
///     A relative seek starts from its position,
/// and its length bounds every seek.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { NowPlaying } from './what_the_app_says_and_hears.ts';
/// ```
use crate::what_the_app_says_and_hears::NowPlaying;
/// Imports what the app can be asked for.
/// What:
///     The crate's own `Request`.
/// Why:
///     It is what this file answers with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Request } from './what_the_app_says_and_hears.ts';
/// ```
use crate::what_the_app_says_and_hears::Request;

/// What:
///     `Option<Request>` is "a request,
///     or nothing";
///     `None` is the nothing and `Some(..)` the value.
///     `&Event` borrows the event.
///     `match` picks the arm of the case the event is.
///     `_` is every case not listed.
/// Why:
///     Nothing is asked of the app for what it does not offer:
///     shuffle,
///     repeat,
///     volume,
///     opening an address,
///     and a seek in a track of unknown length or past its end.
///     A relative seek past the end is the next track,
///     as MPRIS asks:
///     <https://specifications.freedesktop.org/mpris-spec/latest/Player_Interface.html#Method:Seek>
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requestFor(event: Event, last: NowPlaying): Request | undefined
/// ```
pub(crate) fn request_for(
    event: &Event,
    last: &NowPlaying,
) -> Option<Request> {
    return match event {
        Event::Play => Some(Request::Play),
        Event::Pause => Some(Request::Pause),
        Event::PlayPause => Some(Request::PlayPause),
        Event::Stop => Some(Request::Stop),
        Event::Next => Some(Request::Next),
        Event::Previous => Some(Request::Previous),
        Event::Raise => Some(Request::Raise),
        Event::Quit => Some(Request::Quit),
        // `?` leaves the function with `None` when the length is unknown.
        // `*position` reads the value behind the borrow.
        Event::SeekTo(position) => {
            if *position > last.duration? {
                return None;
            }
            Some(Request::SeekTo(*position))
        }
        Event::SeekBy(seconds) => seek_by(*seconds, last),
        _ => None,
    };
}

/// What:
///     `Duration::try_from_secs_f64` answers an error for a number that is none,
///     is negative or is too large,
///     and `.ok()` turns the error into "nothing".
/// Why:
///     A position the system hands over as a number,
///     or nothing when it is no position.
///     On the Mac this crate reads it itself (`the_position_command_of_the_mac`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function askedPosition(seconds: number): number | undefined
/// ```
#[cfg(any(test, target_os = "macos"))]
pub(crate) fn asked_position(seconds: f64) -> Option<Duration> {
    return Duration::try_from_secs_f64(seconds).ok();
}

/// What:
///     `f64` is a number with a fraction,
///     as TS's `number`.
///     `Duration::try_from_secs_f64` makes a span of it and answers an error,
///     instead of ending the program,
///     for a number that is not one,
///     is negative or is too large;
///     `.ok()?` turns the error into leaving with `None`.
/// Why:
///     A move forward or back by some seconds,
///     from the last published position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function seekBy(seconds: number, last: NowPlaying): Request | undefined
/// ```
fn seek_by(
    seconds: f64,
    last: &NowPlaying,
) -> Option<Request> {
    let duration = last.duration?;
    // `abs` drops the sign, which the direction below reads instead.
    let offset = Duration::try_from_secs_f64(seconds.abs()).ok()?;
    if seconds < 0.0 {
        // `saturating_sub` stops at zero, the start of the track.
        return Some(Request::SeekTo(last.position.saturating_sub(offset)));
    }
    let target = last.position.saturating_add(offset);
    if target > duration {
        return Some(Request::Next);
    }
    return Some(Request::SeekTo(target));
}

/// What:
///     The test file beside this one,
///     compiled only for tests.
/// Why:
///     The mapping is tested without a system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // what_a_press_asks_for.unit.test.ts
/// ```
#[cfg(test)]
#[path = "what_a_press_asks_for_tests.rs"]
mod tests;
