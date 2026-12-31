//! MP4 audio from a complete or partially available seekable source.
//! Follows ISO/IEC 14496-12 sample tables and QuickTime File Format sample descriptions.
//! The caller supplies a byte allowance for the movie metadata and a single packet.
//! An unsupported source can be rewound and offered to the player's general reader.

use crate::mp4_clock::{
    Clock,
    Tables,
};
use std::io::{
    self,
    BufReader,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

#[path = "mp4_boxes.rs"]
mod boxes;
#[path = "mp4_description.rs"]
mod description;
#[path = "mp4_fragments.rs"]
mod fragments;
#[path = "mp4_packet_locations.rs"]
mod locations;
#[path = "mp4_root.rs"]
mod root;

use boxes::{
    child,
    required,
    word,
};
pub use description::{
    Codec,
    Description,
};
use locations::Index;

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
    fragments: Option<Box<fragments::Fragments>>,
    origin: u64,
    video: bool,
}

/// The timestamp and packet location are both indexed by the same sample number.
pub struct Reader<R> {
    source: BufReader<R>,
    track: Track,
    next: u32,
    position: Option<u64>,
    buffer: Vec<u8>,
}

/// A packet is valid until the next read or seek.
/// The packet decoder supplies
/// the actual number of decoded frames to Clock::packet before applying trims.
pub struct Packet<'a> {
    pub number: u32,
    pub bytes: &'a [u8],
}

