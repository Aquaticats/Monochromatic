// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Seeking and duration probing for an Ogg Opus stream.
//!     RFC 7845 section 4.6 describes page bisection:
//!     seek in the container clock,
//!     then discard compressed packets only up to the requested pre-roll position.
//!     The player resets its decoder and decodes forward from there.
//!     A page position counts decoded frames through its last completed packet,
//!     and any unfinished suffix of that page is the prefix of the next packet.
//! Why:
//!     Seeking directly by byte position cannot work because Opus packets depend on decoder
//!     history and Ogg pages vary in size,
//!     so this file computes a verified restart page,
//!     rebuilds the exact packet clock state there,
//!     and lets the player decode forward.
//!     Duration probing uses the first completed audio page and a bounded tail check
//!     so a joined file's duration stops at the first recording.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function restartPosition(position: bigint, initial: bigint): bigint | undefined { /* align to 2.5 ms grid */ }
//! class Resume { byte: bigint; sequence: number; clock: Clock; partial: Uint8Array; }
//! class OpusReader<R> {
//!   durationFrames(): bigint | undefined;
//!   seekToFrame(relative: bigint): void;
//! }
//! ```

/// What:
///     `super::page_seek` is the sibling module `ogg_page_seek.rs`:
///     `PageUsable` is the policy trait deciding whether a candidate page can restart its codec,
///     and `Search` carries the byte bounds,
///     sample goal and cadence estimate for the weighted bisection.
/// Why:
///     Opus,
///     Vorbis and FLAC share the tail and bisection probes through these two names,
///     and this file passes its own aligned-page policy to `Pages::locate`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PageUsable, Search } from './ogg_page_seek.ts';
/// ```
use super::page_seek::{
    PageUsable,
    Search,
};
/// What:
///     `super` means the parent `ogg` module (`ogg.rs`).
///     From it this file imports `Clock` (the Opus sample clock),
///     `MAX_AUDIO_PACKET_BYTES_PER_STREAM` (the 61,440-byte packet limit),
///     `OpusReader` (the reader this impl block extends),
///     `Page` (one verified page),
///     `invalid` (the `InvalidData` error constructor),
///     and `page::{HEADER_BYTES, MAX_PAGE}`:
///     `HEADER_BYTES` is the 27-byte fixed page header size and `MAX_PAGE` the largest valid page.
/// Why:
///     Seeking resumes through the same clock,
///     page type and reader fields as linear playback,
///     and the header measurement must match the page reader that computed `first_page_bytes`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Clock, MAX_AUDIO_PACKET_BYTES_PER_STREAM, OpusReader, Page, invalid } from './ogg.ts';
/// import { HEADER_BYTES, MAX_PAGE } from './ogg_page.ts';
/// ```
use super::{
    Clock,
    MAX_AUDIO_PACKET_BYTES_PER_STREAM,
    OpusReader,
    Page,
    invalid,
    page::{
        HEADER_BYTES,
        MAX_PAGE,
    },
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`,
///     `Read` and `Seek` are the traits for reading and moving a source cursor,
///     and `SeekFrom` names a position (`Start(offset)` or `End(0)` here).
/// Why:
///     The seek methods move a seekable source to a verified page,
///     query its end for a tail probe
///     or bisection,
///     and report short or impossible positions as I/O errors.
///     In TypeScript the same job uses a seekable stream or `Blob.slice`,
///     and errors are thrown `Error`s.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// // input.seekStart(offset);
/// // const end = input.seekEnd();
/// ```
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `restart_position` snaps a page's granule position to the nearest Opus packet boundary on the 2.5 ms grid,
///     relative to the cropped stream's initial PCM position.
///     Every Opus packet spans a multiple of 2.5 ms at 48 kHz (RFC 6716 section 2.1.4),
///     which is 120 frames,
///     so a real packet boundary has remainder zero.
///     It corrects single-frame rounding (remainder 0 or 1 below,
///     or 119 above by adding one),
///     and returns `None` for a larger discrepancy because that cannot identify a packet boundary.
///     `u64` is an unsigned 64-bit integer (siblings `u32`,
///     `i64`,
///     `usize`) chosen for absolute frame positions,
///     and `Option<u64>` adds "not aligned" as the absence case.
/// Why:
///     A playback reader that keeps packets across drifting page timestamps must still start
///     its re-seek on a real packet boundary;
///     a larger mismatch is not a rounding artifact
///     and the seek falls back to an earlier verified page and counts packets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restartPosition(position: bigint, initial: bigint): bigint | undefined {
///   const STEP = BigInt(RATE / 400); // 120 frames = 2.5 ms at 48 kHz
///   if (position < initial) return undefined;
///   const remainder = (position - initial) % STEP;
///   if (remainder <= 1n) return position - remainder;
///   if (remainder === STEP - 1n) return position + 1n;
///   return undefined;
/// }
/// ```
fn restart_position(
    position: u64,
    initial: u64,
) -> Option<u64> {
    /// What:
    ///     `const STEP: u64 = super::RATE as u64 / 400;` is the number of 48 kHz frames in 2.5 ms:
    ///     `RATE` is 48,000 frames per second,
    ///     divided by 400 (the number of 2.5 ms steps per second).
    ///     `const` is a compile-time constant with an explicit `u64` type,
    ///     and `as u64` widens the rate constant.
    /// Why:
    ///     Every Opus packet length on the wire is a multiple of 2.5 ms,
    ///     so this step is the modulus that identifies a packet boundary in the sample clock.
    ///     RFC 6716 section 2.1.4 is the source for that grid.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const STEP = BigInt(RATE / 400);
    /// ```
    const STEP: u64 = super::RATE as u64 / 400;
    // What:
    //     `position.checked_sub(initial)?` subtracts the cropped start and returns `None` early
    //     when `position` is below it; `% STEP` takes the non-negative remainder modulo 120.
    //     `?` propagates the `None` from `checked_sub` as this function's `None`.
    // Why:
    //     A position before the stream's initial PCM offset cannot belong to this stream,
    //     and aligning relative to the cropped start keeps cropped streams on the same grid.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (position < initial) return undefined;
    // const remainder = (position - initial) % STEP;
    // ```
    let remainder = position.checked_sub(initial)? % STEP;
    // What:
    //     `if remainder <= 1` treats a position up to one frame after a packet boundary as that boundary
    //     and returns `position - remainder`; `if remainder == STEP - 1` treats one frame before the next
    //     boundary as that boundary and returns `position.checked_add(1)`.
    // Why:
    //     One-frame rounding in drift recovery should correct to the real boundary,
    //     while any larger offset is not a rounding error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (remainder <= 1n) return position - remainder;
    // if (remainder === STEP - 1n) return position + 1n;
    // ```
    if remainder <= 1 {
        return Some(position - remainder);
    }
    if remainder == STEP - 1 {
        return position.checked_add(1);
    }
    // What:
    //     `None` is the absent variant of `Option`, meaning the position is not within rounding of a boundary.
    // Why:
    //     A larger discrepancy cannot identify a packet boundary, so the caller must search from an earlier page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///     `OpusPagePolicy` implements `PageUsable` for the shared seek search.
///     `playback` chooses whether drift alignment applies (strict packet inspection does not align),
///     `initial` is the cropped stream's initial PCM frame position,
///     and `goal` is the target absolute frame the aligned restart must not pass.
/// Why:
///     A strict reader already holds each page's granule as the page position,
///     while a playback reader that tolerates drift must also keep the page on the Opus frame grid
///     relative to the cropped start;
///     carrying those values in a struct avoids a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OpusPagePolicy implements PageUsable {
///   constructor(private playback: boolean, private initial: bigint, private goal: bigint) {}
///   usable(page: Page): boolean { /* check grid alignment and goal */ }
/// }
/// ```
struct OpusPagePolicy {
    /// What:
    ///     `playback: bool` is true when the drift-tolerant playback policy is active;
    ///     `bool` is Rust's two-value boolean type.
    /// Why:
    ///     A strict packet inspector must see timestamp errors instead of aligning drift,
    ///     and playback chooses the aligning rule.
    playback: bool,
    /// What:
    ///     `initial: u64` is the stream's initial absolute PCM frame position.
    /// Why:
    ///     Grid alignment is measured from the cropped stream start,
    ///     not from zero.
    initial: u64,
    /// What:
    ///     `goal: u64` is the target absolute PCM frame from the caller's search.
    /// Why:
    ///     An aligned page after the goal cannot become a restart anchor before the target.
    goal: u64,
}

/// What:
///     `impl PageUsable for OpusPagePolicy` provides the trait method the shared `locate` calls
///     to decide whether a candidate page can restart Opus at or before the goal.
/// Why:
///     The shared search accepts any type implementing `PageUsable`,
///     and this one carries the Opus-specific alignment rule without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // PageUsable requires usable(page: Page): boolean.
/// ```
impl PageUsable for OpusPagePolicy {
    /// What:
    ///     `usable` returns true when the page can be the seek anchor:
    ///     for a strict reader always,
    ///     and for playback only when the granule is non-negative,
    ///     aligns to a packet boundary on the 2.5 ms grid relative to `initial`,
    ///     and that aligned frame is at or before `goal`.
    /// Why:
    ///     An unaligned or post-goal page cannot restart the decoder correctly before the target,
    ///     so the search must treat it like any other rejected candidate and narrow its range.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// usable(page: Page): boolean {
    ///   if (!this.playback) return true;
    ///   if (page.granule < 0n) return false;
    ///   const frame = restartPosition(page.granule, this.initial);
    ///   return frame !== undefined && frame <= this.goal;
    /// }
    /// ```
    fn usable(
        &self,
        page: &Page,
    ) -> bool {
        // What:
        //     `if !self.playback { return true; }` lets a strict reader accept any candidate page
        //     whose granule and stream checks already passed in the search.
        // Why:
        //     Strict inspection does not realign page positions, so any valid page on this stream is usable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.playback) return true;
        // ```
        if !self.playback {
            return true;
        }
        // What:
        //     `if page.granule < 0 { return false; }` rejects an incomplete page's `-1` granule
        //     before the unsigned conversion below.
        // Why:
        //     A negative granule has no frame position to align.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (page.granule < 0n) return false;
        // ```
        if page.granule < 0 {
            return false;
        }
        // What:
        //     `match restart_position(page.granule as u64, self.initial)` converts the signed granule
        //     after the negative check and checks whether the aligned frame `Some(frame)` is at or before
        //     the goal; `None` means the page is not near a packet boundary and returns false.
        // Why:
        //     Only a page aligned to the Opus 2.5 ms packet grid can restart the decoder without
        //     decoding the preceding packets, and only before the target.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const frame = restartPosition(page.granule, this.initial);
        // return frame !== undefined && frame <= this.goal;
        // ```
        return match restart_position(page.granule as u64, self.initial) {
            // An aligned boundary is usable only at or before the goal.
            Some(frame) => frame <= self.goal,
            // A page not near a boundary cannot restart the decoder.
            None => false,
        };
    }
}

/// What:
///     `is_full_segment` reports whether a borrowed segment-length byte is the full 255-byte marker.
///     `size: &&u8` is a reference to the reference yielded by a reversed slice iterator,
///     because iterator adapters pass their predicate each item by reference.
/// Why:
///     `after_page` counts trailing full laces with `Iterator::take_while`,
///     and naming this predicate keeps the RFC 3533 rule readable without a closure for a stateless test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isFullSegment(size: number): boolean { return size === 255; }
/// ```
fn is_full_segment(size: &&u8) -> bool {
    // What:
    //     `**size == u8::MAX` dereferences both borrow layers to compare the byte with 255.
    // Why:
    //     A 255-byte lace is a full segment, so its packet continues on the next segment or page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return size === 255;
    // ```
    return **size == u8::MAX;
}

/// What:
///     `Resume` holds the state needed to continue reading just after a verified page:
///     the byte offset after it,
///     the next expected sequence number,
///     the reconstructed `Clock`,
///     and any trailing incomplete packet bytes.
/// Why:
///     Both a rewind to the first audio page and a seek anchor produce this one state shape,
///     so `resume` can install either without separate code paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Resume = { byte: bigint; sequence: number; clock: Clock; partial: Uint8Array };
/// ```
struct Resume {
    /// What:
    ///     `byte: u64` is the absolute byte offset where reading resumes.
    /// Why:
    ///     `resume` seeks the source there before any page read.
    byte: u64,
    /// What:
    ///     `sequence: u32` is the sequence number the next page must carry.
    /// Why:
    ///     The page reader's continuity check is reinstalled with this number.
    sequence: u32,
    /// What:
    ///     `clock: Clock` is the sample clock state matching the resumed position.
    /// Why:
    ///     Packet timestamps and trims must continue exactly as linear playback would produce them.
    clock: Clock,
    /// What:
    ///     `partial: Vec<u8>` holds any unfinished packet suffix from the anchor page.
    /// Why:
    ///     A page ending mid-packet requires those bytes to complete the next packet read on the following page.
    partial: Vec<u8>,
}

/// What:
///     `impl<R: Read + Seek> OpusReader<R>` adds the seek and duration methods to `OpusReader`
///     for any source `R` that can read and seek.
/// Why:
///     Seeking needs source repositioning and end queries,
///     while plain packet reading needs only `Read`;
///     keeping these methods on a bounded impl block makes that requirement explicit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on OpusReader<R extends ReadSeek>.
/// ```
impl<R: Read + Seek> OpusReader<R> {
    /// What:
    ///     `first_byte` resolves the absolute byte offset of the first audio page
    ///     and caches it in `self.audio_start` after the first call.
    /// Why:
    ///     A caller may have opened this stream inside a larger byte source (for example after an ID3 tag),
    ///     so the audio's absolute address is the current source position minus the bytes read since the headers.
    ///     Caching it on the first reposition keeps later rewinds from recomputing from a moved cursor.
    ///
    /// # Errors
    /// Propagates source seek errors,
    /// and returns `InvalidData` when the computed offset would underflow.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// firstByte(): bigint {
    ///   if (this.audioStart !== undefined) return this.audioStart;
    ///   const consumed = this.pages.bytesRead - this.headerBytes;
    ///   const position = this.pages.input.position();
    ///   if (position < consumed) throw invalid("Ogg input position precedes its headers");
    ///   this.audioStart = position - consumed;
    ///   return this.audioStart;
    /// }
    /// ```
    fn first_byte(&mut self) -> io::Result<u64> {
        // What:
        //     `if let Some(position) = self.audio_start` runs when the cached address exists,
        //     and `return Ok(position);` returns a copy of it immediately.
        // Why:
        //     The offset never changes for a given reader, so later seeks reuse the first computation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.audioStart !== undefined) return this.audioStart;
        // ```
        if let Some(position) = self.audio_start {
            return Ok(position);
        }
        // What:
        //     `let consumed = self.pages.bytes_read - self.header_bytes;` is the number of audio bytes
        //     read since the headers ended.
        // What:
        //     `self.pages.input.stream_position()?` asks the source for its current absolute byte position
        //     without moving it.
        //     `position.checked_sub(consumed)` subtracts the audio bytes read so far,
        //     and `let Some(offset) = ... else { return Err(...) }` rejects a computed negative offset.
        // Why:
        //     The source position now may already be past some audio pages; subtracting the bytes read since
        //     the headers gives the exact byte where the first audio page began.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const consumed = this.pages.bytesRead - this.headerBytes;
        // const position = this.pages.input.position();
        // if (position < consumed) throw invalid("Ogg input position precedes its headers");
        // const offset = position - consumed;
        // ```
        let consumed = self.pages.bytes_read - self.header_bytes;
        let position = self.pages.input.stream_position()?;
        let Some(offset) = position.checked_sub(consumed) else {
            return Err(invalid("Ogg input position precedes its headers"));
        };
        // What:
        //     `self.audio_start = Some(offset);` caches the computed offset in the option field.
        // Why:
        //     Later rewinds need the same address without relying on the source's current position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.audioStart = offset;
        // ```
        self.audio_start = Some(offset);
        // What:
        //     `return Ok(offset);` returns the computed absolute address as the success value.
        // Why:
        //     The caller uses this byte as the rewind position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return offset;
        // ```
        return Ok(offset);
    }

    /// What:
    ///     `initial_pcm` reads pages until the first page that completes at least one packet,
    ///     retaining those packets in `ready`,
    ///     and returns that first packet's absolute PCM start frame.
    /// Why:
    ///     A cropped stream's granule timeline starts above zero,
    ///     and the initial PCM position is computed by the clock from the first completed packet page.
    ///     Empty pages or pages holding only a fragment must not turn a metadata or duration query
    ///     into an unbounded scan,
    ///     so the read is bounded by the worst-case pages of one maximal packet
    ///     plus one maximal page.
    ///
    /// # Errors
    /// Returns `InvalidData` when no complete Opus packet is found before the stream ends or the prefix bound,
    /// and propagates page,
    /// read and clock errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// initialPcm(): bigint {
    ///   const SEGMENT = 255;
    ///   const PREFIX_LIMIT = MAX_PAGE + (MAX_AUDIO_PACKET_BYTES_PER_STREAM / SEGMENT) * (HEADER_BYTES + 1 + SEGMENT);
    ///   const before = this.pages.bytesRead;
    ///   while (this.firstFrame === undefined) {
    ///     if (this.ended || this.pages.bytesRead - before >= PREFIX_LIMIT)
    ///       throw invalid("No complete Opus packet at the start of the stream");
    ///     this.readPage();
    ///   }
    ///   return this.firstFrame!;
    /// }
    /// ```
    fn initial_pcm(&mut self) -> io::Result<u64> {
        /// What:
        ///     `const SEGMENT: usize = u8::MAX as usize;` is the largest segment byte length (255),
        ///     used to divide the maximal packet size in the prefix bound below.
        ///     `usize` matches the byte arithmetic,
        ///     and `u8::MAX as usize` widens the byte maximum.
        /// Why:
        ///     Counting how many 255-byte continuations a maximal packet needs requires its segment width.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const SEGMENT = 255;
        /// ```
        const SEGMENT: usize = u8::MAX as usize;
        /// What:
        ///     `const PREFIX_LIMIT: usize` bounds how many bytes of leading pages may be read before giving up:
        ///     one maximal page plus,
        ///     for every 255-byte segment of the maximal packet,
        ///     one page header,
        ///     one lace byte and one full 255-byte segment.
        /// Why:
        ///     The limit allows any legal first packet at the stream start to complete,
        ///     while stopping a file of empty pages from making a seek or duration query scan forever.
        const PREFIX_LIMIT: usize =
            MAX_PAGE + (MAX_AUDIO_PACKET_BYTES_PER_STREAM / SEGMENT) * (HEADER_BYTES + 1 + SEGMENT);
        // What:
        //     `let before = self.pages.bytes_read;` records the page reader's byte total at entry,
        //     so the loop can measure how many bytes it has read from here.
        // Why:
        //     `bytes_read` is cumulative over the reader's lifetime; subtracting `before` bounds only this scan.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const before = this.pages.bytesRead;
        // ```
        let before = self.pages.bytes_read;
        // What:
        //     `while self.first_frame.is_none()` loops until the clock records the first completed packet's
        //     start frame. `self.ended || self.pages.bytes_read - before >= PREFIX_LIMIT as u64`
        //     stops at the stream end or when the byte bound is reached, returning the fixed invalid error.
        //     Otherwise `self.read_page()?` reads the next page and propagates any error.
        // Why:
        //     Pages before the first completed packet may contain only metadata or packet fragments,
        //     and the clock sets `first_frame` only once a complete packet exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (this.firstFrame === undefined) {
        //   if (this.ended || this.pages.bytesRead - before >= BigInt(PREFIX_LIMIT))
        //     throw invalid("No complete Opus packet at the start of the stream");
        //   this.readPage();
        // }
        // ```
        while self.first_frame.is_none() {
            if self.ended || self.pages.bytes_read - before >= PREFIX_LIMIT as u64 {
                return Err(invalid(
                    "No complete Opus packet at the start of the stream",
                ));
            }
            self.read_page()?;
        }
        // What:
        //     `Ok(self.first_frame.expect("a completed packet set the offset"))` unwraps the optional
        //     first frame and wraps it as the success result.
        //     `expect` panics only if the loop ended without a value, which the loop condition makes impossible.
        // Why:
        //     The caller needs the initial absolute PCM frame for duration and wanted-position arithmetic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.firstFrame!;
        // ```
        return Ok(self.first_frame.expect("a completed packet set the offset"));
    }

    /// What:
    ///     `duration_frames` returns the number of audible 48 kHz frames,
    ///     excluding the initial offset,
    ///     pre-skip and end padding,
    ///     or `None` when the final page is unavailable.
    ///     It leaves the next packet unchanged.
    ///     `&mut self` lets the probe read pages and seek the source.
    /// Why:
    ///     A single stream needs only its first completed audio page and a bounded tail window.
    ///     Joined recordings are checked for a clean boundary before publishing the duration,
    ///     and a growing source can call `known_duration_frames` without touching the tail.
    ///
    /// # Errors
    /// Reports an I/O failure,
    /// an interleaved stream or an invalid clock;
    /// a missing final page yields `None`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationFrames(): bigint | undefined {
    ///   if (this.verifiedEnd !== undefined) return this.duration;
    ///   this.firstByte();
    ///   const initial = this.initialPcm();
    ///   const saved = this.pages.input.position();
    ///   const finished = this.ended && this.duration !== undefined ? this.clock.previousGranule : undefined;
    ///   const last = this.pages.playbackTail(saved, finished);
    ///   if (last === undefined) return undefined;
    ///   const duration = last.granule - (initial + BigInt(this.header.preSkip));
    ///   this.duration = duration; this.verifiedEnd = last.byte;
    ///   return duration;
    /// }
    /// ```
    pub fn duration_frames(&mut self) -> io::Result<Option<u64>> {
        // What:
        //     `if self.verified_end.is_some()` checks whether the tail was already checked for this stream;
        //     then `return Ok(self.duration);` returns the cached duration without touching the source.
        // Why:
        //     Repeating a duration query should neither re-read the tail nor move the cursor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.verifiedEnd !== undefined) return this.duration;
        // ```
        if self.verified_end.is_some() {
            return Ok(self.duration);
        }
        // What:
        //     `self.first_byte()?` records the absolute audio offset before any out-of-order reads
        //     change the source position.
        // Why:
        //     Once the tail probe seeks to the end, the original audio start could not be recomputed from
        //     the current position; resolving it first keeps future rewinds accurate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.firstByte();
        // ```
        self.first_byte()?;
        // What:
        //     `let initial = self.initial_pcm()?;` reads to the first page completing a packet
        //     and returns that packet's absolute PCM start frame.
        // Why:
        //     Duration is the final granule minus the first audible frame, which is this initial frame
        //     plus the stream's pre-skip.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const initial = this.initialPcm();
        // ```
        let initial = self.initial_pcm()?;
        // What:
        //     `let saved = self.pages.input.stream_position()?;` records the byte just after the first audio
        //     page so the tail probe can start there and restore the cursor after probing.
        // Why:
        //     The playback tail probe takes `next` as the byte where the first stream's remaining pages begin.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const saved = this.pages.input.position();
        // ```
        let saved = self.pages.input.stream_position()?;
        // What:
        //     `finished` is `Option<u64>`: when linear playback already reached the last page and
        //     `duration` is known, `self.clock.previous_granule` supplies the final granule; otherwise `None`.
        //     `self.ended && self.duration.is_some()` is an `if` expression whose branches produce the option.
        // Why:
        //     A stream that already reached its end does not need a tail read to know the final granule,
        //     while an unread stream needs the bounded tail probe to find it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const finished = this.ended && this.duration !== undefined ? this.clock.previousGranule : undefined;
        // ```
        let finished = if self.ended && self.duration.is_some() {
            self.clock.previous_granule
        } else {
            None
        };
        // What:
        //     `self.pages.playback_tail(saved, finished)?` asks the chain helper for the first stream's
        //     verified boundary, and `let Some(last) = ... else { return Ok(None); }` returns `None`
        //     when no final page is available yet.
        // Why:
        //     A partial or growing source may not have its end page yet; duration stays unknown until it does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const last = this.pages.playbackTail(saved, finished);
        // if (last === undefined) return undefined;
        // ```
        let Some(last) = self.pages.playback_tail(saved, finished)? else {
            return Ok(None);
        };
        // What:
        //     `last.granule.checked_sub(initial + u64::from(self.header.pre_skip))` subtracts the first audible
        //     frame (initial PCM position plus pre-skip) from the final granule; `u64::from` widens pre-skip.
        //     `let Some(duration) = ... else { return Err(...) }` rejects a final position before the first audible frame.
        // Why:
        //     RFC 7845 section 4.5 allows an initial offset and pre-skip, and audible duration excludes both;
        //     a final granule below that first audible frame makes the stream inconsistent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (last.granule < initial + BigInt(this.header.preSkip)) throw invalid("Ogg end precedes the first audible frame");
        // const duration = last.granule - (initial + BigInt(this.header.preSkip));
        // ```
        let Some(duration) = last
            .granule
            .checked_sub(initial + u64::from(self.header.pre_skip))
        else {
            return Err(invalid("Ogg end precedes the first audible frame"));
        };
        // What:
        //     `self.duration = Some(duration);` stores the learned duration, and
        //     `self.verified_end = Some(last.byte);` stores the verified first-stream byte end.
        // Why:
        //     Later duration queries answer from the cache, and seeks must not bisect past the first stream end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.duration = duration;
        // this.verifiedEnd = last.byte;
        // ```
        self.duration = Some(duration);
        self.verified_end = Some(last.byte);
        // What:
        //     `return Ok(self.duration);` returns the stored optional duration as the success value.
        // Why:
        //     The player learns the audible length or that it is still unknown.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.duration;
        // ```
        return Ok(self.duration);
    }
    /// What:
    ///     `after_page` builds the `Resume` state for reading just after a verified anchor page:
    ///     it preserves the anchor's trailing incomplete packet bytes,
    ///     computes its position and the clock state (previous granule,
    ///     audible end and remaining skip),
    ///     and returns the byte after the page with the next sequence number.
    ///     `page` is the anchor page by value,
    ///     `byte` is the offset just past it,
    ///     and `initial` is the stream's initial PCM frame.
    /// Why:
    ///     A seek cannot decode a continuation on its own or repeat pre-skip,
    ///     so trailing full-lace bytes become the prefix of the next packet and the clock's
    ///     initial skip is derived relative to the anchor position.
    ///     A playback reader that tolerates drift aligns the anchor to the Opus packet grid.
    ///
    /// # Errors
    /// Returns `InvalidData` when the anchor granule precedes the stream start,
    /// the trailing packet prefix exceeds the packet limit or is the whole page,
    /// or the playback anchor is not aligned to the Opus packet grid.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// afterPage(page: Page, byte: bigint, initial: bigint): Resume {
    ///   const position = BigInt(page.granule);
    ///   const preSkip = BigInt(this.header.preSkip);
    ///   if (position < initial) throw invalid("Ogg seek position precedes the start");
    ///   let segments = 0; for (const size of page.laces.toReversed()) { if (size !== 255) break; segments++; }
    ///   const trailing = segments * 255;
    ///   if (trailing > MAX_AUDIO_PACKET_BYTES_PER_STREAM || segments === page.laces.length) throw invalid("Ogg seek page has no complete Opus packet");
    ///   const partial = page.body.slice(page.body.length - trailing);
    ///   const decoded = this.playThroughDrift ? restartPosition(position, initial) : position;
    ///   if (decoded === undefined) throw invalid("Unaligned Opus seek page");
    ///   return {
    ///     byte, sequence: (page.sequence + 1) >>> 0, partial,
    ///     clock: { previousGranule: position, audible: max(initial, decoded - preSkip), skip: max(0, initial + preSkip - decoded) },
    ///   };
    /// }
    /// ```
    fn after_page(
        &self,
        page: Page,
        byte: u64,
        initial: u64,
    ) -> io::Result<Resume> {
        // What:
        //     `let position = page.granule as u64;` converts a verified anchor page's non-negative
        //     granule to an unsigned frame position.
        //     `let pre_skip = u64::from(self.header.pre_skip);` widens the stream's pre-skip for arithmetic.
        // Why:
        //     The clock after the anchor starts from this page's position and must know the whole pre-skip
        //     to decide how many frames are still to be discarded and where audible output begins.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const position = BigInt(page.granule);
        // const preSkip = BigInt(this.header.preSkip);
        // ```
        let position = page.granule as u64;
        let pre_skip = u64::from(self.header.pre_skip);
        // What:
        //     `if position < initial` checks that the anchor does not lie before the stream's
        //     initial absolute PCM position.
        // Why:
        //     A page before the cropped stream start cannot be a resume point inside this recording.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (position < initial) throw invalid("Ogg seek position precedes the start");
        // ```
        if position < initial {
            return Err(invalid("Ogg seek position precedes the start"));
        }
        // What:
        //     `page.laces.iter().rev()` walks the lace bytes from the last one backward,
        //     and `.take_while(is_full_segment)` keeps taking while the byte is 255.
        //     `take_while` is a standard iterator adapter that stops at the first false,
        //     and `.count()` returns the number of found bytes as `usize`.
        // Why:
        //     Trailing full laces are the prefix of an unfinished packet that continues on the next page;
        //     the standard iterator expresses this short-circuit scan more briefly than a manual loop,
        //     at the same speed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const segments = page.laces.toReversed().findIndex((size) => size !== 255);
        // const count = segments === -1 ? page.laces.length : segments;
        // ```
        let segments = page.laces.iter().rev().take_while(is_full_segment).count();
        // What:
        //     `let trailing = segments * usize::from(u8::MAX);` multiplies the trailing full-lace count
        //     by 255 to get the unfinished packet's byte length.
        // Why:
        //     `trailing` is the number of bytes from the page body to carry into the next packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const trailing = segments * 255;
        // ```
        let trailing = segments * usize::from(u8::MAX);
        // What:
        //     `if trailing > MAX_AUDIO_PACKET_BYTES_PER_STREAM || segments == page.laces.len()` checks
        //     that the trailing partial packet is within the RFC 7845 section 6 packet limit
        //     and that not all laces are full (which would mean the page completed no packet).
        // Why:
        //     A seek anchor must contain at least one complete packet to establish its clock,
        //     and an oversized prefix cannot be decoded under the stored packet bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (trailing > MAX_AUDIO_PACKET_BYTES_PER_STREAM || segments === page.laces.length)
        //   throw invalid("Ogg seek page has no complete Opus packet");
        // ```
        if trailing > MAX_AUDIO_PACKET_BYTES_PER_STREAM || segments == page.laces.len() {
            return Err(invalid("Ogg seek page has no complete Opus packet"));
        }
        // What:
        //     `page.body[page.body.len() - trailing..].to_vec()` borrows the trailing body bytes
        //     and copies them into an owned `Vec<u8>`; `to_vec()` allocates a copy from a slice.
        // Why:
        //     The resume state must outlive the anchor `Page` value, so the unfinished packet bytes need ownership.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const partial = page.body.subarray(page.body.length - trailing);
        // ```
        let partial = page.body[page.body.len() - trailing..].to_vec();
        // What:
        //     `let decoded = if self.play_through_drift { ... } else { position };`
        //     selects the page's decoded frame position. For playback it calls `restart_position(position, initial)`,
        //     returning an `InvalidData` error when the granule is not near a packet boundary;
        //     a strict reader uses the granule directly.
        // Why:
        //     In drift-tolerant playback, resuming must start on the Opus packet grid
        //     so timestamps and trims match linear playback; a strict reader keeps the reported position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let decoded = position;
        // if (this.playThroughDrift) {
        //   const aligned = restartPosition(position, initial);
        //   if (aligned === undefined) throw invalid("Unaligned Opus seek page");
        //   decoded = aligned;
        // }
        // ```
        let decoded = if self.play_through_drift {
            let Some(aligned) = restart_position(position, initial) else {
                return Err(invalid("Unaligned Opus seek page"));
            };
            aligned
        } else {
            position
        };
        // What:
        //     `Clock { previous_granule: Some(position), audible: initial.max(decoded.saturating_sub(pre_skip)), skip: (initial + pre_skip).saturating_sub(decoded) as u32 }`
        //     reconstructs the sample clock at the anchor:
        //     the previous page position is this anchor's granule,
        //     the audible end is the later of the initial stream position and the anchor position minus pre-skip,
        //     and the remaining skip is how much of initial+pre-skip is still to discard at this anchor.
        //     `saturating_sub` clamps at zero instead of underflowing, and `as u32` narrows the remaining
        //     skip because it is at most the `u16` pre-skip.
        // Why:
        //     The next page's clock continues from the anchor as if every earlier page had been stamped linearly,
        //     including how much pre-skip remains when the anchor lies before the first audible frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const clock = {
        //   previousGranule: position,
        //   audible: max(initial, decoded - preSkip < 0n ? 0n : decoded - preSkip),
        //   skip: Number(max(0n, initial + preSkip - decoded)),
        // };
        // ```
        let clock = Clock {
            previous_granule: Some(position),
            audible: initial.max(decoded.saturating_sub(pre_skip)),
            skip: (initial + pre_skip).saturating_sub(decoded) as u32,
        };
        // What:
        //     `Ok(Resume { byte, sequence: page.sequence.wrapping_add(1), clock, partial })`
        //     packages the resume byte, the next expected sequence number with wrapping modulo 2^32,
        //     the reconstructed clock and the trailing partial bytes.
        // Why:
        //     `resume` installs all four so the next page read continues the stream correctly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { byte, sequence: (page.sequence + 1) >>> 0, clock, partial };
        // ```
        return Ok(Resume {
            byte,
            sequence: page.sequence.wrapping_add(1),
            clock,
            partial,
        });
    }

    /// What:
    ///     `resume` seeks the source to `point.byte`,
    ///     reinstalls the expected serial and sequence,
    ///     replaces the partial bytes and clock with the point's,
    ///     clears queued packets and clears `ended`.
    /// Why:
    ///     Every seek,
    ///     whether a rewind or an anchor,
    ///     must drop packets buffered at the old position
    ///     and make page continuity start at the new point.
    ///
    /// # Errors
    /// Propagates source seek errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// resume(point: Resume): void {
    ///   this.pages.input.seekStart(point.byte);
    ///   this.pages.expected = [this.firstExpected[0], point.sequence];
    ///   this.partial = point.partial;
    ///   this.clock = point.clock;
    ///   this.ready = [];
    ///   this.ended = false;
    /// }
    /// ```
    fn resume(
        &mut self,
        point: Resume,
    ) -> io::Result<()> {
        // What:
        //     `self.pages.input.seek(SeekFrom::Start(point.byte))?` moves the source to the resume byte,
        //     and `self.pages.expected = Some((self.first_expected.0, point.sequence))` reinstalls
        //     the stream serial with the point's next expected sequence number.
        //     `self.partial = point.partial` moves the trailing unfinished bytes in,
        //     and `self.clock = point.clock` moves the reconstructed clock in.
        //     `self.ready.clear()` empties the old packet queue and `self.ended = false` allows reading again.
        // Why:
        //     The page parser must accept the next page as the exact successor of the resume point,
        //     and buffered packets from the previous position must not leak into the new output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pages.input.seekStart(point.byte);
        // this.pages.expected = [this.firstExpected[0], point.sequence];
        // this.partial = point.partial;
        // this.clock = point.clock;
        // this.ready = [];
        // this.ended = false;
        // ```
        self.pages.input.seek(SeekFrom::Start(point.byte))?;
        self.pages.expected = Some((self.first_expected.0, point.sequence));
        self.partial = point.partial;
        self.clock = point.clock;
        self.ready.clear();
        self.ended = false;
        // What:
        //     `Ok(())` is the success value carrying Rust's unit type `void`.
        // Why:
        //     The reader is now positioned to read from the resume point.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///     `seek_to_frame` seeks to a packet at or before an audible frame `relative` to this track
    ///     (elapsed time from the first audible frame),
    ///     clamping at the end and leaving the packet
    ///     containing the requested frame at the front of `ready` without trimming it.
    ///     The caller subtracts decoder pre-roll before seeking and decodes to the exact frame.
    ///     Rewinding to frame zero needs no length probe and restores the stream start.
    /// Why:
    ///     Packet timestamps and trims must match linear playback exactly,
    ///     including completely discarded packets at frame zero,
    ///     so seeking either reuses a buffered packet,
    ///     resumes from a verified anchor page,
    ///     or rewinds to the first audio page.
    ///     The requested frame's packet stays whole because trimming it to the exact frame is the
    ///     player's job after decoder pre-roll.
    ///
    /// # Errors
    /// Propagates source errors and inconsistent page or packet timing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seekToFrame(relative: bigint): void {
    ///   const rewind: Resume = { byte: this.firstByte(), sequence: this.firstExpected[1], partial: new Uint8Array(0), clock: initialClock };
    ///   if (relative === 0n) return this.resume(rewind);
    ///   const initial = this.initialPcm();
    ///   const target = this.duration !== undefined ? min(relative, this.duration - 1n) : relative;
    ///   const wanted = initial + target;
    ///   const buffered = this.ready.length > 0 && this.ready[0].startFrame <= wanted && wanted < this.clock.audible;
    ///   if (!buffered) {
    ///     const point = target < this.firstPageFrames - preSkip ? rewind : locateAnchor(...) ?? rewind;
    ///     this.resume(point);
    ///     while (!this.ended && this.clock.audible <= wanted) this.readPage();
    ///   }
    ///   while (this.ready.length > 1 && this.ready[1].startFrame <= wanted) this.ready.shift();
    /// }
    /// ```
    pub fn seek_to_frame(
        &mut self,
        relative: u64,
    ) -> io::Result<()> {
        // What:
        //     The rewind `Resume` records the absolute audio start from `self.first_byte()?`,
        //     the first audio page's expected sequence from `self.first_expected.1`,
        //     an empty partial packet vector (`Vec::new()`), and the fresh `Clock`
        //     with no previous granule, zero audible frames and the whole pre-skip to discard.
        // Why:
        //     Frame zero always starts at the first audio page with the header clock state,
        //     and this value both handles `relative == 0` and serves as the fallback when no anchor is found.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rewind = {
        //   byte: this.firstByte(), sequence: this.firstExpected[1], partial: new Uint8Array(0),
        //   clock: { previousGranule: undefined, audible: 0n, skip: this.header.preSkip },
        // };
        // ```
        let rewind = Resume {
            byte: self.first_byte()?,
            sequence: self.first_expected.1,
            partial: Vec::new(),
            clock: Clock {
                previous_granule: None,
                audible: 0,
                skip: u32::from(self.header.pre_skip),
            },
        };
        // What:
        //     `if relative == 0 { return self.resume(rewind); }` rewinds directly for frame-zero requests
        //     without reading the first page or probing.
        // Why:
        //     Rewinding needs no length or first-packet measurement and is the common restart case.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (relative === 0n) return this.resume(rewind);
        // ```
        if relative == 0 {
            return self.resume(rewind);
        }
        // What:
        //     `let initial = self.initial_pcm()?;` reads to the first page completing a packet and returns
        //     the absolute PCM frame where the stream's timeline starts.
        // Why:
        //     The requested relative frame becomes an absolute wanted frame by adding this initial position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const initial = this.initialPcm();
        // ```
        let initial = self.initial_pcm()?;
        // What:
        //     `target` is the clamped relative frame: when `self.duration` is `Some(frames)`,
        //     `relative.min(frames.saturating_sub(1))` clamps to the last audible frame; otherwise `relative` is kept.
        // Why:
        //     A request at or past the end must still return the final packet rather than an anchor past the stream.
        //     `saturating_sub(1)` keeps an empty-duration case at zero instead of underflowing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = this.duration !== undefined ? min(relative, max(0n, this.duration - 1n)) : relative;
        // ```
        let target = match self.duration {
            Some(frames) => relative.min(frames.saturating_sub(1)),
            None => relative,
        };
        // What:
        //     `let wanted = initial.saturating_add(target);` converts the clamped relative target to an
        //     absolute PCM frame number on the stream timeline, clamping at `u64::MAX`.
        // Why:
        //     Packet start frames and the clock's audible position are absolute (including a cropped start),
        //     so comparisons with buffered and newly read packets use absolute frames.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wanted = initial + target;
        // ```
        let wanted = initial.saturating_add(target);
        // What:
        //     `buffered` checks whether the packet at the front of `ready` already covers `wanted`:
        //     the front packet exists, starts at or before `wanted`, and `wanted` is before `clock.audible`
        //     (the end of the packets stamped so far).
        // Why:
        //     A seek inside already-buffered packets needs no reposition or page read;
        //     the discard loop below then trims queued packets before the wanted one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const buffered = this.ready.length > 0 && this.ready[0].startFrame <= wanted && wanted < this.clock.audible;
        // ```
        let buffered = match self.ready.front() {
            Some(packet) => packet.start_frame <= wanted && wanted < self.clock.audible,
            None => false,
        };
        // What:
        //     `if !buffered { ... }` enters repositioning only when the wanted frame is not already buffered:
        //     it computes `point`, a `Resume` from either the rewind or a verified anchor,
        //     calls `self.resume(point)?`, then reads pages until `clock.audible > wanted` or the stream ends.
        // Why:
        //     After repositioning the reader must decode forward from the anchor until the packet containing
        //     the target is stamped, because the anchor's own first packet may be before it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!buffered) {
        //   const point = /* rewind or located anchor */;
        //   this.resume(point);
        //   while (!this.ended && this.clock.audible <= wanted) this.readPage();
        // }
        // ```
        if !buffered {
            // What:
            //     `let pre_skip = u64::from(self.header.pre_skip);` widens the stream's pre-skip for the
            //     first-page threshold comparison.
            // Why:
            //     `first_page_frames` counts decoded frames through the first page including pre-skip,
            //     and the first audible span is that minus pre-skip.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const preSkip = BigInt(this.header.preSkip);
            // ```
            let pre_skip = u64::from(self.header.pre_skip);
            // What:
            //     `point` chooses the resume state: if `target < self.first_page_frames.saturating_sub(pre_skip)`,
            //     the target is inside the first page's audible span, so the rewind state is used;
            //     otherwise the `else` block tries to locate a verified restart page.
            // Why:
            //     A target in the first page is fastest and exact by rewinding,
            //     while later targets need a page anchor to avoid decoding from the start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let point: Resume;
            // if (target < this.firstPageFrames - preSkip) point = rewind;
            // else { /* search and build anchor or fall back to rewind */ }
            // ```
            let point = if target < self.first_page_frames.saturating_sub(pre_skip) {
                rewind
            } else {
                // What:
                //     `let end = match self.verified_end { Some(known) => known, None => self.pages.input.seek(SeekFrom::End(0))? };`
                //     uses the already-verified first-stream byte end when present; otherwise it asks the
                //     source for the physical file end with `SeekFrom::End(0)`.
                // Why:
                //     Bisection must not search past the first recording, and a complete source supplies its
                //     end; a held source without a known end seeks the underlying end only if it can.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const end = this.verifiedEnd ?? this.pages.input.seekEnd();
                // ```
                let end = match self.verified_end {
                    Some(known) => known,
                    None => self.pages.input.seek(SeekFrom::End(0))?,
                };
                // What:
                //     The `Search` struct fills the shared bisection inputs:
                //     byte range `start: rewind.byte` to `end`, `serial: self.first_expected.0`,
                //     `relative: target`, `goal: (initial + pre_skip).saturating_add(target)`,
                //     `duration: self.duration`, and page cadence from the first page's measurements.
                // Why:
                //     `goal` is in the container's granule timeline, which includes the initial PCM
                //     position and pre-skip on top of the audible target, so the search stops at
                //     a page whose granule is at or before that absolute sample position.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const search: Search = {
                //   start: rewind.byte, end, serial: this.firstExpected[0], relative: target,
                //   goal: initial + preSkip + target, duration: this.duration,
                //   pageBytes: this.firstPageBytes, pageFrames: this.firstPageFrames,
                // };
                // ```
                let search = Search {
                    start: rewind.byte,
                    end,
                    serial: self.first_expected.0,
                    relative: target,
                    goal: (initial + pre_skip).saturating_add(target),
                    duration: self.duration,
                    page_bytes: self.first_page_bytes,
                    page_frames: self.first_page_frames,
                };
                // What:
                //     `playback` copies the reader's drift policy and `goal` copies the absolute target;
                //     `self.pages.locate(search, OpusPagePolicy { playback, initial, goal })?`
                //     runs the weighted bisection with the Opus alignment policy;
                //     `Some((byte, page)) => self.after_page(page, byte, initial)?` builds a resume point,
                //     while `None => rewind` falls back to the start.
                // Why:
                //     `OpusPagePolicy` accepts a page only when it can restart the Opus clock before the goal,
                //     and a found anchor page's trailing partial bytes must be carried into the resume state.
                //     With no usable page the safe restart is the first audio page.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const playback = this.playThroughDrift;
                // const goal = search.goal;
                // const anchor = this.pages.locate(search, new OpusPagePolicy(playback, initial, goal));
                // point = anchor !== undefined ? this.afterPage(anchor[1], anchor[0], initial) : rewind;
                // ```
                let playback = self.play_through_drift;
                let goal = search.goal;
                match self.pages.locate(
                    search,
                    OpusPagePolicy {
                        playback,
                        initial,
                        goal,
                    },
                )? {
                    // A verified anchor page resumes just after that page with its clock rebuilt.
                    Some((byte, page)) => self.after_page(page, byte, initial)?,
                    // No usable anchor rewinds to the first audio page.
                    None => rewind,
                }
            };
            // What:
            //     `self.resume(point)?` installs the chosen resume state, then
            //     `while !self.ended && self.clock.audible <= wanted { self.read_page()?; }` reads pages
            //     until the clock's audible end passes the wanted frame or the stream ends.
            //     `self.clock.audible` is the absolute position after the packets stamped so far.
            // Why:
            //     `next_packet` and the discard loop below need `ready` to contain the packet covering `wanted`,
            //     so the reader decodes/stamps pages forward from the resume point until it is queued.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.resume(point);
            // while (!this.ended && this.clock.audible <= wanted) this.readPage();
            // ```
            self.resume(point)?;
            while !self.ended && self.clock.audible <= wanted {
                self.read_page()?;
            }
        }
        // What:
        //     The loop keeps the packet containing the requested frame at the front, never trimming it here:
        //     `while let Some(next) = self.ready.get(1)` looks at the second queued packet;
        //     `if next.start_frame > wanted { break; }` stops once the second packet starts after the target;
        //     `self.ready.pop_front();` drops the front packet whose successor also starts at or before `wanted`.
        // Why:
        //     At the end, the front packet is the one whose span contains `wanted`
        //     (its start is at or before `wanted` and the next packet starts after it).
        //     The player trims leading samples after decoder pre-roll, so this method does not cut the packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (this.ready.length > 1 && this.ready[1].startFrame <= wanted) this.ready.shift();
        // ```
        while let Some(next) = self.ready.get(1) {
            if next.start_frame > wanted {
                break;
            }
            self.ready.pop_front();
        }
        // What:
        //     `Ok(())` is the success value carrying Rust's unit type `void`.
        // Why:
        //     The packet containing the requested frame is now at the front of `ready` for `next_packet`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }
}
