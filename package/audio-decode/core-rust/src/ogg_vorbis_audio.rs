// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Place complete Vorbis packets on the audible timeline.
//!     Vorbis I appendix A.2 allows a nonzero starting position,
//!     an initial partial overlap to discard,
//!     and a final partial block.
//!     PCM frame counts are independent of channel count.
//! Why:
//!     The Ogg page reader supplies packets,
//!     but only the packet clock knows how many audible frames each packet owns
//!     after the first overlap,
//!     any crop at the start,
//!     and final padding.
//!     Keeping this arithmetic out of the file probe makes the listener's sample count exact.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Methods added to Playback in ogg_vorbis.ts that advance the packet clock.
//! ```

/// What:
///     `super` names the parent `ogg_vorbis` module in `src/ogg_vorbis.rs`.
///     It supplies `Packet`,
///     the queued compressed packet with its timing fields,
///     `Playback`,
///     the state that owns the byte source and decoder,
///     and `packets`,
///     the sibling module that assembles pages into packets.
/// Why:
///     This file extends `Playback` with page and packet clock methods,
///     and uses the parent's shared packet and header-history definitions.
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
///     `crate::ogg::page` is the shared Ogg page reader in `src/ogg_page.rs`.
///     `HEADER_BYTES` is the fixed 27-byte Ogg page header size,
///     `Page` is one verified page with its laces and body,
///     and `invalid` builds an `InvalidData` error from a fixed message.
/// Why:
///     This file needs the page's header size to record the first audio page's byte span for seek hints,
///     and reports malformed pages through `invalid`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HEADER_BYTES, Page, invalid } from './ogg_page.ts';
/// ```
use crate::ogg::page::{
    HEADER_BYTES,
    Page,
    invalid,
};
/// What:
///     `std::io` is Rust's standard input and output module,
///     used as `io::Result` and `io::Error`.
///     `Read` and `Seek` are the standard traits for reading bytes and moving a cursor,
///     and `SeekFrom` names a seek target such as an absolute start position.
/// Why:
///     The reader restores the source to a page start after a partial read,
///     and every page or decoder error reaches the caller as `io::Error`.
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
///     The `impl Playback` block for a seekable byte source holds the page and packet clock methods.
///     `R: Read + Seek` bounds the generic source type to one that can read and seek.
/// Why:
///     Playback moves through pages,
///     restores a partial page,
///     and keeps a cached packet list over the same source whose handle is owned by the shared page reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on class Playback<R extends ReadSeek>.
/// ```
impl<R: Read + Seek> Playback<R> {
    /// What:
    ///     Verify a complete page before changing the packet clock.
    ///     `self` borrows the playback state mutably,
    ///     and the return value is the next verified `Page`.
    /// Why:
    ///     A partial read from a held source must not leave the next retry inside a page.
    ///     Count bytes here to avoid a position query per page.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextPage(): Page {
    ///   const page = readOrRestore(input, nextByte);
    ///   nextByte += bytesReadDelta;
    ///   return page;
    /// }
    /// ```
    ///
    /// # Errors
    /// Propagates the page reader's checksum,
    /// sequence or input errors.
    fn next_page(&mut self) -> io::Result<Page> {
        // What:
        //     `self.pages.bytes_read` is the page reader's running count of bytes
        //     taken from the source before this call.
        // Why:
        //     Subtracting this saved value from the count after the call measures the
        //     complete page's byte length even when the source had no extra position query.
        let before = self.pages.bytes_read;
        // What:
        //     `match self.pages.next()` branches on the result of reading one page.
        //     `Ok(page)` carries the verified page on success;
        //     `Err(error)` carries an `io::Error` on failure.
        // Why:
        //     A failed read may already have consumed part of a page from the source,
        //     so the error branch may need to restore the source before returning the error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let page: Page;
        // try { page = pages.next(); }
        // catch (error) { ... }
        // ```
        let page = match self.pages.next() {
            // Success carries the verified page through without changes.
            Ok(page) => page,
            // Failure checks whether bytes were consumed and rewinds to the page start.
            Err(error) => {
                // What:
                //     `self.pages.input.seek(SeekFrom::Start(self.next_byte))?` moves the
                //     source cursor back to the start of the failed page.
                //     `SeekFrom::Start` names an offset from the start of the stream,
                //     and `&mut` inside the method call lends the source to `seek`.
                //     `?` returns early on a seek error, otherwise unwraps the new position.
                // Why:
                //     The next retry must read the same page from its first byte;
                //     only seek when bytes were actually consumed, saving a call on a pure read error.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (pages.bytesRead !== before) input.seek(SeekFrom.Start(nextByte));
                // throw error;
                // ```
                if self.pages.bytes_read != before {
                    self.pages.input.seek(SeekFrom::Start(self.next_byte))?;
                }
                // Return the same error with `Err`, the failure variant of `io::Result`.
                return Err(error);
            }
        };
        // What:
        //     `self.pages.bytes_read - before` is the successful page's byte count.
        //     `checked_add` returns `Some(sum)` only when adding it to `next_byte` cannot overflow.
        //     `let Some(next_byte) = ... else` extracts the sum or returns the `InvalidData` error.
        //     The sum uses `u64`, the unsigned 64-bit unsigned integer whose siblings
        //     `u32`, `usize` and `i64` are narrower, platform-sized or signed.
        // Why:
        //     `next_byte` is the absolute file offset of the next page and must not
        //     wrap on a huge input; `u64` matches the page reader's `bytes_read`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const nextByte = this.nextByte + pages.bytesRead - before;
        // if (nextByte > 0xFFFFFFFFFFFFFFFFn) throw invalid("Ogg Vorbis page position overflow");
        // this.nextByte = nextByte;
        // ```
        let Some(next_byte) = self.next_byte.checked_add(self.pages.bytes_read - before) else {
            return Err(invalid("Ogg Vorbis page position overflow"));
        };
        // Save the position after this verified page for the next read and seeks.
        self.next_byte = next_byte;
        // `Ok(page)` wraps the verified page as the success value of `io::Result<Page>`.
        return Ok(page);
    }

