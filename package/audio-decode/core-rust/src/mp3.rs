// SPDX-License-Identifier: LGPL-3.0-or-later
//! Play native MPEG-1,
//! MPEG-2 and MPEG-2.5 Layer III over a caller-owned source.
//! The player keeps the same file handle during probing,
//! playback and seeking.
//!
//! `mp3_timing` reads the timing tags.
//! `mp3_frames` validates packet boundaries.
//! `mp3_seek` locates reference frames.
//! This module hands those frames to the
//! Rust `rusty_mp3` decoder and discards only the non-audible sample ranges.
//! The file reader adapts FFmpeg n9.1 `libavformat/mp3dec.c` and `libavformat/id3v2.c`,
//! copyright (c) 2003 Fabrice Bellard.
//! Rust changes began on 2026-12-31.

/// Parse complete Layer III packets including their optional checksum fields.
#[path = "mp3_frames.rs"]
mod frames;
/// Packet decoding for containers that supply their own seek index and trims.
#[path = "mp3_packet.rs"]
mod packet;
pub use packet::PacketDecoder;
/// Resolve exact frame addresses and the preceding compressed data they need.
#[path = "mp3_seek.rs"]
mod seek;
/// Locate the audio data and its audible interval.
#[path = "mp3_timing.rs"]
mod timing;
/// All MPEG audio layers and ADTS can begin with the same sequence of ID3v2 tags.
pub(crate) use timing::first_header as first_after_id3;

/// What:
/// the decoder keeps its bit reservoir,
/// spectral overlap and synthesis history.
/// Why:
/// the public frame API accepts exactly one packet without a second parser or process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Mp3Decode } from "rusty_mp3";
/// ```
use rusty_mp3::Mp3Decode;
/// What:
/// a buffered reader wraps the caller's file,
/// memory or held-source handle.
/// Why:
/// all devices can supply partial packets and report drive failures directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from "node:fs/promises";
/// ```
use std::io::{
    self,
    BufRead,
    BufReader,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
/// hand back either a primed player or the original input at its initial address.
/// Why:
/// the ID3 marker can belong to other formats,
/// and an undecodable first packet
/// must not leave the next reader stranded in the middle of the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Probe<R> = { ready: Playback<R> } | { other: R };
/// ```
pub enum Probe<R> {
    /// The boxed playback state has a verified first block.
    Ready(Box<Playback<R>>),
    /// The input can be tried with another reader.
    Other(R),
}

/// A native MP3 cursor and exactly one open handle.
pub struct Playback<R> {
    /// The caller's reader,
    /// with read-ahead enabled only for complete sources.
    input: BufReader<R>,
    /// The MPEG decoder and its presentation clock.
    state: State,
    /// A primed first block is returned once,
    /// unless a seek replaces it.
    first: Option<Vec<f32>>,
}

/// What:
/// one stream's framing,
/// decoding and gapless sample count.
/// Why:
/// never move to a different clock when the bitrate changes between frames.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type State = { frames: Frames, timing: Timing, index: Index, decoder: Mp3Decode,
///   next: bigint, wanted: bigint, duration: number, ended: boolean };
/// ```
struct State {
    /// The current encoded packet and stable output shape.
    frames: frames::Frames,
    /// Sample positions before removing delay and trailing padding.
    timing: timing::Timing,
    /// Lazy sparse frame addresses shared between playback and seeks.
    index: seek::Index,
    /// Only the first decoded frame after seeking needs external reservoir bytes.
    reservoir: seek::Reservoir,
    /// The transform history stays on the heap across packet and cursor moves.
    decoder: Box<Mp3Decode>,
    /// Next encoded packet's number in the untrimmed timeline.
    next: u64,
    /// First sample to present after the last seek,
    /// including initial delay.
    wanted: u64,
    /// Exact gapless duration when the file supplies it.
    /// Otherwise an estimate or zero.
    duration: f64,
    /// EOF is stable until a new seek.
    ended: bool,
}

/// A non-claim leaves the open file in the same position for another reader.
impl<R: Read + Seek> Probe<R> {
    /// What:
    /// probe a seekable MP3,
    /// including files with ID3v2 tags and no filename hint.
    /// Why:
    /// held sources cannot rely on a tail read to open the first audible packet.
    /// Pass `complete` only when the source can report its length without waiting for data.
    ///
    /// # Errors
    ///
    /// A failure reading,
    /// positioning or restoring the caller's source propagates unchanged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const start = input.position;
    /// const ready = prepare(input);
    /// if (!ready) input.seek(start);
    /// ```
    pub fn open(
        mut input: R,
        complete: bool,
    ) -> io::Result<Self> {
        let origin = input.stream_position()?;
        // A zero-capacity buffer delegates each exact request to the held reader.
        let mut reader = if complete {
            BufReader::new(input)
        } else {
            BufReader::with_capacity(0, input)
        };
        match prepare(&mut reader, origin, complete) {
            Ok(Some((state, first))) => {
                return Ok(Self::Ready(Box::new(Playback {
                    input: reader,
                    state,
                    first: Some(first),
                })));
            }
            Err(error)
                if !matches!(
                    error.kind(),
                    ErrorKind::UnexpectedEof | ErrorKind::InvalidData | ErrorKind::Unsupported
                ) =>
            {
                return Err(error);
            }
            _ => {
                // Discard buffered lookahead before restoring the exact starting position.
                let mut original = reader.into_inner();
                original.seek(SeekFrom::Start(origin))?;
                return Ok(Self::Other(original));
            }
        }
    }
}

/// Header metadata and the same presentation duration used during playback.
#[derive(Clone, Copy, Debug)]
pub struct Details {
    /// Samples per second in each channel.
    pub rate: u32,
    /// Channels before device mixing.
    pub channels: u16,
    /// Exact when a frame count is present,
    /// otherwise an estimate from the first bitrate.
    pub duration_secs: f64,
}

/// Read at most the first MPEG packet after the tags.
/// The packet can carry
/// Xing,
/// Info or VBRI timing metadata.
/// Restore the starting position even
/// when the file belongs to a different codec.
///
/// # Errors
///
/// Returns storage and seek errors unchanged.
pub fn details(input: &mut (impl Read + Seek)) -> io::Result<Option<Details>> {
    let origin = input.stream_position()?;
    let result = layout(input, origin, true);
    input.seek(SeekFrom::Start(origin))?;
    return match result {
        Ok(value) => Ok(value.map(|(_, _, details)| return details)),
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::InvalidData | ErrorKind::UnexpectedEof | ErrorKind::Unsupported
            ) =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    };
}

