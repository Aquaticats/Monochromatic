//! Tests of the room a picture-bearing file gets ahead of its place.

use super::{
    PICTURE_AHEAD_SECONDS,
    picture_room,
};

#[test]
fn a_film_keeps_only_its_stretch_ahead() {
    let room = 100 * 1024 * 1024_usize;
    let seconds = 1000.0;
    let file_bytes = 1000 * 1024 * 1024_u64;
    let bytes_per_second = file_bytes as f64 / seconds;
    let expected = (bytes_per_second * PICTURE_AHEAD_SECONDS).ceil() as usize;
    assert_eq!(picture_room(file_bytes, seconds, room), expected);
}

#[test]
fn a_short_file_or_a_stretch_larger_than_the_room_keeps_the_whole_room() {
    let room = 4 * 1024 * 1024_usize;
    assert_eq!(picture_room(40 * 1024, 1.0, room), room);
    assert_eq!(picture_room(100 * 1024 * 1024, 1.0, room), room);
}

#[test]
fn an_unknown_or_bad_duration_keeps_the_whole_room() {
    let room = 1024 * 1024_usize;
    for duration in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(picture_room(10_000_000, duration, room), room);
    }
}
