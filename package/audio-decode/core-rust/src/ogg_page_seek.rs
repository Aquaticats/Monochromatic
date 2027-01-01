// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Shared physical page search for Ogg Vorbis and Opus.
//!     RFC 7845 section 4.6 describes seeking by bisecting pages
//!     whose granule positions correspond to a target PCM position,
//!     and with weights taken from the first observed page cadence.
//!     The codec supplies its clock and decides whether a page can restart its decoder.
//! Why:
//!     Both codecs read the same Ogg pages and need the same checksum,
//!     serial and granule validation while jumping through a large file,
//!     and a page found by a guess is only trusted after its checksum passes.
//!     The codec-specific restart rules stay in the callers through `PageUsable`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Search = {
//!   serial: number;
//!   start: bigint;
//!   end: bigint;
//!   goal: bigint;
//!   relative: bigint;
//!   duration?: bigint;
//!   pageBytes: bigint;
//!   pageFrames: bigint;
//! };
//! function tailGranule(pages: Pages, serial: number, start: bigint, end: bigint): Boundary | undefined { /* bounded tail */ }
//! function locate(pages: Pages, search: Search, usable: PageUsable): [bigint, Page] | undefined { /* weighted bisection */ }
//! ```

/// What:
///     `super::chain` is the sibling module in `ogg_chain.rs` that holds `Boundary`,
///     the final byte offset and granule position of one recording.
/// Why:
///     The tail probe returns that shared boundary type directly,
///     so callers do not convert between two shapes of the same two numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Boundary } from './ogg_chain.ts';
/// ```
use super::chain::Boundary;
/// What:
///     `super::page` is the sibling module in `ogg_page.rs`.
///     `MAX_PAGE` is the largest valid Ogg page size in bytes,
///     `Page` is one verified page,
///     and `Pages` owns a byte source with its expected stream serial and sequence number.
/// Why:
///     The search seeks the same `Pages` source the reader uses,
///     bounds its read windows with `MAX_PAGE`,
///     and returns a verified `Page` that callers hand to their clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MAX_PAGE, Page, Pages } from './ogg_page.ts';
/// ```
use super::page::{
    MAX_PAGE,
    Page,
    Pages,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`,
///     `Read` is the trait for reading bytes,
///     `Seek` is the trait for moving a source cursor,
///     and `SeekFrom` names a position (`Start(offset)` or `End(0)`).
///     A trait in Rust is like a TypeScript interface with methods.
/// Why:
///     The search both seeks directly to guessed offsets and reads fixed-size windows,
///     and it reports damaged pages as I/O errors with a kind.
///     In TypeScript the same job uses `Blob.slice` or a seekable stream,
///     and errors are thrown `Error` objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// // const slice = file.slice(Number(offset), Number(offset + width));
/// // const bytes = new Uint8Array(await slice.arrayBuffer());
/// ```
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `SIGNATURE` is the five-byte Ogg capture pattern from RFC 3533 section 6:
///     the ASCII bytes `OggS` followed by the stream-structure version byte,
///     which is zero for every supported page.
///     `[u8; 5]` is a fixed-size array of five unsigned 8-bit bytes,
///     whose siblings are a borrowed slice `&[u8]` and a growable `Vec<u8>`.
/// Why:
///     A byte slice longer than the pattern must be searched with its exact length,
///     and a constant array lets `windows(SIGNATURE.len())` scan in one pass.
///     `&[u8]` would borrow a literal without a named length,
///     and `Vec<u8>` would allocate.
///     The leading `*` reads the array out of the byte-string reference into a plain array value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGNATURE = new Uint8Array([0x4f, 0x67, 0x67, 0x53, 0x00]); // "OggS\0"
/// ```
const SIGNATURE: [u8; 5] = *b"OggS\0";

/// What:
///     `signature` tests whether a five-byte window equals the Ogg capture pattern.
///     `tag: &[u8]` borrows a byte slice from the input without copying it.
/// Why:
///     `windows(5).position(...)` needs a predicate function,
///     and naming the test keeps the capture pattern's meaning visible at the scan.
///     Naming the predicate also avoids an avoidable closure at the call site.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signature(tag: Uint8Array): boolean {
///   return tag.length === SIGNATURE.length && tag.every((b, i) => b === SIGNATURE[i]);
/// }
/// ```
fn signature(tag: &[u8]) -> bool {
    // What:
    //     `tag == SIGNATURE` compares a borrowed slice with the fixed array through Rust's
    //     slice equality, which compares elements in order and lengths first.
    // Why:
    //     The scan tries every byte offset where these five bytes match the capture pattern.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return equalBytes(tag, SIGNATURE);
    // ```
    return tag == SIGNATURE;
}

/// What:
///     `candidate` searches inside a bounded byte slice for the first complete,
///     checksum-verified page and returns its byte offset and parsed `Page`.
///     `Option<(usize, Page)>` is Rust's "maybe a pair" type:
///     `Some((offset, page))` when a page was found and `None` when no candidate validated.
///     `usize` is the machine's pointer-sized unsigned integer,
///     the sibling of `u32`,
///     `u64` and `isize`;
///     it is used for slice indices and lengths.
/// Why:
///     The capture pattern `OggS\0` can also appear inside a compressed audio packet,
///     so a match is only accepted when the whole page header,
///     segment table,
///     body and CRC checksum parse successfully.
///     The bounded slice keeps every read to a known window,
///     and `usize` matches Rust's slice indexing and `windows` offsets.
///     `u64` would need casts for every slice access and `isize` is signed.
///     In TypeScript an index is always a `number`,
///     with the same role as `usize`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function candidate(bytes: Uint8Array): [number, Page] | undefined {
///   let offset = 0;
///   while ((offset = findSignature(bytes, offset)) >= 0) {
///     const parsed = tryReadPage(bytes.subarray(offset));
///     if (parsed !== undefined) return [offset + parsed.consumed, parsed.page];
///     offset += 1;
///   }
///   return undefined;
/// }
/// ```
fn candidate(bytes: &[u8]) -> Option<(usize, Page)> {
    // What:
    //     `let mut rest = bytes;` creates a writable local slice view of the remaining bytes.
    //     `mut` lets the following loop move `rest` to later offsets without modifying `bytes`.
    // Why:
    //     Each failed candidate advances by one byte so overlapping capture patterns are found.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rest = bytes;
    // ```
    let mut rest = bytes;
    // What:
    //     `rest.windows(SIGNATURE.len()).position(signature)` scans overlapping five-byte
    //     windows and returns `Some(index)` of the first match, or `None` at the end.
    //     `while let Some(at) = ...` repeats the loop for each found match,
    //     binding `at` to its offset inside `rest`.
    // Why:
    //     A false capture pattern inside packet bytes must not stop the search for a real page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) {
    //   const at = findSignatureWindow(rest);
    //   if (at === undefined) break;
    // ```
    while let Some(at) = rest.windows(SIGNATURE.len()).position(signature) {
        // What:
        //     `&rest[at..]` borrows the suffix starting at the candidate offset,
        //     and `let mut page_bytes` makes a local copy of that slice view so `Page::read`
        //     can advance it past the page it consumes.
        //     `&` means borrow rather than take ownership; the bytes are not copied.
        // Why:
        //     `Page::read` reads exactly one page from a `Read` source and leaves the slice
        //     pointing after that page; borrowing the suffix avoids copying bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let pageBytes = rest.subarray(at);
        // ```
        let mut page_bytes = &rest[at..];
        // What:
        //     `Page::read(&mut page_bytes)` parses and checksum-verifies one page,
        //     returning `Ok(page)` when valid and `Err` when the candidate is not a valid page.
        //     `if let Ok(page) = ...` runs the body only on success; the error is intentionally ignored
        //     because the scan tries the next byte when this candidate fails.
        //     `&mut page_bytes` lends the cursor to `Page::read` so it can advance.
        // Why:
        //     Only a complete checksummed page may be returned;
        //     any error means this offset was not a real page boundary, so scanning continues.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const page = tryReadPage(pageBytes);
        // if (page !== undefined) {
        // ```
        if let Ok(page) = Page::read(&mut page_bytes) {
            // What:
            //     `bytes.len() - page_bytes.len()` is the number of bytes consumed from the
            //     beginning of this window, which includes the offset `at` plus the page length.
            //     `Some((... , page))` wraps that offset and the page as the found candidate.
            // Why:
            //     The caller advances its own window by this exact number to reach the next page.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [bytes.length - pageBytes.length, page];
            // ```
            return Some((bytes.len() - page_bytes.len(), page));
        }
        // What:
        //     `rest = &rest[at + 1..]` moves the slice view one byte past the failed candidate.
        // Why:
        //     Overlapping capture patterns and false matches inside page data must still be searched.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rest = rest.subarray(at + 1);
        // ```
        rest = &rest[at + 1..];
    }
    // What:
    //     `None` is the absent variant of `Option`, meaning no valid page was found in this window.
    // Why:
    //     The caller treats this as "no page here" and narrows its search window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///     `check_stream` rejects a page that belongs to another logical stream.
///     `page` is the candidate page and `serial` is the serial of the stream being read.
/// Why:
///     Joining packets or clocks from a second logical stream would mix two songs or recordings;
///     this shared probe belongs to one stream only,
///     so another stream returns `Unsupported`.
///
/// # Errors
/// Returns `Unsupported` when the page starts a stream or carries a different serial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkStream(page: Page, serial: number): void {
///   if (page.first || page.serial !== serial) throw unsupported("Multiple Ogg streams require another reader");
/// }
/// ```
fn check_stream(
    page: &Page,
    serial: u32,
) -> io::Result<()> {
    // What:
    //     `page.first` is the page's beginning-of-stream flag,
    //     and `page.serial` is the 32-bit stream serial number from the page header.
    //     `u32` is an unsigned 32-bit integer, sibling of `u64`, `i32` and `usize`;
    //     it matches the four-byte serial field in RFC 3533 section 6.
    // Why:
    //     A page with the beginning flag starts a new logical stream even when it reuses the serial,
    //     and a different serial is another interleaved or appended stream.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (page.first || page.serial !== serial) {
    // ```
    if page.first || page.serial != serial {
        // What:
        //     `io::Error::new(io::ErrorKind::Unsupported, message)` builds an I/O error
        //     whose category tells the caller this is a well-formed file the reader does not handle.
        // Why:
        //     The player uses `Unsupported` to decline the file rather than report corruption,
        //     and the chain code keys on this kind to start checking appended streams.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw Object.assign(new Error("Multiple Ogg streams require another reader"), { kind: "Unsupported" });
        // ```
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Multiple Ogg streams require another reader",
        ));
    }
    // What:
    //     `Ok(())` is the success value carrying the unit `()` (Rust's empty value, like `void`).
    // Why:
    //     The caller only needs to know the page passed the stream check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///     `Search` carries the verified byte range,
///     the target position,
///     and the first observed page cadence into the bisection.
///     `serial` is `u32`;
///     `start`,
///     `end`,
///     `goal`,
///     `relative`,
///     `page_bytes` and `page_frames` are `u64`;
///     `duration` is `Option<u64>`.
///     `u64` is an unsigned 64-bit integer,
///     sibling of `u32`,
///     `i32` and `usize`:
///     it matches byte offsets and sample-frame counts,
///     which are non-negative and can exceed 32 bits
///     for long recordings,
///     while `i64` is signed and `usize` changes width between platforms.
///     `Option<u64>` adds "absent" to that number,
///     for a partial stream whose duration is not known.
/// Why:
///     A useful first estimate saves remote reads,
///     but only a valid page can establish a position,
///     and no estimate is required for partial or held streams.
///     Byte bounds and sample bounds both use the same `u64` as the rest of the reader,
///     and `Option` avoids a sentinel duration value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Search = {
///   serial: number;
///   start: bigint;
///   end: bigint;
///   goal: bigint;
///   relative: bigint;
///   duration?: bigint;
///   pageBytes: bigint;
///   pageFrames: bigint;
/// };
/// ```
pub(crate) struct Search {
    /// What:
    ///     `serial: u32` is the stream serial number every candidate page must carry.
    /// Why:
    ///     A capture pattern from another stream in the same file must not become a seek anchor.
    pub(crate) serial: u32,
    /// What:
    ///     `start: u64` is the first byte the probe may read inside this recording,
    ///     the end of its headers.
    /// Why:
    ///     A seek must not jump back into or across another recording before this point.
    pub(crate) start: u64,
    /// What:
    ///     `end: u64` is the byte limit of this recording,
    ///     the verified end of its last page or the physical file end during probing.
    /// Why:
    ///     The bisection and its read windows stop at this byte so they never see a later recording.
    pub(crate) end: u64,
    /// What:
    ///     `goal: u64` is the target in the container's granule timeline,
    ///     the absolute decoded sample frame the anchor must not pass.
    /// Why:
    ///     A page with a granule above this goal is after the target and narrows the upper bound.
    pub(crate) goal: u64,
    /// What:
    ///     `relative: u64` is the target in audible frames relative to the recording's first audible frame,
    ///     used only to weight the first estimate.
    /// Why:
    ///     A linear estimate of byte position from audible fraction reaches the target in one probe on regular files.
    pub(crate) relative: u64,
    /// What:
    ///     `duration: Option<u64>` is the known audible duration in frames when the caller already probed the tail.
    /// Why:
    ///     Without it the search halves the range instead of using a weighted guess;
    ///     `None` supports partial and held streams whose end is not yet known.
    pub(crate) duration: Option<u64>,
    /// What:
    ///     `page_bytes: u64` is the byte size of the first audio page with a packet,
    ///     the observed page cadence used to size the first weighted read window.
    /// Why:
    ///     Starting one page-look behind the guessed byte lets the probe end just before the target.
    pub(crate) page_bytes: u64,
    /// What:
    ///     `page_frames: u64` is the sample frames covered by that first observed audio page.
    /// Why:
    ///     When the remaining gap to the goal is within one page's frames,
    ///     walking forward from the anchor replaces another distant probe.
    pub(crate) page_frames: u64,
}

/// What:
///     `PageUsable` is a policy deciding whether a candidate seek page can restart its codec.
///     In Rust a trait is an interface of methods implemented for types;
///     here a caller passes the policy as an argument to `locate`.
/// Why:
///     Opus must stay on its frame grid,
///     Vorbis needs one complete predecessor block,
///     and FLAC needs a complete trailing packet;
///     keeping those rules with each codec avoids closures passed into the shared search.
///     The blanket implementation below lets a plain function path serve as a policy too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface PageUsable {
///   usable(page: Page): boolean;
/// }
/// ```
pub(crate) trait PageUsable {
    /// What:
    ///     `usable` answers whether one checksum-verified candidate page can be the anchor
    ///     whose granule position starts the decoded restart.
    ///     `&self` borrows the policy read-only and `page: &Page` borrows the candidate.
    /// Why:
    ///     A page's checksum and granule only describe the container;
    ///     the codec decides whether restarting there would produce correct audio.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// usable(page: Page): boolean;
    /// ```
    fn usable(
        &self,
        page: &Page,
    ) -> bool;
}

/// What:
///     `impl<F: Fn(&Page) -> bool> PageUsable for F` makes every function or closure
///     that takes a page and returns a boolean usable as a `PageUsable` policy.
///     `Fn(&Page) -> bool` is Rust's function-call trait,
///     like `(page: Page) => boolean` in TypeScript.
/// Why:
///     Callers with a stateless predicate,
///     such as Vorbis's `restartable` or FLAC's `ends_packet`,
///     pass the function path directly without wrapping it in a struct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TypeScript functions already satisfy an interface with one method.
/// ```
impl<F: Fn(&Page) -> bool> PageUsable for F {
    /// What:
    ///     `usable` forwards the page to the wrapped function `self`,
    ///     calling it through the `Fn` implementation.
    /// Why:
    ///     The generic blanket implementation lets `locate` call one trait method
    ///     whether the policy is a struct or a plain function path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// usable(page: Page): boolean { return self(page); }
    /// ```
    fn usable(
        &self,
        page: &Page,
    ) -> bool {
        // What:
        //     `self(page)` invokes the borrowed function value on the page.
        // Why:
        //     A function-path policy has no state; the page alone decides.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return self(page);
        // ```
        return self(page);
    }
}

/// What:
///     `impl<R: Read + Seek> Pages<R>` adds the seek probe methods to `Pages`.
///     `R` is a generic input type that supports reading and seeking.
/// Why:
///     Both Vorbis and Opus read their bytes through the same `Pages` wrapper,
///     so the search works for files,
///     memory buffers and growing sources alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on Pages<R extends ReadSeek>.
/// ```
impl<R: Read + Seek> Pages<R> {
    /// What:
    ///     `tail_granule` checks the last page and any other complete pages in the bounded tail,
    ///     returning the first recording's final `Boundary` when one is found.
    ///     `serial` is the stream to validate,
    ///     and `start..end` is the byte range to inspect.
    /// Why:
    ///     File details and duration probes need the final granule without reading the whole file.
    ///     A trailing artwork tag can be longer than the final-page window,
    ///     so only after a recognized bounded tag chain is the end moved back
    ///     and the tail checked again.
    ///     A probe over the physical end also handles a file whose last page is before trailing tags.
    ///
    /// # Errors
    /// Returns `Unsupported` for data after the final page or a stream from another reader,
    /// `InvalidData` for a damaged page,
    /// and propagates device errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tailGranule(serial: number, start: bigint, end: bigint): Boundary | undefined {
    ///   const physical = this.tailIn(serial, start, end);
    ///   if (physical instanceof Error) {
    ///     if (physical.kind !== 'Unsupported' && physical.kind !== 'InvalidData') throw physical;
    ///   } else if (physical !== undefined) return physical;
    ///   const audioEnd = trailingStart(this.input, start, end);
    ///   if (audioEnd === end) return physical;
    ///   return this.tailIn(serial, start, audioEnd);
    /// }
    /// ```
    pub(crate) fn tail_granule(
        &mut self,
        serial: u32,
        start: u64,
        end: u64,
    ) -> io::Result<Option<Boundary>> {
        // What:
        //     `self.tail_in(...)` runs the normal one-window probe and returns its `io::Result`.
        //     `physical` is stored as a value so the match can inspect the error kind
        //     and still return the same result later.
        // Why:
        //     The common untagged file needs exactly one tail read and no tag lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const physical = this.tailIn(serial, start, end);
        // ```
        let physical = self.tail_in(serial, start, end);
        // What:
        //     `match &physical` borrows the result so it can be returned later without moving.
        //     `Ok(Some(_))` is a successful probe that found a final page.
        //     `Err(error) if !matches!(error.kind(), Unsupported | InvalidData)` selects errors
        //     that are neither a format refusal nor a damaged-tail report,
        //     because those must reach the caller unchanged.
        //     `matches!` is a macro that tests a pattern and yields a boolean.
        // Why:
        //     A found final page or a device/cancellation error is final;
        //     only an unreadable tail or a format-shaped tail failure warrants the tag-chain retry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (physical instanceof Error) {
        //   if (physical.kind !== 'Unsupported' && physical.kind !== 'InvalidData') return physical;
        // } else if (physical !== undefined) return physical;
        // ```
        match &physical {
            // A verified final page is the answer.
            Ok(Some(_)) => return physical,
            // Any error except a format refusal or damaged bytes is returned unchanged.
            Err(error)
                if !matches!(
                    error.kind(),
                    io::ErrorKind::Unsupported | io::ErrorKind::InvalidData
                ) =>
            {
                return physical;
            }
            // `Ok(None)` and the two format-shaped errors continue to the tag lookup.
            _ => {}
        }
        // What:
        //     `crate::prefix::trailing_start` returns where recognized trailing tags begin,
        //     using the same bounded recognition as the prefix reader.
        // Why:
        //     An artwork tag can be larger than the final-page window,
        //     so the tail window must be moved to end before the tag before looking for the page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const audioEnd = trailingStart(this.input, start, end);
        // ```
        let audio_end = crate::prefix::trailing_start(&mut self.input, start, end)?;
        // What:
        //     `if audio_end == end` checks that the tag scan did not move the end back.
        // Why:
        //     With no recognized trailer the physical result is already the best answer;
        //     re-reading the same window would only repeat it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (audioEnd === end) return physical;
        // ```
        if audio_end == end {
            return physical;
        }
        // What:
        //     `self.tail_in(serial, start, audio_end)` re-runs the bounded tail probe
        //     against the new end before the tags.
        // Why:
        //     The new end must still land exactly after one validated final page;
        //     a trailer boundary that does not is rejected by `tail_in`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.tailIn(serial, start, audioEnd);
        // ```
        return self.tail_in(serial, start, audio_end);
    }

    /// What:
    ///     `tail_in` is the normal tail path:
    ///     read one bounded window ending at `end`
    ///     and walk complete pages until a final page is found.
    ///     `start` is the lowest byte the window may reach,
    ///     and `serial` filters the stream.
    /// Why:
    ///     The largest valid Ogg page fits in one `MAX_PAGE` window,
    ///     so a complete final page is always contained in the window that ends at the audio end.
    ///     Walking from the window start skips any earlier complete page that also falls inside.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tailIn(serial: number, start: bigint, end: bigint): Boundary | undefined {
    ///   const offset = Math.max(start, end - BigInt(MAX_PAGE));
    ///   if (end <= offset) return undefined;
    ///   seekStart(offset);
    ///   const window = readExact(Number(end - offset));
    ///   let rest = window;
    ///   while (true) {
    ///     const found = candidate(rest);
    ///     if (found === undefined) return undefined;
    ///     const [size, page] = found;
    ///     checkStream(page, serial);
    ///     rest = rest.subarray(size);
    ///     if (page.last) {
    ///       if (rest.length !== 0) throw unsupported("Data follows the final Ogg page");
    ///       return boundary(page, end);
    ///     }
    ///   }
    /// }
    /// ```
    fn tail_in(
        &mut self,
        serial: u32,
        start: u64,
        end: u64,
    ) -> io::Result<Option<Boundary>> {
        // What:
        //     `end.saturating_sub(MAX_PAGE as u64)` subtracts one maximum page size,
        //     clamping at zero instead of wrapping below it.
        //     `start.max(...)` chooses the later of the start limit and that window beginning.
        //     `MAX_PAGE as u64` casts the `usize` constant to a 64-bit offset.
        // Why:
        //     The window covers at most one maximum page before the end,
        //     and never starts before the caller's allowed range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const offset = max(start, end - BigInt(MAX_PAGE));
        // ```
        let offset = start.max(end.saturating_sub(MAX_PAGE as u64));
        // What:
        //     `if end <= offset` detects an empty or reversed range.
        // Why:
        //     A file with no audio bytes after the caller's start has no tail to inspect.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (end <= offset) return undefined;
        // ```
        if end <= offset {
            return Ok(None);
        }
        // What:
        //     `self.input.seek(SeekFrom::Start(offset))?` moves the source to the window start.
        // Why:
        //     The tail probe reads a fixed range ending at the physical or tag-stripped end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // seekStart(offset);
        // ```
        self.input.seek(SeekFrom::Start(offset))?;
        // What:
        //     `vec![0; (end - offset) as usize]` allocates a zero-filled growable byte vector
        //     of exactly the window length; `as usize` narrows the length for indexing because
        //     the window is at most one page and fits the platform's index width.
        // Why:
        //     `read_exact` needs a writable buffer; a `Vec<u8>` is allocated at the window size
        //     so the read is one bounded call rather than a per-byte loop.
        //     `Vec<u8>` is chosen over a fixed array because the length depends on the file size at run time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const window = new Uint8Array(Number(end - offset));
        // ```
        let mut window = vec![0; (end - offset) as usize];
        // What:
        //     `self.read_exact(&mut window)?` fills the whole buffer through the `Read` wrapper
        //     and increments `bytes_read`; a short read or EOF returns an error.
        // Why:
        //     A partial page at the tail is a truncated file and must be reported, not parsed as zeros.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // readExactly(input, window);
        // ```
        self.read_exact(&mut window)?;
        // What:
        //     `window.as_slice()` borrows the vector's bytes as `&[u8]`, and `let mut rest` keeps
        //     a writable slice view for walking pages forward.
        // Why:
        //     Page parsing works on borrowed bytes, so slicing avoids copying the window per page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let rest: Uint8Array = window;
        // ```
        let mut rest = window.as_slice();
        // What:
        //     `while let Some((size, page)) = candidate(rest)` repeats for each complete page
        //     found inside the remaining window until no more valid pages remain.
        // Why:
        //     The window may hold earlier pages before the final page;
        //     each found page is checked and the window advances by its exact byte size.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) {
        //   const found = candidate(rest);
        //   if (found === undefined) return undefined;
        //   const [size, page] = found;
        // ```
        while let Some((size, page)) = candidate(rest) {
            // What:
            //     `check_stream(&page, serial)?` verifies the page belongs to this stream
            //     or returns `Unsupported` immediately; `&page` borrows the page read-only.
            // Why:
            //     A final page from another logical stream is not this recording's end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // checkStream(page, serial);
            // ```
            check_stream(&page, serial)?;
            // What:
            //     `rest = &rest[size..]` moves the slice past the page just parsed.
            //     `size` is the byte count consumed by that page, measured from the window start.
            // Why:
            //     The bytes after the page must be empty exactly when the page has the end flag.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // rest = rest.subarray(size);
            // ```
            rest = &rest[size..];
            // What:
            //     `if page.last` checks the end-of-stream flag on the page.
            // Why:
            //     Only a page with the end flag can supply the first recording's final granule;
            //     earlier pages in the window continue the search.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (page.last) {
            // ```
            if page.last {
                // What:
                //     `!rest.is_empty()` is true when bytes remain after the final page.
                // Why:
                //     Junk or a second recording after the end flag means the file does not end here;
                //     the caller needs `Unsupported` so a chain check or a different reader can handle it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (rest.length !== 0) throw unsupported("Data follows the final Ogg page");
                // ```
                if !rest.is_empty() {
                    return Err(io::Error::new(
                        io::ErrorKind::Unsupported,
                        "Data follows the final Ogg page",
                    ));
                }
                // What:
                //     `page.boundary(end)` builds the boundary from this final page,
                //     and `.map(Some)` converts `Result<Boundary, E>` into `Result<Option<Boundary>, E>`
                //     by wrapping the success value in `Some`.
                // Why:
                //     The boundary byte is the end of the inspected audio range,
                //     which is the physical end or the start of stripped trailing tags.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return boundary(page, end);
                // ```
                return page.boundary(end).map(Some);
            }
        }
        // What:
        //     `Ok(None)` returns success with no final page found.
        // Why:
        //     A partial source or a window holding no end flag may still become complete later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return Ok(None);
    }

    /// What:
    ///     `locate` finds a verified restart page before the goal,
    ///     or returns `None` when no such page exists and the caller should start from the first audio page.
    ///     It returns `(after_page_byte, page)`,
    ///     where `after_page_byte` is just past the anchor page
    ///     and `page` is that verified page whose granule is at or before the target.
    ///     `search` carries the byte and sample bounds,
    ///     and `usable` decides codec restartability.
    /// Why:
    ///     RFC 7845 section 4.6 recommends a weighted bisection over page granules,
    ///     which reaches a target in one or two probes on files with regular pages
    ///     while still working by halving on irregular or partial streams.
    ///     A single probe window is `WINDOW` bytes;
    ///     only a checksummed page with a valid stream serial
    ///     and an acceptable granule can move the lower bound.
    ///
    /// # Errors
    /// Propagates seek and read errors,
    /// and returns `Unsupported` when a candidate page belongs to another logical stream.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// locate(search: Search, usable: PageUsable): [bigint, Page] | undefined {
    ///   let [lower, upper] = [search.start, search.end];
    ///   let anchor: [bigint, Page] | undefined;
    ///   let estimate = search.duration !== undefined && search.duration > search.relative ? search.duration : undefined;
    ///   const WINDOW = 2n * BigInt(MAX_PAGE);
    ///   while (upper - lower > WINDOW) {
    ///     const span = upper - lower;
    ///     let offset: bigint, width: bigint;
    ///     if (estimate !== undefined) {
    ///       const guess = (span * search.relative) / estimate;
    ///       estimate = undefined;
    ///       width = search.pageBytes * 2n;
    ///       offset = max(0n, guess - width);
    ///     } else { offset = span / 2n; width = WINDOW; }
    ///     if (offset === 0n) break;
    ///     const middle = lower + offset;
    ///     const buffer = readExact(middle, min(upper - middle, width));
    ///     const found = candidate(buffer);
    ///     if (found === undefined) { upper = middle; continue; }
    ///     const [size, page] = found;
    ///     checkStream(page, search.serial);
    ///     if (page.last || page.granule < 0n || page.granule > search.goal || !usable.usable(page)) {
    ///       upper = middle;
    ///     } else {
    ///       lower = middle + BigInt(size);
    ///       anchor = [lower, page];
    ///       if (search.goal - page.granule <= search.pageFrames) break;
    ///     }
    ///   }
    ///   return anchor;
    /// }
    /// ```
    pub(crate) fn locate(
        &mut self,
        search: Search,
        usable: impl PageUsable,
    ) -> io::Result<Option<(u64, Page)>> {
        // What:
        //     `lower` and `upper` are the current byte bounds of the search range;
        //     `mut` lets each probe move one bound.
        //     `goal` and `relative` are copies of the sample targets used inside the loop.
        //     `anchor` is `Option<(u64, Page)>`, initially `None` until a page passes every check.
        // Why:
        //     Bisection narrows the byte range until it fits one probe window,
        //     and the last accepted page is the restart point the caller uses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let lower = search.start;
        // let upper = search.end;
        // const goal = search.goal;
        // const relative = search.relative;
        // let anchor: [bigint, Page] | undefined;
        // ```
        let mut lower = search.start;
        let mut upper = search.end;
        let goal = search.goal;
        let relative = search.relative;
        let mut anchor = None;
        /// What:
        ///     `const WINDOW: u64 = 2 * MAX_PAGE as u64;` is the minimum byte range
        ///     that can hold one split page plus one full page.
        ///     `const` is a compile-time constant with an explicit `u64` annotation.
        /// Why:
        ///     Once the range fits two maximum pages,
        ///     walking from the start is cheaper
        ///     and exact compared with another guessed probe.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const WINDOW = 2n * BigInt(MAX_PAGE);
        /// ```
        const WINDOW: u64 = 2 * MAX_PAGE as u64;
        // What:
        //     `estimate` is `Option<u64>` used once for the weighted first probe.
        //     `match search.duration` keeps the duration only when it is present and larger than
        //     `relative`, because dividing by zero or by a smaller-than-relative value would be wrong.
        // Why:
        //     The weighted guess assumes the target is strictly inside the duration;
        //     otherwise the search falls back to halving the range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let estimate = search.duration !== undefined && search.duration > relative ? search.duration : undefined;
        // ```
        let mut estimate = match search.duration {
            // A known duration greater than the relative target authorizes the weighted first probe.
            Some(frames) if frames > relative => Some(frames),
            // A missing or too-small duration leaves only binary halving.
            _ => None,
        };
        // What:
        //     `Vec::new()` creates an empty growable byte buffer reused for every probe window.
        // Why:
        //     Reusing one buffer avoids reallocating a page-sized vector on each bisection round;
        //     its length is adjusted with `resize` below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let buffer = new Uint8Array(0);
        // ```
        let mut buffer = Vec::new();
        // What:
        //     `while upper.saturating_sub(lower) > WINDOW` loops while the byte range is wider
        //     than two maximum pages, clamping at zero if the bounds crossed.
        // Why:
        //     A range this wide cannot be settled by a single read window,
        //     so each probe must narrow either the lower or upper bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (upper - lower > WINDOW) {
        // ```
        while upper.saturating_sub(lower) > WINDOW {
            // What:
            //     `span` is the current byte width of the search range.
            // Why:
            //     Both the weighted guess and the halving offset are fractions of this width.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const span = upper - lower;
            // ```
            let span = upper - lower;
            // What:
            //     The block computes `offset` from `lower` and `width` of the next read window.
            //     `estimate.take()` returns `Some(duration)` the first time and leaves `None` afterward,
            //     so only the first round is weighted and later rounds halve.
            //     `u128` is an unsigned 128-bit integer,
            //     sibling of `u64`, `u32` and `i64`; it holds the intermediate `span * relative` product
            //     before dividing by the duration, avoiding overflow for large files while `u64` would truncate.
            //     `as u64` narrows the quotient back because the result is a byte offset inside `span`.
            // Why:
            //     The weighted guess lands near the target on regular pages;
            //     halving afterward guarantees progress even when granules are irregular.
            //     Starting the window `width` bytes before the guess lets the probe end before
            //     the target, so a valid page found in it is at or before the goal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let offset: bigint, width: bigint;
            // if (estimate !== undefined) {
            //   const duration = estimate; estimate = undefined;
            //   const guess = Number((BigInt(span) * BigInt(relative)) / BigInt(duration));
            //   width = search.pageBytes * 2n;
            //   offset = max(0n, guess - width);
            // } else {
            //   offset = span / 2n;
            //   width = WINDOW;
            // }
            // ```
            let (offset, width) = if let Some(duration) = estimate.take() {
                // What:
                //     `u128::from(span) * u128::from(relative) / u128::from(duration)` is the
                //     proportional byte guess in 128-bit arithmetic, then `as u64` narrows the quotient.
                // Why:
                //     The quotient fits `u64` because `relative` is strictly less than `duration`,
                //     and the wider type prevents the product from overflowing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const guess = Number((BigInt(span) * BigInt(relative)) / BigInt(duration));
                // ```
                let guess =
                    ((u128::from(span) * u128::from(relative)) / u128::from(duration)) as u64;
                // What:
                //     `search.page_bytes * 2` is two observed page widths,
                //     the width of the probe window before the guessed position.
                // Why:
                //     A page that starts before the guess and ends near it fits in roughly one page width,
                //     and starting one page earlier lets the probe find an anchor before the target.
                //     Irregular pages still use their actual granules to decide the next bounds.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // width = search.pageBytes * 2n;
                // ```
                let width = search.page_bytes * 2;
                // What:
                //     `(guess.saturating_sub(width), width)` returns a tuple of the starting offset,
                //     clamped at zero, and the chosen width.
                // Why:
                //     A guess near the file start must not underflow the byte offset.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return [max(0n, guess - width), width];
                // ```
                (guess.saturating_sub(width), width)
            } else {
                // What:
                //     `(span / 2, WINDOW)` returns a tuple that probes the midpoint with a two-page window.
                // Why:
                //     Halving halves the range on every failed probe and needs no duration estimate.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return [span / 2n, WINDOW];
                // ```
                (span / 2, WINDOW)
            };
            // What:
            //     `if offset == 0` detects a probe that would start at the current lower bound.
            // Why:
            //     A zero offset would re-read the same starting bytes forever,
            //     so the loop stops and returns any anchor already found.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (offset === 0n) break;
            // ```
            if offset == 0 {
                break;
            }
            // What:
            //     `middle = lower + offset` is the absolute byte position where this probe reads.
            // Why:
            //     Reading a window around this middle narrows the range without seeking the whole file.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const middle = lower + offset;
            // ```
            let middle = lower + offset;
            // What:
            //     `self.input.seek(SeekFrom::Start(middle))?` moves the source to the probe start.
            // Why:
            //     The probe reads a byte range near the estimated target rather than from the beginning.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // seekStart(middle);
            // ```
            self.input.seek(SeekFrom::Start(middle))?;
            // What:
            //     `buffer.resize((upper - middle).min(width) as usize, 0)` sets the reusable buffer's
            //     length to the smaller of the remaining range and `width`, filling new bytes with zero.
            //     `as usize` narrows the length for the allocation; it is at most one window.
            // Why:
            //     The buffer must never read past `upper` or the chosen window width,
            //     and reusing its allocation avoids repeated page-sized allocations.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // buffer = new Uint8Array(Number(min(upper - middle, width)));
            // ```
            buffer.resize((upper - middle).min(width) as usize, 0);
            // What:
            //     `self.read_exact(&mut buffer)?` fills the whole buffer or returns a read error.
            // Why:
            //     A short read inside the file means a damaged or truncated source,
            //     which must propagate as an error rather than look like a missing page.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // readExactly(this.input, buffer);
            // ```
            self.read_exact(&mut buffer)?;
            // What:
            //     `candidate(&buffer)` searches the window for a verified page;
            //     `let Some((size, page)) = ... else { ... }` narrows the window to `middle`
            //     when no valid page begins inside it.
            // Why:
            //     Without a verified page the target region cannot be before this window's end,
            //     so the upper bound moves down to the probe start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const found = candidate(buffer);
            // if (found === undefined) { upper = middle; continue; }
            // const [size, page] = found;
            // ```
            let Some((size, page)) = candidate(&buffer) else {
                upper = middle;
                continue;
            };
            // What:
            //     `check_stream(&page, search.serial)?` rejects a page from another stream
            //     as `Unsupported`, and `?` returns that error.
            // Why:
            //     A valid page of another logical stream is not a restart point for this one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // checkStream(page, search.serial);
            // ```
            check_stream(&page, search.serial)?;
            // What:
            //     The condition accepts the page as a possible anchor only when it is not the final page,
            //     its granule is non-negative and not beyond the goal, and the codec policy approves it.
            //     `page.granule as u64` reinterprets the signed granule after the `< 0` check;
            //     the sibling conversion `try_from` would return a result, but the sign guard already proved it safe.
            // Why:
            //     A final page ends the stream rather than starting a restart region,
            //     a granule past the goal is too late, and a page the codec cannot restart from is unusable.
            //     When any check fails, this page and everything after it cannot be the anchor,
            //     so the upper bound moves to the probe start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (page.last || page.granule < 0n || page.granule > goal || !usable.usable(page)) {
            //   upper = middle;
            // } else {
            // ```
            if page.last || page.granule < 0 || page.granule as u64 > goal || !usable.usable(&page)
            {
                upper = middle;
            } else {
                // What:
                //     `gap` is the number of sample frames between this page's granule and the goal.
                // Why:
                //     A gap within one observed page is close enough that walking forward from here
                //     avoids a second distant probe.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const gap = goal - BigInt(page.granule);
                // ```
                let gap = goal - page.granule as u64;
                // What:
                //     `lower = middle + size as u64` moves the lower bound to the byte after this page;
                //     `size` is a `usize` byte count narrowed from the window, so `as u64` widens it.
                // Why:
                //     Bytes before this page cannot hold a later anchor,
                //     and the next page starts immediately after these `size` bytes.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // lower = middle + BigInt(size);
                // ```
                lower = middle + size as u64;
                // What:
                //     `anchor = Some((lower, page))` stores the byte after the page and the page itself
                //     as the best restart point found so far.
                // Why:
                //     The caller resumes at `lower` with the page's granule as its previous clock,
                //     so the page itself must travel with its byte offset.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // anchor = [lower, page];
                // ```
                anchor = Some((lower, page));
                // What:
                //     `if gap <= search.page_frames` stops the search when the goal is within one page.
                // Why:
                //     Walking the final page at the observed cadence is exact for regular files
                //     and irregular pages still use their actual granule times when walked.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (gap <= search.pageFrames) break;
                // ```
                if gap <= search.page_frames {
                    break;
                }
            }
        }
        // What:
        //     `Ok(anchor)` wraps the optional last accepted page as the success value.
        // Why:
        //     The caller uses `Some` to resume from an anchor page or `None` to restart from the first audio page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return anchor;
        // ```
        return Ok(anchor);
    }
}
