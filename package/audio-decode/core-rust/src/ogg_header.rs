// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Read the two mandatory Ogg Opus headers:
//!     the identification packet `OpusHead`
//!     and the comment packet `OpusTags`,
//!     from RFC 7845 sections 5.1 and 5.2.
//!     The comment packet is checked field by field across page boundaries
//!     without keeping its metadata text in memory.
//! Why:
//!     Playback must know the output channel count,
//!     pre-skip and gain before the first audio packet,
//!     and a malformed header must be refused before any decoder is configured.
//!     A cover image can make the comment packet span many pages,
//!     so retaining only the current page keeps memory bounded.
//!     Adapted 2026-12-31 from FFmpeg n9.1 `libavformat/oggparseopus.c` (copyright (c) 2012 Nicolas George,
//!     original licence LGPL-2.1-or-later).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type OpusHeader = { channels: number; preSkip: number; inputRate: number; outputGainQ8: number };
//! function headerEnds(page: Page): boolean { /* true when this page finishes its only packet */ }
//! function parseOpusHeader(bytes: Uint8Array): OpusHeader { /* check mapping family zero */ }
//! function readHeaders(pages: Pages, idPage: Page): OpusHeader { /* parse ID then skip comments */ }
//! ```

/// What:
///     `super::page` is the sibling module in `ogg_page.rs`.
///     `Page` is one verified Ogg page,
///     `Pages` owns the byte input and enforces stream continuity,
///     and `invalid` builds an `InvalidData` I/O error from a fixed message.
/// Why:
///     Header pages are read by the same checksum-verified page parser as audio pages,
///     and this file rejects header layout problems with the same error type as the rest of the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Page, Pages, invalid } from './ogg_page.ts';
/// ```
use super::page::{
    Page,
    Pages,
    invalid,
};
/// What:
///     `oxideav_opus` is a pure-Rust implementation of Opus from RFC 6716,
///     7845 and related RFCs.
///     `OpusHead` is its parsed identification record,
///     `OPUS_TAGS_MAGIC` is the eight-byte packet signature `OpusTags`,
///     and `OPUS_TAGS_MAX_LEN` is the 120 MiB accepted size limit from RFC 7845 section 5.2.
/// Why:
///     Parsing the fixed ID fields and checking the magic through the same library the decoder uses
///     keeps the Ogg and Matroska header readers in agreement.
///     A local parser would duplicate field widths and mapping-family checks that `OpusHead::parse` already owns.
///     In TypeScript the equivalent would be a small package or local parser for the RFC 7845 fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// // const OPUS_TAGS_MAGIC = new TextEncoder().encode('OpusTags');
/// // const OPUS_TAGS_MAX_LEN = 125_829_120; // RFC 7845 section 5.2's 120 MiB limit
/// // opusHeadParse(bytes) reads the fields with a DataView.
/// ```
use oxideav_opus::{
    OPUS_TAGS_MAGIC,
    OPUS_TAGS_MAX_LEN,
    OpusHead,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`,
///     and `Read` is the trait a byte source implements (like reading from a stream in TypeScript).
/// Why:
///     The header parser reads pages through any `Read` source and returns I/O errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// // throw Object.assign(new Error("Invalid OpusHead packet"), { kind: "InvalidData" });
/// ```
use std::io::{
    self,
    Read,
};

/// What:
///     `OpusHeader` holds the stream-wide Opus settings from RFC 7845 section 5.1,
///     independent of any one audio packet.
///     `#[derive(Clone, Copy, Debug, PartialEq, Eq)]` generates copying,
///     printing and equality
///     for this plain record so callers can compare and duplicate it without hand-written methods.
/// Why:
///     Opus may switch coded channel counts without changing its output layout,
///     and the decoder needs one fixed layout,
///     pre-skip and gain for the whole stream.
///     The four fields are plain numbers,
///     so `Copy` makes passing the header cheap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpusHeader = { channels: number; preSkip: number; inputRate: number; outputGainQ8: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpusHeader {
    /// What:
    ///     `channels: u8` is the output channel count from the ID header,
    ///     one for mono or two for stereo.
    ///     `u8` is an unsigned 8-bit integer,
    ///     sibling of `u16`,
    ///     `u32` and `usize`;
    ///     it matches the one-byte field in the packet header,
    ///     and `u16` or wider would not match that field width.
    /// Why:
    ///     The decoder is configured for this layout once,
    ///     and a channel mapping family other than zero is rejected before this value is used.
    pub channels: u8,
    /// What:
    ///     `pre_skip: u16` is the number of decoded frames per channel to discard from the beginning at 48 kHz,
    ///     the codec's fixed output rate.
    ///     Each packet already accounts for its share of this value in `trim_start`.
    ///     `u16` matches the two-byte pre-skip field in RFC 7845 section 5.1;
    ///     `u32` and `u64` would be wider than the field.
    /// Why:
    ///     The encoder's priming frames must be decoded but not played,
    ///     and the reader subtracts them from the initial trim and the final duration.
    pub pre_skip: u16,
    /// What:
    ///     `input_rate: u32` is the original encoder input sample rate in Hz,
    ///     zero when the encoder did not specify one.
    ///     The decoded output clock is always 48 kHz.
    ///     `u32` matches the four-byte field;
    ///     `u64`,
    ///     `i32` and `usize` are wider or signed.
    /// Why:
    ///     File details can show the original rate,
    ///     while playback uses the fixed 48 kHz output clock.
    pub input_rate: u32,
    /// What:
    ///     `output_gain_q8: i16` is the gain to apply after decoding,
    ///     in signed 1/256 dB units (Q7.8 in the RFC diagram).
    ///     `i16` is a signed 16-bit integer,
    ///     sibling of `u16`,
    ///     `i32` and `i64`;
    ///     it matches the two-byte little-endian field and must be signed because gain can be negative.
    /// Why:
    ///     Both players apply the signed gain before peak measurement and playback,
    ///     and Ogg stores it little-endian while MP4 stores the same value big-endian.
    pub output_gain_q8: i16,
}

