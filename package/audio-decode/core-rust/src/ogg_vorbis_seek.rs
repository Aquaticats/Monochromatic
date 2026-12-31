// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Restart Vorbis synthesis without decoding every earlier packet.
//!     A complete preceding block is necessary and sufficient for Vorbis I overlap-add.
//!     The actual target packet retains its normal timing,
//!     and only the leading samples before the requested frame are discarded.
//! Why:
//!     Seeking through a long song would be slow if the reader had to decode every packet from the start,
//!     while a listener expects a move to a new position promptly.
//!     The complete predecessor packet is enough to rebuild the overlapping transform.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Seek helpers added to Playback in ogg_vorbis.ts.
//! ```

/// What:
///     `super` names the parent `ogg_vorbis` module in `src/ogg_vorbis.rs`.
///     It supplies `Packet`,
///     the queued packet timing record,
///     `Playback`,
///     the playback state that owns the source and decoder,
///     and `packets`,
///     the sibling module that assembles pages into packets.
/// Why:
///     This file extends `Playback` with tail inspection and seeking,
///     and needs the same packet record and page assembler as normal playback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Packet, Playback, packets } from './ogg_vorbis.ts';
/// ```
use super::{
    Packet,
    Playback,
    packets,
};
/// What:
///     `crate::ogg::page` is the shared Ogg page reader in `src/ogg_page.rs`;
///     `Page` is one verified page and `invalid` builds an `InvalidData` error.
///     `crate::ogg::page_seek` is the shared page bisection in `src/ogg_page_seek.rs`;
///     its `Search` record describes the byte and frame bounds of a seek.
/// Why:
///     Seeking shares the validated page search with Opus and needs the same
///     error constructor for a malformed tail or page position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Page, invalid } from './ogg_page.ts';
/// import { Search } from './ogg_page_seek.ts';
/// ```
use crate::ogg::{
    page::{
        Page,
        invalid,
    },
    page_seek::Search,
};
/// What:
///     `std::io` is Rust's standard input and output module,
///     used as `io::Result` and `io::Error`.
///     `Read` and `Seek` are the standard traits for reading bytes and moving a cursor,
///     and `SeekFrom` names a seek target such as an absolute start or the end of the stream.
/// Why:
///     Seeking and tail inspection move the shared byte source and report their failures as `io::Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a source with read and seek methods,
/// // and a thrown Error with a `kind` property.
/// ```
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     A predicate that tells whether a page can restart Vorbis synthesis.
///     `page` borrows the candidate page,
///     and the return value is a `bool`,
///     true when the page holds a whole completed packet besides any packet that began on an earlier page.
///     If the first packet crosses into this page it cannot prime synthesis on its own.
///     Require at least one other completed packet on that page.
/// Why:
///     A restart uses the page's last completed packet as the overlap predecessor;
///     a page whose only completed lace is the tail of a continued packet leaves no whole packet to prime the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restartable(page: Page): boolean {
///   const complete = page.laces.count((n) => n !== 255);
///   return complete > (page.continued ? 1 : 0);
/// }
/// ```
fn restartable(page: &Page) -> bool {
    // What:
    //     `complete` counts segment lengths shorter than 255, the terminating laces
    //     that each finish one packet; it uses `usize` because it counts list entries
    //     and `page.laces.len()` is `usize` (siblings `u32`, `u64`, `isize`).
    // Why:
    //     A terminating lace marks a packet boundary, and the count must compare
    //     with the one-bit continuation flag below.
    let mut complete = 0;
    // What:
    //     `for &size in &page.laces` borrows the lace list and copies each one-byte
    //     length out of the shared slice; `&page.laces` lends the list read-only.
    // Why:
    //     The predicate inspects every segment without altering the page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const size of page.laces) {
    //   if (size !== 255) complete++;
    // }
    // ```
    for &size in &page.laces {
        // A lace of 255 continues a packet; a shorter one ends it.
        if size != u8::MAX {
            complete += 1;
        }
    }
    // What:
    //     `usize::from(page.continued)` converts the page's continuation flag
    //     from `bool` to 0 or 1, and the comparison requires strictly more
    //     completed packets than that flag.
    // Why:
    //     A continued page spends its first terminating lace finishing a packet
    //     whose prefix was on an earlier page, so it needs a second terminator
    //     to own a whole packet; a fresh page needs only one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return complete > (page.continued ? 1 : 0);
    // ```
    return complete > usize::from(page.continued);
}

