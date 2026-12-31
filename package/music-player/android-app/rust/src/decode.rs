//! The Android player,
//! the file probe and both peak readers use the shared
//! in-process Rust decoders.
//! A source keeps exactly one descriptor or held
//! reader,
//! including after a seek.
//! Providers need not supply a file name.

use crate::error::PlayerError;
use monochromatic_audio_decode::{
    playback::{
        Opened,
        Track,
    },
    source::{
        MediaSource,
        prepare,
    },
};
use monochromatic_file_read_ahead::HeldFile;
use std::{
    fs::File,
    io::Cursor,
    os::fd::{
        BorrowedFd,
        RawFd,
    },
    path::Path,
};

/// Output before mixing.
/// A zero duration means that the end is not known yet.
#[derive(Clone, Copy, Debug)]
pub struct AudioSpec {
    pub rate: u32,
    pub channels: u16,
    pub duration_secs: f64,
}

/// The worker and meter consume interleaved float samples,
/// an empty vector
/// for EOF,
/// or the source error if playback cannot continue.
pub trait Source: Send {
    fn spec(&self) -> AudioSpec;
    fn next_chunk(&mut self) -> Result<Vec<f32>, PlayerError>;
    fn seek(
        &mut self,
        secs: f64,
    ) -> Result<(), PlayerError>;
}

#[path = "decode_from_bytes.rs"]
mod from_bytes;

type AndroidTrack = Track<Box<dyn MediaSource>>;

/// What:
/// Open one byte source by its contents,
/// independent of the extension.
/// Why:
/// An Android document provider can hand the app an unnamed descriptor
/// or a pipe.
/// Read failures,
/// including cancellation,
/// must stop this probe.
/// In TypeScript,
/// `return decoder.open(prepare(file, { partial }))`.
fn open_track(
    source: Box<dyn MediaSource>,
    held: Option<&HeldFile>,
) -> Result<Box<AndroidTrack>, PlayerError> {
    let partial = held.is_some_and(|file| return !file.is_whole());
    let (input, access) = prepare(source, partial);
    let Opened::Ready(mut track) = Opened::open(input, access)? else {
        return Err(PlayerError::no_audio_track());
    };
    if let Some(file) = held {
        // A small recording can become wholly resident while reading the first
        // block. Its tail now costs no drive access and can provide a duration.
        if partial
            && let Track::Flac(flac) = track.as_mut()
            && file.is_whole()
        {
            flac.recover_duration()?;
        }
        let seconds = track.duration_secs();
        truepeak_core::held_container::set_picture_room(
            file,
            track.has_video(),
            (seconds > 0.0).then_some(seconds),
        );
    }
    return Ok(track);
}

pub(crate) fn open_media_source_with_held(
    source: Box<dyn MediaSource>,
    held: Option<HeldFile>,
) -> Result<Box<dyn Source>, PlayerError> {
    return Ok(open_track(source, held.as_ref())?);
}

pub(crate) fn open_media_source(
    source: Box<dyn MediaSource>
) -> Result<Box<dyn Source>, PlayerError> {
    return open_media_source_with_held(source, None);
}

/// Open a named file through the same read-ahead and decoder path as a descriptor.
pub fn open(path: &Path) -> Result<Box<dyn Source>, PlayerError> {
    return open_file(File::open(path)?, false);
}

/// What:
/// Clone the provider handle while JNI's caller still owns it.
/// Why:
/// File closes only the duplicate when the decoder is replaced.
/// In TypeScript,
/// `return duplicateBorrowedFile(fd)`.
fn duplicate(fd: RawFd) -> Result<File, PlayerError> {
    if fd < 0 {
        return Err(PlayerError::Unsupported(
            "invalid file descriptor".to_owned(),
        ));
    }
    // SAFETY: JNI and the service keep the borrowed file open through this
    // synchronous call. The borrowed handle is never stored or closed here.
    let borrowed = unsafe { BorrowedFd::borrow_raw(fd) };
    return Ok(File::from(borrowed.try_clone_to_owned()?));
}

pub fn open_borrowed_fd(fd: RawFd) -> Result<Box<dyn Source>, PlayerError> {
    return open_file(duplicate(fd)?, false);
}

pub fn open_borrowed_fd_for_measuring(fd: RawFd) -> Result<Box<dyn Source>, PlayerError> {
    return open_file(duplicate(fd)?, true);
}

fn open_file(
    file: File,
    measuring: bool,
) -> Result<Box<dyn Source>, PlayerError> {
    if let Some(held) = crate::read_ahead_held_file::joined_for_file(&file) {
        let source = crate::read_ahead::reader_source(&held, file.byte_len());
        return open_media_source_with_held(Box::new(source), Some(held));
    }
    if measuring {
        return open_media_source(crate::read_ahead::for_measuring(file));
    }
    if let Some(turns) = crate::measuring_reads_take_turns::turns_of_this_thread() {
        let taking = crate::measuring_reads_take_turns::TakingTurns::new(file, turns);
        return open_media_source(Box::new(taking));
    }
    return open_media_source(Box::new(file));
}

/// The on-device JNI test checks one signed PCM sample from a RIFF file.
/// The expected half-scale value makes a silent decoder fail as well.
pub(crate) fn self_test() -> bool {
    let sample = (1_i16 << 14).to_le_bytes();
    let rate = monochromatic_audio_decode::opus::RATE;
    let width = sample.len() as u16;
    let channels = 1_u16;
    let pcm = 1_u16;
    let format = [
        &pcm.to_le_bytes()[..],
        &channels.to_le_bytes(),
        &rate.to_le_bytes(),
        &(rate * u32::from(width)).to_le_bytes(),
        &width.to_le_bytes(),
        &i16::BITS.to_le_bytes()[..2],
    ]
    .concat();
    let payload = [
        b"WAVEfmt ".as_slice(),
        &(format.len() as u32).to_le_bytes(),
        &format,
        b"data",
        &(sample.len() as u32).to_le_bytes(),
        &sample,
    ]
    .concat();
    let bytes = [
        b"RIFF".as_slice(),
        &(payload.len() as u32).to_le_bytes(),
        &payload,
    ]
    .concat();
    let Ok(mut source) = open_media_source(Box::new(Cursor::new(bytes))) else {
        return false;
    };
    return source.spec().rate == rate
        && source.spec().channels == channels
        && source
            .next_chunk()
            .is_ok_and(|samples| return samples == [0.5])
        && source
            .next_chunk()
            .is_ok_and(|samples| return samples.is_empty());
}

#[cfg(test)]
#[path = "decode_seek_tests.rs"]
mod seek_tests;
#[cfg(test)]
#[path = "decode_tests.rs"]
mod tests;
