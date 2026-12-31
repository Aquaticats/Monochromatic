// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Read Core Audio Format (CAF) audio by its signature,
//!     independent of the filename.
//!     CAF is Apple's container for PCM,
//!     G.711,
//!     IMA ADPCM,
//!     FLAC,
//!     Apple Lossless and AAC streams:
//!     a `desc` chunk describes the stream,
//!     and a `data` chunk holds the packets.
//! Why:
//!     Both players open `.caf` files through the shared probe,
//!     and this file exposes file details and one packet-at-a-time playback.
//!     It handles fixed-width PCM and QuickTime IMA blocks,
//!     and AAC or Apple Lossless packets whose lengths are stored separately.
//!     Adapted from FFmpeg n9.1 `libavformat/cafdec.c` `read_packet` and `read_seek`,
//!     copyright 2007 Justin Ruggles and 2009 Peter Ross.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Details = { codec: string; rate: number; channels: number; durationSecs: number; bitsPerSample?: number; isFloat: boolean };
//! export function details(input: ReadSeek): Details | undefined;
//! export class Playback<R> {
//!   rate(): number; channels(): number; nextChunk(): Float32Array; seekSeconds(seconds: number): void;
//! }
//! ```

/// What:
///     The `format` module interprets the CAF audio description and chooses a decoder,
///     living in `caf_format.rs`.
/// Why:
///     Description parsing and decoder selection are independent of chunk walking and packet addressing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as format from './caf_format.ts';
/// ```
#[path = "caf_format.rs"]
mod format;
/// What:
///     The `header` module addresses packets and builds the two entry points,
///     living in `caf_header.rs`.
/// Why:
///     Playback and file details share header parsing while needing different amounts of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as header from './caf_header.ts';
/// ```
#[path = "caf_header.rs"]
mod header;

/// What:
///     `Access`,
///     `Opened` and `Track` come from the shared `playback` module.
///     `Access` says how much of the file may be read,
///     `Opened` carries either a ready track or the untouched source,
///     and `Track` is the enum of every playable container.
/// Why:
///     CAF uses the same unclaimed-input contract as WAVE and AIFF,
///     so a file from a held source can already be cached when the format is identified.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Access, Opened, Track } from './playback.ts';
/// ```
use crate::playback::{
    Access,
    Opened,
    Track,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result`,
///     `ErrorKind` names the broad error category behind an error,
///     and `Read`,
///     `Seek` and `SeekFrom` are the traits and seek instruction for reading and moving a source.
/// Why:
///     Playback works on any seekable byte source and reports bad data apart from a failing drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an Error with a kind, and a source with read() and seek().
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `Details` is the audio format at the start of one CAF recording.
///     Its fields are exactly what file details reports:
///     a codec name,
///     a sample rate,
///     channels,
///     a duration and the sample precision and float flag.
/// Why:
///     File details must report a CAF file without opening a decoder or reading its audio,
///     so this small record is what `details()` builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Details = { codec: string; rate: number; channels: number; durationSecs: number; bitsPerSample?: number; isFloat: boolean };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Details {
    /// What:
    ///     `codec` is a human-readable codec name such as `PCM`,
    ///     `FLAC` or `AAC`.
    ///     `&'static str` is borrowed text baked into the binary (its sibling `String` would allocate a copy).
    /// Why:
    ///     The player displays it in file details.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// codec: string;
    /// ```
    pub codec: &'static str,
    /// What:
    ///     `rate` is the audio frames per second.
    ///     `u32` matches the player's rate fields (its siblings `u16` and `u64` are narrower or wider).
    /// Why:
    ///     Playback and seeking convert seconds to frames with it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate: number;
    /// ```
    pub rate: u32,
    /// What:
    ///     `channels` is the number of interleaved channels before mixing.
    ///     `u16` matches the player's channel count type.
    /// Why:
    ///     The player lays out interleaved samples by it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels: number;
    /// ```
    pub channels: u16,
    /// What:
    ///     `duration_secs` is the audible duration after excluding priming and remainder frames.
    ///     `f64` is a double-precision float (its siblings `f32` and `u32` lose fractional seconds or range).
    /// Why:
    ///     The player shows the length and bounds seeks by it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationSecs: number;
    /// ```
    pub duration_secs: f64,
    /// What:
    ///     `bits_per_sample: Option<u32>` is the stored precision when the recording defines one.
    ///     `Option<T>` is Rust's `T | undefined` (its sibling `Result` carries an error instead of absence),
    ///     and `None` means the codec has no fixed linear precision.
    /// Why:
    ///     File details shows the precision,
    ///     and compressed codecs without one report nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bitsPerSample?: number;
    /// ```
    pub bits_per_sample: Option<u32>,
    /// What:
    ///     `is_float` is true when the precision represents an IEEE floating-point sample.
    /// Why:
    ///     File details displays float audio differently from integer PCM.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isFloat: boolean;
    /// ```
    pub is_float: bool,
}