/// What:
///     `is_short_lace` reports whether a borrowed segment-length byte is shorter than 255.
///     `lace: &u8` borrows the byte from the segment table without copying the whole table.
/// Why:
///     `header_ends` needs a predicate for `Iterator::any` to find an earlier lace that ends a packet;
///     naming it keeps the RFC 7845 rule readable and avoids a closure for a stateless test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isShortLace(lace: number): boolean { return lace !== 255; }
/// ```
fn is_short_lace(lace: &u8) -> bool {
    // What:
    //     `*lace != u8::MAX` dereferences the borrowed byte to compare it with 255.
    // Why:
    //     A lace shorter than 255 terminates a packet; this predicate finds such a lace before the last one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lace !== 255;
    // ```
    return *lace != u8::MAX;
}

/// What:
///     `header_ends` checks whether one page finishes the single header packet it carries.
///     It returns `Ok(true)` when the page's last lace terminates the packet,
///     `Ok(false)` when all laces are 255 and the packet continues on the next page,
///     and `Err` when the page violates the Opus header layout.
///     `page.laces.split_last()` splits the segment list into its last byte and the preceding bytes,
///     so the returned tuple is `(&last, prior_laces)`.
/// Why:
///     RFC 7845 section 3 requires the identification and comment packets each to end on a page boundary
///     and occupy separate header pages before audio begins.
///     The page granule is zero when it finishes a header packet and `-1` when it holds only a fragment,
///     which is another way to catch a wrong header position.
///
/// # Errors
/// Returns `InvalidData` when the page has no segments,
/// has the end-of-stream flag,
/// has an earlier short lace,
/// or carries the wrong granule position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function headerEnds(page: Page): boolean {
///   const last = page.laces.at(-1);
///   if (last === undefined) throw invalid("Ogg Opus header page has no segments");
///   if (page.last || page.laces.slice(0, -1).some((lace) => lace !== 255))
///     throw invalid("Ogg Opus headers require separate pages before audio");
///   const complete = last !== 255;
///   if (page.granule !== (complete ? 0n : -1n))
///     throw invalid("Ogg Opus header page has the wrong sample position");
///   return complete;
/// }
/// ```
pub(super) fn header_ends(page: &Page) -> io::Result<bool> {
    // What:
    //     `page.laces.split_last()` returns `Option<(&u8, &[u8])>`:
    //     the last segment byte and the borrowed slice of all earlier laces.
    //     The pattern `Some((&last, prior))` copies the last byte and binds the earlier slice;
    //     `let ... else` returns the fixed invalid error when the page has no laces.
    // Why:
    //     A header page must contain at least one segment;
    //     an empty page carries no packet bytes at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (page.laces.length === 0) throw invalid("Ogg Opus header page has no segments");
    // const last = page.laces.at(-1)!;
    // const prior = page.laces.subarray(0, -1);
    // ```
    let Some((&last, prior)) = page.laces.split_last() else {
        return Err(invalid("Ogg Opus header page has no segments"));
    };
    // What:
    //     `page.last || prior.iter().any(is_short_lace)` rejects the page when the end flag
    //     is set or any earlier lace is not a full 255-byte segment.
    //     `prior.iter()` yields borrowed bytes and `any(is_short_lace)` stops at the first lace
    //     for which the named predicate returns true.
    // Why:
    //     Only the last lace of this header page may be shorter than 255;
    //     any earlier short lace would terminate another packet on the same page,
    //     violating RFC 7845's one-header-packet-per-page rule,
    //     and the short-circuiting `any` scans no further than the first offending lace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (page.last || prior.some(isShortLace)) throw invalid("Ogg Opus headers require separate pages before audio");
    // ```
    if page.last || prior.iter().any(is_short_lace) {
        return Err(invalid(
            "Ogg Opus headers require separate pages before audio",
        ));
    }
    // What:
    //     `let complete = last != u8::MAX;` is true when the last lace is shorter than 255,
    //     meaning this page ends its header packet; a full last lace means it continues.
    // Why:
    //     The caller uses this to know whether to advance to another page for the same packet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const complete = last !== 255;
    // ```
    let complete = last != u8::MAX;
    // What:
    //     `expected` is an integer (`i32` inferred from the branches, then compared with the `i64` granule):
    //     zero when the page completes a header, and `-1` when it is only a fragment.
    // Why:
    //     RFC 3533 section 6 and RFC 7845 require a completed header page's granule to be zero,
    //     while a page with no completed packet carries the `-1` sentinel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expected = complete ? 0n : -1n;
    // ```
    let expected = if complete { 0 } else { -1 };
    // What:
    //     `page.granule != expected` compares the page's 64-bit signed granule with that expected value;
    //     a mismatch returns an `InvalidData` error naming the sample position.
    // Why:
    //     A wrong granule means the header packet is on the wrong kind of page,
    //     so later timing would be inconsistent before any audio is decoded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (page.granule !== expected) throw invalid("Ogg Opus header page has the wrong sample position");
    // ```
    if page.granule != expected {
        return Err(invalid(
            "Ogg Opus header page has the wrong sample position",
        ));
    }
    // What:
    //     `Ok(complete)` wraps the boolean in the success variant of `io::Result`.
    // Why:
    //     The caller needs to know whether the page finished the packet it was reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return complete;
    // ```
    return Ok(complete);
}