    /// What:
    ///     Count a packet's completed frames from the two neighboring transform sizes.
    ///     `raw` is the owned list of compressed packet byte vectors completed on one page,
    ///     and the return value is their total completed frame count per channel.
    ///     Only the first audio packet has no predecessor.
    /// Why:
    ///     Vorbis I section 4.3.8 returns `(previous_block + current_block) / 4`
    ///     frames per channel for each packet after the first,
    ///     and the packet clock needs that sum before it can apply trims and timestamps.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unpack(raw: Uint8Array[]): bigint {
    ///   // take previous last packet as prior, then map each packet's block size
    /// }
    /// ```
    ///
    /// # Errors
    /// Propagates an invalid mode or block size from the decoder.
    fn unpack(
        &mut self,
        raw: Vec<Vec<u8>>,
    ) -> io::Result<u64> {
        // What:
        //     `self.packets.pop()` removes the last packet from the previous page,
        //     returning `Option<Packet>`: `Some(previous)` when one existed,
        //     or `None` when this is the first page.
        //     `if let Some(previous) = ...` runs the body only for the present variant.
        // Why:
        //     Keep exactly one complete predecessor for a restart at the next page:
        //     the next page's first packet overlaps that window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const previous = this.packets.pop();
        // if (previous !== undefined) this.prior = previous;
        // ```
        if let Some(previous) = self.packets.pop() {
            self.prior = Some(previous);
        }
        // Drop the previous page's packet list now that the prior packet is saved.
        self.packets.clear();
        // What:
        //     `self.packets.reserve(raw.len())` grows the owned packet list once
        //     for the number of packets on this page, avoiding repeated growth.
        //     `Vec<Packet>` is a growable list; its siblings `&[Packet]` and `[Packet; N]`
        //     borrow or fix the length and cannot be extended here.
        // Why:
        //     The page already tells how many packets it completed.
        self.packets.reserve(raw.len());
        // Reset the read cursor so playback starts at this page's first packet.
        self.cursor = 0;
        // What:
        //     `previous: Option<u32>` starts as no block size, and the `if let`
        //     inspects the optional prior packet by reference when one exists.
        //     `Some(packet)` binds a shared reference to `Packet`,
        //     and `Some(packet.block)` copies its prior window size into `previous`.
        // Why:
        //     The first packet of this page has a previous transform window only when
        //     a preceding packet exists; its block size seeds the frame formula.
        //     `Option<u32>` marks that first-packet absence without a sentinel number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let previous: number | undefined = this.prior?.block;
        // ```
        let mut previous: Option<u32> = None;
        if let Some(packet) = self.prior.as_ref() {
            // Borrow the prior packet's block size without moving its bytes.
            previous = Some(packet.block);
        }
        // `total` accumulates completed frames per channel as `u64`; `0` is inferred as `u64` by later addition.
        let mut total = 0;
        // What:
        //     `for bytes in raw` consumes the owned `Vec<Vec<u8>>` and yields
        //     each packet's owned `Vec<u8>` in order, moving it into the loop variable.
        //     `Vec<T>` is the growable heap list (siblings `&[T]` and `[T; N]`).
        // Why:
        //     The page's packet bytes now belong to the playback queue,
        //     and the loop moves each one into its `Packet` without copying.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const bytes of raw) {
        //   // ...
        // }
        // ```
        for bytes in raw {
            // Read the packet's mode window size in frames; `?` returns a codec error early.
            let block = self.decoder.block_size(&bytes)?;
            // What:
            //     `match previous` branches on the optional prior block size.
            //     `Some(last)` extracts the previous window size,
            //     and `None` yields zero for the first packet of the stream.
            // Why:
            //     Vorbis I section 4.3.8 fixes the returned frame count at
            //     `(previous_window_blocksize / 4) + (current_window_blocksize / 4)`;
            //     the first packet only primes the decoder and returns no audio.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const frames = previous === undefined ? 0 : (previous + block) / 4;
            // ```
            let frames = match previous {
                // Both windows contribute a quarter of their frame lengths.
                Some(last) => (last + block) / 4,
                // No predecessor means this packet is the priming packet.
                None => 0,
            };
            // The current block becomes the predecessor for the next packet in this page.
            previous = Some(block);
            // What:
            //     `bytes.len()` is the packet's byte length (`usize`).
            //     `as u64` widens it and `max` keeps the largest seen packet
            //     in `self.largest`, the read-ahead bound.
            // Why:
            //     The player sizes its read-ahead buffer from the largest packet seen.
            self.largest = self.largest.max(bytes.len() as u64);
            // Add this packet's completed frame count to the page total.
            total += u64::from(frames);
            // What:
            //     `self.packets.push(Packet { ... })` appends one owned packet record
            //     with its bytes, transform block size, placeholder start, skip and frame count.
            //     `Packet` is the parent module's struct; `start` and `skip` become real
            //     values in `advance` once the page's trims are known.
            // Why:
            //     Playback needs all packets of the page queued before it can map requested
            //     positions and decode them in order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.packets.push({ bytes, block, start: 0n, skip: 0, frames });
            // ```
            self.packets.push(Packet {
                bytes,
                block,
                start: 0,
                skip: 0,
                frames,
            });
        }
        // `Ok(total)` wraps the page's total completed frames as a success value.
        return Ok(total);
    }

