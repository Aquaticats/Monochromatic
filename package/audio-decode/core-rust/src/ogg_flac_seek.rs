// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Seeking and tail verification for Ogg FLAC playback.
//!     Ogg FLAC seeks resume at the first full packet after a verified granule,
//!     and a FLAC frame has no dependency on the preceding frame's predictor history,
//!     so one complete packet at the anchor is enough to decode from a new position.
//!     RFC 9639 section 10.1 says an Ogg FLAC page's granule is the sample number
//!     of the last sample in the last completed packet on that page.
//! Why:
//!     File playback asks the duration before opening and seeks by time in seconds,
//!     so this file verifies the first stream's final granule
//!     and finds a page whose complete packet ends before the requested sample.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Playback {
//!   inspectTail(): void { /* check final granule against STREAMINFO */ }
//!   seekSeconds(seconds: number): void { /* anchor, seek and clear cached packets */ }
//! }
//! ```

/// What:
///     `super::Playback` is the Ogg FLAC playback struct declared in `ogg_flac.rs`;
///     it owns the page reader,
///     stream info and current packet cache this impl block extends.
/// Why:
///     The seek methods operate directly on that playback state,
///     so they live in this sibling file while still being methods on `Playback`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Playback } from './ogg_flac.ts';
/// ```
use super::Playback;
/// What:
///     `crate::ogg::page` holds `Page` (one verified Ogg page) and `invalid`
///     (the constructor for an `InvalidData` error with a fixed message).
///     `crate::ogg::page_seek` holds `Search`,
///     the byte and sample bounds passed to the shared checksum-verified page search.
/// Why:
///     The tail probe and seek anchor are shared with Opus and Vorbis,
///     and FLAC supplies its own predicate that only a page ending a complete packet may restart.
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
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`,
///     `Read`,
///     `Seek` and `SeekFrom` are the traits and enum for reading and moving a source cursor.
///     `SeekFrom::Start(n)` means move to absolute byte `n`.
/// Why:
///     Seeking clears the current page and repositions the source at an anchor or at the first audio page.
///     The errors share the container's `io::Error` type,
///     with `InvalidInput` for a non-finite time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// // input.seekStart(offset);
/// // throw Object.assign(new Error("non-finite Ogg FLAC seek"), { kind: "InvalidInput" });
/// ```
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `ends_packet` reports whether a candidate page's last segment terminates a packet
///     rather than carrying a packet prefix onto the next page.
/// Why:
///     A lace byte of 255 means the packet continues on the next page,
///     and a FLAC seek resumes by reading whole frames after the anchor,
///     so a page ending with 255 would leave the anchor's trailing partial packet unstarted.
///     The predicate needs no captured state,
///     so it is a named function for the shared search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endsPacket(page: Page): boolean {
///   return page.laces.length > 0 && page.laces.at(-1) !== 255;
/// }
/// ```
fn ends_packet(page: &Page) -> bool {
    // What:
    //     `page.laces.last()` returns `Option<&u8>`; `match` tests the last segment length.
    //     `Some(&lace)` copies the referenced `u8` into `lace`, and `None` covers an empty segment table.
    // Why:
    //     A page with a short last lace ends a complete packet, while an absent or 255 last lace does not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const last = page.laces.at(-1);
    // return last !== undefined && last !== 255;
    // ```
    return match page.laces.last() {
        // A last lace shorter than 255 terminates the final packet, including a zero lace.
        Some(&lace) => lace != u8::MAX,
        // A page with no laces completes no packet.
        None => false,
    };
}

