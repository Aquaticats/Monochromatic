//! A joined file plays the first recording only,
//! including when the same recording was appended to itself.
//! Check the shared dispatch used by both players.

use super::page::Page;
use crate::playback::{
    Access,
    Opened,
    Track,
};
use std::io::{
    self,
    Cursor,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

const OPUS: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.opus");
const CROPPED: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/offset.opus");
const MORE_OPUS: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/seek.opus");
const VORBIS: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone.ogg");
const MORE_VORBIS: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/seek.ogg");
const FLAC: &[u8] = include_bytes!("../../../music-player/desktop-app/fixture/tone-flac.oga");

/// Returning the original input would lose the first recording.
fn open(
    bytes: &[u8],
    access: Access,
) -> Box<Track<Cursor<&[u8]>>> {
    let Opened::Ready(source) = Opened::open(Cursor::new(bytes), access).expect("read") else {
        panic!("verified Ogg recording declined");
    };
    return source;
}

/// Compare packet boundaries as well as the entire remaining waveform.
fn remaining(
    original: &mut Track<Cursor<&[u8]>>,
    player: &mut Track<Cursor<&[u8]>>,
) -> usize {
    let mut frames = 0;
    loop {
        let expected = original.next_chunk().expect("original");
        let block = player.next_chunk().expect("first recording");
        assert!(block == expected);
        if block.is_empty() {
            return frames;
        }
        frames += block.len() / usize::from(player.channels());
    }
}

/// Include rewinding from the first recording's exact end.
fn compare(
    first: &[u8],
    joined: &[u8],
    access: Access,
) {
    let mut original = open(first, access);
    let mut player = open(joined, access);
    assert_eq!(player.rate(), original.rate());
    assert_eq!(player.channels(), original.channels());
    assert_eq!(player.duration_secs(), original.duration_secs());
    let frames = remaining(&mut original, &mut player);
    assert!(frames > 0);
    let rate = f64::from(player.rate());
    assert_eq!(player.duration_secs(), frames as f64 / rate);
    for target in [frames, frames - 1, frames / 2, 0] {
        let seconds = target as f64 / rate;
        original.seek_seconds(seconds).expect("control seek");
        player
            .seek_seconds(seconds)
            .expect("seek within first recording");
        assert_eq!(remaining(&mut original, &mut player), frames - target);
    }
}

#[test]
fn joined_recordings_keep_the_first_duration_trims_and_seek_clock() {
    for (first, following) in [
        (OPUS, MORE_OPUS),
        (CROPPED, VORBIS),
        (MORE_OPUS, FLAC),
        (VORBIS, MORE_VORBIS),
        (MORE_VORBIS, OPUS),
        (FLAC, VORBIS),
    ] {
        let serial = |mut bytes: &[u8]| return Page::read(&mut bytes).expect("header").serial;
        assert_ne!(serial(first), serial(following));
        for joined in [[first, first].concat(), [first, following].concat()] {
            compare(first, &joined, Access::Complete);
            compare(first, &joined, Access::Held);
        }
    }
}

#[test]
fn a_second_recording_must_begin_at_the_join_and_end_without_junk() {
    let mut broken = MORE_VORBIS.to_vec();
    *broken.last_mut().expect("final page") ^= 1;
    let mut missing_beginning = MORE_VORBIS;
    Page::read(&mut missing_beginning).expect("skip first header");
    for suffix in [
        [b"extra".as_slice(), MORE_VORBIS].concat(),
        [MORE_VORBIS, b"extra"].concat(),
        MORE_VORBIS[..MORE_VORBIS.len() - 1].to_vec(),
        broken,
        missing_beginning.to_vec(),
    ] {
        let prefix = b"prefix";
        let mut input = Cursor::new([prefix.as_slice(), OPUS, &suffix].concat());
        input.set_position(prefix.len() as u64);
        let Opened::Other(returned) = Opened::open(input, Access::Complete).expect("decline")
        else {
            panic!("unverified tail accepted");
        };
        assert_eq!(returned.position(), prefix.len() as u64);
    }
}

/// Cancellation while checking a join must reach the caller.
struct CancelAtJoin(Cursor<Vec<u8>>);

impl Read for CancelAtJoin {
    fn read(
        &mut self,
        target: &mut [u8],
    ) -> io::Result<usize> {
        if self.0.position() == OPUS.len() as u64 {
            return Err(io::Error::from(ErrorKind::ConnectionAborted));
        }
        return self.0.read(target);
    }
}

impl Seek for CancelAtJoin {
    fn seek(
        &mut self,
        position: SeekFrom,
    ) -> io::Result<u64> {
        return self.0.seek(position);
    }
}

#[test]
fn cancellation_during_chain_validation_is_not_a_format_mismatch() {
    let input = CancelAtJoin(Cursor::new([OPUS, VORBIS].concat()));
    let Err(error) = Opened::open(input, Access::Complete) else {
        panic!("cancelled read treated as a completed probe");
    };
    assert_eq!(error.kind(), ErrorKind::ConnectionAborted);
}
