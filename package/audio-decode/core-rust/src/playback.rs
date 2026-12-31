//! Dispatch files by their signatures.
//! The caller supplies one already-open,
//! interruptible handle.
//! A format probe either primes a playable stream or returns
//! that same handle at its original position for the remaining formats.

// What: Import the native audio paths behind one set of playback operations.
// Why: Both players must claim the same files, including files without a name.
// In TypeScript, `import { flac, wave, opusPlayback } from "audio-decode"`.
use crate::flac::{
    FlacPlayback,
    FlacProbe,
};
use crate::mp3;
use crate::mp4_playback;
use crate::opus::RATE;
use crate::opus_playback::Playback;
use crate::wave::{
    WavePlayback,
    WaveProbe,
};
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

/// The caller knows whether the end of the file can be read without waiting for
/// another piece of the download or another trip to a removable drive.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Access {
    ForwardOnly,
    Held,
    Complete,
}

/// Return a playable,
/// primed track or the file itself.
/// Errors from the device propagate.
pub enum Opened<R> {
    Ready(Box<Track<R>>),
    Other(R),
}

/// Each variant owns the only handle and its previously decoded first chunk.
pub enum Track<R> {
    Wave(WavePlayback<R>),
    Aiff(crate::aiff::Playback<R>),
    Caf(Box<crate::caf::Playback<R>>),
    Flac(FlacPlayback<R>),
    Opus(Box<Playback<R>>),
    Mp4(Box<mp4_playback::Playback<R>>),
    Matroska(Box<crate::matroska::Playback<R>>),
    Mp3(Box<mp3::Playback<R>>),
    Elementary(Box<crate::elementary::Playback<R>>),
    OggVorbis(Box<crate::ogg_vorbis::Playback<R>>),
    OggFlac(Box<crate::ogg_flac::Playback<R>>),
}

impl<R: Read + Seek> Opened<R> {
    /// What:
    /// Identify RIFF,
    /// FLAC,
    /// Ogg and EBML by the signature at this position.
    /// Why:
    /// Opening the wrong reader may walk metadata or seek to the end.
    /// In
    /// particular,
    /// forward-only sources cannot be put back after reading a prefix.
    /// In TypeScript,
    /// `return selectReader(input.peek(4), input, access)`.
    pub fn open(
        mut input: R,
        access: Access,
    ) -> io::Result<Self> {
        if access == Access::ForwardOnly {
            return Ok(Self::Other(input));
        }
        let origin = input.stream_position()?;
        let Some((start, magic)) = crate::prefix::locate_at(&mut input, origin)? else {
            return Ok(Self::Other(input));
        };
        let mut result = Self::payload(input, access, start, magic)?;
        // Even when a valid ID3 tag or zero prefix precedes an unrelated
        // file, the next reader must receive the original byte boundary.
        if start != origin
            && let Self::Other(remaining) = &mut result
        {
            remaining.seek(SeekFrom::Start(origin))?;
        }
        return Ok(result);
    }

    /// Classify the candidate only after the common prefix has been consumed.
    fn payload(
        input: R,
        access: Access,
        start: u64,
        magic: [u8; 8],
    ) -> io::Result<Self> {
        let sync = magic[0] == 0xff && magic[1] & 0xe0 == 0xe0;
        if sync {
            let complete = access == Access::Complete;
            let remaining = if magic[1] & 0x06 == 0x02 {
                match mp3::Probe::open(input, complete)? {
                    mp3::Probe::Ready(player) => {
                        return Ok(Self::Ready(Box::new(Track::Mp3(player))));
                    }
                    mp3::Probe::Other(original) => original,
                }
            } else {
                input
            };
            return match crate::elementary::Probe::open(remaining, complete)? {
                crate::elementary::Probe::Ready(player) => {
                    Ok(Self::Ready(Box::new(Track::Elementary(player))))
                }
                crate::elementary::Probe::Other(original) => Ok(Self::Other(original)),
            };
        }
        if &magic[4..] == b"ftyp" {
            return mp4_playback::Playback::probe(input, start, access == Access::Complete);
        }
        match &magic[..4] {
            b"caff" => return crate::caf::Playback::probe(input, start, access),
            b"FORM" => return crate::aiff::Playback::probe(input, start, access),
            b"RIFF" => {
                return match WaveProbe::open(input, true)? {
                    WaveProbe::Ready(wave) => Ok(Self::Ready(Box::new(Track::Wave(wave)))),
                    WaveProbe::Other(original) => Ok(Self::Other(original)),
                };
            }
            b"fLaC" => {
                return match FlacProbe::open(input, true)? {
                    FlacProbe::Ready(mut flac) => {
                        if access == Access::Complete {
                            flac.recover_duration()?;
                        }
                        Ok(Self::Ready(Box::new(Track::Flac(flac))))
                    }
                    FlacProbe::Other(original) => Ok(Self::Other(original)),
                };
            }
            b"OggS" => return crate::ogg_vorbis::probe(input, access == Access::Complete),
            // Matroska and WebM begin with the EBML header ID from RFC 8794 section 11.2.
            &[0x1a, 0x45, 0xdf, 0xa3] => {
                return crate::matroska::Playback::probe(input, start, access);
            }
            _ => return Ok(Self::Other(input)),
        }
    }
}

