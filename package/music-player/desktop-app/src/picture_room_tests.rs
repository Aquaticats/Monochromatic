//! The room a held picture-bearing file gets,
//! and the files that still get the whole room.

use crate::decode;
use crate::read_ahead::ReadAhead;
use crate::test_fixture::fixture;
use monochromatic_file_read_ahead::PIECE_BYTES;
use monochromatic_waiting_in_tests::wait_until;
use std::time::Duration;

/// Opens the held file through the player's own path and decoder open.
fn played_to_open(
    path: &std::path::Path
) -> (
    ReadAhead,
    monochromatic_file_read_ahead::HeldFile,
    Box<dyn crate::decode::Source>,
) {
    let mut player = ReadAhead::default();
    let held = player
        .play_checked(path, None)
        .expect("the held file starts");
    let source = decode::open_heard(path, held.clone()).expect("the file opens");
    return (player, held, source);
}

/// A film stops at its stretch and is not held whole.
#[test]
fn a_film_stops_at_its_stretch() {
    let path = fixture("stretch.webm");
    let (_player, held, mut source) = played_to_open(&path);
    let size = std::fs::metadata(&path).expect("the fixture").len();
    let duration = source.spec().duration_secs;
    assert!(duration > 0.0, "the fixture has a length");
    let expected =
        monochromatic_file_read_ahead::picture_room(size, duration, held.full_room_bytes());
    assert_eq!(
        held.room_bytes(),
        expected,
        "the room is the film's stretch"
    );
    assert!(
        expected < held.full_room_bytes(),
        "the stretch is under the room"
    );
    wait_until("the film fills its stretch", || {
        return held.held_bytes().saturating_add(PIECE_BYTES) >= expected;
    });
    std::thread::sleep(Duration::from_millis(50));
    assert!(!held.is_whole(), "a film is not kept whole");
    assert!(
        held.held_bytes() <= expected,
        "the film goes no farther than its stretch"
    );
    assert!(!source.next_chunk().expect("the first sound").is_empty());
    source.seek(5.0).expect("seek into the film");
    assert!(
        !source.next_chunk().expect("sound after a seek").is_empty(),
        "playing goes on past the first stretch"
    );
    assert!(!held.is_spent(), "the film stays usable as it goes on");
    assert!(!held.is_whole(), "playing does not make it whole");
    assert!(held.held_bytes() <= expected, "the stretch stays the bound");
}

/// A song with an attached cover keeps the whole room and is held whole.
#[test]
fn a_song_with_a_cover_is_held_whole() {
    let path = fixture("tone-cover.m4a");
    let (_player, held, _source) = played_to_open(&path);
    let size = std::fs::metadata(&path).expect("the fixture").len();
    assert!(
        held.full_room_bytes() as u64 > size,
        "the test room holds the song"
    );
    assert_eq!(
        held.room_bytes(),
        held.full_room_bytes(),
        "the cover takes no room from the song"
    );
    wait_until("the song with its cover is whole", || {
        return held.is_whole();
    });
}
