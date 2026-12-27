//! The room a held picture-bearing file gets on Android,
//! and the files that still get the whole room.

use crate::decode;
use crate::decode::Source;
use crate::read_ahead::ReadAhead;
use monochromatic_file_read_ahead::{
    Drive,
    HeldFile,
    HeldReader,
    PIECE_BYTES,
    Readiness,
    Stamp,
};
use monochromatic_waiting_in_tests::wait_until;
use std::fs::File;
use std::io::{
    Read,
    Seek,
    SeekFrom,
};
use std::path::PathBuf;
use std::time::{
    Duration,
    Instant,
};
use symphonia::core::formats::probe::Hint;
use symphonia::core::io::MediaSource;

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
    let playing = player.play_file(1, file, Some(length));
    let held = playing.held_file().expect("the playing file is held");
    let opened =
        decode::open_media_source_with_held(Box::new(playing), Hint::new(), Some(held.clone()))
            .expect("the file opens");
    return (player, held, opened);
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
    // A room of `room_pieces` pieces keeps `room_pieces - 1` pieces when the file does not fit,
    // so the reader stops one piece short of the stretch.
    wait_until("the film fills its stretch", || {
        return held.held_bytes().saturating_add(2 * PIECE_BYTES) >= expected;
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

/// A drive that serves at 2 MB/s and takes 20 ms for each read.
struct SlowDrive {
    file: File,
    stamp: Stamp,
    per_read: Duration,
    byte_nanos: u128,
}

impl Drive for SlowDrive {
    fn stamp(&mut self) -> std::io::Result<Stamp> {
        return Ok(self.stamp);
    }

    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        let bytes = into.len();
        let nanos = self.per_read.as_nanos() + bytes as u128 * self.byte_nanos;
        std::thread::sleep(Duration::from_nanos(nanos as u64));
        self.file.seek(SeekFrom::Start(offset))?;
        let mut filled = 0;
        while filled < bytes {
            let got = self.file.read(&mut into[filled..])?;
            if got == 0 {
                break;
            }
            filled += got;
        }
        return Ok(filled);
    }
}

/// The decoder's media source over a held reader.
struct SlowMedia(HeldReader);

impl Read for SlowMedia {
    fn read(
        &mut self,
        into: &mut [u8],
    ) -> std::io::Result<usize> {
        return self.0.read(into);
    }
}

impl Seek for SlowMedia {
    fn seek(
        &mut self,
        to: SeekFrom,
    ) -> std::io::Result<u64> {
        return self.0.seek(to);
    }
}

impl MediaSource for SlowMedia {
    fn is_seekable(&self) -> bool {
        return true;
    }

    fn byte_len(&self) -> Option<u64> {
        return self.0.size().ok();
    }
}

/// A film on a 2 MB/s drive with 20 ms per read plays past its 6.5 s stretch without a gap.
#[test]
fn a_film_on_a_slow_drive_plays_without_a_gap() {
    let path = fixture("stretch.webm");
    let file = File::open(&path).expect("the film opens");
    let stamp = Stamp::of(&file.metadata().expect("the film's metadata"));
    let drive = SlowDrive {
        file,
        stamp,
        per_read: Duration::from_millis(20),
        byte_nanos: 500,
    };
    let full_room = 16 * PIECE_BYTES;
    let held = HeldFile::start(
        Box::new(move || return Ok(Box::new(drive) as Box<dyn Drive>)),
        3 * PIECE_BYTES,
        Box::new(|| return Box::new(())),
    );
    held.set_full_room_bytes(full_room);
    let media = SlowMedia(held.leading_reader());
    let mut source =
        decode::open_media_source_with_held(Box::new(media), Hint::new(), Some(held.clone()))
            .expect("the film opens");
    let spec = source.spec();
    let rate = f64::from(spec.rate);
    let channels = usize::from(spec.channels.max(1));
    let start = Instant::now();
    let mut frames = 0_u64;
    let played = |heard: u64| return Duration::from_secs_f64(heard as f64 / rate);
    while played(frames) < Duration::from_secs(8) {
        assert_eq!(
            held.readiness(0),
            Readiness::Ready,
            "the film waits for the drive after {:?}",
            start.elapsed()
        );
        let chunk = source.next_chunk().expect("sound of the film");
        assert!(!chunk.is_empty(), "the film ended early");
        frames += (chunk.len() / channels) as u64;
        let target = played(frames);
        if let Some(wait) = target.checked_sub(start.elapsed()) {
            std::thread::sleep(wait);
        }
    }
    assert!(!held.is_whole(), "the film stays bounded while it plays");
    assert!(held.held_bytes() <= held.room_bytes());
}