/// What:
///     `Comments` is a cursor over the pages of one `OpusTags` comment packet.
///     `'a` is a lifetime marker saying the borrowed `pages` reference must outlive this cursor.
///     It keeps only the current page's `body` bytes,
///     an `offset` into them,
///     whether the packet `complete`d,
///     and `total_bytes` read so far for the size cap.
///     `usize` is the machine-sized unsigned index type used for byte offsets into the page body,
///     the sibling of `u32`,
///     `u64` and `isize`;
///     it matches Rust's slice indexing and length.
/// Why:
///     A cover image or long vendor string can span many Ogg pages,
///     so reading the whole comment packet into one vector would allocate and retain metadata playback never uses.
///     Streaming over one page at a time still validates every field and its packet boundary.
///     `usize` is the index type Rust slices require,
///     while `total_bytes` uses it for the running sum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Comments {
///   constructor(
///     private pages: Pages,
///     private body: Uint8Array = new Uint8Array(),
///     private offset = 0,
///     private complete = false,
///     private totalBytes = 0,
///   ) {}
/// }
/// ```
struct Comments<'a, R> {
    /// What:
    ///     `pages: &'a mut Pages<R>` borrows the page reader mutably for the cursor's lifetime,
    ///     so reading comment pages advances the same source and sequence state playback uses.
    /// Why:
    ///     After the comment header the audio reader continues from the next page,
    ///     and the reader must reject a broken page sequence across the header.
    pages: &'a mut Pages<R>,
    /// What:
    ///     `body: Vec<u8>` owns the current page's payload bytes only.
    ///     `Vec<u8>` is a growable heap byte list,
    ///     sibling of `&[u8]` and `[u8; N]`;
    ///     it is used because each page arrives as an owned vector from the page parser,
    ///     and we move that vector in instead of copying its bytes.
    ///     `&[u8]` could not take ownership of the parsed page,
    ///     and `[u8; N]` has a compile-time length.
    /// Why:
    ///     The cursor walks one page at a time,
    ///     keeping only the bytes of the current fragment.
    body: Vec<u8>,
    /// What:
    ///     `offset: usize` is the next byte to read inside `body`.
    /// Why:
    ///     Length words and fields can be split across pages,
    ///     so the cursor tracks how many bytes of the current page have been consumed.
    offset: usize,
    /// What:
    ///     `complete: bool` records whether the page holding `body` finished the `OpusTags` packet.
    /// Why:
    ///     Trying to read a field after the packet ended means the declared field lengths ran past the packet,
    ///     which is a malformed comment header.
    complete: bool,
    /// What:
    ///     `total_bytes: usize` is the sum of all page body lengths read so far.
    /// Why:
    ///     RFC 7845 section 5.2 caps the comment packet at 120 MiB,
    ///     and the running sum rejects a huge packet before it is retained.
    total_bytes: usize,
}

