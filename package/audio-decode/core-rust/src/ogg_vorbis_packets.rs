// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Packet assembly and Vorbis header layout from Vorbis I appendix A.2.
//!     An Ogg page carries a list of segment lengths,
//!     called laces here:
//!     a lace of 255 means the packet continues in the next segment,
//!     and any shorter lace,
//!     including zero,
//!     ends the current packet.
//!     The identification packet occupies its own page.
//!     Comment and setup packets may share a page or span pages,
//!     but audio starts on a fresh page.
//! Why:
//!     Playback must recover complete compressed Vorbis packets from Ogg pages,
//!     and the setup packet is needed before packet timing can be read.
//!     The shared page reader already checked checksums and sequence numbers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function assemble(page: Page, partial: Uint8Array): Uint8Array[];
//! export function headers(pages: Pages, identification: Page): Decoder;
//! ```

/// What:
///     `crate::ogg::page` is the shared Ogg page reader in `src/ogg_page.rs`.
///     `PACKET_LIMIT` is the largest packet byte count the player accepts,
///     `Page` is one verified page with its laces and body bytes,
///     `Pages` owns the input and checks serial and sequence continuity,
///     and `invalid` builds an `InvalidData` error from a fixed message.
/// Why:
///     This file needs the verified page fields and the same packet bound as the
///     shared owner so a corrupt lace list cannot allocate past that limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PACKET_LIMIT, Page, Pages, invalid } from './ogg_page.ts';
/// ```
use crate::ogg::page::{
    PACKET_LIMIT,
    Page,
    Pages,
    invalid,
};
/// What:
///     `crate::vorbis` is the Vorbis packet decoder in `src/vorbis.rs`.
///     `Decoder` reads the identification,
///     comment and setup header bytes
///     and keeps the setup tables needed to decode audio packets later.
/// Why:
///     Header assembly ends by building the decoder that owns those setup tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Decoder } from './vorbis.ts';
/// ```
use crate::vorbis::Decoder;
/// What:
///     `std::io` is Rust's standard input and output module,
///     used here as `io::Result` and `io::Error`.
///     `Read` is the standard trait for a byte source that can supply bytes.
/// Why:
///     Malformed Ogg data and a device read failure share the `io::Result` error type,
///     and the header loop reads pages through a generic `Read` source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a thrown Error with a `kind`
/// // and a `read(buffer: Uint8Array): number` method on the source.
/// ```
use std::io::{
    self,
    Read,
};

/// What:
///     Append one packet fragment after checking the cumulative size.
///     `partial` is the growable byte buffer holding the unfinished packet,
///     `fragment` is the borrowed slice of page body bytes being added,
///     and the return value is `()` on success.
/// Why:
///     Neither the number of continuation pages nor a comment length can be trusted as an allocation size.
///     The check happens before copying bytes so an oversized packet is refused without growing memory past the limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function append(partial: Uint8Array, fragment: Uint8Array): void {
///   checkSize(partial.length + fragment.length);
///   partial.append(fragment);
/// }
/// ```
fn append(
    partial: &mut Vec<u8>,
    fragment: &[u8],
) -> io::Result<()> {
    // What:
    //     `partial.len() + fragment.len()` adds the two byte counts as `usize`,
    //     the machine's unsigned memory-sized integer (siblings `u32`, `u64`, `isize`).
    //     `&mut Vec<u8>` lets this function grow the caller's buffer in place.
    // Why:
    //     Both slice lengths are bounded by page reads, so the sum shows whether
    //     the combined packet would cross the player's fixed `PACKET_LIMIT`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (partial.length + fragment.length > PACKET_LIMIT) {
    //   throw invalid("packet exceeds the player's Ogg packet limit");
    // }
    // ```
    // Partial cannot exceed PACKET_LIMIT and a page is at most 65,307 bytes.
    if partial.len() + fragment.len() > PACKET_LIMIT {
        // Return the fixed `InvalidData` error built by the shared page module.
        return Err(invalid("packet exceeds the player's Ogg packet limit"));
    }
    // What:
    //     `extend_from_slice(fragment)` copies the borrowed fragment bytes onto
    //     the end of the owned vector, growing it as needed.
    // Why:
    //     The finished packet must own bytes copied out of the page that will be
    //     dropped once this page is processed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // partial.push(...fragment);
    // ```
    partial.extend_from_slice(fragment);
    // `Ok(())` is the success variant carrying Rust's unit value, meaning no error.
    return Ok(());
}