/// Both metadata and playback use the same gapless interval and skip the
/// timing packet.
/// Only playback allocates the transform and decodes samples.
fn layout<R: Read + Seek>(
    input: &mut R,
    origin: u64,
    complete: bool,
) -> io::Result<Option<(frames::Frames, timing::Timing, Details)>> {
    let Some((mut frames, first)) = frames::Frames::open(input, origin)? else {
        return Ok(None);
    };
    let timing = if let Some(tag) = timing::metadata(frames.packet(), &first) {
        // The Xing or VBRI frame describes the song. It has no PCM samples of its own.
        frames.consume()?;
        tag
    } else {
        timing::Timing::default()
    };
    let duration = if let Some(end) = timing.end {
        // A metadata block that leaves no samples cannot describe a playable recording.
        if end <= timing.delay {
            return Ok(None);
        }
        (end - timing.delay) as f64 / f64::from(frames.layout.rate)
    } else if complete {
        // Untagged streams lack a frame count. A bitrate estimate informs the UI only.
        // Decode and seek always use actual packets through their physical end.
        let resume = input.stream_position()?;
        let end = input.seek(SeekFrom::End(0))?;
        input.seek(SeekFrom::Start(resume))?;
        end.saturating_sub(frames.offset) as f64 * 8.0 / (f64::from(first.bitrate_kbps) * 1000.0)
    } else {
        0.0
    };
    let metadata = Details {
        rate: frames.layout.rate,
        channels: frames.layout.channels,
        duration_secs: duration,
    };
    return Ok(Some((frames, timing, metadata)));
}

/// Borrow the input until the first nonempty PCM block establishes that this file plays.
fn prepare<R: Read + Seek>(
    input: &mut BufReader<R>,
    origin: u64,
    complete: bool,
) -> io::Result<Option<(State, Vec<f32>)>> {
    let Some((frames, timing, metadata)) = layout(input, origin, complete)? else {
        return Ok(None);
    };
    let mut state = State {
        index: seek::Index::new(&frames),
        reservoir: seek::Reservoir::default(),
        frames,
        timing,
        decoder: Box::new(Mp3Decode::new()),
        next: 0,
        wanted: timing.delay,
        duration: metadata.duration_secs,
        ended: false,
    };
    let samples = state.read(input)?;
    if samples.is_empty() {
        return Ok(None);
    }
    return Ok(Some((state, samples)));
}