    /// What:
    ///     Infer the initial offset and remove a leading partial overlap.
    ///     `page` borrows the current Ogg page,
    ///     `granule` is its unsigned sample position,
    ///     `total` is the page's completed frame count before trims,
    ///     and the return value is the number of leading frames to discard.
    /// Why:
    ///     A one-page stream uses a smaller granule for end padding.
    ///     Only a nonfinal page ending with the second audio packet may crop the start,
    ///     because Vorbis I appendix A.2 permits at most one partial overlap before audio.
    ///     The origin and first page's byte/frame sizes also seed later seek hints.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// initialSkip(page: Page, granule: bigint, total: bigint): bigint {
    ///   // initial = max(0, granule - total)
    /// }
    /// ```
    ///
    /// # Errors
    /// A start trim larger than the first overlap is an `InvalidData` error.
    fn initial_skip(
        &mut self,
        page: &Page,
        granule: u64,
        total: u64,
    ) -> io::Result<u64> {
        // What:
        //     `self.origin.is_some()` checks whether the first audio page already
        //     established the track's starting granule.
        // Why:
        //     Only the first audible page can crop the start; later pages return zero skip.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.origin !== undefined) return 0n;
        // ```
        if self.origin.is_some() {
            // `Ok(0)` reports no leading discard for every page after the first.
            return Ok(0);
        }
        // What:
        //     `granule.saturating_sub(total)` subtracts the page's decoded frame count
        //     from its granule and clamps at zero instead of wrapping or panicking.
        // Why:
        //     When the first page ends after the priming overlap, the granule is larger
        //     than `total` and the difference is the absolute start position;
        //     a one-page stream may report a smaller granule as end padding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const origin = granule > total ? granule - total : 0n;
        // ```
        let origin = granule.saturating_sub(total);
        // What:
        //     The ternary-like match sets `skip` to zero on a final page and to
        //     `total.saturating_sub(granule)` otherwise.
        // Why:
        //     A nonfinal page whose granule is below its completed frames is cropping
        //     the first overlap, while a final page's smaller granule is end padding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const skip = page.last ? 0n : (total > granule ? total - granule : 0n);
        // ```
        let skip = if page.last {
            // A final page trims the end, never the start.
            0
        } else {
            // A nonfinal page with a smaller granule discards that many leading frames.
            total.saturating_sub(granule)
        };
        // What:
        //     This condition requires any nonzero `skip` to occur when only the
        //     priming packet and its first overlap exist.
        //     `self.packets.len()` is the page's packet count (`usize`),
        //     `usize::from(self.prior.is_some())` converts the prior-packet test to 0 or 1,
        //     and their sum counts the two packets that can take part in the first overlap.
        // Why:
        //     Vorbis I appendix A.2 allows the initial crop only inside the first
        //     overlap, which two packets cover; a larger crop would shift later windows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (skip > 0n && this.packets.length + (this.prior ? 1 : 0) !== 2) {
        //   throw invalid("Vorbis start trim extends beyond the first overlap");
        // }
        // ```
        if skip > 0 && (self.packets.len() + usize::from(self.prior.is_some()) != 2) {
            return Err(invalid(
                "Vorbis start trim extends beyond the first overlap",
            ));
        }
        // What:
        //     `Some(origin)` wraps the inferred start position in the present `Option`
        //     variant so later pages and seeks can subtract it.
        // Why:
        //     The origin is the absolute granule frame where audible time zero lies.
        self.origin = Some(origin);
        // What:
        //     `self.first_page_bytes == 0` tests whether the first audible page's
        //     size hint has been recorded yet.
        // Why:
        //     Only the first page establishes the page size and frame count used
        //     to estimate seek positions; later pages must not overwrite that cadence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.firstPageBytes === 0n) {
        //   const bytes = HEADER_BYTES + page.laces.length + page.body.length;
        //   this.firstPageBytes = BigInt(bytes);
        //   this.firstPageFrames = total - skip;
        // }
        // ```
        if self.first_page_bytes == 0 {
            // What:
            //     `HEADER_BYTES + page.laces.len() + page.body.len()` sums the
            //     fixed 27-byte page header, the lace bytes and the body bytes
            //     into the page's physical byte length as `usize`.
            // Why:
            //     The Ogg page layout is header, laces, then body in one contiguous
            //     unit; seeking uses this byte length as its first cadence guess.
            let bytes = HEADER_BYTES + page.laces.len() + page.body.len();
            // `as u64` widens the byte length to the field's unsigned 64-bit type.
            self.first_page_bytes = bytes as u64;
            // The audible frames on the first page exclude any leading crop.
            self.first_page_frames = total - skip;
        }
        // `Ok(skip)` returns the number of leading frames this page drops.
        return Ok(skip);
    }

