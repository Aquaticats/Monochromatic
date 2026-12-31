//! MP4 audio from a complete or partially available seekable source.
//! Follows ISO/IEC 14496-12 sample tables and QuickTime File Format sample descriptions.
//! The caller supplies a byte allowance for the movie metadata and a single packet.
//! An unsupported source can be rewound and offered to the player's general reader.

use crate::mp4_clock::Clock;
use std::io::{
    self,
    BufReader,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

#[path = "mp4_boxes.rs"]
pub mod boxes;
#[path = "mp4_picture.rs"]
mod picture;
pub use picture::moving_picture_duration;
#[path = "mp4_description.rs"]
mod description;
#[path = "mp4_fragments.rs"]
mod fragments;
#[path = "mp4_packet_locations.rs"]
mod locations;
#[path = "mp4_root.rs"]
mod root;
#[path = "mp4_pcm.rs"]
mod sound;
#[path = "mp4_track.rs"]
mod track;

pub(crate) use description::aac_descriptor;
pub use description::{
    Codec,
    Description,
};
use locations::Index;
pub use locations::{
    TextSample,
    text_samples,
};
pub use root::{
    Header,
    header,
    next_box as top_level_box,
};
pub use sound::Pcm;
use track::rate;

fn invalid(reason: &'static str) -> io::Error {
    return io::Error::new(ErrorKind::InvalidData, reason);
}

fn unsupported(reason: &'static str) -> io::Error {
    return io::Error::new(ErrorKind::Unsupported, reason);
}

/// The configuration and position tables of one local audio track.
struct Track {
    description: Description,
    clock: Clock,
    index: Option<Index>,
    group: u32,
    fragments: Option<Box<fragments::Fragments>>,
    origin: u64,
    video: bool,
}

/// The timestamp and packet location are both indexed by the same sample number.
pub struct Reader<R> {
    source: BufReader<R>,
    track: Track,
    next_number: u32,
    packet_end: Option<u64>,
    buffer: Vec<u8>,
}

/// A packet is valid until the next read or seek.
/// The packet decoder supplies
/// the actual number of decoded frames to Clock::packet before applying trims.
pub struct Packet<'a> {
    pub number: u32,
    pub bytes: &'a [u8],
}

impl<R: Read + Seek> Reader<R> {
    /// A failed probe returns the same source.
    /// Seek failures and device errors
    /// remain visible to the caller,
    /// including cancellation.
    pub fn try_open(
        source: R,
        allowance: usize,
    ) -> Result<Self, (R, io::Error)> {
        return Self::open(source, allowance, allowance, true);
    }

    /// What:
    /// Open a partial track using only the file type,
    /// movie and media header.
    /// Why:
    /// An end seek moves the leading download window.
    /// Speculatively
    /// filling a buffer can request bytes beyond the packet the listener needs.
    /// A movie stored after the media still requires that specific range.
    ///
    /// # Errors
    /// On failure the input is returned with its original position restored
    /// unless repositioning itself failed.
    /// A cancelled read remains an error.
    ///
    /// In TypeScript,
    /// `open(source, {readAhead: false})`.
    pub fn try_open_held(
        source: R,
        allowance: usize,
    ) -> Result<Self, (R, io::Error)> {
        return Self::open(source, allowance, allowance, false);
    }

    pub(crate) fn open(
        mut source: R,
        metadata_limit: usize,
        packet_limit: usize,
        tail_available: bool,
    ) -> Result<Self, (R, io::Error)> {
        let start = match source.stream_position() {
            Ok(value) => value,
            Err(error) => return Err((source, error)),
        };
        let parsed = match root::locate(&mut source, start, metadata_limit, tail_available) {
            Ok(movie) => Track::parse(movie, packet_limit, metadata_limit),
            Err(error) => Err(error),
        };
        let track = match parsed {
            Ok(value) => value,
            Err(error) => {
                let failure = source.seek(SeekFrom::Start(start)).err().unwrap_or(error);
                return Err((source, failure));
            }
        };
        return Ok(Self {
            source: if tail_available {
                BufReader::new(source)
            } else {
                // Direct reads from the held source have their own cancellation boundary.
                BufReader::with_capacity(0, source)
            },
            track,
            next_number: 0,
            packet_end: None,
            buffer: Vec::new(),
        });
    }

    /// Get back the original handle when another decoder needs to rewind it.
    pub fn into_inner(self) -> R {
        return self.source.into_inner();
    }

    pub fn clock(&self) -> &Clock {
        return &self.track.clock;
    }

