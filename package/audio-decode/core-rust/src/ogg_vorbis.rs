// SPDX-License-Identifier: LGPL-3.0-or-later
//! Ogg Vorbis playback over a byte source supplied by the host.
//! The Ogg probe reads the first page once,
//! then dispatches Opus,
//! Vorbis or FLAC.
//! The shared Ogg page reader owns checksum and sequence validation.
//! This reader implements Vorbis I appendix A.2 packet timing and seeks
//! by replaying one complete predecessor,
//! without a file-wide packet index.

#[path = "ogg_vorbis_audio.rs"]
mod audio;
#[path = "ogg_vorbis_packets.rs"]
mod packets;
/// The Ogg FLAC reader uses the same packet laces and continuation constraints.
pub(crate) use packets::assemble;
#[path = "ogg_vorbis_seek.rs"]
mod seek;

use crate::ogg::{
    OpusReader,
    page::{
        Pages,
        invalid,
    },
};
use crate::opus_playback::Probe;
use crate::playback::{
    Opened,
    Track,
};
use crate::vorbis::Decoder;
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// The packet clock is distinct from the decoder's internal window schedule.
/// Store only the audible interval of each packet and the initial frames to drop.
struct Packet {
    bytes: Vec<u8>,
    block: u32,
    start: u64,
    frames: u32,
    skip: u32,
}

/// What:
/// One verified page of complete packets and enough history to restart it.
/// Why:
/// The player can repeat a nearby seek without re-fetching the entire file.
/// A held source tracks duration only after its last page arrives.
/// In TypeScript,
/// `class Playback { pages; decoder; packets; pending; duration }`.
pub struct Playback<R> {
    pages: Pages<R>,
    decoder: Decoder,
    audio_start: u64,
    first_expected: (u32, u32),
    first_page_bytes: u64,
    first_page_frames: u64,
    file_end: Option<u64>,
    duration: Option<u64>,
    origin: Option<u64>,
    largest: u64,
    next_byte: u64,
    partial: Vec<u8>,
    prior: Option<Packet>,
    packets: Vec<Packet>,
    cursor: usize,
    through: u64,
    last: bool,
    requested: u64,
    pending: Option<Vec<f32>>,
}

/// Restore the caller's handle only for formats another reader may recognize.
/// A device error or a cancellation must reach the caller unchanged.
pub(crate) fn recover<R: Seek>(
    mut input: R,
    start: u64,
    error: io::Error,
) -> io::Result<Opened<R>> {
    if matches!(
        error.kind(),
        ErrorKind::InvalidData | ErrorKind::Unsupported | ErrorKind::UnexpectedEof
    ) {
        input.seek(SeekFrom::Start(start))?;
        return Ok(Opened::Other(input));
    }
    return Err(error);
}

/// What:
/// Share the Ogg identification read across the supported audio codecs.
/// Why:
/// Opening a held track cannot assume another read will be cheap or available.
/// In TypeScript,
/// `const track = openOgg(input, tailAvailable)`.
pub(crate) fn probe<R: Read + Seek>(
    mut input: R,
    tail_available: bool,
) -> io::Result<Opened<R>> {
    let start = input.stream_position()?;
    let mut pages = Pages::new(input);
    let id = match pages.next() {
        Ok(first) => first,
        Err(error) => return recover(pages.input, start, error),
    };
    if id.body.starts_with(b"OpusHead") {
        let reader = match OpusReader::from_identification(pages, id) {
            Ok(opus) => opus,
            Err((source, error)) => return recover(source, start, error),
        };
        return match Probe::from_ogg(reader, start, tail_available)? {
            Probe::Ready(opus) => Ok(Opened::Ready(Box::new(Track::Opus(opus)))),
            Probe::Other(source) => Ok(Opened::Other(source)),
        };
    }
    if id.body.starts_with(crate::ogg_flac::MARKER) {
        return crate::ogg_flac::probe(pages, id, start, tail_available);
    }
    if !id.body.starts_with(b"\x01vorbis") {
        return recover(pages.input, start, invalid("Unknown Ogg audio type"));
    }
    let decoder = match packets::headers(&mut pages, &id) {
        Ok(parsed) => parsed,
        Err(error) => return recover(pages.input, start, error),
    };
    let Some(audio_start) = start.checked_add(pages.bytes_read) else {
        return recover(
            pages.input,
            start,
            invalid("Vorbis header position overflow"),
        );
    };
    let mut playback = Box::new(Playback {
        audio_start,
        first_expected: pages.expected.expect("headers ended on a verified page"),
        pages,
        decoder,
        first_page_bytes: 0,
        first_page_frames: 0,
        file_end: None,
        duration: None,
        origin: None,
        largest: 0,
        next_byte: audio_start,
        partial: Vec::new(),
        prior: None,
        packets: Vec::new(),
        cursor: 0,
        through: 0,
        last: false,
        requested: 0,
        pending: None,
    });
    if let Err(error) = playback.prime(tail_available) {
        return recover(playback.pages.input, start, error);
    }
    return Ok(Opened::Ready(Box::new(Track::OggVorbis(playback))));
}

impl<R: Read + Seek> Playback<R> {
    /// Confirm the first audible packet before taking ownership from the caller.
    fn prime(
        &mut self,
        tail_available: bool,
    ) -> io::Result<()> {
        let first = self.audible()?;
        if first.is_empty() {
            return Err(invalid("Vorbis track has no audible frames"));
        }
        if tail_available {
            self.inspect_tail()?;
        }
        self.pending = Some(first);
        return Ok(());
    }

    /// Frames per second from the Vorbis identification packet.
    pub fn rate(&self) -> u32 {
        return self.decoder.rate();
    }

    /// Samples per frame.
    /// The decoder accepts only defined speaker layouts.
    pub fn channels(&self) -> u16 {
        return self.decoder.channels() as u16;
    }

    /// Relative audible length.
    /// A held file with no observed final page returns zero.
    pub fn duration_secs(&self) -> f64 {
        return self.duration.unwrap_or_default() as f64 / f64::from(self.rate());
    }

    /// Largest compressed audio packet encountered,
    /// used to size read-ahead.
    pub fn largest_packet_bytes(&self) -> u64 {
        return self.largest;
    }

    /// Return interleaved floating-point PCM through the end of a packet,
    /// or an empty vector at the end of the track.
    ///
    /// # Errors
    /// Propagates source,
    /// page,
    /// timing or synthesis errors.
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        if let Some(first) = self.pending.take() {
            return Ok(first);
        }
        let Some(end) = self.duration else {
            return self.audible();
        };
        if self.requested >= end {
            return Ok(Vec::new());
        }
        return self.audible();
    }
}

#[cfg(test)]
#[path = "ogg_vorbis_tests.rs"]
mod tests;