/// What:
///     `invalid` builds an `io::Error` whose kind is `InvalidData`.
///     `reason: &'static str` is a fixed message that lives for the whole program
///     (its sibling `String` would allocate a copy for a constant message).
/// Why:
///     A malformed packet or description is distinct from a failing drive,
///     so callers can try another reader on bad data but propagate device errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invalid(reason: string): Error {
///   return Object.assign(new Error(reason), { kind: 'InvalidData' });
/// }
/// ```
fn invalid(reason: &'static str) -> io::Error {
    // Build a new error value with the InvalidData category and the fixed reason.
    return io::Error::new(ErrorKind::InvalidData, reason);
}

/// What:
///     `declined` reports whether an error means "this is not a CAF file this reader can use"
///     rather than a device failure or cancellation.
///     `error: &io::Error` borrows the error to inspect its kind.
/// Why:
///     The probe hands the source back for bad data,
///     unsupported features and a short held file,
///     while a drive error must reach the player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function declined(error: Error): boolean {
///   return ['InvalidData', 'Unsupported', 'UnexpectedEof'].includes(error.kind);
/// }
/// ```
fn declined(error: &io::Error) -> bool {
    // What:
    //     `matches!(error.kind(), ErrorKind::InvalidData | ErrorKind::Unsupported | ErrorKind::UnexpectedEof)`
    //     tests the error's category against the three bad-file kinds.
    //     `error.kind()` borrows the category and `matches!` compares it with alternatives.
    // Why:
    //     These three categories mean bad or unsupported data,
    //     and every other error is a device or cancellation failure to propagate.
    return matches!(
        error.kind(),
        ErrorKind::InvalidData | ErrorKind::Unsupported | ErrorKind::UnexpectedEof
    );
}

/// What:
///     `details` reads the fixed packet counts without decoding or parsing the seek index.
///     `input` is a read-and-seekable source.
///     It returns `Ok(Some(details))` for a CAF file,
///     `Ok(None)` for a file this reader declines,
///     or a device error,
///     leaving the source at its original position.
/// Why:
///     The shared probe asks every container reader for details before choosing one,
///     and a declined source must be reusable.
///
/// # Errors
/// Returns failures from accessing or restoring the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function details(input: ReadSeek): Details | undefined {
///   const start = input.streamPosition();
///   const result = inspect(input, start);
///   input.seek(start);
///   if (declined(result.error)) return undefined;
///   return result;
/// }
/// ```
pub fn details(input: &mut (impl Read + Seek)) -> io::Result<Option<Details>> {
    // What:
    //     `let start = input.stream_position()?;` records the source's current byte offset.
    //     `stream_position()` reads the cursor without moving it,
    //     and `?` returns early on a device error.
    // Why:
    //     The header walk moves the source,
    //     and the probe must get it back at the same offset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = input.streamPosition();
    // ```
    let start = input.stream_position()?;
    // What:
    //     `let result = header::inspect(input, start);` walks the chunks in summary mode.
    //     The result is an `io::Result<Details>` kept unsresolved so the source can be rewound first.
    // Why:
    //     The source is restored whatever `inspect` answered.
    let result = header::inspect(input, start);
    // Move the source back to its original offset.
    input.seek(SeekFrom::Start(start))?;
    // What:
    //     `match result { Ok(parsed) => Ok(Some(parsed)), Err(error) if declined(&error) => Ok(None), Err(error) => Err(error) }`
    //     turns the walk's answer into the probe's three outcomes.
    //     `&error` borrows the error for `declined`,
    //     `Some(parsed)` wraps a parsed description as "this is CAF",
    //     and `None` means "try another reader".
    // Why:
    //     The shared probe needs to tell an accepted file from a declined one and from a device failure.
    return match result {
        // A parsed description means the file is CAF.
        Ok(parsed) => Ok(Some(parsed)),
        // A bad or unsupported file is declined so another reader may try.
        Err(error) if declined(&error) => Ok(None),
        // Every other error (a device failure or cancellation) propagates.
        Err(error) => Err(error),
    };
}