/// What:
///     Split a verified Ogg page into packets in decode order.
///     `page` borrows the page's laces and body without changing it,
///     `partial` carries bytes of a packet that began on an earlier page,
///     and the vector returns the packets that this page completed.
///     A lace of 255 continues a packet;
///     a shorter lace terminates it,
///     including a zero after a whole number of 255-byte segments.
/// Why:
///     Vorbis audio and header packets can span pages,
///     and the caller must see every packet exactly once in stream order.
///     Bytes left after the last terminating lace stay in `partial`
///     for the next page.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function assemble(page: Page, partial: Uint8Array): Uint8Array[] {
///   return splitSegments(page, partial);
/// }
/// ```
pub(crate) fn assemble(
    page: &Page,
    partial: &mut Vec<u8>,
) -> io::Result<Vec<Vec<u8>>> {
    // What:
    //     `!page.laces.is_empty()` is true when the page carries segment lengths,
    //     and `page.continued == partial.is_empty()` compares the page's continuation
    //     flag with whether no prefix bytes are waiting.
    //     When they agree, the page claims a continuation that exists or lacks.
    // Why:
    //     A continuation byte stream is only meaningful when the earlier page
    //     actually left the prefix of that packet behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (page.laces.length > 0 && page.continued === (partial.length === 0)) {
    //   throw invalid("Ogg packet continuation has no matching prefix");
    // }
    // ```
    if !page.laces.is_empty() && page.continued == partial.is_empty() {
        return Err(invalid("Ogg packet continuation has no matching prefix"));
    }
    // What:
    //     `Vec::with_capacity(page.laces.len())` allocates an owned list reserved
    //     for at most one completed packet per lace.
    //     `Vec<T>` is Rust's growable heap list (siblings `&[T]` and `[T; N]`),
    //     and the page reader caps laces at 255.
    // Why:
    //     At most one packet can end at each segment terminator,
    //     so reserving the lace count avoids reallocating the result list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packets: Uint8Array[] = [];
    // ```
    let mut packets = Vec::with_capacity(page.laces.len());
    // What:
    //     `start` and `end` are byte offsets into `page.body`.
    //     `start` is where the current segment run began and `end` is where the
    //     current lace ends; both use `usize` because slice indexing needs it.
    // Why:
    //     The body is one contiguous byte list, and each packet is a slice between
    //     the previous terminator and this one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let start = 0;
    // let end = 0;
    // ```
    let mut start = 0;
    let mut end = 0;
    // The page reader verified that the segment lengths sum to exactly body.len().
    // What:
    //     `for &size in &page.laces` iterates over the segment lengths read-only.
    //     `&size` copies the one-byte length out of the borrowed lace list.
    // Why:
    //     Each lace advances the body cursor and decides whether it ends a packet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const size of page.laces) {
    //   // ...
    // }
    // ```
    for &size in &page.laces {
        // Add this segment's bytes to the current packet end offset.
        end += usize::from(size);
        // What:
        //     `size != u8::MAX` tests for a terminating lace.
        //     `u8::MAX` is the all-ones byte 255, the continuation marker.
        // Why:
        //     Only a shorter lace finishes a packet at `end`; a 255-byte segment
        //     continues into the next lace.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (size !== 255) {
        //   // ...
        // }
        // ```
        if size != u8::MAX {
            // What:
            //     `&page.body[start..end]` is a borrowed slice of the bytes in this
            //     segment run; `start..end` is Rust's half-open range index syntax.
            // Why:
            //     The packet bytes are already in the verified page body,
            //     so only the finished packet needs its own copy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const fragment = page.body.subarray(start, end);
            // ```
            let fragment = &page.body[start..end];
            // What:
            //     `partial.is_empty()` checks whether no earlier continuation bytes exist.
            // Why:
            //     A packet wholly on this page can be copied directly from the body
            //     without touching the carry buffer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (partial.length === 0) {
            //   packets.push(fragment.slice());
            // } else {
            //   append(partial, fragment);
            //   packets.push(take(partial));
            // }
            // ```
            if partial.is_empty() {
                // `to_vec()` allocates a new owned byte vector copied from the
                // borrowed fragment; the page body may be dropped later.
                packets.push(fragment.to_vec());
            } else {
                // Append this terminating segment to the carried packet bytes.
                append(partial, fragment)?;
                // What:
                //     `std::mem::take(partial)` replaces the vector with an empty one
                //     and returns the old owned bytes, moving them into the result.
                // Why:
                //     The completed packet leaves the carry buffer so the next packet
                //     starts clean without copying its bytes again.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // packets.push(partial);
                // partial = new Uint8Array();
                // ```
                packets.push(std::mem::take(partial));
            }
            // The next segment starts where this completed packet ended.
            start = end;
        }
    }
    // What:
    //     `&page.body[start..]` borrows from `start` to the end of the body;
    //     the open-ended range keeps any trailing continuation bytes.
    // Why:
    //     A page can end inside a packet whose final 255-byte segments still
    //     need to be carried into the next page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // append(partial, page.body.subarray(start));
    // ```
    append(partial, &page.body[start..])?;
    // What:
    //     `page.last && !partial.is_empty()` combines the end-of-stream flag with
    //     whether an unfinished packet still waits in the carry buffer.
    // Why:
    //     The final page must end every packet; a leftover prefix means the stream
    //     was cut inside a packet.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (page.last && partial.length > 0) {
    //   throw invalid("final Ogg page ends inside a packet");
    // }
    // ```
    if page.last && !partial.is_empty() {
        return Err(invalid("final Ogg page ends inside a packet"));
    }
    // `Ok(packets)` is the success variant carrying the owned list of completed
    // packets as this function's tail expression, which Rust returns automatically.
    return Ok(packets);
}