/// What:
///     The `impl Playback` block for a seekable byte source holds tail inspection,
///     restart preparation and seeking.
/// Why:
///     Every seek works on the same packet queue,
///     page reader and decoder state
///     that opened the track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on class Playback<R extends ReadSeek>.
/// ```
impl<R: Read + Seek> Playback<R> {
    /// What:
    ///     Check a complete source's final position without losing the primed page.
    ///     `self` borrows playback mutably and the return value is `()` on success.
    /// Why:
    ///     The primed first packet established the track origin,
    ///     and the final page's granule relative to that origin supplies both the audible duration and the seek limit.
    ///     A held file without a final page refuses to open as complete until one arrives.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// inspectTail(): void {
    ///   const initial = this.origin!;
    ///   const last = this.pages.playbackTail(this.nextByte, finished);
    ///   if (last === undefined) throw invalid("Missing final Ogg Vorbis page");
    ///   this.duration = last.granule - initial;
    ///   this.fileEnd = last.byte;
    /// }
    /// ```
    ///
    /// # Errors
    /// Propagates input errors and rejects a missing or too-early final page.
    pub(super) fn inspect_tail(&mut self) -> io::Result<()> {
        // What:
        //     `self.origin.expect(...)` unwraps the optional start frame position
        //     or panics with the message; the value was set when the first audible
        //     packet's overlap was resolved.
        // Why:
        //     The final granule is an absolute frame number, so the duration is its
        //     difference from this origin.
        let initial = self
            .origin
            .expect("a decoded packet established the origin");
        // What:
        //     `self.last.then_some(initial + self.through)` returns `Some(boundary)`
        //     when the current primed page is already the final one,
        //     or `None` otherwise; `then_some` takes its value only for the true case.
        // Why:
        //     Passing the already known final boundary to the page reader avoids
        //     scanning the whole file again when the listener opened it at the end.
        let finished = self.last.then_some(initial + self.through);
        // What:
        //     `self.pages.playback_tail(self.next_byte, finished)?` asks the shared
        //     page reader for the final page, lending both byte bounds; `?` returns
        //     its error early, and `let Some(last) = ... else` requires a present page.
        // Why:
        //     `playback_tail` seeks to the end, verifies the stream and restores
        //     the cursor to `next_byte`; a stream with no final page cannot give a duration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const last = this.pages.playbackTail(this.nextByte, finished);
        // if (last === undefined) throw invalid("Missing final Ogg Vorbis page");
        // ```
        let Some(last) = self.pages.playback_tail(self.next_byte, finished)? else {
            return Err(invalid("Missing final Ogg Vorbis page"));
        };
        // What:
        //     `last.granule.checked_sub(initial)` subtracts the origin from the final
        //     page's sample position; `let Some(length) = ... else` rejects a value
        //     that would fall below the origin.
        // Why:
        //     A file whose final position precedes its own start is inconsistent,
        //     and a `u64` duration cannot be negative.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (last.granule < initial) throw invalid("Vorbis duration precedes the track start");
        // const length = last.granule - initial;
        // ```
        let Some(length) = last.granule.checked_sub(initial) else {
            return Err(invalid("Vorbis duration precedes the track start"));
        };
        // What:
        //     `length < self.through` compares the final duration with the audible
        //     frames already observed on the first completed page.
        // Why:
        //     The primed page already completed audio, so a shorter final duration
        //     contradicts what the decoder has seen.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (length < this.through) {
        //   throw invalid("Vorbis duration precedes the first completed page");
        // }
        // ```
        if length < self.through {
            return Err(invalid("Vorbis duration precedes the first completed page"));
        }
        // What:
        //     `Some(length)` stores the audible frame length as an optional duration.
        // Why:
        //     `duration_secs` divides this frame count by the stream rate.
        self.duration = Some(length);
        // What:
        //     `Some(last.byte)` stores the verified byte offset where the first
        //     Ogg stream ends, so a seek never reads a joined second recording.
        // Why:
        //     The page search bounds its upper end at this byte.
        self.file_end = Some(last.byte);
        // `Ok(())` reports that the tail supplied both duration and seek limit.
        return Ok(());
    }