/// What:
///     `Playback<R>` is a primed,
///     seekable CAF stream over one source `R`.
///     The logical position advances only after a full packet has been read.
/// Why:
///     Packets are decoded one at a time with the header's checked index,
///     and the first audible packet is decoded during probing and delivered once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Playback<R> { input: R; header: Header; next: number; wanted: number; retry: boolean; data: Uint8Array; first?: Float32Array }
/// ```
pub struct Playback<R> {
    /// What:
    ///     `input: R` is the caller's source,
    ///     owned by this stream from probing through end of file.
    /// Why:
    ///     Every packet read and seek uses this one handle.
    input: R,
    /// What:
    ///     `header` is the checked packet index and active decoder from `caf_header.rs`.
    /// Why:
    ///     Packet addresses,
    ///     frame geometry and decoding all come from it.
    header: header::Header,
    /// What:
    ///     `next: u64` is the frame index of the next packet to decode,
    ///     including priming frames before the audible start.
    ///     `u64` holds frame positions of long streams (its siblings `u32` and `usize` would overflow or vary by machine).
    /// Why:
    ///     Reads advance it and a seek sets it;
    ///     the loop stops when it reaches `total`.
    next: u64,
    /// What:
    ///     `wanted: u64` is the first audible frame,
    ///     which is priming frames plus the requested seek position.
    /// Why:
    ///     Packets before this frame decode only to prime the decoder and their samples are discarded.
    wanted: u64,
    /// What:
    ///     `retry: bool` records that the decoder's input cursor is no longer at the next packet.
    /// Why:
    ///     After a seek or a failed read the source must be repositioned before reading.
    retry: bool,
    /// What:
    ///     `data: Vec<u8>` is the one-packet input buffer,
    ///     reused across packets.
    ///     `Vec<u8>` is the growable owned byte list;
    ///     its siblings `&[u8]` and `[u8; N]` borrow or fix the length.
    /// Why:
    ///     Packets vary in byte length,
    ///     and resizing one buffer avoids an allocation per packet.
    data: Vec<u8>,
    /// What:
    ///     `first: Option<Vec<f32>>` is the first audible packet decoded during probing,
    ///     delivered once unless a seek discards it.
    ///     `Option<T>` is Rust's `T | undefined` and `None` means nothing is prefetched.
    /// Why:
    ///     Probing verifies one audible block,
    ///     and that decoded block is handed to the player on the first call.
    first: Option<Vec<f32>>,
}

