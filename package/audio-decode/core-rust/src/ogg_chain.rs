// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Find where the first logical stream of an Ogg file ends
//!     and verify that every recording appended after it is a complete Ogg stream.
//!     Only the first logical stream plays.
//!     RFC 3533 section 4 defines chaining as concatenating complete logical streams directly at a page boundary.
//!     A byte-for-byte concatenation may reuse the stream serial number,
//!     so the reader accepts a serial reset only after a verified end page
//!     followed immediately by a fresh beginning page.
//! Why:
//!     Players show the duration and allow seeks only inside one recording,
//!     and a damaged or truncated second recording must not make the first one unusable
//!     without the file being declared unplayable.
//!     File details still reads the first stream's metadata from the same pages.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Boundary = { byte: bigint; granule: bigint };
//! function boundary(page: Page, byte: bigint): Boundary { /* check end packet and granule */ }
//! function playbackTail(pages: Pages, next: bigint, finished?: bigint): Boundary | undefined { /* bounded tail or chain check */ }
//! function verifyLinks(pages: Pages, next: bigint, end: bigint, first?: Boundary): Boundary | undefined { /* sequential page check */ }
//! ```

/// What:
///     `super` names the parent `ogg` module,
///     and `page` is its page reader module (`ogg_page.rs`).
///     `Page` is one checksum-verified Ogg page,
///     `Pages` owns an input together with the expected stream serial and sequence number,
///     and `invalid` builds an `InvalidData` I/O error from a fixed message.
/// Why:
///     Chaining is checked on the same verified page structure that playback reads,
///     so this file never re-implements the capture pattern,
///     checksum or header width.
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
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path used for `io::Result` and `io::Error`,
///     `BufReader` wraps a reader and reads larger blocks ahead,
///     `ErrorKind` is the enum of broad error categories behind an I/O error,
///     `Read` is the trait a byte source implements,
///     `Seek` is the trait that lets a source move its cursor,
///     and `SeekFrom` names the position to move to (`Start(0)` or `End(0)`).
///     In Rust a trait is like a TypeScript interface with methods,
///     and a type satisfies it by implementing those methods.
/// Why:
///     The chain scan needs both reading and seeking,
///     and it distinguishes a chained stream (`Unsupported`) from a corrupt stream (`InvalidData`)
///     while propagating device errors unchanged.
///     `BufReader` keeps the one-page-at-a-time scan cheap even when pages are tiny.
///     In TypeScript a byte source is any object with `read` and `seek`,
///     and errors are thrown `Error` objects carrying a `kind`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// // const end = await file.size;
/// // const reader = file.stream().getReader();
/// // throw Object.assign(new Error(reason), { kind: 'Unsupported' });
/// ```
use std::io::{
    self,
    BufReader,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `Boundary` is the end of one recording,
///     holding the byte offset just past its final page and its final granule position.
///     `u64` is an unsigned 64-bit integer,
///     the sibling of `u32` (narrower),
///     `i64` (signed) and `usize` (pointer-sized).
///     `#[derive(Clone, Copy)]` makes Rust generate the code to duplicate and copy this struct,
///     so passing a `Boundary` around copies its two numbers instead of moving it.
/// Why:
///     Seeking past the byte limit could otherwise read a page from a later recording,
///     and a duration must stop at the first recording's granule.
///     `u64` matches the byte offsets and granule positions used by the readers,
///     which are non-negative and can exceed `u32` for long recordings;
///     `i64` is signed and `usize` changes width between platforms.
///     `Clone` and `Copy` are like returning a fresh plain object by value in TypeScript,
///     where no type derives copy behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Boundary = { byte: bigint; granule: bigint };
/// ```
#[derive(Clone, Copy)]
pub(crate) struct Boundary {
    /// What:
    ///     `byte: u64` is the absolute byte position just past the final page of this stream.
    /// Why:
    ///     A duration or seek limit compares against byte offsets,
    ///     and `u64` matches the offset arithmetic elsewhere in this crate.
    pub(crate) byte: u64,
    /// What:
    ///     `granule: u64` is the final granule position of the stream,
    ///     the total decoded sample frames on the stream's original timeline.
    ///     The Ogg field is a signed 64-bit integer where `-1` marks an incomplete page,
    ///     so `boundary` rejects the negative value before storing this unsigned one.
    /// Why:
    ///     Duration is the final granule minus the first audible frame,
    ///     and `u64` matches the frame counters in the rest of the reader.
    pub(crate) granule: u64,
}

/// What:
///     `impl Page` adds one method to the `Page` type declared in `ogg_page.rs`.
///     An `impl` block in Rust is where methods of one type live;
///     it plays the role of adding methods to a class in TypeScript.
/// Why:
///     A page already holds the laces and granule needed to prove that it ends a complete packet,
///     so the check belongs beside those fields rather than in a free function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Page type.
/// ```
impl Page {
    /// What:
    ///     `boundary` turns a verified final page into a `Boundary`,
    ///     checking that its last lace ends a packet and that its granule is non-negative.
    ///     `&self` borrows the page read-only,
    ///     and `byte` is the absolute offset just after this page.
    /// Why:
    ///     A final page that ends inside a packet has no complete last sample,
    ///     and an Ogg page with no completed packet carries the sentinel granule `-1`.
    ///     Both make the recording's endpoint unusable for duration or seeks,
    ///     so they are rejected before any caller sees a boundary.
    ///     `io::Result<Boundary>` is Rust's `Result` with `io::Error` as the failure type:
    ///     `Ok` carries the boundary and `Err` carries the reason.
    ///
    /// # Errors
    /// Returns `InvalidData` when the page ends inside a packet
    /// or when its granule position is negative.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// boundary(byte: bigint): Boundary {
    ///   const last = this.laces.at(-1);
    ///   if (last === undefined || last === 255) throw invalid("Final Ogg page contains no packet end");
    ///   if (this.granule < 0n) throw invalid("Final Ogg page has no sample position");
    ///   return { byte, granule: this.granule };
    /// }
    /// ```
    pub(super) fn boundary(
        &self,
        byte: u64,
    ) -> io::Result<Boundary> {
        // What:
        //     `self.laces` is the page's list of one-byte segment lengths,
        //     and `.last()` returns `Option<&u8>`: `Some` holding a reference to the last byte,
        //     or `None` when the page has no segments.
        //     `match` extracts the two cases explicitly;
        //     `&last` in the pattern borrows the byte value to compare it without copying the whole page.
        // Why:
        //     A page ending with a full 255-byte lace started a packet that continues on the next page,
        //     so it cannot be the complete end of a stream.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const endsPacket = this.laces.length > 0 && this.laces.at(-1) !== 255;
        // ```
        let ends_packet = match self.laces.last() {
            // A last lace shorter than 255 terminates a packet, including a zero-length lace.
            Some(&last) => last != u8::MAX,
            // A page with no laces cannot complete any packet.
            None => false,
        };
        // What:
        //     `!ends_packet` negates the boolean;
        //     `Err(invalid(...))` constructs the failure variant of `io::Result` carrying an `InvalidData` error.
        // Why:
        //     A final page that ends inside a packet gives no position for the last sample.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!endsPacket) throw invalid("Final Ogg page contains no packet end");
        // ```
        if !ends_packet {
            return Err(invalid("Final Ogg page contains no packet end"));
        }
        // What:
        //     `u64::try_from(self.granule)` converts the page's signed `i64` granule into an unsigned `u64`,
        //     returning `Ok(value)` when it is non-negative and `Err` when it is below zero.
        //     The siblings of `try_from` are `as` (which truncates or wraps instead of failing)
        //     and `from` (which cannot fail).
        // Why:
        //     Ogg stores an incomplete page's granule as `-1`;
        //     a final page with no valid sample position is invalid rather than a huge unsigned number.
        //     The match names the conversion failure so the error mentions the page's position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.granule < 0n) throw invalid("Final Ogg page has no sample position");
        // const granule = BigInt(this.granule);
        // ```
        let granule = match u64::try_from(self.granule) {
            // `Ok(granule)` is the success variant holding the non-negative granule.
            Ok(granule) => granule,
            // `Err(_)` is the negative-value variant; the conversion error itself adds no detail.
            Err(_) => return Err(invalid("Final Ogg page has no sample position")),
        };
        // What:
        //     `Ok(Boundary { byte, granule })` wraps a new boundary record in the success variant.
        //     This is the tail expression of the function, so Rust returns it without the `return` keyword.
        // Why:
        //     Hand both the byte limit and the final sample position to the caller together.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { byte, granule };
        // ```
        return Ok(Boundary {
            byte,
            granule,
        });
    }
}

/// What:
///     `impl<R: Read + Seek> Pages<R>` adds methods to `Pages` for any input type `R`
///     that can read bytes and seek.
///     The angle-bracket part is a generic parameter,
///     like `<R>` in TypeScript,
///     with trait bounds saying what operations `R` supports.
/// Why:
///     Playback and metadata call the same tail probe on files and in-memory buffers,
///     so the methods work for any such source instead of one concrete type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on Pages<R extends ReadSeek>.
/// ```
impl<R: Read + Seek> Pages<R> {
    /// What:
    ///     `playback_tail` returns the verified end of the first recording without disturbing the primed audio page.
    ///     `next` is the byte offset just after the page the caller already read,
    ///     and `finished` is the final granule if that page already ended the stream.
    /// Why:
    ///     A complete recording ending on the primed page needs only the file-length query.
    ///     A longer single stream uses the bounded tail probe,
    ///     while a file whose tail belongs to another stream falls through to `verify_links`.
    ///     The cursor is restored to `next` so the caller's next packet read starts where it left off.
    ///
    /// # Errors
    /// Propagates seek and read failures from the source,
    /// and returns `Unsupported` or `InvalidData` when a chain or tail is not valid.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// playbackTail(next: bigint, finished?: bigint): Boundary | undefined {
    ///   const end = seekEnd();
    ///   const known = finished === undefined ? undefined : { byte: next, granule: finished };
    ///   if (next === end) return known;
    ///   const result = known !== undefined ? verifyLinks(next, end, known) : tailOrLinks(next, end);
    ///   seekStart(next);
    ///   return result;
    /// }
    /// ```
    pub(crate) fn playback_tail(
        &mut self,
        next: u64,
        finished: Option<u64>,
    ) -> io::Result<Option<Boundary>> {
        // What:
        //     `self.input.seek(SeekFrom::End(0))` moves the owned source to the end of the file
        //     and returns the new absolute byte position.
        //     `?` returns early on `Err`, otherwise unwraps the `Ok` number.
        // Why:
        //     The physical end tells whether there is anything after the primed page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = input.seekFromEnd(0);
        // ```
        let end = self.input.seek(SeekFrom::End(0))?;
        // What:
        //     `Option<u64>` is Rust's "number or nothing" type:
        //     `Some(value)` is present and `None` is absent,
        //     the sibling of `Result<T, E>` which carries an error when absent.
        //     The match wraps `finished` in a boundary whose byte is the current page end.
        // Why:
        //     A caller that already reached the end-of-stream page knows both the granule and the byte,
        //     so the common complete-file case answers without another read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const known = finished === undefined ? undefined : { byte: next, granule: finished };
        // ```
        let known = match finished {
            // A known final granule is paired with the byte just past the primed page.
            Some(granule) => Some(Boundary {
                byte: next,
                granule,
            }),
            // Without a known final granule there is no boundary yet.
            None => None,
        };
        // What:
        //     `if next == end` compares the read position with the physical end.
        // Why:
        //     When the primed page is the last page of the file,
        //     the known boundary is final and no seek or scan is needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (next === end) return known;
        // ```
        if next == end {
            return Ok(known);
        }
        // What:
        //     `known.is_some()` is true when the `Option` holds a boundary.
        //     `self.verify_links` and `self.tail_granule` both return `io::Result<Option<Boundary>>`,
        //     and `match` on the tail probe's `Err` checks whether the error kind is `Unsupported`.
        // Why:
        //     When the reader already saw the first stream's end,
        //     the remaining bytes can only be appended recordings, so they get the sequential check.
        //     Otherwise a different serial at the tail is the signal of a chain,
        //     and that one case switches from the bounded tail window to the sequential check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let result: Boundary | undefined;
        // if (known !== undefined) result = verifyLinks(next, end, known);
        // else {
        //   try { result = tailGranule(serial, next, end); }
        //   catch (e) { if (e.kind === 'Unsupported') result = verifyLinks(next, end, undefined); else throw e; }
        // }
        // ```
        let result = if known.is_some() {
            self.verify_links(next, end, known)
        } else {
            // What:
            //     `self.expected` is the `(serial, next sequence)` pair left by the page parser,
            //     and `.expect(message)` unwraps its `Option`, panicking only if the invariant broke.
            //     `let (serial, _) = ...` destructures the tuple;
            //     `_` discards the sequence number because the probe only needs the serial.
            // Why:
            //     A primed audio page always established the expected serial,
            //     and the tail probe must reject a tail page with a different serial.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [serial] = pages.expected!;
            // ```
            let (serial, _) = self.expected.expect("a primed audio page");
            match self.tail_granule(serial, next, end) {
                // `Err(error) if error.kind() == ErrorKind::Unsupported` narrows the error to the
                // "another stream or data after the final page" case, which is what a chain looks like.
                Err(error) if error.kind() == ErrorKind::Unsupported => {
                    self.verify_links(next, end, None)
                }
                // Any other answer, including a valid tail or a real read error, is returned unchanged.
                answer => answer,
            }
        };
        // What:
        //     `self.input.seek(SeekFrom::Start(next))` moves the cursor back to the audio page
        //     that the caller had already read, so reading can continue normally.
        // Why:
        //     The tail probe moved the shared source to the file end;
        //     leaving it there would lose the queued audio page's position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // input.seekStart(next);
        // ```
        self.input.seek(SeekFrom::Start(next))?;
        // What:
        //     `return result;` hands the probe's outcome back as this function's result.
        // Why:
        //     The caller needs either `Some(boundary)`, `None` for a partial stream, or the error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return result;
        // ```
        return result;
    }

    /// What:
    ///     `verify_links` checks consecutive pages from `next` to `end`
    ///     only when the physical end disagrees with the first stream.
    ///     It returns the first recording's boundary,
    ///     taken from `first` when known
    ///     and from the first end-of-stream page it sees otherwise.
    ///     `mut first` marks the parameter as writable inside this function.
    ///     `#[cold]` tells the compiler this path is rare,
    ///     so it stays out of the hot playback code.
    /// Why:
    ///     A different serial at the tail alone cannot distinguish a join from interleaved streams,
    ///     so a join must be proved by valid checksums,
    ///     sequence numbers and continuation flags without decoding any later song.
    ///     The scan is sequential with one buffered page even for many short recordings.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function verifyLinks(next: bigint, end: bigint, first?: Boundary): Boundary | undefined {
    ///   const audio = trailingStart(input, next, end);
    ///   if (audio === next) return first;
    ///   const pages = new Pages(new BufReader(input.take(audio - next)));
    ///   let continued: boolean | undefined;
    ///   while (pages.bytesRead < audio - next) {
    ///     const page = pages.next();
    ///     if (page.first && (page.last || page.laces.length === 0 || page.body.length === 0)) throw invalid("Missing Ogg identification packet");
    ///     if (page.laces.length !== 0) { /* check continued matches last lace */ }
    ///     if (page.last) { first ??= boundary(page, next + pages.bytesRead); pages.expected = undefined; }
    ///   }
    ///   if (pages.expected !== undefined) throw unsupported("Incomplete appended Ogg stream");
    ///   return first;
    /// }
    /// ```
    #[cold]
    fn verify_links(
        &mut self,
        next: u64,
        end: u64,
        mut first: Option<Boundary>,
    ) -> io::Result<Option<Boundary>> {
        // What:
        //     `crate::prefix::trailing_start` asks the prefix module (`prefix_tags.rs`)
        //     where recognized ID3v1 and APEv2 trailers begin inside `next..end`,
        //     restoring the source cursor afterward.
        //     `&mut self.input` lends the source to that function so it can seek it temporarily.
        // Why:
        //     A trailing tag after the last Ogg page is not part of the audio chain,
        //     and stripping it keeps a valid tagged file from looking like junk after the page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const audio = trailingStart(input, next, end);
        // ```
        let audio = crate::prefix::trailing_start(&mut self.input, next, end)?;
        // What:
        //     `audio.checked_sub(next)` returns `Some(difference)` only when `audio >= next`,
        //     and `let ... else` returns early when it is `None`.
        // Why:
        //     A trailer boundary before the audio page would be nonsensical ownership of bytes;
        //     callers expect a short or impossible chain to be reported as invalid input.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (audio < next) throw invalid("Short Ogg input");
        // const length = audio - next;
        // ```
        let Some(length) = audio.checked_sub(next) else {
            return Err(invalid("Short Ogg input"));
        };
        // What:
        //     `if length == 0` checks that no bytes remain between the first audio page and the trailer.
        // Why:
        //     Only trailing tags after the first stream means there is no appended stream to validate,
        //     so the first boundary stands as it is.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (length === 0n) return first;
        // ```
        if length == 0 {
            return Ok(first);
        }
        // What:
        //     `self.input.seek(SeekFrom::Start(next))` positions the source at the first page to scan.
        // Why:
        //     `trailing_start` restored the cursor to wherever it was before,
        //     which is the file end after the earlier length query, not `next`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // input.seekStart(next);
        // ```
        self.input.seek(SeekFrom::Start(next))?;
        // What:
        //     `self.expected` copies the `Option<(u32, u32)>` expected stream and sequence pair,
        //     which is `Copy` because both numbers are.
        // Why:
        //     When the first recording has not yet ended, the scan must continue checking its sequence,
        //     while after its end page the next stream is allowed to reset its serial.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = pages.expected;
        // ```
        let expected = self.expected;
        // What:
        //     `self.take(length)` wraps the borrowed source in an adapter that reads at most `length` bytes,
        //     and `BufReader::new(...)` buffers that limited adapter.
        //     `Pages::new(...)` builds a fresh page parser over those exact bytes.
        // Why:
        //     Limiting the wrapper keeps the scan inside the audio range and away from trailing tags,
        //     and buffering avoids one tiny read per header while keeping one page of memory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pages = new Pages(new BufReader(limitedPages(self, length)));
        // ```
        let mut pages = Pages::new(BufReader::new(self.take(length)));
        // What:
        //     `first.is_none()` checks whether no boundary is known yet.
        // Why:
        //     When the first recording's end has not been seen,
        //     the first scanned page must continue that stream's sequence number;
        //     once an end page is seen (or was already known), a new stream may start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (first === undefined) pages.expected = expected;
        // ```
        if first.is_none() {
            pages.expected = expected;
        }
        // What:
        //     `continued` is `Option<bool>`: it records whether the previous page
        //     ended with a 255-byte lace that requires the next page's continuation flag.
        //     It starts as `None` because no previous scanned page exists yet.
        // Why:
        //     A malformed join can reset the serial correctly but still break a packet across the boundary,
        //     and checking the flag sequence detects that without assembling any packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let continued: boolean | undefined;
        // ```
        let mut continued = None;
        // What:
        //     `while pages.bytes_read < length` loops until the limited page parser consumed every byte.
        //     `pages.bytes_read` is a `u64` field of `Pages` counting bytes returned by reads.
        // Why:
        //     The scan must visit every page in the audio range,
        //     including empty packets and zero-body pages, without knowing page count in advance.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (pages.bytesRead < length) {
        // ```
        while pages.bytes_read < length {
            // What:
            //     `self.pages.next()` parses one whole page, verifies its checksum and continuity,
            //     and `?` propagates any read or format error immediately.
            // Why:
            //     Every page of an appended recording must be valid before the first recording is accepted.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const page = pages.next();
            // ```
            let page = pages.next()?;
            // What:
            //     `page.first` is the beginning-of-stream flag,
            //     `page.last` the end-of-stream flag,
            //     `page.laces.is_empty()` checks for no segment table,
            //     and `page.body.is_empty()` checks for no payload bytes.
            //     The `&&` and `||` are logical, unlike the bitwise `&` used on raw flag bytes.
            // Why:
            //     A new logical stream must begin with an identification packet,
            //     so a first page that is also the last page or has no segment or no body is missing it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (page.first && (page.last || page.laces.length === 0 || page.body.length === 0))
            //   throw invalid("Missing Ogg identification packet");
            // ```
            if page.first && (page.last || page.laces.is_empty() || page.body.is_empty()) {
                return Err(invalid("Missing Ogg identification packet"));
            }
            // What:
            //     `!page.laces.is_empty()` runs the continuation tracking only on pages that have segments,
            //     because an empty page cannot start or continue a packet.
            // Why:
            //     Continuation flags only mean something for a page carrying packet data;
            //     empty pages are legal between streams or within metadata and carry no packet boundary.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (page.laces.length !== 0) {
            // ```
            if !page.laces.is_empty() {
                // What:
                //     `if let Some(required) = continued` unwraps the previous page's flag only when present,
                //     and compares it with this page's `continued` flag.
                //     `page.continued` is passed through from the raw page's continuation bit.
                // Why:
                //     Every page after the first in a packet must say whether it continues it,
                //     and a mismatch means the page sequence no longer forms complete packets.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (continued !== undefined && continued !== page.continued)
                //   throw invalid("Invalid Ogg packet continuation at a join");
                // ```
                if let Some(required) = continued {
                    if required != page.continued {
                        return Err(invalid("Invalid Ogg packet continuation at a join"));
                    }
                }
                // What:
                //     `Some(page.laces.last() == Some(&u8::MAX))` stores whether the last lace is a full 255-byte segment.
                //     `Some(&u8::MAX)` builds an `Option` holding a reference to the constant 255 byte.
                // Why:
                //     A full last lace means this page's final packet continues on the next page,
                //     so the next page must carry the continuation flag;
                //     otherwise the next page must not.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // continued = page.laces.at(-1) === 255;
                // ```
                continued = Some(page.laces.last() == Some(&u8::MAX));
            }
            // What:
            //     `if page.last` checks the end-of-stream flag on this page.
            // Why:
            //     The first end-of-stream page marks the first recording's boundary,
            //     and every page after it belongs to another stream that must start fresh.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (page.last) {
            // ```
            if page.last {
                // What:
                //     `first.get_or_insert(value)` sets `first` only if it is still `None`
                //     and returns a mutable reference that is discarded here.
                //     The value is `page.boundary(next + pages.bytes_read)?`,
                //     whose byte is the end of this page in the original file.
                // Why:
                //     Only the first recording's end matters for playback duration and seek limits,
                //     so a later stream's end pages must not overwrite it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (first === undefined) first = boundary(page, next + pages.bytesRead);
                // ```
                first.get_or_insert(page.boundary(next + pages.bytes_read)?);
                // What:
                //     `pages.expected = None` clears the expected serial and sequence
                //     so the next page is accepted as the first page of a new logical stream.
                // Why:
                //     Each appended recording starts its own sequence at zero with its own serial,
                //     and the page parser otherwise rejects a serial change.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // pages.expected = undefined;
                // ```
                pages.expected = None;
            }
        }
        // What:
        //     `pages.expected.is_some()` asks whether the scan ended while still expecting a continuation page.
        // Why:
        //     Every stream in the chain must end on a page with the end flag;
        //     still expecting a page means the appended recording was cut off.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (pages.expected !== undefined) throw unsupported("Incomplete appended Ogg stream");
        // ```
        if pages.expected.is_some() {
            return Err(io::Error::new(
                ErrorKind::Unsupported,
                "Incomplete appended Ogg stream",
            ));
        }
        // What:
        //     `Ok(first)` wraps the optional first boundary as the success value of this scan.
        // Why:
        //     The caller wants the first recording's end even when the rest was only validated.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return first;
        // ```
        return Ok(first);
    }
}
