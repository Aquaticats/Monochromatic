//! Exercise the player's held-file policy with real container headers.
//! The old time-base arithmetic is tested in the comparison-only previous_clock module.

use super::held_container::{
    limit_picture_room_of_held,
    set_picture_room,
};
use monochromatic_audio_decode::source::MediaSource;
use monochromatic_file_read_ahead::{
    Drive,
    HeldFile,
    PICTURE_AHEAD_SECONDS,
    PIECE_BYTES,
    Stamp,
    picture_room,
};
use std::io::{
    self,
    Cursor,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// A disposable held file with a known stamp.
/// Probes receive their own reader as in the apps.
struct SizedDrive;

impl Drive for SizedDrive {
    fn stamp(&mut self) -> io::Result<Stamp> {
        return Ok(Stamp {
            size: (PIECE_BYTES * 4) as u64,
            modified_nanos: 0,
        });
    }
    fn read_at(
        &mut self,
        offset: u64,
        into: &mut [u8],
    ) -> io::Result<usize> {
        let left = self.stamp()?.size.saturating_sub(offset);
        let count = into.len().min(left as usize);
        into[..count].fill(0);
        return Ok(count);
    }
}

fn held() -> HeldFile {
    let file = HeldFile::start(
        Box::new(|| return Ok(Box::new(SizedDrive))),
        PIECE_BYTES * 4,
        Box::new(|| return Box::new(())),
    );
    let _ = file.reader().size().expect("held source opened");
    return file;
}

/// Build a complete ISO box without relying on the playback implementation.
fn atom(
    kind: &[u8; 4],
    contents: &[u8],
) -> Vec<u8> {
    let header = 2 * size_of::<u32>();
    let mut bytes = ((contents.len() + header) as u32).to_be_bytes().to_vec();
    bytes.extend_from_slice(kind);
    bytes.extend_from_slice(contents);
    return bytes;
}

/// Use the handler and sample entry,
/// independent of whether a frame can be decoded.
fn track(
    kind: &[u8; 4],
    codec: &[u8; 4],
) -> Vec<u8> {
    let handler = atom(b"hdlr", &[&[0; 8][..], kind].concat());
    let mut entries = vec![0; 4];
    entries.extend_from_slice(&1_u32.to_be_bytes());
    entries.extend(atom(codec, &[]));
    let tables = atom(b"stbl", &atom(b"stsd", &entries));
    let media = [handler, atom(b"minf", &tables)].concat();
    return atom(b"trak", &atom(b"mdia", &media));
}

/// Both versions of the movie clock include a time scale.
fn movie(
    version: u8,
    seconds: u32,
    codec: Option<&[u8; 4]>,
) -> Vec<u8> {
    let mut fields = vec![0; if version == 0 { 12 } else { 20 }];
    fields[0] = version;
    fields.extend_from_slice(&1_u32.to_be_bytes());
    if version == 0 {
        fields.extend_from_slice(&seconds.to_be_bytes());
    } else {
        fields.extend_from_slice(&u64::from(seconds).to_be_bytes());
    }
    let mut data = atom(b"mvhd", &fields);
    data.extend(track(b"soun", b"mp4a"));
    if let Some(kind) = codec {
        data.extend(track(b"vide", kind));
    }
    return [atom(b"ftyp", b"isom"), atom(b"moov", &data)].concat();
}

#[test]
fn moving_pictures_are_told_from_still_covers() {
    let file = held();
    let seconds = (PICTURE_AHEAD_SECONDS * 4.0) as u32;
    let full = file.full_room_bytes();
    let smaller = picture_room(file.stamp().expect("stamp").size, f64::from(seconds), full);
    assert!(smaller < full);
    for version in [0, 1] {
        for cover in [
            None,
            Some(b"png "),
            Some(b"jpeg"),
            Some(b"jpe "),
            Some(b"mjpg"),
            Some(b"webp"),
            Some(b"gif "),
        ] {
            limit_picture_room_of_held(
                &file,
                Box::new(Cursor::new(movie(version, seconds, Some(b"vp09")))),
            );
            assert_eq!(file.room_bytes(), smaller);
            limit_picture_room_of_held(
                &file,
                Box::new(Cursor::new(movie(version, seconds, cover))),
            );
            assert_eq!(file.room_bytes(), full);
        }
    }
    set_picture_room(&file, true, Some(f64::from(seconds)));
    assert_eq!(file.room_bytes(), smaller);
    set_picture_room(&file, true, None);
    assert_eq!(file.room_bytes(), full);
    set_picture_room(&file, false, Some(f64::from(seconds)));
    assert_eq!(file.room_bytes(), full);
    file.let_go();
}

/// Fail a read or release the held file from inside that read.
struct Interrupted {
    release: Option<HeldFile>,
    reason: ErrorKind,
}
impl Read for Interrupted {
    fn read(
        &mut self,
        _: &mut [u8],
    ) -> io::Result<usize> {
        if let Some(file) = &self.release {
            file.let_go();
        }
        return Err(self.reason.into());
    }
}
impl Seek for Interrupted {
    fn seek(
        &mut self,
        _: SeekFrom,
    ) -> io::Result<u64> {
        return Err(self.reason.into());
    }
}
impl MediaSource for Interrupted {
    fn is_seekable(&self) -> bool {
        return true;
    }
    fn byte_len(&self) -> Option<u64> {
        return None;
    }
}

#[test]
fn cancellation_or_release_during_a_probe_preserves_the_current_room() {
    let file = held();
    let room = file.full_room_bytes() / 2;
    file.set_room_bytes(room);
    limit_picture_room_of_held(
        &file,
        Box::new(Interrupted {
            release: None,
            reason: ErrorKind::WouldBlock,
        }),
    );
    assert_eq!(file.room_bytes(), room);
    limit_picture_room_of_held(
        &file,
        Box::new(Interrupted {
            release: None,
            reason: ErrorKind::InvalidData,
        }),
    );
    assert_eq!(file.room_bytes(), file.full_room_bytes());
    file.set_room_bytes(room);
    limit_picture_room_of_held(
        &file,
        Box::new(Interrupted {
            release: Some(file.clone()),
            reason: ErrorKind::Other,
        }),
    );
    assert!(file.is_spent());
    assert_eq!(file.room_bytes(), room);
    limit_picture_room_of_held(&file, Box::new(Cursor::new(b"RIFFaudio".to_vec())));
    assert_eq!(file.room_bytes(), room);
}