/// What:
///     The `impl Playback<R>` block holds probing and playback methods.
///     `R: Read + Seek` bounds the source to something readable and seekable.
/// Why:
///     Both players call these methods on a `Track::Caf` variant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Playback<R extends Read & Seek>
/// ```
impl<R: Read + Seek> Playback<R> {
    /// What:
    ///     `probe` verifies one audible block and returns either a ready CAF track or the caller's original handle.
    ///     `mut input: R` owns the source,
    ///     `start: u64` is its starting byte offset,
    ///     and `access: Access` says whether the file is complete or held.
    /// Why:
    ///     The shared probe must not claim a file whose first audio block cannot decode,
    ///     and must hand the source back untouched when it declines.
    ///
    /// # Errors
    /// Returns device and cancellation errors from reading or seeking.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static probe(input: R, start: number, access: Access): Opened<R> {
    ///   // read header, build playback, decode first chunk, else rewind and return Other
    /// }
    /// ```
    pub(crate) fn probe(
        mut input: R,
        start: u64,
        access: Access,
    ) -> io::Result<Opened<R>> {
        // What:
        //     `header::read(&mut input, start, access == Access::Complete)` builds the playback header.
        //     `&mut input` lends the source for the header read,
        //     `start` is the origin offset,
        //     and the comparison is true only for a complete file.
        // Why:
        //     The header walk seeks over chunks and reads the FLAC first frame header when needed.
        let prepared = header::read(&mut input, start, access == Access::Complete);
        // What:
        //     `let reason = match prepared { Ok(header) => { ... }, Err(error) => Some(error) };`
        //     either sets up the player and tries its first chunk or keeps the header error.
        //     `Box::new(Self { ... })` puts the playback state on the heap,
        //     `wanted: header.priming` asks the first chunk to discard priming frames,
        //     and `next: 0` starts at the first packet.
        //     A successful first chunk sets `player.first` and returns `Opened::Ready`.
        //     A declined chunk error leaves the loop with `input = player.input` and `None` as the reason,
        //     while a device error returns early.
        // Why:
        //     Claiming the file requires both a valid header and one decoded audible block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let reason: Error | undefined;
        // if (prepared.ok) { const player = new Playback(input, header); try { const samples = player.nextChunk(); if (samples.length > 0) return ready; } catch (e) { ... } }
        // ```
        let reason = match prepared {
            // The header parsed: build the player and verify the first audible chunk.
            Ok(header) => {
                // What:
                //     `let mut player = Box::new(Self { ... });` allocates the playback state on the heap.
                //     `mut` allows calling `next_chunk` and setting its fields.
                // Why:
                //     `Opened::Ready` takes a boxed `Track`,
                //     and the player is built before moving its source into the track.
                let mut player = Box::new(Self {
                    input,
                    wanted: header.priming,
                    header,
                    next: 0,
                    retry: false,
                    data: Vec::new(),
                    first: None,
                });
                // What:
                //     `match player.next_chunk()` tests whether one audible block decodes:
                //     `Ok(samples) if !samples.is_empty()` stores it and returns the ready track,
                //     a device error returns early,
                //     and any other outcome falls through with the source recovered for the fallback.
                // Why:
                //     The probe must prove the file plays before claiming it.
                match player.next_chunk() {
                    Ok(samples) if !samples.is_empty() => {
                        // Store the verified first block for the first playback call.
                        player.first = Some(samples);
                        // What:
                        //     `return Ok(Opened::Ready(Box::new(Track::Caf(player))))` hands out the ready CAF track.
                        // Why:
                        //     The probe succeeded and the player owns the source.
                        return Ok(Opened::Ready(Box::new(Track::Caf(player))));
                    }
                    // A device or cancellation error propagates instead of falling back.
                    Err(error) if !declined(&error) => return Err(error),
                    // A declined read or empty first block falls through to the rewind below.
                    _ => {}
                }
                // Recover the source from the box before giving it back.
                input = player.input;
                // No header error to report; the chunk failure already decided the fallback.
                None
            }
            // The header walk failed; keep its error for the decline check below.
            Err(error) => Some(error),
        };
        // What:
        //     `if let Some(error) = reason && !declined(&error) { return Err(error); }`
        //     propagates any header error that is not a bad-file category.
        //     The let-chain binds the error by value and tests its kind.
        // Why:
        //     Device failures and cancellation must reach the player,
        //     while a bad CAF layout may be another reader's file.
        if let Some(error) = reason
            && !declined(&error)
        {
            return Err(error);
        }
        // Rewind the source to the offset the probe started at.
        input.seek(SeekFrom::Start(start))?;
        // Hand the untouched source back as the not-claimed variant.
        return Ok(Opened::Other(input));
    }