/// What:
///     `impl<R: Read + Seek> Playback<R>` adds the tail check and seek method to the
///     Ogg FLAC `Playback` type for any source `R` that can read and seek.
/// Why:
///     Playback only offers `seek_seconds` for seekable sources,
///     while decoding itself uses the same `Playback` type for any readable source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on Playback<R extends ReadSeek>.
/// ```
impl<R: Read + Seek> Playback<R> {
    /// What:
    ///     `inspect_tail` asks the shared tail probe for the first recording's final boundary
    ///     and checks it against the stream info and the pages already decoded.
    ///     `self.next_byte` is the byte just after the last decoded page,
    ///     and `self.last.then_some(self.through)` supplies the final granule
    ///     when decoding already reached the end-of-stream page.
    /// Why:
    ///     Only the first stream's final granule can confirm its STREAMINFO duration
    ///     or replace a missing total sample count;
    ///     a later stream's boundaries must not be used.
    ///     The check also rejects a final position before the already decoded samples
    ///     and a final position that contradicts a nonzero STREAMINFO total.
    ///
    /// # Errors
    /// Returns `InvalidData` when no final boundary is available or the granule disagrees,
    /// and propagates source and page errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// inspectTail(): void {
    ///   const last = this.pages.playbackTail(this.nextByte, this.last ? this.through : undefined);
    ///   if (last === undefined) throw invalid("Ogg FLAC final granule is unavailable");
    ///   if (last.granule < this.through) throw invalid("Ogg FLAC final granule disagrees with STREAMINFO");
    ///   if (this.duration !== undefined && this.duration !== Number(last.granule))
    ///     throw invalid("Ogg FLAC final granule disagrees with STREAMINFO");
    ///   this.duration = Number(last.granule);
    ///   this.fileEnd = Number(last.byte);
    /// }
    /// ```
    pub(super) fn inspect_tail(&mut self) -> io::Result<()> {
        // What:
        //     `self.last.then_some(self.through)` returns `Some(through)` when `self.last` is true
        //     and `None` otherwise, for the probe's optional known granule.
        //     `self.pages.playback_tail(...)` returns `io::Result<Option<Boundary>>`,
        //     and the `?` propagates source errors before the `let ... else` unwraps `Some(last)`.
        // Why:
        //     A stream already decoded to its end knows the final granule without another read,
        //     while an undecoded stream must find its final page through the bounded tail probe.
        //     A partial or missing final page leaves no `Some` boundary to check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const last = this.pages.playbackTail(this.nextByte, this.last ? this.through : undefined);
        // if (last === undefined) throw invalid("Ogg FLAC final granule is unavailable");
        // ```
        let Some(last) = self
            .pages
            .playback_tail(self.next_byte, self.last.then_some(self.through))?
        else {
            return Err(invalid("Ogg FLAC final granule is unavailable"));
        };
        // What:
        //     `last.granule < self.through` compares the declared final granule with the
        //     sample count through the last decoded page.
        // Why:
        //     A final position before the frames already decoded would make the duration shorter than
        //     the audio this playback has produced, so the file is inconsistent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (last.granule < this.through) throw invalid("Ogg FLAC final granule disagrees with STREAMINFO");
        // ```
        if last.granule < self.through {
            return Err(invalid("Ogg FLAC final granule disagrees with STREAMINFO"));
        }
        // What:
        //     `if let Some(length) = self.duration` checks whether STREAMINFO already gave a nonzero
        //     total sample count, borrowed as a copied `Option<u64>`.
        // Why:
        //     When STREAMINFO declares an exact duration, the first stream's final granule must equal it
        //     or the file contradicts its own header.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.duration !== undefined && this.duration !== Number(last.granule))
        //   throw invalid("Ogg FLAC final granule disagrees with STREAMINFO");
        // ```
        if let Some(length) = self.duration {
            if length != last.granule {
                return Err(invalid("Ogg FLAC final granule disagrees with STREAMINFO"));
            }
        }
        // What:
        //     `self.duration = Some(last.granule)` stores the verified final granule as the duration,
        //     and `self.file_end = Some(last.byte)` stores the verified first-stream byte end for seeking.
        // Why:
        //     Calling `seek_seconds` later needs both the duration limit and the byte limit
        //     so a seek cannot cross into an appended recording.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.duration = Number(last.granule);
        // this.fileEnd = Number(last.byte);
        // ```
        self.duration = Some(last.granule);
        self.file_end = Some(last.byte);
        // What:
        //     `Ok(())` is the success value carrying Rust's unit type `void`.
        // Why:
        //     The caller only needs to know that the tail agreed with the stream parameters.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///     `seek_seconds` moves playback to the first decoded frame at or before `seconds`
    ///     on the original stream timeline,
    ///     clamping to the track's bounds.
    ///     `f64` is a double-precision floating-point number,
    ///     the sibling of `f32` (single precision) and the integer types;
    ///     it is used because the caller's time in seconds is fractional.
    /// Why:
    ///     The player hands a seek position in seconds,
    ///     and FLAC's original sample rate converts it to a sample frame.
    ///     Repeated seeks inside the currently cached page do not reposition the source
    ///     or rebuild compressed packets,
    ///     so scrubbing nearby stays cheap.
    ///
    /// # Errors
    /// Returns `InvalidInput` for a non-finite position,
    /// and propagates I/O or framing errors during the page search.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seekSeconds(seconds: number): void {
    ///   if (!Number.isFinite(seconds)) throw Object.assign(new Error("non-finite Ogg FLAC seek"), { kind: "InvalidInput" });
    ///   const target = BigInt(Math.round(seconds * this.rate()));
    ///   if (target === 0n && this.pending !== undefined) return;
    ///   this.pending = undefined;
    ///   this.target = target;
    ///   if (this.duration !== undefined && target >= this.duration) { this.cursor = this.packets.length; return; }
    ///   if (target is inside cached page) { this.cursor = binarySearch(this.packets, target); return; }
    ///   if (target >= this.through && this.fileEnd === undefined) { this.cursor = this.packets.length; return; }
    ///   const anchor = this.fileEnd !== undefined && target >= this.firstPageFrames
    ///     ? locate(search, endsPacket) : undefined;
    ///   // reset pages, expected serial/sequence, nextByte, through, cache and cursor
    ///   // from anchor or from the first audio page
    /// }
    /// ```
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        // What:
        //     `seconds.is_finite()` is true for every value except NaN, positive infinity and negative infinity.
        // Why:
        //     Rounding NaN or infinity to an integer frame is meaningless and would silently seek to 0 or
        //     the largest frame, so the method reports `InvalidInput` first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!Number.isFinite(seconds)) throw Object.assign(new Error("non-finite Ogg FLAC seek"), { kind: "InvalidInput" });
        // ```
        if !seconds.is_finite() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "non-finite Ogg FLAC seek",
            ));
        }
        // What:
        //     `(seconds * f64::from(self.rate())).round() as u64` multiplies seconds by the stream's
        //     sample rate in frames per second, rounds to the nearest frame,
        //     and casts the non-negative finite double to an unsigned 64-bit frame number.
        //     Negative times saturate to zero in Rust's float-to-integer cast.
        //     `f64::from(self.rate())` widens the `u32` rate to double precision without a cast.
        // Why:
        //     A seek is defined on FLAC sample frames, and the original sample rate is the only rate at
        //     which the granule positions advance; `u64` matches those frame numbers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = BigInt(Math.round(seconds * this.rate()));
        // ```
        let target = (seconds * f64::from(self.rate())).round() as u64;
        // What:
        //     `if target == 0 && self.pending.is_some()` sees a seek to the start while the primed first
        //     chunk is still pending.
        // Why:
        //     That pending chunk was already decoded from the start with target zero,
        //     so returning keeps it and avoids resetting the page cache.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (target === 0n && this.pending !== undefined) return;
        // ```
        if target == 0 && self.pending.is_some() {
            return Ok(());
        }
        // What:
        //     `self.pending = None` drops the primed first chunk, and `self.target = target` records
        //     the requested frame for `next_chunk` to trim the leading samples of its packet.
        // Why:
        //     Any other seek must decode from the new position rather than replay the primed start,
        //     and the decoder keeps the packet containing `target` plus any leading trim.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pending = undefined;
        // this.target = target;
        // ```
        self.pending = None;
        self.target = target;
        // What:
        //     `if let Some(end) = self.duration` checks a known duration bound,
        //     and `target >= end` treats a target at or past the end as end-of-stream.
        // Why:
        //     A seek to or beyond the last sample should make the next read return an empty chunk
        //     rather than walk to a missing page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.duration !== undefined && target >= this.duration) { this.cursor = this.packets.length; return; }
        // ```
        if let Some(end) = self.duration {
            if target >= end {
                self.cursor = self.packets.len();
                return Ok(());
            }
        }
        // What:
        //     `self.packets.first()` returns `Option<&Packet>` for the first cached packet;
        //     the match checks whether the cached page still spans `target`,
        //     meaning the first packet starts at or before it and the page's decoded end is after it.
        // Why:
        //     A seek within the current page keeps the source cursor and decoded packet cache in place,
        //     which is the common scrub case and avoids a page read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cached = this.packets.length > 0 && this.packets[0].start <= target && target < this.through;
        // ```
        let cached = match self.packets.first() {
            // The cached page covers the target when it begins at or before target and ends after it.
            Some(first) => first.start <= target && target < self.through,
            // No cached packets cannot cover any target.
            None => false,
        };
        // What:
        //     `if cached` runs the binary search over the cached packets
        //     to find the first packet whose end is greater than `target`.
        // Why:
        //     `next_chunk` reads that packet and trims samples before `target`,
        //     and the backward-style lower-bound search works because packet starts are increasing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (cached) {
        //   let low = 0, high = this.packets.length;
        //   while (low < high) {
        //     const middle = low + Math.floor((high - low) / 2);
        //     if (this.packets[middle].end <= target) low = middle + 1; else high = middle;
        //   }
        //   this.cursor = low;
        //   return;
        // }
        // ```
        if cached {
            // What:
            //     `low` and `high` delimit the half-open range of packet indices still being searched;
            //     `self.packets` is an indexable growable list of cached packets.
            // Why:
            //     A page holds at most 255 completed packets, so the index finds the covering packet
            //     without decoding or seeking the source again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let low = 0;
            // let high = this.packets.length;
            // ```
            let mut low = 0;
            let mut high = self.packets.len();
            // What:
            //     `while low < high` repeats until the range is empty; `middle` picks its midpoint
            //     without overflowing by adding half the width to the low bound.
            // Why:
            //     Each comparison halves the candidate range.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (low < high) {
            //   const middle = low + Math.floor((high - low) / 2);
            // ```
            while low < high {
                let middle = low + (high - low) / 2;
                // What:
                //     `self.packets[middle].end <= target` asks whether this packet ends at or before
                //     the target frame, which means the covering packet is to its right.
                // Why:
                //     A packet that ends at the target has no sample at or after it to keep.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (this.packets[middle].end <= target) low = middle + 1; else high = middle;
                // ```
                if self.packets[middle].end <= target {
                    low = middle + 1;
                } else {
                    high = middle;
                }
            }
            // What:
            //     `self.cursor = low` installs the found packet index for the next `next_chunk`.
            // Why:
            //     The cached page needs no reposition, and decoding starts at that packet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.cursor = low;
            // return;
            // ```
            self.cursor = low;
            return Ok(());
        }
        // What:
        //     `if target >= self.through && self.file_end.is_none()` checks for a forward seek on a
        //     held stream whose end is not known yet.
        // Why:
        //     A held stream can walk forward through pages on demand;
        //     jumping to the end of the page list lets `next_chunk` read the next pages until the target
        //     without asking the source for its far end, which is unavailable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (target >= this.through && this.fileEnd === undefined) { this.cursor = this.packets.length; return; }
        // ```
        if target >= self.through && self.file_end.is_none() {
            self.cursor = self.packets.len();
            return Ok(());
        }
        // What:
        //     The `if let Some(end) = self.file_end && target >= self.first_page_frames`
        //     binds `end` and checks the target is outside the first page while the file end is known.
        //     That is a let-chain, allowed in Rust 2024: the second condition runs only when the pattern matches.
        //     It then constructs a `Search` from the current playback state:
        //     the byte range starts at `self.start` and ends at the verified `end`,
        //     `serial` is the stream serial, `goal` and `relative` are both `target`,
        //     `duration` is the known audible length,
        //     and the first page's byte and frame sizes are the cadence estimate.
        //     `self.pages.locate(search, ends_packet)?` returns an optional anchor page ending a packet.
        //     Otherwise `None` means start from the first audio page.
        // Why:
        //     Only a complete file with a known end and a target past its first page can use bisection.
        //     In Ogg FLAC the original granule clock starts at sample zero for a normal stream,
        //     so the relative and goal positions are the same frame number here.
        //     A page whose last lace is 255 would leave a partial packet, so `ends_packet` requires
        //     a complete packet boundary; otherwise the search returns `None` and the reader rewinds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let anchor: [bigint, Page] | undefined = undefined;
        // if (this.fileEnd !== undefined && target >= this.firstPageFrames) {
        //   const search = {
        //     start: this.start, end: this.fileEnd, serial: this.expected[0],
        //     goal: target, relative: target, duration: this.duration,
        //     pageBytes: this.firstPageBytes, pageFrames: this.firstPageFrames,
        //   };
        //   anchor = this.pages.locate(search, endsPacket);
        // }
        // ```
        let anchor = if let Some(end) = self.file_end
            && target >= self.first_page_frames
        {
            let search = Search {
                start: self.start,
                end,
                serial: self.expected.0,
                goal: target,
                relative: target,
                duration: self.duration,
                page_bytes: self.first_page_bytes,
                page_frames: self.first_page_frames,
            };
            // What:
            //     `self.pages.locate(search, ends_packet)?` searches for a verified page before the
            //     target whose last lace is a complete packet; `ends_packet` is a function path,
            //     accepted because the shared trait makes functions usable as a `PageUsable` policy.
            // Why:
            //     An independent restart requires an anchor ending on a complete packet boundary;
            //     a lace of 255 leaves a partial packet that would need its earlier bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return this.pages.locate(search, endsPacket);
            // ```
            self.pages.locate(search, ends_packet)?
        } else {
            // What:
            //     `None` is the absent `Option` value meaning no bisection anchor is used.
            // Why:
            //     The target lies in the first page, the stream is held with no end, or the search
            //     declined; the reset below starts from the first audio page instead.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // undefined;
            // ```
            None
        };
        // What:
        //     The match turns `anchor` into a tuple of `(offset, expected, through)`:
        //     `Some((after, page))` uses the byte after the anchor page,
        //     the next serial and sequence number from the page, and its granule as the sample count through it.
        //     `None` falls back to the first audio page (`self.start`), the original expected serial/sequence,
        //     and sample zero.
        // Why:
        //     The page reader resumes at the byte after the anchor with the next sequence number,
        //     and the FLAC clock continues from the anchor's granule rather than from zero
        //     so frame timestamps and durations stay on the stream timeline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [offset, expected, through] = anchor !== undefined
        //   ? [anchor[0], [anchor[1].serial, (anchor[1].sequence + 1) >>> 0], BigInt(anchor[1].granule)]
        //   : [this.start, this.expected, 0n];
        // ```
        let (offset, expected, through) = match anchor {
            // `Some((after, page))` is the verified anchor: resume just after it.
            Some((after, page)) => (
                after,
                (page.serial, page.sequence.wrapping_add(1)),
                page.granule as u64,
            ),
            // `None` restarts from the first audio page with sample count zero.
            None => (self.start, self.expected, 0),
        };
        // What:
        //     `self.pages.input.seek(SeekFrom::Start(offset))?` moves the underlying source to the resume byte.
        //     `self.pages.expected = Some(expected)` reinstalls the serial and sequence continuity check.
        //     `self.next_byte = offset` records that byte and `self.through = through` sets the sample clock.
        //     `self.last = false` clears end-of-stream, `self.partial.clear()` drops unfinished packet bytes,
        //     `self.packets.clear()` drops cached packets, and `self.cursor = 0` starts at the first new packet.
        // Why:
        //     A seek must forget the old page cache and any bytes from the old position,
        //     while keeping the page reader proved continuous at the new anchor
        //     so a later page with a wrong sequence number is rejected.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pages.input.seekStart(offset);
        // this.pages.expected = expected;
        // this.nextByte = offset;
        // this.through = through;
        // this.last = false;
        // this.partial.length = 0;
        // this.packets.length = 0;
        // this.cursor = 0;
        // ```
        self.pages.input.seek(SeekFrom::Start(offset))?;
        self.pages.expected = Some(expected);
        self.next_byte = offset;
        self.through = through;
        self.last = false;
        self.partial.clear();
        self.packets.clear();
        self.cursor = 0;
        // What:
        //     `Ok(())` is the success value carrying Rust's unit type `void`.
        // Why:
        //     The seek is complete once the page state is reset;
        //     the next `next_chunk` call decodes from the new position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }
}