    /// What:
    ///     Locate a verified packet boundary,
    ///     avoiding any end query on a held track when the requested frame belongs to its first page.
    ///     `target` is the requested frame relative to the track origin.
    /// Why:
    ///     Restarting from a later page avoids decoding every earlier packet,
    ///     while a held track able to answer inside its first page must not ask for the file end.
    ///     A failed read after a rewind may have left the first page unavailable,
    ///     so retry from that page until the initial clock can be established again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// restart(target: bigint): void {
    ///   const found = this.origin === undefined || target < this.firstPageFrames
    ///     ? undefined : this.pages.locate(search, restartable);
    ///   // reset queue and source to found page or the first audio page
    /// }
    /// ```
    ///
    /// # Errors
    /// Propagates input errors and rejects a page position before the origin.
    fn restart(
        &mut self,
        target: u64,
    ) -> io::Result<()> {
        // What:
        //     `self.origin.is_none() || target < self.first_page_frames` selects
        //     a restart from the first audio page, with no page search at all.
        //     Otherwise the `else` branch builds a `Search` and calls `self.pages.locate(...)`.
        // Why:
        //     When the origin is unknown or the target lies in the first page,
        //     restarting from `audio_start` needs no tail query, which a held source lacks.
        //     Any later target can bisect over verified pages up to `file_end`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let found: [bigint, Page] | undefined;
        // if (this.origin !== undefined && target >= this.firstPageFrames) {
        //   const end = this.fileEnd ?? input.seek(SeekFrom.End(0));
        //   found = this.pages.locate({
        //     start: this.audioStart, end, serial: this.firstExpected.serial,
        //     relative: target, goal: this.origin + target, duration: this.duration,
        //     pageBytes: this.firstPageBytes, pageFrames: this.firstPageFrames,
        //   }, restartable);
        // }
        // ```
        let found = if self.origin.is_none() || target < self.first_page_frames {
            // `None` tells the branch below to reset to the first audio page.
            None
        } else {
            // What:
            //     The `match self.file_end` selects the known stream end or asks
            //     the source for its current end position with `seek(SeekFrom::End(0))?`.
            //     `SeekFrom::End(0)` means zero bytes from the end of the file.
            // Why:
            //     A complete source already learned its stream end from `inspect_tail`;
            //     a seek on a held source can still query a cached length.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const end = this.fileEnd !== undefined ? this.fileEnd : input.seek(SeekFrom.End(0));
            // ```
            let end = match self.file_end {
                // Use the verified stream end without another input seek.
                Some(known) => known,
                // Ask the source for its end; `?` propagates a seek failure.
                None => self.pages.input.seek(SeekFrom::End(0))?,
            };
            // What:
            //     `Search { ... }` builds the shared seek request record with the
            //     audio byte start, byte end, stream serial, requested relative frame,
            //     absolute goal frame, optional duration and first-page cadence hints.
            //     `self.origin.unwrap_or_default()` evaluates the optional origin to zero
            //     only when absent; this branch runs only after the origin test proved it present.
            // Why:
            //     The shared page bisection uses the goal and cadence to estimate a
            //     byte offset before verifying any page it reads.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const search: Search = {
            //   start: this.audioStart, end, serial: this.firstExpected.serial,
            //   relative: target, goal: (this.origin ?? 0n) + target,
            //   duration: this.duration, pageBytes: this.firstPageBytes,
            //   pageFrames: this.firstPageFrames,
            // };
            // ```
            let search = Search {
                start: self.audio_start,
                end,
                serial: self.first_expected.0,
                relative: target,
                goal: self.origin.unwrap_or_default().saturating_add(target),
                duration: self.duration,
                page_bytes: self.first_page_bytes,
                page_frames: self.first_page_frames,
            };
            // `self.pages.locate(search, restartable)?` returns an optional byte-and-page
            // pair at or before the goal, lending the predicate `restartable`; `?` propagates errors.
            self.pages.locate(search, restartable)?
        };
        // Reset the packet queue and decoder position before installing a restart page.
        self.cursor = 0;
        self.last = false;
        self.packets.clear();
        self.partial.clear();
        self.prior = None;
        // What:
        //     `if let Some((after, mut page)) = found` runs when the page search found
        //     an anchor, extracting the byte after the page and the owned page itself.
        //     `mut page` allows the code below to clear its continuation flag.
        // Why:
        //     A located page provides a complete predecessor packet and its sample position;
        //     otherwise the code restarts at the first audio page and recomputes the crop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (found !== undefined) {
        //   const [after, page] = found;
        //   // ...
        // }
        // ```
        if let Some((after, mut page)) = found {
            // Discard a partial initial packet.
            // `restartable` proved the final completed packet is whole,
            // even when the page starts mid-packet.
            // Clearing `continued` stops `assemble` from requiring a missing prefix.
            page.continued = false;
            // What:
            //     `packets::assemble(&page, &mut self.partial)?` splits the page
            //     into packets, lending the cleared carry buffer for any trailing partial.
            //     `let mut complete` is the owned list of complete packets on this page.
            // Why:
            //     The last completed packet is the overlap predecessor for the target.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const complete = assemble(page, this.partial);
            // ```
            let mut complete = packets::assemble(&page, &mut self.partial)?;
            // What:
            //     `complete.pop()` removes and returns the last packet as `Option`,
            //     and `.expect(...)` unwraps it or panics if the page held none.
            // Why:
            //     `restartable` guaranteed at least one whole completed packet on the page,
            //     and the last one is the predecessor of whatever continues after this page.
            let bytes = complete
                .pop()
                .expect("a restart page ends a complete packet");
            // Read the predecessor packet's transform block size for overlap timing.
            let block = self.decoder.block_size(&bytes)?;
            // What:
            //     `Some(Packet { ... })` wraps a new predecessor record in the present
            //     `Option`; its `bytes` and `block` are real while `start`, `skip` and
            //     `frames` are zero because the predecessor only primes synthesis.
            // Why:
            //     The next `advance` call treats `self.prior` as the previous packet,
            //     so packet frame counting starts from its window size.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.prior = { bytes, block, start: 0n, skip: 0, frames: 0 };
            // ```
            self.prior = Some(Packet {
                bytes,
                block,
                start: 0,
                skip: 0,
                frames: 0,
            });
            // What:
            //     `(page.granule as u64).checked_sub(self.origin.unwrap_or_default())`
            //     converts the page's signed granule to unsigned, subtracts the track
            //     origin, and returns `Some(through)` or `None` if it would go below zero.
            //     `let Some(through) = ... else` rejects a page before the track start.
            // Why:
            //     The anchor page's granule already includes all frames up to its last
            //     completed packet; subtracting the origin gives the audible position
            //     from which reading continues after this page.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (page.granule < (this.origin ?? 0n)) {
            //   throw invalid("Vorbis seek page precedes the track");
            // }
            // this.through = page.granule - (this.origin ?? 0n);
            // ```
            let Some(through) = (page.granule as u64).checked_sub(self.origin.unwrap_or_default())
            else {
                return Err(invalid("Vorbis seek page precedes the track"));
            };
            // Save the frame position at the end of the anchor page.
            self.through = through;
            // Continue reading from the byte just after this verified page.
            self.next_byte = after;
            // What:
            //     `Some((page.serial, page.sequence.wrapping_add(1)))` sets the page
            //     reader's next expected serial and sequence; `wrapping_add` adds one
            //     and wraps at the 32-bit maximum like Ogg sequence numbers.
            // Why:
            //     The shared page reader rejects gaps, so the next read must expect the
            //     page that follows this anchor.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.pages.expected = { serial: page.serial, sequence: (page.sequence + 1) >>> 0 };
            // ```
            self.pages.expected = Some((page.serial, page.sequence.wrapping_add(1)));
        } else {
            // Recompute any initial crop from the first packet pair.
            // Clearing the origin makes `initial_skip` work out the crop again on the first page.
            self.origin = None;
            // With no anchor page, the audible position restarts at frame zero.
            self.through = 0;
            // Reading restarts at the byte after the headers.
            self.next_byte = self.audio_start;
            // Restore the page reader's first expected serial and sequence from the header pages.
            self.pages.expected = Some(self.first_expected);
        }
        // What:
        //     `self.pages.input.seek(SeekFrom::Start(self.next_byte))?` moves the
        //     underlying source to the byte where reading resumes.
        // Why:
        //     The page search and tail inspection moved the shared cursor; the packet
        //     reader must read from the anchor page's end or the first audio page.
        self.pages.input.seek(SeekFrom::Start(self.next_byte))?;
        // `Ok(())` reports that the queue, page position and last-page flag are reset.
        return Ok(());
    }