    /// What:
    ///     `rate` returns the original clock of the selected decoder in frames per second.
    /// Why:
    ///     The player schedules and seeks by this rate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate(): number { return this.header.details.rate; }
    /// ```
    pub fn rate(&self) -> u32 {
        return self.header.details.rate;
    }

    /// What:
    ///     `channels` returns the samples per interleaved frame.
    /// Why:
    ///     The player needs the channel count to mix and lay out samples.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels(): number { return this.header.details.channels; }
    /// ```
    pub fn channels(&self) -> u16 {
        return self.header.details.channels;
    }

    /// What:
    ///     `duration_secs` returns the duration on the presentation clock.
    /// Why:
    ///     The player shows the length and bounds seeks with it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationSecs(): number { return this.header.details.durationSecs; }
    /// ```
    pub fn duration_secs(&self) -> f64 {
        return self.header.details.duration_secs;
    }

    /// What:
    ///     `largest_packet_bytes` returns the maximum bytes requested in one packet on a slow source,
    ///     used to size the player's read-ahead window.
    /// Why:
    ///     A held file must be able to wait for one whole packet before decoding it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// largestPacketBytes(): number { return this.header.largest; }
    /// ```
    pub fn largest_packet_bytes(&self) -> u64 {
        return self.header.largest;
    }