/// What:
///     `impl<R: Read> Comments<'_, R>` adds the reading methods to `Comments` without naming the cursor's lifetime,
///     because the methods only use the borrowed reader.
///     `'_` is an unnamed lifetime,
///     like omitting a type parameter that is inferred.
/// Why:
///     The methods only need the source to implement `Read`,
///     and each call works for any cursor lifetime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on Comments<R extends Read>.
/// ```
impl<R: Read> Comments<'_, R> {
    /// What:
    ///     `advance` reads the next page of the comment packet into `body`
    ///     and updates its continuation,
    ///     completion and size state.
    /// Why:
    ///     A field or a long vendor string can split across pages,
    ///     so the cursor must pull each page fragment while keeping the packet boundary checks.
    ///
    /// # Errors
    /// Returns `InvalidData` when a field is read past the end of the packet,
    /// when the continuation flag disagrees with the previous page,
    /// when the header page layout is wrong,
    /// or when the size cap is exceeded,
    /// and propagates read and page errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// advance(): void {
    ///   if (this.complete) throw invalid("OpusTags field exceeds the comment packet");
    ///   const page = this.pages.next();
    ///   if (page.continued !== (this.totalBytes !== 0)) throw invalid("OpusTags continuation flag is inconsistent");
    ///   this.complete = headerEnds(page);
    ///   this.totalBytes += page.body.length;
    ///   if (this.totalBytes > OPUS_TAGS_MAX_LEN) throw invalid("OpusTags packet exceeds the RFC 7845 size limit");
    ///   this.body = page.body;
    ///   this.offset = 0;
    /// }
    /// ```
    fn advance(&mut self) -> io::Result<()> {
        // What:
        //     `if self.complete` checks whether the previous page finished the packet.
        // Why:
        //     Any further page read after the packet's end means the field lengths
        //     describe more data than the packet actually contains.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.complete) throw invalid("OpusTags field exceeds the comment packet");
        // ```
        if self.complete {
            return Err(invalid("OpusTags field exceeds the comment packet"));
        }
        // What:
        //     `self.pages.next()?` reads the next verified page or propagates the error.
        // Why:
        //     The comment packet is a sequence of Ogg pages that must continue the stream serial and sequence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const page = this.pages.next();
        // ```
        let page = self.pages.next()?;
        // What:
        //     `page.continued != (self.total_bytes != 0)` compares the page's continuation flag
        //     with whether this is a later page of the packet.
        // Why:
        //     The first page must not have the continuation flag, and every later page must have it;
        //     a mismatch means the packet is broken at a page boundary.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (page.continued !== (this.totalBytes !== 0)) throw invalid("OpusTags continuation flag is inconsistent");
        // ```
        if page.continued != (self.total_bytes != 0) {
            return Err(invalid("OpusTags continuation flag is inconsistent"));
        }
        // What:
        //     `self.complete = header_ends(&page)?` checks the page's header layout
        //     and stores whether this page finished the comment packet.
        // Why:
        //     A completing page has granule zero and a short last lace,
        //     while a fragment page has granule `-1` and only full laces.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.complete = headerEnds(page);
        // ```
        self.complete = header_ends(&page)?;
        // What:
        //     `self.total_bytes += page.body.len()` adds the current page's payload length
        //     to the running size, and `if self.total_bytes > OPUS_TAGS_MAX_LEN` checks the cap.
        // Why:
        //     RFC 7845 section 5.2 caps accepted comment data at 120 MiB,
        //     and at most one additional page can enter the sum before this check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.totalBytes += page.body.length;
        // if (this.totalBytes > OPUS_TAGS_MAX_LEN) throw invalid("OpusTags packet exceeds the RFC 7845 size limit");
        // ```
        self.total_bytes += page.body.len();
        if self.total_bytes > OPUS_TAGS_MAX_LEN {
            return Err(invalid("OpusTags packet exceeds the RFC 7845 size limit"));
        }
        // What:
        //     `self.body = page.body` moves the page's owned payload vector into the cursor,
        //     and `self.offset = 0` starts reading at its first byte.
        // Why:
        //     The previous page is no longer needed once the cursor moves to this one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.body = page.body;
        // this.offset = 0;
        // ```
        self.body = page.body;
        self.offset = 0;
        // What:
        //     `Ok(())` is the success value carrying Rust's unit type `void`.
        // Why:
        //     The cursor state now holds the next fragment for the field readers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///     `word` reads one four-byte little-endian unsigned integer
    ///     (a length or comment count),
    ///     crossing page boundaries byte by byte when needed.
    /// Why:
    ///     RFC 7845 section 5.2 encodes every comment field length and the comment count as
    ///     32-bit little-endian numbers,
    ///     and a page boundary can fall inside any of the four bytes.
    ///     Reading a byte loop handles every split without buffering the whole packet.
    ///
    /// # Errors
    /// Returns `InvalidData` when the field runs past the end of the comment packet,
    /// and propagates page or read errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// word(): number {
    ///   const bytes = new Uint8Array(4);
    ///   for (let i = 0; i < 4; i++) {
    ///     while (this.offset === this.body.length) this.advance();
    ///     bytes[i] = this.body[this.offset++];
    ///   }
    ///   return new DataView(bytes.buffer).getUint32(0, true);
    /// }
    /// ```
    fn word(&mut self) -> io::Result<u32> {
        // What:
        //     `let mut bytes = [0; size_of::<u32>()]` creates a fixed four-byte array filled with zeros;
        //     `size_of::<u32>()` asks the compiler for four at compile time instead of writing the width.
        //     `u32` is an unsigned 32-bit integer, sibling of `u16`, `u64` and `i32`;
        //     it matches the four-byte field width of a length or count.
        // Why:
        //     A fixed buffer collects the bytes across page boundaries before converting them once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = new Uint8Array(4);
        // ```
        let mut bytes = [0; size_of::<u32>()];
        // What:
        //     `for byte in &mut bytes` iterates over mutable references to each array slot,
        //     letting the loop write one byte per slot.
        //     `&mut` is a mutable borrow: only this loop may write the slot while it runs.
        // Why:
        //     Each iteration fills the next byte of the four-byte field in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const byte of bytes.keys()) {
        // ```
        for byte in &mut bytes {
            // What:
            //     `while self.offset == self.body.len()` repeats while the cursor is at the end of the current page;
            //     `self.advance()?` reads the next page fragment or returns its error.
            // Why:
            //     A zero-byte terminating segment can occupy a page alone,
            //     so a page can hold zero payload bytes and the field still continues on the next page.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (this.offset === this.body.length) this.advance();
            // ```
            while self.offset == self.body.len() {
                self.advance()?;
            }
            // What:
            //     `*byte = self.body[self.offset]` writes the current byte through the mutable borrow,
            //     and `self.offset += 1` advances the cursor.
            //     `*byte` dereferences the reference to the slot before assigning.
            // Why:
            //     The four bytes are read one at a time from the streaming page body.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // bytes[i] = this.body[this.offset];
            // this.offset += 1;
            // ```
            *byte = self.body[self.offset];
            self.offset += 1;
        }
        // What:
        //     `u32::from_le_bytes(bytes)` turns the four bytes into an unsigned 32-bit integer
        //     in little-endian order, and `Ok(...)` wraps it as the success value.
        // Why:
        //     RFC 7845 section 5.2 stores lengths and counts little-endian;
        //     the caller needs the number, not the bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new DataView(bytes.buffer).getUint32(0, true);
        // ```
        return Ok(u32::from_le_bytes(bytes));
    }

    /// What:
    ///     `skip_field` reads one four-byte length and skips that many following bytes across pages,
    ///     checking the packet end and the size cap as it goes.
    /// Why:
    ///     The vendor string and user comments are not needed for playback,
    ///     so skipping them without allocating avoids retaining a large cover image or tag list.
    ///     Every length word must still be consumed to find the next field and the packet's end.
    ///
    /// # Errors
    /// Returns `InvalidData` when the length runs past the packet end,
    /// and propagates page or read errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// skipField(): void {
    ///   let remaining = this.word();
    ///   while (remaining !== 0) {
    ///     if (this.offset === this.body.length) this.advance();
    ///     const consumed = Math.min(remaining, this.body.length - this.offset);
    ///     this.offset += consumed;
    ///     remaining -= consumed;
    ///   }
    /// }
    /// ```
    fn skip_field(&mut self) -> io::Result<()> {
        // What:
        //     `self.word()? as usize` reads the field's byte length and widens it for slice arithmetic;
        //     `as usize` cast is safe for byte counts on this reader's targets, where `usize` is at least 32 bits.
        // Why:
        //     The remaining counter is compared and subtracted against page body lengths,
        //     which are `usize` values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let remaining = this.word();
        // ```
        let mut remaining = self.word()? as usize;
        // What:
        //     `while remaining != 0` loops until every byte of the field has been skipped.
        // Why:
        //     A field can span many pages, so each iteration consumes at most the current page's rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (remaining !== 0) {
        // ```
        while remaining != 0 {
            // What:
            //     `if self.offset == self.body.len()` checks for the end of the current page,
            //     and `self.advance()?` loads the next fragment or returns its error.
            // Why:
            //     The next byte of the field may be at the start of a later page.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.offset === this.body.length) this.advance();
            // ```
            if self.offset == self.body.len() {
                self.advance()?;
            }
            // What:
            //     `consumed = remaining.min(self.body.len() - self.offset)` takes as many bytes
            //     as remain in this page body without passing the field length.
            // Why:
            //     Skipping whole pages at once avoids a byte-by-byte loop for large fields.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const consumed = Math.min(remaining, this.body.length - this.offset);
            // ```
            let consumed = remaining.min(self.body.len() - self.offset);
            // What:
            //     `self.offset += consumed` moves the cursor past the skipped bytes,
            //     and `remaining -= consumed` reduces the field left to skip.
            // Why:
            //     The loop continues until the declared field length is satisfied.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.offset += consumed;
            // remaining -= consumed;
            // ```
            self.offset += consumed;
            remaining -= consumed;
        }
        // What:
        //     `Ok(())` is the success value after the field is fully skipped.
        // Why:
        //     The caller may read the next field now.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///     `finish` validates the mandatory first page of `OpusTags`:
    ///     its magic signature,
    ///     vendor string length and comment count,
    ///     then skips every listed comment and any remaining padding pages until the packet ends.
    /// Why:
    ///     The comment header is mandatory in every Ogg Opus stream,
    ///     and its declared fields must not run past the packet or exceed the size cap.
    ///     Skipping optional padding still checks the packet boundary so playback starts after the exact
    ///     end of the comment header.
    ///
    /// # Errors
    /// Returns `InvalidData` for a missing signature,
    /// a field past the packet end,
    /// an inconsistent continuation,
    /// or a size above the cap,
    /// and propagates read and page errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(): void {
    ///   this.advance();
    ///   if (!startsWith(this.body, OPUS_TAGS_MAGIC)) throw invalid("Missing OpusTags signature");
    ///   this.offset = OPUS_TAGS_MAGIC.length;
    ///   this.skipField();
    ///   const count = this.word();
    ///   for (let i = 0; i < count; i++) this.skipField();
    ///   while (!this.complete) this.advance();
    /// }
    /// ```
    fn finish(&mut self) -> io::Result<()> {
        // What:
        //     `self.advance()?` reads the first page of the comment packet into the cursor.
        // Why:
        //     The signature and field lengths begin on that first page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.advance();
        // ```
        self.advance()?;
        // What:
        //     `self.body.starts_with(OPUS_TAGS_MAGIC)` checks that the current fragment begins with
        //     the eight bytes `OpusTags`; the slice `body` is the first page, which is non-final
        //     so it holds at least one 255-byte segment or the whole short signature.
        // Why:
        //     RFC 7845 section 5.2 requires the comment packet to start with this magic,
        //     and a wrong signature means the second page is not a comment header.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!startsWith(this.body, OPUS_TAGS_MAGIC)) throw invalid("Missing OpusTags signature");
        // ```
        if !self.body.starts_with(OPUS_TAGS_MAGIC) {
            return Err(invalid("Missing OpusTags signature"));
        }
        // What:
        //     `self.offset = OPUS_TAGS_MAGIC.len()` moves the cursor past the eight-byte magic.
        // Why:
        //     The vendor length field begins immediately after the signature.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.offset = OPUS_TAGS_MAGIC.length;
        // ```
        self.offset = OPUS_TAGS_MAGIC.len();
        // What:
        //     `self.skip_field()?` reads the vendor length and skips that many bytes.
        // Why:
        //     The vendor string itself is not needed for playback, but its length must be consumed
        //     to reach the comment count that follows it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.skipField();
        // ```
        self.skip_field()?;
        // What:
        //     `let count = self.word()?;` reads the 32-bit number of user comments.
        // Why:
        //     Each comment is a length-prefixed field, and the count tells how many to skip.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const count = this.word();
        // ```
        let count = self.word()?;
        // What:
        //     `for _ in 0..count` repeats the skip once per user comment;
        //     `_` discards the loop counter because only the side effect matters.
        //     Each iteration consumes one complete length word or returns an error.
        // Why:
        //     User comments are retained by File details from the raw comment packet,
        //     but playback only needs to walk past them to reach the packet end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < count; i++) this.skipField();
        // ```
        for _ in 0..count {
            self.skip_field()?;
        }
        // What:
        //     `while !self.complete` keeps advancing pages while the comment packet has not ended.
        // Why:
        //     A comment packet with trailing padding or an extension may continue on later pages,
        //     and playback must consume them so the next page read starts at the first audio page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (!this.complete) this.advance();
        // ```
        while !self.complete {
            self.advance()?;
        }
        // What:
        //     `Ok(())` is the success value after the whole comment packet is validated and consumed.
        // Why:
        //     The caller knows the source now sits after the exact end of the comment header.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }
}

/// What:
///     `read` parses the opened identification page and then advances the page reader past the
///     mandatory comment header,
///     returning the parsed `OpusHeader`.
///     `pages` is the reader holding the input and expected sequence,
///     and `id` is the already-verified first page passed in by the caller.
/// Why:
///     The shared Ogg probe reads the first page once and dispatches by its contents,
///     so this function reuses that page instead of reading it twice,
///     and leaves the page reader positioned at the first audio page.
///
/// # Errors
/// Returns `InvalidData` when the identification packet does not fit its first page
/// or is malformed,
/// and `Unsupported` when its channel mapping family is not zero,
/// plus page and read errors from the comment header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOpusHeaders(pages: Pages, id: Page): OpusHeader {
///   if (!headerEnds(id)) throw invalid("OpusHead must fit on the first Ogg page");
///   const header = parseOpusHeader(id.body);
///   new Comments(pages).finish();
///   return header;
/// }
/// ```
pub(super) fn read<R: Read>(
    pages: &mut Pages<R>,
    id: Page,
) -> io::Result<OpusHeader> {
    // What:
    //     `!header_ends(&id)?` rejects a first page that leaves the identification packet unfinished
    //     or violates the header page layout; `?` propagates a layout error from `header_ends`.
    // Why:
    //     RFC 7845 section 3 requires the ID packet to fit completely on the first page;
    //     a fragment here has no later page to complete it before comments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!headerEnds(id)) throw invalid("OpusHead must fit on the first Ogg page");
    // ```
    if !header_ends(&id)? {
        return Err(invalid("OpusHead must fit on the first Ogg page"));
    }
    // What:
    //     `OpusHeader::parse(&id.body)?` parses the page's payload bytes into the header record;
    //     `&id.body` borrows the page payload without copying it, and `?` propagates the error.
    // Why:
    //     The identification fields are in that payload, and the parsed record is what playback uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = parseOpusHeader(id.body);
    // ```
    let header = OpusHeader::parse(&id.body)?;
    // What:
    //     `Comments { pages, ... }` constructs the cursor struct with empty body, zero offset,
    //     not complete and zero total bytes, borrowing `pages` mutably; `.finish()?` walks the comment packet.
    //     `Vec::new()` creates an empty growable byte list for the first page load.
    // Why:
    //     The cursor lends the page reader for the length of the comment packet and returns it
    //     immediately after `finish`, leaving the reader at the audio start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // new Comments(pages, new Uint8Array(), 0, false, 0).finish();
    // ```
    Comments {
        pages,
        body: Vec::new(),
        offset: 0,
        complete: false,
        total_bytes: 0,
    }
    .finish()?;
    // What:
    //     `Ok(header)` wraps the parsed header as the success result of this function.
    // Why:
    //     The caller stores this header for playback and File details after the headers are consumed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return header;
    // ```
    return Ok(header);
}

/// What:
///     `impl OpusHeader` adds the shared parser to the header type.
/// Why:
///     Both the Ogg reader and the Matroska reader need the same interpretation of channel count,
///     pre-skip,
///     input rate and output gain,
///     so one method owns it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the OpusHeader type.
/// ```
impl OpusHeader {
    /// What:
    ///     `parse` parses the identification record shared by Ogg and Matroska
    ///     from its payload bytes and accepts only channel mapping family zero.
    ///     `&[u8]` is a borrowed byte slice,
    ///     sibling of owned `Vec<u8>` and fixed `[u8; N]`;
    ///     it borrows the caller's page bytes without allocating or copying them.
    /// Why:
    ///     Using the same parser in both readers makes the channel and gain interpretation identical,
    ///     and this player configures Opus for mono or stereo layouts only.
    ///     `&[u8]` fits because the parser reads the bytes immediately and keeps only numbers;
    ///     `Vec<u8>` would own a copy the caller must free,
    ///     and `[u8; N]` has a fixed length.
    ///     `OpusHead::parse` returns `Result<OpusHead, Error>`;
    ///     the match turns its failure into the container's `InvalidData` error with the same fixed message.
    ///
    /// # Errors
    /// Returns `InvalidData` when the payload is not a valid Opus identification record,
    /// and `Unsupported` when its channel mapping family is not zero.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static parse(bytes: Uint8Array): OpusHeader {
    ///   let parsed: OpusHead;
    ///   try { parsed = OpusHead.parse(bytes); } catch { throw invalid("Invalid OpusHead packet"); }
    ///   if (parsed.mappingFamily !== 0) throw unsupported("Opus playback requires channel mapping family zero");
    ///   return {
    ///     channels: parsed.channelCount,
    ///     preSkip: parsed.preSkip,
    ///     inputRate: parsed.inputSampleRate,
    ///     outputGainQ8: parsed.outputGainQ7_8,
    ///   };
    /// }
    /// ```
    pub(crate) fn parse(bytes: &[u8]) -> io::Result<Self> {
        // What:
        //     `OpusHead::parse(bytes)` returns `Result<OpusHead, oxideav_opus::Error>`.
        //     The match converts its error into the container's `InvalidData` error,
        //     dropping the library error detail in favour of a fixed message.
        // Why:
        //     A wrong signature, version or field layout all mean this is not a valid identification packet;
        //     the caller only needs the fixed reason that no playback can use it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let parsed: OpusHead;
        // try { parsed = OpusHead.parse(bytes); } catch { throw invalid("Invalid OpusHead packet"); }
        // ```
        let parsed = match OpusHead::parse(bytes) {
            // `Ok(parsed)` is the successfully parsed identification fields.
            Ok(parsed) => parsed,
            // Any library parse error becomes the fixed invalid-packet error.
            Err(_) => return Err(invalid("Invalid OpusHead packet")),
        };
        // What:
        //     `parsed.mapping_family` is the one-byte mapping family field from RFC 7845 section 5.1;
        //     family zero means one or two channels with the fixed speaker mapping, while other families
        //     need a channel mapping table this player does not implement.
        // Why:
        //     The player configures the decoder for mono or stereo only,
        //     so a multichannel family is declined as `Unsupported` rather than misrouted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (parsed.mappingFamily !== 0) throw unsupported("Opus playback requires channel mapping family zero");
        // ```
        if parsed.mapping_family != 0 {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "Opus playback requires channel mapping family zero",
            ));
        }
        // What:
        //     `Ok(Self { channels: ..., pre_skip: ..., input_rate: ..., output_gain_q8: ... })`
        //     builds the public header record from the parsed fields.
        //     `Self` means the type this impl block is for, `OpusHeader`.
        // Why:
        //     The rest of the crate reads its own fields and does not depend on the library's struct layout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { channels: parsed.channelCount, preSkip: parsed.preSkip, inputRate: parsed.inputSampleRate, outputGainQ8: parsed.outputGainQ7_8 };
        // ```
        return Ok(Self {
            channels: parsed.channel_count,
            pre_skip: parsed.pre_skip,
            input_rate: parsed.input_sample_rate,
            output_gain_q8: parsed.output_gain_q7_8,
        });
    }
}