/// What:
/// Use the handler rather than codec spelling to select the first audio track.
/// Why:
/// Tracks can be interleaved,
/// and an unsupported first song must never silently
/// turn into another track.
/// In TypeScript,
/// `return tracks.find(track => track.handler === "soun")`.
fn select(movie: &[u8]) -> io::Result<(&[u8], bool)> {
    let mut audio = None;
    let mut video = false;
    let mut fields = movie;
    while let Some((kind, body)) = boxes::next(&mut fields)? {
        match &kind {
            b"trak" => {
                let media = required(body, b"mdia")?;
                let handler = required(media, b"hdlr")?;
                match handler.get(8..12) {
                    Some(b"soun") if audio.is_none() => audio = Some(body),
                    Some(b"vide") => video = true,
                    None => return Err(invalid("short MP4 handler")),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    return Ok((
        audio.ok_or_else(|| return unsupported("no MP4 audio track"))?,
        video,
    ));
}

/// Movie and media headers both store creation and modification times
/// before the time scale.
/// In version one these fields are 64 bits.
fn rate(bytes: &[u8]) -> io::Result<u32> {
    return match bytes.first() {
        Some(0) => word(bytes, size_of::<u32>() * 3),
        Some(1) => word(bytes, size_of::<u32>() + size_of::<u64>() * 2),
        _ => Err(unsupported("unrecognized MP4 header version")),
    };
}

impl Track {
    fn parse(
        located: root::Movie,
        packet_limit: usize,
        metadata_limit: usize,
    ) -> io::Result<Self> {
        let movie = located.metadata.as_slice();
        let extensions = child(movie, b"mvex")?;
        let (audio, video) = select(movie)?;
        let media = required(audio, b"mdia")?;
        let information = required(media, b"minf")?;
        let references = required(required(information, b"dinf")?, b"dref")?;
        // ISO/IEC 14496-12 DataEntryUrlBox flag 1 denotes the enclosing file.
        // Never interpret a different source's offsets as local data.
        if word(references, 0)? != 0
            || word(references, 4)? != 1
            || required(&references[8..], b"url ")? != 1_u32.to_be_bytes()
        {
            return Err(unsupported("MP4 audio uses external media"));
        }
        let table = required(information, b"stbl")?;
        if child(table, b"ctts")?.is_some() || child(table, b"senc")?.is_some() {
            return Err(unsupported(
                "MP4 audio has composition offsets or encryption",
            ));
        }
        let description = Description::parse(required(table, b"stsd")?)?;
        let edits = match child(audio, b"edts")? {
            Some(bytes) => child(bytes, b"elst")?,
            None => None,
        };
        let media_header = required(media, b"mdhd")?;
        let clock = Tables {
            movie_rate: rate(required(movie, b"mvhd")?)?,
            media_rate: rate(media_header)?,
            output_rate: description.rate,
            time_to_sample: required(table, b"stts")?,
            edit_list: edits,
            itunes_gapless: boxes::gapless(movie)?,
            pre_skip: u32::from(description.pre_skip),
        }
        .build(extensions.is_some())?;
        let index = if clock.packet_count() == 0 {
            None
        } else {
            let data = located.data.as_ref().ok_or_else(|| return invalid("missing MP4 media"))?;
            let range = data.start - located.origin..data.end - located.origin;
            Some(Index::build(table, range, clock.packet_count(), packet_limit)?)
        };
        let fragments = if let Some(defaults) = extensions {
            // tkhd stores the track id immediately after the timestamps,
            // in the same position as the timescale in mdhd.
            let selected = rate(required(audio, b"tkhd")?)?;
            Some(Box::new(fragments::Fragments::new(
                &located, defaults, selected, &clock, media_header, packet_limit, metadata_limit,
            )?))
        } else {
            if located.at < located.limit && located.limit != u64::MAX {
                return Err(invalid("MP4 fragment without track defaults"));
            }
            None
        };
        return Ok(Self {
            description,
            clock,
            index,
            fragments,
            origin: located.origin,
            video,
        });
    }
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
        let parsed = root::locate(&mut source, start, metadata_limit, tail_available)
            .and_then(|movie| return Track::parse(movie, packet_limit, metadata_limit));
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
            next: 0,
            position: None,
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
        let first = self.track.index.as_ref().map_or(0, |index| return index.largest);
        return self.track.fragments.as_ref().map_or(first, |state| return first.max(state.largest));
    }

    /// A fragmented movie may omit the duration until its final segment.
    /// The display estimate never limits packet reads or seeks.
    pub fn duration_frames(&self) -> Option<u64> {
        if let Some(state) = &self.track.fragments && !state.finished() {
            return state.hint;
        }
        return Some(self.clock().frames());
    }

    pub(crate) fn fully_indexed(&self) -> bool {
        return self.track.fragments.as_ref().is_none_or(|state| return state.finished());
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
            state.target = (frame != 0 && frame >= self.track.clock.frames() && !state.finished()).then_some(frame);
        }
        self.next = if frame == 0 {
            0
        } else {
            self.clock()
                .packet_at(frame)
                .unwrap_or_else(|| return self.clock().packet_count())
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
        if self.next == self.track.clock.packet_count()
            && let Some(state) = &mut self.track.fragments
        {
            while !state.finished() {
                self.position = None;
                state.extend(self.source.get_mut(), &mut self.track.clock)?;
                if let Some(target) = state.target {
                    self.next = self.track.clock.packet_at(target).unwrap_or(self.track.clock.packet_count());
                    if self.next == self.track.clock.packet_count() {
                        continue;
                    }
                    state.target = None;
                }
                break;
            }
        }
        if self.next == self.clock().packet_count() {
            return Ok(None);
        }
        let number = self.next;
        let (start, size) = if let Some(range) = self.track.fragments.as_ref().and_then(|state| return state.get(number)) {
            range
        } else {
            let index = self.track.index.as_ref().ok_or_else(|| return invalid("missing MP4 packet location"))?;
            let (offset, length) = index.get(number);
            (self.track.origin + offset, length)
        };
        if self.position.take() != Some(start) {
            self.source.seek(SeekFrom::Start(start))?;
        }
        self.buffer.resize(size, 0);
        self.source.read_exact(&mut self.buffer)?;
        self.position = Some(start + size as u64);
        self.next += 1;
        return Ok(Some(Packet {
            number,
            bytes: &self.buffer,
        }));
    }
}

#[cfg(test)]
#[path = "mp4_reader_tests.rs"]
mod tests;