impl<R: Read + Seek> Track<R> {
    /// The sample rate of the output frames.
    pub fn rate(&self) -> u32 {
        return match self {
            Self::Aiff(source) => source.rate(),
            Self::Caf(source) => source.rate(),
            Self::Wave(source) => source.reader().rate(),
            Self::Flac(source) => source.rate(),
            Self::Elementary(source) => source.rate(),
            Self::Mp3(source) => source.rate(),
            Self::OggVorbis(source) => source.rate(),
            Self::OggFlac(source) => source.rate(),
            Self::Opus(_) => RATE,
            Self::Matroska(source) => source.rate(),
            Self::Mp4(source) => source.reader().description().rate,
        };
    }

    /// The number of samples per output frame.
    pub fn channels(&self) -> u16 {
        return match self {
            Self::Aiff(source) => source.channels(),
            Self::Caf(source) => source.channels(),
            Self::Wave(source) => source.reader().channels(),
            Self::Flac(source) => source.channels(),
            Self::Elementary(source) => source.channels(),
            Self::Mp3(source) => source.channels(),
            Self::OggVorbis(source) => source.channels(),
            Self::OggFlac(source) => source.channels(),
            Self::Opus(source) => source.channels(),
            Self::Matroska(source) => source.channels(),
            Self::Mp4(source) => source.reader().description().channels,
        };
    }

    /// Known duration,
    /// or zero while the file's end remains unknown.
    pub fn duration_secs(&self) -> f64 {
        return match self {
            Self::Aiff(source) => source.duration_secs(),
            Self::Caf(source) => source.duration_secs(),
            Self::Wave(source) => source.duration_secs(),
            Self::Flac(source) => source.duration_secs(),
            Self::Elementary(source) => source.duration_secs(),
            Self::Mp3(source) => source.duration_secs(),
            Self::OggVorbis(source) => source.duration_secs(),
            Self::OggFlac(source) => source.duration_secs(),
            Self::Opus(source) => source.duration_secs(),
            Self::Matroska(source) => source.duration_secs(),
            Self::Mp4(source) => source.duration_secs(),
        };
    }

    /// Read-ahead policy treats videos separately from static cover art.
    pub fn has_video(&self) -> bool {
        return match self {
            Self::Opus(source) => source.has_video(),
            Self::Matroska(source) => source.has_video(),
            Self::Mp4(source) => source.reader().has_video(),
            Self::Wave(_)
            | Self::Elementary(_)
            | Self::Aiff(_)
            | Self::Caf(_)
            | Self::Flac(_)
            | Self::Mp3(_)
            | Self::OggVorbis(_)
            | Self::OggFlac(_) => false,
        };
    }

    /// The read-ahead margin is chosen from the compressed packet size.
    pub fn largest_packet_bytes(&self) -> u64 {
        return match self {
            Self::Aiff(source) => source.largest_packet_bytes(),
            Self::Caf(source) => source.largest_packet_bytes(),
            Self::Wave(source) => source.largest_packet_bytes(),
            Self::Flac(source) => source.largest_packet_bytes(),
            Self::Elementary(source) => source.largest_packet_bytes(),
            Self::Mp3(source) => source.largest_packet_bytes(),
            Self::OggVorbis(source) => source.largest_packet_bytes(),
            Self::OggFlac(source) => source.largest_packet_bytes(),
            Self::Opus(source) => source.largest_packet_bytes(),
            Self::Matroska(source) => source.largest_packet_bytes(),
            Self::Mp4(source) => source.reader().largest_packet_bytes() as u64,
        };
    }

    /// Return interleaved sound up to a packet boundary or an empty vector at EOF.
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        return match self {
            Self::Aiff(source) => source.next_chunk(),
            Self::Caf(source) => source.next_chunk(),
            Self::Wave(source) => source.next_chunk(),
            Self::Flac(source) => source.next_chunk(),
            Self::Elementary(source) => source.next_chunk(),
            Self::Mp3(source) => source.next_chunk(),
            Self::OggVorbis(source) => source.next_chunk(),
            Self::OggFlac(source) => source.next_chunk(),
            Self::Opus(source) => source.next_chunk(),
            Self::Matroska(source) => source.next_chunk(),
            Self::Mp4(source) => source.next_chunk(),
        };
    }

    /// Seek from the first audible frame.
    /// Each codec reconstructs its own history.
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        return match self {
            Self::Aiff(source) => source.seek_seconds(seconds),
            Self::Caf(source) => source.seek_seconds(seconds),
            Self::Wave(source) => source.seek_seconds(seconds),
            Self::Flac(source) => source.seek_seconds(seconds),
            Self::Elementary(source) => source.seek_seconds(seconds),
            Self::Mp3(source) => source.seek_seconds(seconds),
            Self::OggVorbis(source) => source.seek_seconds(seconds),
            Self::OggFlac(source) => source.seek_seconds(seconds),
            Self::Opus(source) => source.seek_seconds(seconds),
            Self::Matroska(source) => source.seek_seconds(seconds),
            Self::Mp4(source) => source.seek_seconds(seconds),
        };
    }
}

#[cfg(test)]
#[path = "playback_tests.rs"]
mod tests;
