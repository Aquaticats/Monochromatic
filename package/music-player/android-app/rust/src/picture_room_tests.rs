//! The room a held picture-bearing file gets on Android,
//! and the files that still get the whole room.

use crate::decode;
use crate::decode::Source;
use crate::read_ahead::ReadAhead;
use monochromatic_file_read_ahead::PIECE_BYTES;
use monochromatic_waiting_in_tests::wait_until;
use std::fs::File;
use std::path::PathBuf;
use std::time::Duration;
use symphonia::core::formats::probe::Hint;

/// A fixture beside the desktop fixtures both crates test.
fn fixture(name: &str) -> PathBuf {
    return std::path::Path::new(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../desktop-app/fixture"
    ))
    .join(name);
}

/// Starts a held file through the engine's own open path and opens its decoder.
fn played_to_open(
    path: &PathBuf
) -> (
    ReadAhead,
    monochromatic_file_read_ahead::HeldFile,
    Box<dyn Source>,
) {
    let file = File::open(path).expect("the fixture opens");
    let length = file.metadata().expect("the fixture's size").len();
    let mut player = ReadAhead::default();
    player.set_room(16 * PIECE_BYTES);
    let source = player.play_file(1, file, Some(length));
    let held = source.held_file().expect("the playing file is held");
    let source =
        decode::open_media_source_with_held(Box::new(source), Hint::new(), Some(held.clone()))
            .expect("the file opens");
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