/// Audio frames can carry filter history even when all of their samples are trimmed.
impl State {
    /// Read until an audible block or the end of the recording.
    fn read<R: Read>(
        &mut self,
        input: &mut BufReader<R>,
    ) -> io::Result<Vec<f32>> {
        let layout = self.frames.layout;
        let end = self.timing.end.unwrap_or(u64::MAX);
        while !self.ended {
            let start = self.next.saturating_mul(layout.samples);
            if start >= end {
                self.ended = true;
                break;
            }
            // Borrow complete frames directly. A held input may instead require multiple reads.
            let (header, bytes, direct) =
                if let Some((parsed, size)) = self.frames.buffered(input.buffer()) {
                    (parsed, &input.buffer()[..size], size)
                } else {
                    let Some(parsed) = self.frames.next(input)? else {
                        self.ended = true;
                        break;
                    };
                    (parsed, self.frames.packet(), 0)
                };
            self.index.remember(self.next, self.frames.offset);
            // The checked boundary excludes the MPEG header and any transport checksum.
            let side = frames::side_start(&header);
            let main = frames::main_start(&header);
            let decoded = self.reservoir.decode(
                &mut self.decoder,
                &header,
                &bytes[side..main],
                &bytes[main..],
            );
            if direct != 0 {
                // The read-ahead cursor must advance by exactly the borrowed packet.
                input.consume(direct);
                self.frames.advance(direct)?;
            } else {
                self.frames.consume()?;
            }
            self.next += 1;
            // Invalid side information drops one packet. The decoder retains its main data
            // so a later valid frame can still refer to the corresponding reservoir bytes.
            let Ok(mut samples) = decoded else {
                continue;
            };
            let through = start.saturating_add(layout.samples);
            if through <= self.wanted || self.decoder.last_frame_concealed() {
                continue;
            }
            // Clip both ends in whole frames before multiplying by the channel count.
            let width = usize::from(layout.channels);
            let keep = end.min(through) - start;
            let skip = self.wanted.saturating_sub(start);
            if skip >= keep {
                continue;
            }
            samples.truncate(keep as usize * width);
            if skip != 0 {
                samples.drain(..skip as usize * width);
            }
            return Ok(samples);
        }
        return Ok(Vec::new());
    }
}

/// Playback on the original encoded clock,
/// with presentation time starting after priming.
impl<R: Read + Seek> Playback<R> {
    /// Sample frames per second.
    pub fn rate(&self) -> u32 {
        return self.state.frames.layout.rate;
    }
    /// Interleaved output channels.
    pub fn channels(&self) -> u16 {
        return self.state.frames.layout.channels;
    }
    /// Presentation duration excluding known delay and padding.
    pub fn duration_secs(&self) -> f64 {
        return self.state.duration;
    }
    /// Maximum wire size for this version and rate even on variable-bitrate streams.
    pub fn largest_packet_bytes(&self) -> u64 {
        return self.state.frames.layout.max_packet;
    }

    /// Return one block of interleaved floating-point PCM,
    /// or an empty buffer at EOF.
    ///
    /// # Errors
    ///
    /// A drive interruption or failed read is returned with its original error kind.
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        if let Some(samples) = self.first.take() {
            return Ok(samples);
        }
        return self.state.read(&mut self.input);
    }

    /// Seek to the nearest sample on the gapless presentation timeline,
    /// including after EOF.
    ///
    /// # Errors
    ///
    /// Propagates failures to read the seek history or reposition the source.
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        // Saturating conversion sends negative positions to the beginning.
        let audible = (seconds * f64::from(self.rate())).round() as u64;
        let wanted = audible.saturating_add(self.state.timing.delay);
        let next = self
            .state
            .next
            .saturating_mul(self.state.frames.layout.samples);
        if let Some(first) = self.first.as_mut() {
            // The first valid packet may follow corrupt ones. Its actual size accounts
            // for padding even on a track with just one playable packet.
            let width = usize::from(self.state.frames.layout.channels);
            let end = next.min(self.state.timing.end.unwrap_or(u64::MAX));
            let start = end.saturating_sub((first.len() / width) as u64);
            if (start..end).contains(&wanted) {
                // A seek within the primed block needs no filter reset.
                first.drain(..(wanted - start) as usize * width);
                self.state.wanted = wanted;
                return Ok(());
            }
        }
        // A primed source has a verified reader position immediately after the first block.
        let current = self.first.take().map(|_| return self.state.next);
        if self
            .state
            .timing
            .end
            .is_some_and(|end| return wanted >= end)
        {
            self.state.ended = true;
            return Ok(());
        }
        // Rebuild the reservoir only when repositioning the packet reader.
        let Some(anchor) = self.state.index.locate(
            &mut self.input,
            &mut self.state.frames,
            wanted,
            &mut self.state.reservoir,
            current,
        )?
        else {
            self.state.ended = true;
            return Ok(());
        };
        *self.state.decoder = Mp3Decode::new();
        self.state.next = anchor;
        self.state.wanted = wanted;
        self.state.ended = false;
        return Ok(());
    }
}

/// Exercise the gapless timeline and short-read behavior with the player's recordings.
#[cfg(test)]
#[path = "mp3_tests.rs"]
mod tests;