    /// What:
    ///     Reconstruct the previous window,
    ///     then resume inside the target packet.
    ///     `seconds` is the requested position in seconds from the audible track start.
    /// Why:
    ///     Even when a position falls within a cached page,
    ///     the previous synthesis state may belong to the opposite end of that page,
    ///     so the decoder must be primed with the packet just before the target.
    ///     A nonfinite position is invalid,
    ///     and a request at or beyond the audible duration returns EOF on the next read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seekSeconds(seconds: number): void;
    /// ```
    ///
    /// # Errors
    /// Propagates input or packet errors and rejects a nonfinite position or a missing overlap.
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        // What:
        //     `!seconds.is_finite()` is true for NaN and positive or negative infinity,
        //     which cannot name a frame position.
        // Why:
        //     Multiplying a nonfinite number by the rate would yield a meaningless target,
        //     so it fails before any state changes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!Number.isFinite(seconds)) throw new Error("Vorbis seek position is not finite");
        // ```
        if !seconds.is_finite() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "Vorbis seek position is not finite",
            ));
        }
        // What:
        //     `seconds * f64::from(self.rate())` converts seconds to frames,
        //     `.round()` rounds to the nearest whole frame,
        //     and `as u64` converts the `f64` to an unsigned frame count,
        //     saturating negative values at zero and values past `u64::MAX` at `u64::MAX`.
        //     `f64` is a 64-bit floating-point number; its sibling `f32` stores a sample.
        // Why:
        //     The players pass seconds, while packet timing counts frames;
        //     saturating conversion makes a request before zero clamp to the start,
        //     as both player seek tests expect.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = BigInt(Math.max(0, Math.min(Number.MAX_SAFE_INTEGER,
        //   Math.round(seconds * rate))));
        // ```
        let target = (seconds * f64::from(self.rate())).round() as u64;
        // Record the requested target in playback frames; `audible` uses it to trim the start.
        self.requested = target;
        // What:
        //     `self.pending.is_some() && target == 0` combines the optional primed-chunk
        //     test with a zero target.
        // Why:
        //     Rewinding to the start while the first chunk is still pending would
        //     discard and re-decode identical audio, so keep that pending chunk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.pending !== undefined && target === 0n) return;
        // ```
        if self.pending.is_some() && target == 0 {
            return Ok(());
        }
        // Any other seek drops the pending chunk so the next read decodes from the target.
        self.pending = None;
        // What:
        //     `if let Some(end) = self.duration && target >= end` extracts the known
        //     audible duration when available and detects a request at or after the end
        //     in one condition; the `&&` joins an `Option` pattern with a boolean test.
        // Why:
        //     Such a request should make the next `next_chunk` report EOF without reading audio.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.duration !== undefined && target >= this.duration) return;
        // ```
        if let Some(end) = self.duration
            && target >= end
        {
            return Ok(());
        }
        // What:
        //     The `match self.packets.first()` tests whether the target lies inside
        //     the packets still cached from the current page.
        //     `Some(first)` checks `first.start <= target && target < self.through`.
        // Why:
        //     A nearby seek inside a loaded page needs no page search,
        //     but the decoder still must be primed at the computed cursor below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cached = this.packets.length > 0
        //   && this.packets[0].start <= target && target < this.through;
        // ```
        let cached = match self.packets.first() {
            // The first cached packet starts the page, so its check covers the page range.
            Some(first) => first.start <= target && target < self.through,
            // No cached page means the target cannot be served in place.
            None => false,
        };
        // What:
        //     `if !cached` runs the explicit page seek; the `while` loop advances
        //     pages until the target lies before `through` or the stream ends.
        // Why:
        //     `restart` installs the page just before the target, and `advance` reads
        //     whole pages while they still end at or before the requested frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!cached) {
        //   this.restart(target);
        //   while (!this.last && this.through <= target) this.advance();
        // }
        // ```
        if !cached {
            // Locate and install a page at or before the target.
            self.restart(target)?;
            // Load pages until the target falls inside the current page or the track ends.
            while !self.last && self.through <= target {
                self.advance()?;
            }
        }
        // What:
        //     `binary_search_by_key(&target, Packet::end)` looks for `target` among the ends of the packets.
        //     It opens the list in the middle, drops the half that cannot hold the answer, and repeats.
        //     `&target` lends the number searched for, and `Packet::end` is the method itself, handed over without a call:
        //     the search calls it for each packet it looks at.
        //     The answer is `Ok(at)` when a packet ends exactly at the target
        //     and `Err(at)` with the place of the first packet that ends after it when none does.
        //     `Ok(at) | Err(at)` takes the number out of either.
        // Why:
        //     The packets stand in playing order, so their ends only grow, and a page holds up to 255 of them.
        //     About ten looks find the packet where a walk from the front takes half the page on average.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let cursor = binarySearch(this.packets, target, (packet) => packet.end());
        // ```
        let mut cursor = match self.packets.binary_search_by_key(&target, Packet::end) {
            Ok(at) | Err(at) => at,
        };
        // A packet that ends at the target is over by then, and packets cut to no frames can share that end.
        while cursor < self.packets.len() && self.packets[cursor].end() <= target {
            cursor += 1;
        }
        // Store the first packet that contains or follows the target.
        self.cursor = cursor;
        // What:
        //     `cursor == self.packets.len()` means every cached packet lies before
        //     the target, so no packet here needs priming and EOF is near.
        // Why:
        //     The target is at the page's end or the next `advance` will load it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (cursor === this.packets.length) return;
        // ```
        if cursor == self.packets.len() {
            return Ok(());
        }
        // What:
        //     The previous packet is `self.prior` when the target is the page's first
        //     packet (`cursor == 0`), or the packet at `cursor - 1` otherwise.
        //     `self.prior.as_ref()` borrows the optional prior packet without moving it,
        //     and `self.packets.get(cursor - 1)` returns an optional borrowed packet.
        // Why:
        //     Vorbis overlap-add requires the complete predecessor of the target window,
        //     and for a page's first packet that predecessor lives outside the page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const primer = cursor === 0 ? this.prior : this.packets[cursor - 1];
        // ```
        let primer = if cursor == 0 {
            self.prior.as_ref()
        } else {
            self.packets.get(cursor - 1)
        };
        // What:
        //     `let Some(preceding) = primer else` extracts the borrowed predecessor
        //     or returns the `InvalidData` error when none exists.
        // Why:
        //     A non-first packet always has its preceding packet in the page queue,
        //     so absence means the restart page was chosen wrongly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (primer === undefined) throw invalid("No Vorbis overlap before seek");
        // ```
        let Some(preceding) = primer else {
            return Err(invalid("No Vorbis overlap before seek"));
        };
        // Forget the decoder's old overlap state before priming at the new position.
        self.decoder.reset();
        // What:
        //     `self.decoder.decode(&preceding.bytes)?` decodes only the predecessor
        //     packet to rebuild the overlap history; `&` lends its owned byte vector.
        // Why:
        //     The next `audible` call decodes the target packet and its overlap-add
        //     must use the predecessor's right half, not stale samples from the old seek.
        //     The decoder returns an empty vector for this priming frame, which is ignored.
        self.decoder.decode(&preceding.bytes)?;
        // `Ok(())` reports that the next `next_chunk` starts inside the target packet.
        return Ok(());
    }
}