    /// What:
    ///     `next_chunk` decodes one complete packet and discards only inaudible frames.
    ///     An empty vector marks clean end of audio.
    /// Why:
    ///     The player calls it in a loop until the empty vector,
    ///     and priming frames before the audible start must be decoded (to prime the codec) but not played.
    ///
    /// # Errors
    /// Returns invalid packet data,
    /// unsupported configurations or interrupted reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextChunk(): Float32Array {
    ///   if (this.first !== undefined) { const first = this.first; this.first = undefined; return first; }
    ///   while (this.next < this.header.total) {
    ///     const [offset, length, frames] = this.header.packet(this.next);
    ///     if (this.retry) this.input.seek(offset);
    ///     this.retry = true;
    ///     this.data = new Uint8Array(length);
    ///     this.input.readExactly(this.data);
    ///     const samples = this.header.decoder.decode(this.data, this.channels());
    ///     // ... check length, advance next, trim before wanted ...
    ///   }
    ///   return new Float32Array(0);
    /// }
    /// ```
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        // What:
        //     `if let Some(first) = self.first.take() { return Ok(first); }` returns the prefetched block once.
        //     `.take()` moves the value out and leaves `None`.
        // Why:
        //     Probing decoded this block already,
        //     and a seek clears it.
        if let Some(first) = self.first.take() {
            return Ok(first);
        }
        // Decode packets until one contributes audible samples or the stream ends.
        while self.next < self.header.total {
            // The frame index of this packet.
            let start = self.next;
            // What:
            //     `let (offset, length, frames) = self.header.packet(start)?;` asks the index for this packet's
            //     absolute byte address,
            //     encoded byte length and physical frame count.
            //     `?` returns an invalid-table error early.
            // Why:
            //     Each read seeks to the address and sizes its buffer by the byte length.
            let (offset, length, frames) = self.header.packet(start)?;
            // After a seek or a failed read the source must be moved back to this packet's address.
            if self.retry {
                self.input.seek(SeekFrom::Start(offset))?;
            }
            // Mark the cursor untrusted while the fallible read runs.
            self.retry = true;
            // What:
            //     `self.data.resize(length, 0);` sets the packet buffer length to this packet's bytes,
            //     filling any new bytes with zero.
            // Why:
            //     Packet lengths vary, and one reused buffer avoids allocating per packet.
            self.data.resize(length, 0);
            // Read exactly this packet's bytes from the source.
            self.input.read_exact(&mut self.data)?;
            // The stream's channel count for this decode.
            let channels = self.channels();
            // What:
            //     `let mut samples = self.header.decoder.decode(&self.data, channels)?;`
            //     decodes the packet into interleaved floats.
            //     `&self.data` lends the buffer read-only, `channels` lets FLAC check its frame header,
            //     and `?` returns a decode error early.
            // Why:
            //     Every codec returns interleaved floats from one call.
            let mut samples = self.header.decoder.decode(&self.data, channels)?;
            // What:
            //     `let valid = frames.min(self.header.total - start);` is how many frames of this packet are audible or prime,
            //     capped by the frames left in the stream.
            // Why:
            //     The final packet may only partially contribute before the total frame count ends.
            let valid = frames.min(self.header.total - start);
            // The samples are interleaved across all channels, so one frame occupies this many floats.
            let width = usize::from(channels);
            // What:
            //     The condition rejects a decoder output shorter than the declared valid frames,
            //     or a FLAC packet whose frame count differs from the table's (FLAC packets are whole frames).
            //     `samples.len() / width` is the decoded frame count,
            //     `valid as usize` widens the expected count,
            //     and `matches!(self.header.decoder, format::Decoder::Flac { .. })` selects the FLAC strict check.
            // Why:
            //     A short buffer would read uninitialised silence or shift channel order,
            //     and FLAC frames cannot be split across packets.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (samples.length / width < valid || (isFlac && samples.length / width !== frames)) throw invalid("short CAF audio packet");
            // ```
            if samples.len() / width < valid as usize
                || (matches!(self.header.decoder, format::Decoder::Flac { .. })
                    && samples.len() / width != frames as usize)
            {
                return Err(invalid("short CAF audio packet"));
            }
            // The packet read and decoded, so advance the frame position and trust the cursor again.
            self.next += valid;
            self.retry = false;
            // What:
            //     `let trim = self.wanted.saturating_sub(start);` is how many of this packet's leading frames lie before the audible start.
            //     `saturating_sub` stops at zero when the packet starts after `wanted`.
            // Why:
            //     Priming frames and frames before a seek target decode to prime the codec but must not be played.
            let trim = self.wanted.saturating_sub(start);
            // What:
            //     `if trim >= valid { continue; }` skips a packet whose every frame is inaudible,
            //     going on to decode the next packet.
            //     `continue` starts the next loop iteration.
            // Why:
            //     Early packets only prime the decoder; the player hears none of them.
            if trim >= valid {
                continue;
            }
            // What:
            //     `samples.truncate(valid as usize * width);` drops any decoded beyond the valid frame count.
            //     `truncate` shortens the list to the given length,
            //     and `as usize` narrows the frame count for the length.
            // Why:
            //     A decoder may produce a whole block where the table declares fewer frames.
            samples.truncate(valid as usize * width);
            // Trim the inaudible leading frames from this packet's output.
            if trim != 0 {
                // What:
                //     `samples.drain(..trim as usize * width);` removes the first `trim` frames across all channels.
                //     `drain(..n)` removes a prefix and shifts the rest down.
                // Why:
                //     The player must not hear priming frames or frames before a seek target.
                samples.drain(..trim as usize * width);
            }
            // What:
            //     `return Ok(samples);` gives the audible part of this packet to the player.
            // Why:
            //     One call delivers one packet's audible samples.
            return Ok(samples);
        }
        // What:
        //     `Ok(Vec::new())` is the empty chunk that marks clean end of audio.
        // Why:
        //     The player recognises end of audio by the empty vector.
        return Ok(Vec::new());
    }

    /// What:
    ///     `seek_seconds` moves playback to an arbitrary output time using checked packet positions.
    ///     `seconds: f64` is the requested time in seconds.
    /// Why:
    ///     A seek snaps to a packet start,
    ///     keeps AAC's preceding history packets for HE-AAC recovery,
    ///     and then decodes and trims forward to the requested frame.
    ///
    /// # Errors
    /// Returns invalid times and underlying seek failures.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seekSeconds(seconds: number): void {
    ///   if (!Number.isFinite(seconds)) throw invalidInput("non-finite CAF seek");
    ///   const frame = Math.round(seconds * this.rate());
    ///   const wanted = Math.min(frame + priming, total);
    ///   let start = wanted;
    ///   if (wanted < total) { start = this.header.anchor(start); if (isAac) start = Math.max(0, start - history); ... }
    ///   if (isAac) decoder.reset();
    ///   this.first = undefined; this.wanted = wanted; this.next = start; this.retry = false;
    /// }
    /// ```
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        // A NaN or infinite time has no frame to land on, so reject it.
        if !seconds.is_finite() {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "non-finite CAF seek",
            ));
        }
        // What:
        //     `let frame = (seconds * f64::from(self.rate())).round() as u64;` converts seconds to a rounded frame.
        //     `f64::from(...)` widens the rate to double precision,
        //     `.round()` rounds to nearest,
        //     and `as u64` saturates negative and huge values.
        // Why:
        //     The player requests times in seconds,
        //     and the stream counts frames from the start including priming.
        let frame = (seconds * f64::from(self.rate())).round() as u64;
        // What:
        //     `let wanted = frame.saturating_add(self.header.priming).min(self.header.total);`
        //     adds the priming frames and clamps to the total frame count.
        //     `saturating_add` stops at the largest `u64` instead of wrapping.
        // Why:
        //     `wanted` is the absolute frame position that is the first audible one after the seek.
        let wanted = frame
            .saturating_add(self.header.priming)
            .min(self.header.total);
        // The packet start to resume decoding from defaults to the requested position.
        let mut start = wanted;
        // A target inside the stream snaps back to a packet start so the decoder can begin there.
        if wanted < self.header.total {
            // Snap to the start of the packet containing the requested frame.
            start = self.header.anchor(start);
            // A seek without preceding history primes the codec wrong, so AAC keeps its history frames.
            if let format::Decoder::Aac(decoder) = &self.header.decoder {
                // What:
                //     `start = start.saturating_sub(decoder.seek_history_frames());` moves the resume packet back by the AAC history frames,
                //     clamped at zero.
                //     `saturating_sub` stops at zero,
                //     and `seek_history_frames()` reports how many output frames the AAC decoder needs before the target.
                // Why:
                //     AAC-LC needs the preceding transform and HE-AAC needs its history packets,
                //     or the sound after the seek loses its high-frequency content.
                start = start.saturating_sub(decoder.seek_history_frames());
            }
            // Ask the index for the resume packet's byte address to position the source there.
            let (offset, _, _) = self.header.packet(start)?;
            // Record that the cursor is untrusted until the source is actually moved below.
            self.retry = true;
            // Seek the source to the resume packet's address.
            self.input.seek(SeekFrom::Start(offset))?;
        }
        // What:
        //     `if let format::Decoder::Aac(decoder) = &mut self.header.decoder { decoder.reset(); }`
        //     clears the AAC decoder's history after the move.
        //     The pattern borrows the decoder mutably only when the active decoder is AAC,
        //     and its history is rebuilt from the packets decoded forward from `start`.
        // Why:
        //     Old history belongs to the old playback position and would corrupt the sound after the seek.
        if let format::Decoder::Aac(decoder) = &mut self.header.decoder {
            decoder.reset();
        }
        // Drop the prefetched first packet so the next call decodes from the new position.
        self.first = None;
        // Record the new audible target frame.
        self.wanted = wanted;
        // Restart decoding at the chosen packet.
        self.next = start;
        // Tell the next read to seek to that packet's address before reading.
        self.retry = false;
        // Every field is set to the new position.
        return Ok(());
    }
}

/// What:
///     The `tests` module holds the CAF reader's unit tests in a sidecar file.
/// Why:
///     The package rule keeps tests beside the shipped module in their own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './caf_tests.ts';
/// ```
#[cfg(test)]
#[path = "caf_tests.rs"]
mod tests;