    pub fn description(&self) -> &Description {
        return &self.track.description;
    }

    pub fn has_video(&self) -> bool {
        return self.track.video;
    }

    pub fn largest_packet_bytes(&self) -> usize {
        let first = match &self.track.index {
            Some(index) => index.largest * self.track.group as usize,
            None => 0,
        };
        return match &self.track.fragments {
            Some(state) => first.max(state.largest_packet),
            None => first,
        };
    }

    /// A fragmented movie may omit the duration until its final segment.
    /// The display estimate never limits packet reads or seeks.
    pub fn duration_frames(&self) -> Option<u64> {
        if let Some(state) = &self.track.fragments
            && !state.finished()
        {
            return state.duration_hint;
        }
        return Some(self.clock().frames());
    }

    pub(crate) fn fully_indexed(&self) -> bool {
        return match &self.track.fragments {
            Some(state) => state.finished(),
            None => true,
        };
    }

    /// Only use a fixed packet width when both tables cover the whole track.
    pub(crate) fn fixed_packet_bytes(
        &self,
        frames: u64,
    ) -> Option<usize> {
        if self.track.fragments.is_some() || !self.track.clock.uniform_duration(frames) {
            return None;
        }
        return self.track.index.as_ref()?.fixed_bytes();
    }

    /// A zero target returns all priming packets.
    /// Other targets identify
    /// the containing packet,
    /// or EOF.
    /// The decoder chooses any extra history.
    pub fn seek_to_frame(
        &mut self,
        frame: u64,
    ) {
        if let Some(state) = &mut self.track.fragments {
            state.seek_target =
                (frame != 0 && frame >= self.track.clock.frames() && !state.finished())
                    .then_some(frame);
        }
        self.next_number = if frame == 0 {
            0
        } else {
            match self.clock().packet_at(frame) {
                Some(number) => number,
                None => self.clock().packet_count(),
            }
        };
    }

    /// What:
    /// Reuse storage and issue a seek only for a noncontiguous packet.
    /// Why:
    /// Video interleaving and random access can introduce gaps between chunks.
    /// A partial read leaves the same packet pending and forces a physical reposition.
    /// In TypeScript,
    /// `const data = readExact(offset, size); cursor++`.
    pub fn next_packet(&mut self) -> io::Result<Option<Packet<'_>>> {
        return self.next_group(false);
    }

    /// Group consecutive PCM frames only for playback.
    /// Packet callers can
    /// still inspect the exact ISO samples represented by the tables.
    pub(crate) fn next_group(
        &mut self,
        group_pcm: bool,
    ) -> io::Result<Option<Packet<'_>>> {
        if self.next_number == self.track.clock.packet_count()
            && let Some(state) = &mut self.track.fragments
        {
            while !state.finished() {
                self.packet_end = None;
                state.extend(self.source.get_mut(), &mut self.track.clock)?;
                if let Some(target) = state.seek_target {
                    self.next_number = match self.track.clock.packet_at(target) {
                        Some(number) => number,
                        None => self.track.clock.packet_count(),
                    };
                    if self.next_number == self.track.clock.packet_count() {
                        continue;
                    }
                    state.seek_target = None;
                }
                break;
            }
        }
        if self.next_number == self.clock().packet_count() {
            return Ok(None);
        }
        let number = self.next_number;
        let mut count = 1;
        let fragment_range = match &self.track.fragments {
            Some(state) => state.packet_range(number),
            None => None,
        };
        let (start, size) = if let Some(range) = fragment_range {
            range
        } else {
            let Some(index) = self.track.index.as_ref() else {
                return Err(invalid("missing MP4 packet location"));
            };
            let (offset, length) = index.get(number);
            if group_pcm && self.track.group > 1 {
                count =
                    index.consecutive(number, self.track.clock.packet_count(), self.track.group);
            }
            (self.track.origin + offset, length * count as usize)
        };
        if self.packet_end.take() != Some(start) {
            self.source.seek(SeekFrom::Start(start))?;
        }
        self.buffer.resize(size, 0);
        self.source.read_exact(&mut self.buffer)?;
        self.packet_end = Some(start + size as u64);
        self.next_number += count;
        return Ok(Some(Packet {
            number,
            bytes: &self.buffer,
        }));
    }
}

#[cfg(test)]
#[path = "mp4_audio_tests.rs"]
mod audio_tests;
#[cfg(test)]
#[path = "mp4_fragment_tests.rs"]
mod fragment_tests;
#[cfg(test)]
#[path = "mp4_reader_tests.rs"]
mod tests;