    /// What:
    ///     Install the next group of packets once at least one has completed.
    ///     `self` borrows the playback state and the return value is `()` on success.
    ///     A complete priming packet with no frames can occupy a page on its own.
    /// Why:
    ///     The audible loop asks for the next packet page when the cached page runs out,
    ///     and this method reads pages until a page completes at least one audio packet,
    ///     then computes every packet's kept start,
    ///     skip and frame count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// advance(): void {
    ///   // read pages until one has completed packets, then stamp all of them
    /// }
    /// ```
    ///
    /// # Errors
    /// Propagates input,
    /// framing and timing errors from malformed pages or packets.
    pub(super) fn advance(&mut self) -> io::Result<()> {
        // What:
        //     The `loop { ... break (page, raw); ... }` repeatedly reads a page until
        //     `assemble` returns at least one complete packet,
        //     then breaks with the page and its owned packet bytes as a tuple `(page, raw)`.
        //     `let (page, raw) = loop { ... };` binds the two tuple elements.
        // Why:
        //     An Ogg page can hold only the continuation of a packet that began earlier,
        //     completing nothing; the reader must keep reading until a packet exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let page: Page;
        // let raw: Uint8Array[];
        // while (true) {
        //   const next = this.nextPage();
        //   raw = assemble(next, this.partial);
        //   if (raw.length > 0) { page = next; break; }
        //   if (next.last || next.granule !== -1n || next.laces.length === 0) {
        //     throw invalid("Empty Ogg Vorbis audio page has no valid continuation");
        //   }
        // }
        // ```
        let (page, raw) = loop {
            // Read the next verified page from the source and advance the byte position.
            let next = self.next_page()?;
            // Split the page into completed packets, carrying any unfinished bytes forward.
            let raw = packets::assemble(&next, &mut self.partial)?;
            // A page with at least one completed packet ends the read loop.
            if !raw.is_empty() {
                break (next, raw);
            }
            // What:
            //     `next.last || next.granule != -1 || next.laces.is_empty()` rejects
            //     a page that completed nothing while claiming an end, a position,
            //     or carrying no segments at all.
            // Why:
            //     RFC 3533 permits a page with no segments only in limited positions,
            //     and a Vorbis audio page with no completed packet must not end the stream
            //     or report a sample position.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (next.last || next.granule !== -1n || next.laces.length === 0) {
            //   throw invalid("Empty Ogg Vorbis audio page has no valid continuation");
            // }
            // ```
            if next.last || next.granule != -1 || next.laces.is_empty() {
                return Err(invalid(
                    "Empty Ogg Vorbis audio page has no valid continuation",
                ));
            }
        };
        // What:
        //     `u64::try_from(page.granule)` converts the signed Ogg granule to an
        //     unsigned frame position; `let Ok(granule) = ... else` returns on the
        //     -1 sentinel or any other negative value.
        // Why:
        //     A page with completed Vorbis audio packets must report a non-negative
        //     sample position; a missing position makes the page's timing unusable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (page.granule < 0n) throw invalid("Missing Ogg Vorbis sample position");
        // const granule = page.granule;
        // ```
        let Ok(granule) = u64::try_from(page.granule) else {
            return Err(invalid("Missing Ogg Vorbis sample position"));
        };
        // Unpack the page's packets into the queue and get their total completed frames.
        let total = self.unpack(raw)?;
        // What:
        //     `total == 0` tests whether this page held only the priming packet,
        //     which yields no audible frames yet.
        // Why:
        //     Vorbis I section 4.3.8 does not return audio from the first frame;
        //     its page can be alone and has no origin or trims yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (total === 0n) {
        //   if (page.last || granule !== 0n) {
        //     throw invalid("Ogg Vorbis priming packet cannot end the recording");
        //   }
        //   return;
        // }
        // ```
        if total == 0 {
            // A priming-only page cannot end the stream or carry a nonzero position.
            if page.last || granule != 0 {
                return Err(invalid(
                    "Ogg Vorbis priming packet cannot end the recording",
                ));
            }
            // `Ok(())` reports success without installing audible packets yet.
            return Ok(());
        }
        // What:
        //     `let mut skip = self.initial_skip(&page, granule, total)?` computes the
        //     leading crop for the first audible page, borrowing the page and lending
        //     `self` mutably to record the origin and first-page hints.
        //     `mut` marks the variable as changeable because the trim loop consumes it.
        // Why:
        //     The leading crop removes a partial overlap from the front of the page's frames.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let skip = this.initialSkip(page, granule, total);
        // ```
        let mut skip = self.initial_skip(&page, granule, total)?;
        // What:
        //     `self.origin.expect(...)` extracts the origin set by `initial_skip`
        //     or panics if the invariant is broken; the `&mut` receiver is used above.
        // Why:
        //     The next lines subtract this origin from every granule,
        //     and `initial_skip` always sets it before returning.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const origin = this.origin!;
        // ```
        let origin = self
            .origin
            .expect("the first overlap established an origin");
        // What:
        //     `granule.checked_sub(origin)` subtracts the track origin from this page's
        //     sample position; `let Some(end) = ... else` extracts the end frame or errors.
        // Why:
        //     The audible position before this page begins at zero,
        //     so a granule below the origin would make the page precede the track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (granule < origin) throw invalid("Ogg Vorbis granule precedes the track");
        // const end = granule - origin;
        // ```
        let Some(end) = granule.checked_sub(origin) else {
            return Err(invalid("Ogg Vorbis granule precedes the track"));
        };
        // What:
        //     `end.checked_sub(self.through)` subtracts the frames already completed
        //     before this page; `mut available` holds this page's offered frame count.
        //     `self.through` is the audible frame position at the end of the previous page.
        // Why:
        //     A page must advance the granule position; a smaller value means pages
        //     arrived out of order or the file's clock went backwards.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (end < this.through) throw invalid("Ogg Vorbis granule moved backwards");
        // let available = end - this.through;
        // ```
        let Some(mut available) = end.checked_sub(self.through) else {
            return Err(invalid("Ogg Vorbis granule moved backwards"));
        };
        // What:
        //     This compares `available` with `total - skip`, the page's audible frames
        //     before any final padding. On a nonfinal page they must be equal;
        //     on the final page `available` may be smaller because it trims the end.
        // Why:
        //     Vorbis I appendix A.2 lets a final page report fewer frames than its
        //     packets decoded, while an interior page must account for all of them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (available > total - skip || (!page.last && available !== total - skip)) {
        //   throw invalid("Ogg Vorbis page duration disagrees with its packets");
        // }
        // ```
        if available > total - skip || (!page.last && available != total - skip) {
            return Err(invalid(
                "Ogg Vorbis page duration disagrees with its packets",
            ));
        }
        // Frames beyond the final page's declared length are padding.
        // What:
        //     `for packet in &mut self.packets` borrows the packet list mutably
        //     and yields each packet in order, allowing the loop to rewrite its timing fields.
        // Why:
        //     Each packet's leading skip, starting frame and kept frame count must be
        //     set before playback can decode and trim the page's audio.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const packet of this.packets) {
        //   const drop = min(skip, packet.frames);
        //   skip -= drop;
        //   packet.skip = drop;
        //   packet.start = this.through;
        //   const keep = min(available, packet.frames - drop);
        //   packet.frames = keep;
        //   this.through += keep;
        //   available -= keep;
        // }
        // ```
        for packet in &mut self.packets {
            // What:
            //     `skip.min(u64::from(packet.frames))` takes the smaller of the
            //     page's remaining leading crop and this packet's decoded frame count.
            //     `u64::from` widens the packet's `u32` frame count to `u64`.
            // Why:
            //     A leading crop may cover only part of a packet; no more than its
            //     frames can be dropped from its front.
            let drop = skip.min(u64::from(packet.frames));
            // Remove the frames this packet dropped from the page's remaining crop.
            skip -= drop;
            // Remember how many frames at the packet's front playback will discard.
            packet.skip = drop as u32;
            // The packet begins at the audible frame position reached so far.
            packet.start = self.through;
            // What:
            //     `available.min(u64::from(packet.frames) - drop)` caps this packet's
            //     kept frames by the page's remaining budget after its front drop.
            // Why:
            //     Final-page padding and the leading crop can both shorten packets,
            //     and a packet can keep no more frames than it decoded after `drop`.
            let keep = available.min(u64::from(packet.frames) - drop);
            // Store the kept frame count back into the packet's `u32` field.
            packet.frames = keep as u32;
            // Advance the audible clock through this packet's kept frames.
            self.through += keep;
            // Subtract this packet's kept frames from the page's remaining budget.
            available -= keep;
        }
        // Remember whether this page ends the stream.
        self.last = page.last;
        // What:
        //     `page.last` true means this was the final page, so `self.duration`
        //     records the total audible frames now reached.
        // Why:
        //     Held files have no tail read at open and learn their length only here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (page.last) this.duration = this.through;
        // ```
        if page.last {
            // Wrap the finished frame count in `Some` for the optional duration field.
            self.duration = Some(self.through);
        }
        // `Ok(())` reports that this page's packets are now installed with their trims.
        return Ok(());
    }