/// What:
///     Consume all three ordered Vorbis headers before the first audio page.
///     `pages` borrows the Ogg page reader and its input,
///     `identification` is the already-verified first page,
///     and the return value is the configured Vorbis decoder.
///     Vorbis I section 4.2.2 requires identification,
///     comment and setup headers in that order before any audio packet.
/// Why:
///     The setup packet contains the mode table needed for packet timing,
///     and audio is only allowed to start on a fresh Ogg page after setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function headers(pages: Pages, identification: Page): Decoder {
///   return new Decoder(id, comment, setup);
/// }
/// ```
pub(super) fn headers<R: Read>(
    pages: &mut Pages<R>,
    identification: &Page,
) -> io::Result<Decoder> {
    // What:
    //     The comparison checks that the identification page is not the last page,
    //     has granule position zero, and carries exactly one 30-byte segment.
    //     `identification.laces != [30]` compares the lace list to a one-element array.
    // Why:
    //     Vorbis I section 4.2.2 fixes the identification header at 30 bytes,
    //     and the identification packet must occupy a page of its own with no
    //     samples before it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (identification.last || identification.granule !== 0n
    //     || identification.laces.length !== 1 || identification.laces[0] !== 30) {
    //   throw invalid("Expected a single Vorbis identification packet");
    // }
    // ```
    // Vorbis I section 4.2.2 fixes the identification header at 30 bytes.
    if identification.last || identification.granule != 0 || identification.laces != [30] {
        return Err(invalid("Expected a single Vorbis identification packet"));
    }
    // What:
    //     `partial` is an owned growable byte buffer (`Vec<u8>`, siblings `&[u8]`
    //     and `[u8; N]`) that holds bytes of a header packet continued across pages.
    // Why:
    //     The comment and setup packets may span pages, so their unfinished bytes
    //     must survive each page read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let partial = new Uint8Array();
    // ```
    let mut partial = Vec::new();
    // What:
    //     `comment: Option<Vec<u8>>` is an optional owned comment packet.
    //     `Option<T>` is Rust's `T | undefined` (siblings `Result<T, E>` which carries
    //     an error); `Some` holds bytes and `None` means not seen yet.
    // Why:
    //     The loop may see the comment and setup on the same page or on different
    //     pages, so it records the comment until the setup packet arrives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let comment: Uint8Array | undefined = undefined;
    // ```
    let mut comment: Option<Vec<u8>> = None;
    // Read pages until the setup packet completes.
    loop {
        // `?` propagates a page read or checksum error to the caller unchanged.
        let page = pages.next()?;
        // What:
        //     `page.last || page.laces.is_empty()` is true when the stream ended
        //     or a header page carries no segments at all.
        // Why:
        //     Either case means the setup header can never arrive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (page.last || page.laces.length === 0) {
        //   throw invalid("Incomplete Ogg Vorbis headers");
        // }
        // ```
        if page.last || page.laces.is_empty() {
            return Err(invalid("Incomplete Ogg Vorbis headers"));
        }
        // What:
        //     `assemble(&page, &mut partial)?` splits this page into completed
        //     header packets, and `.into_iter()` makes an iterator over that vector.
        //     `&mut partial` lends the carry buffer for appending and taking.
        // Why:
        //     The iterator yields at most the comment and setup packets this page finishes,
        //     and `.len()` below reports how many packets were completed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const complete = assemble(page, partial);
        // ```
        let mut complete = assemble(&page, &mut partial)?.into_iter();
        // A page that completes no packet may use the Ogg sentinel -1.
        // What:
        //     `page.granule != 0` tests for a nonzero sample position, and
        //     `complete.len() == 0 && page.granule == -1` allows the one Ogg case
        //     where no packet finishes on this page.
        // Why:
        //     Headers hold no audio samples, so their pages must report position zero
        //     unless the page only continues a packet and the sender wrote -1.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (page.granule !== 0n && !(complete.length === 0 && page.granule === -1n)) {
        //   throw invalid("Ogg Vorbis headers have a nonzero sample position");
        // }
        // ```
        if page.granule != 0 && !(complete.len() == 0 && page.granule == -1) {
            return Err(invalid("Ogg Vorbis headers have a nonzero sample position"));
        }
        // What:
        //     `comment.is_none()` checks whether the comment packet is still missing.
        // Why:
        //     Only the first completed packet after identification is the comment;
        //     later header pages start with the setup packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (comment === undefined) comment = complete.next();
        // ```
        if comment.is_none() {
            // `complete.next()` yields the next completed packet, or `None` if none.
            comment = complete.next();
        }
        // What:
        //     `if let Some(setup) = complete.next()` extracts the next completed
        //     packet when present; `Some` is the present `Option` variant.
        // Why:
        //     When this page finishes setup, both earlier headers are ready and the
        //     decoder can be built.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const setup = complete.next();
        // if (setup !== undefined) {
        //   // ...
        // }
        // ```
        if let Some(setup) = complete.next() {
            // What:
            //     This condition is true when this page held a packet after setup or
            //     when an unfinished packet still sits in `partial`.
            //     `!partial.is_empty()` checks the borrowed carry buffer.
            // Why:
            //     Vorbis I appendix A.2 requires the first audio packet to begin on a
            //     fresh page, so no extra packet or partial packet may remain here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (complete.length !== 0 || partial.length !== 0) {
            //   throw invalid("Vorbis audio must start on a new Ogg page");
            // }
            // ```
            if complete.len() != 0 || !partial.is_empty() {
                return Err(invalid("Vorbis audio must start on a new Ogg page"));
            }
            // What:
            //     `comment.as_deref()` borrows the optional vector as `Option<&[u8]>`,
            //     `.expect(...)` extracts the bytes or panics with the given message,
            //     and `&identification.body` and `&setup` borrow the other two packets.
            // Why:
            //     The loop only reaches here after it saw the comment packet, so the
            //     value exists; borrowing avoids copying the header bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const tags = comment!;
            // return new Decoder(identification.body, tags, setup);
            // ```
            let tags = comment.as_deref().expect("setup follows a comment packet");
            // `Decoder::new` parses and validates all three headers; `?` returns its
            // error or yields the configured decoder as this function's tail value.
            return Decoder::new(&identification.body, tags, &setup);
        }
    }
}
