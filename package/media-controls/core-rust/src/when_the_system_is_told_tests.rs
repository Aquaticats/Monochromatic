//! The publication rules,
//! with a clock the tests set:
//! every moment is one start plus a span.

use std::time::Duration;
use std::time::Instant;

use super::JUMP;
use super::LINUX_REFRESH;
use super::Publication;
use super::Telling;
use super::WINDOWS_REFRESH;
use super::refresh_of_this_system;
use crate::what_the_app_says_and_hears::NowPlaying;

/// Less than any step a rule distinguishes.
const BIT: Duration = Duration::from_millis(1);

fn playing_at(position: Duration) -> NowPlaying {
    return NowPlaying {
        track_number: 1,
        title: "Title".to_string(),
        artist_line: "Folder".to_string(),
        duration: Some(position + Duration::from_secs(600)),
        position,
        playing: true,
    };
}

/// A system told of a track one minute in,
/// playing,
/// at `start`.
fn told_one_minute_in(
    refresh: Option<Duration>,
    start: Instant,
) -> (Telling, NowPlaying) {
    let now_playing = NowPlaying {
        duration: Some(Duration::from_secs(600)),
        ..playing_at(Duration::from_secs(60))
    };
    let mut telling = Telling::new(refresh);
    telling.remember(Publication {
        at: start,
        now_playing: now_playing.clone(),
    });
    return (telling, now_playing);
}

fn at(
    telling: &Telling,
    at: Instant,
    now_playing: &NowPlaying,
) -> Vec<NowPlaying> {
    return telling.what_to_tell(&Publication {
        at,
        now_playing: now_playing.clone(),
    });
}

#[test]
fn the_first_publication_is_told() {
    let first = playing_at(Duration::from_secs(3));
    assert_eq!(at(&Telling::new(None), Instant::now(), &first), vec![first]);
}

#[test]
fn another_track_text_length_or_playing_is_told_at_once() {
    let start = Instant::now();
    let (telling, told) = told_one_minute_in(None, start);
    let changes = [
        NowPlaying {
            track_number: 2,
            ..told.clone()
        },
        NowPlaying {
            title: "Other".to_string(),
            ..told.clone()
        },
        NowPlaying {
            artist_line: "Elsewhere".to_string(),
            ..told.clone()
        },
        NowPlaying {
            duration: None,
            ..told.clone()
        },
        NowPlaying {
            playing: false,
            ..told.clone()
        },
    ];
    for changed in changes {
        assert_eq!(at(&telling, start, &changed), vec![changed]);
    }
}

#[test]
fn a_position_where_playing_brings_it_is_not_told_without_a_pace() {
    let start = Instant::now();
    let (telling, told) = told_one_minute_in(None, start);
    let hour = Duration::from_secs(300);
    let later = NowPlaying {
        position: told.position + hour,
        ..told
    };
    assert_eq!(at(&telling, start + hour, &later), Vec::new());
}

#[test]
fn a_jump_of_two_seconds_either_way_is_told_with_where_the_track_would_have_been_first() {
    let start = Instant::now();
    let (telling, told) = told_one_minute_in(None, start);
    let since = Duration::from_millis(900);
    let expected = told.position + since;
    for position in [expected + JUMP, expected - JUMP] {
        let jumped = NowPlaying {
            position,
            ..told.clone()
        };
        let before = NowPlaying {
            position: expected,
            ..jumped.clone()
        };
        assert_eq!(at(&telling, start + since, &jumped), vec![before, jumped]);
    }
    for position in [expected + JUMP - BIT, expected - JUMP + BIT] {
        let near = NowPlaying {
            position,
            ..told.clone()
        };
        assert_eq!(at(&telling, start + since, &near), Vec::new());
    }
}

#[test]
fn the_expected_position_stops_at_the_end_of_the_track() {
    let start = Instant::now();
    let (telling, told) = told_one_minute_in(None, start);
    let at_the_end = NowPlaying {
        position: told.duration.expect("the track has a length"),
        ..told
    };
    let long = Duration::from_secs(100_000);
    assert_eq!(at(&telling, start + long, &at_the_end), Vec::new());
}

#[test]
fn a_paused_position_is_told_whenever_it_moved_and_never_otherwise() {
    let start = Instant::now();
    let mut telling = Telling::new(Some(LINUX_REFRESH));
    let paused = NowPlaying {
        playing: false,
        ..playing_at(Duration::from_secs(60))
    };
    telling.remember(Publication {
        at: start,
        now_playing: paused.clone(),
    });
    let long = Duration::from_secs(100);
    assert_eq!(at(&telling, start + long, &paused), Vec::new());
    let nudged = NowPlaying {
        position: paused.position + BIT,
        ..paused
    };
    assert_eq!(at(&telling, start + BIT, &nudged), vec![nudged]);
}

#[test]
fn a_playing_position_is_told_at_the_pace_of_the_system() {
    for refresh in [LINUX_REFRESH, WINDOWS_REFRESH] {
        let start = Instant::now();
        let (telling, told) = told_one_minute_in(Some(refresh), start);
        let early = NowPlaying {
            position: told.position + refresh - BIT,
            ..told.clone()
        };
        assert_eq!(at(&telling, start + refresh - BIT, &early), Vec::new());
        let due = NowPlaying {
            position: told.position + refresh,
            ..told
        };
        assert_eq!(at(&telling, start + refresh, &due), vec![due]);
    }
}

#[test]
fn the_pace_is_that_of_the_running_system() {
    let expected = if cfg!(target_os = "macos") {
        None
    } else if cfg!(windows) {
        Some(WINDOWS_REFRESH)
    } else {
        Some(LINUX_REFRESH)
    };
    assert_eq!(refresh_of_this_system(), expected);
}