    /// What:
    ///     Decode through any fully discarded packets.
    ///     `self` borrows playback mutably and the return value is the next chunk of interleaved `f32` samples,
    ///     or an empty vector at the end of the track.
    ///     Even the initial packet must be consumed to prime the overlap.
    /// Why:
    ///     The player calls `next_chunk` repeatedly to hear one packet's audible range;
    ///     priming packets still advance the decoder's overlap history before any output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// audible(): Float32Array {
    ///   // decode packets until one contains frames at or after requested
    /// }
    /// ```
    ///
    /// # Errors
    /// Propagates input,
    /// decoder and packet-clock errors.
    pub(super) fn audible(&mut self) -> io::Result<Vec<f32>> {
        // The `loop` repeats until a packet produces audible samples or the track ends.
        loop {
            // What:
            //     `self.cursor == self.packets.len()` tests whether every packet of the
            //     current page has been decoded.
            //     `self.last` records whether the last page installed was the final page.
            // Why:
            //     The reader must either move to the next page or report end of track.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.cursor === this.packets.length) {
            //   if (this.last) return new Float32Array();
            //   this.advance();
            // }
            // ```
            if self.cursor == self.packets.len() {
                if self.last {
                    // Return an empty sample vector to mark normal end of track.
                    return Ok(Vec::new());
                }
                // Load the next page of packets before continuing the decode loop.
                self.advance()?;
            }
            // What:
            //     `&self.packets[self.cursor]` borrows the next packet record read-only,
            //     indexing the growable list with a `usize` cursor.
            // Why:
            //     The loop needs the packet's owned bytes now while keeping its timing
            //     metadata for the trimming code below.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const packet = this.packets[this.cursor];
            // ```
            let packet = &self.packets[self.cursor];
            // What:
            //     `self.decoder.decode(&packet.bytes)?` lends the packet bytes to the
            //     Vorbis decoder and returns an owned `Vec<f32>` of interleaved samples.
            //     `f32` is a 32-bit floating-point sample; its sibling `f64` is double precision.
            // Why:
            //     The player's audio pipeline expects 32-bit float samples,
            //     and decoding a whole packet is necessary even when it is fully discarded.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const samples = this.decoder.decode(packet.bytes);
            // ```
            let mut samples = self.decoder.decode(&packet.bytes)?;
            // Step past this packet so a later call decodes the following one.
            self.cursor += 1;
            // How many interleaved samples one frame has; the decoder's channel count.
            let width = self.decoder.channels();
            // What:
            //     `self.requested.saturating_sub(packet.start)` subtracts the packet's
            //     start position from the requested frame target, clamping at zero.
            //     `self.requested` is the target frame set by a seek, or zero initially.
            // Why:
            //     A seek inside this packet keeps only the part at or after the target,
            //     while a target beyond the packet yields a count at least as large as its frames.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const wanted = this.requested > packet.start ? this.requested - packet.start : 0n;
            // ```
            let wanted = self.requested.saturating_sub(packet.start);
            // What:
            //     `wanted >= u64::from(packet.frames)` tests whether the whole packet
            //     lies at or before the requested target.
            // Why:
            //     Such a packet is decoded only for overlap history and contributes no audio.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (wanted >= packet.frames) continue;
            // ```
            if wanted >= u64::from(packet.frames) {
                continue;
            }
            // What:
            //     `first` and `after` are sample indices into the interleaved output.
            //     `packet.skip` drops the cropped front frames, `wanted` drops frames
            //     before the seek target, and `packet.frames` is the kept frame count;
            //     multiplying by `width` converts frames to samples.
            // Why:
            //     The returned slice must contain exactly the audible part of this packet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const first = (packet.skip + wanted) * width;
            // const after = (packet.skip + packet.frames) * width;
            // ```
            let first = (packet.skip as usize + wanted as usize) * width;
            let after = (packet.skip as usize + packet.frames as usize) * width;
            // What:
            //     `after > samples.len()` checks whether the decoder returned fewer
            //     samples than the packet clock expected.
            // Why:
            //     Copying beyond the vector would panic; a mismatch means the decoder
            //     and container disagreed about the packet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (after > samples.length) {
            //   throw invalid("Vorbis decoder returned fewer samples than the packet clock");
            // }
            // ```
            if after > samples.len() {
                return Err(invalid(
                    "Vorbis decoder returned fewer samples than the packet clock",
                ));
            }
            // What:
            //     `first != 0` tests whether any samples at the front must be dropped.
            //     `samples.copy_within(first..after, 0)` copies the half-open sample range
            //     `first..after` to index zero inside the same vector, handling overlap safely.
            // Why:
            //     Moving the audible range to the front lets `truncate` drop the prefix
            //     without allocating a second sample vector.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (first !== 0) samples.copyWithin(0, first, after);
            // samples.length = after - first;
            // ```
            if first != 0 {
                samples.copy_within(first..after, 0);
            }
            // Shorten the owned sample vector to just the audible range.
            samples.truncate(after - first);
            // `Ok(samples)` returns this packet's trimmed interleaved float samples.
            return Ok(samples);
        }
    }
}
