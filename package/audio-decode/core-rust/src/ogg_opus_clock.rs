// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Ogg Opus sample positions and end trimming under RFC 7845 section 4.
//!     A granule position is the Ogg page's sample stamp for the last packet completed on that page;
//!     Opus counts it in 48 kHz decoded frames,
//!     including the encoder delay that the stream header calls pre-skip.
//!     The audible clock counts only frames that remain after pre-skip and end padding.
//! Why:
//!     Both players need packet timestamps and exact trims,
//!     and the Ogg page reader already checked checksums,
//!     sequence numbers and lacing.
//!     The code adapts FFmpeg n9.1 libavformat/oggparseopus.c,
//!     copyright (c) 2012 Nicolas George,
//!     LGPL-2.1-or-later.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Clock {
//!   stamp(page: Page, packets: Packet[], playThroughDrift: boolean): void;
//! }
//! ```

/// What:
///     `super` names the parent `ogg` module in `src/ogg.rs`.
///     It supplies `Packet`,
///     the packet record with decoded frame count and trims,
///     `Page`,
///     one verified Ogg page with its laces and granule position,
///     and `invalid`,
///     which builds an `InvalidData` error from a fixed message.
/// Why:
///     The clock assigns timestamps directly to parsed packets from the parent reader,
///     and shared page fields avoid copying an Ogg page before stamping it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Packet } from './ogg.ts';
/// import { Page, invalid } from './ogg_page.ts';
/// ```
use super::{
    Packet,
    Page,
    invalid,
};
/// What:
///     `VecDeque` is Rust's double-ended queue,
///     a growable list whose front packets can be popped in playback order.
///     Its siblings `Vec` keep a contiguous array and can remove only from the end,
///     while `VecDeque` lets the reader hold page packets and pop from the front.
///     `io` is Rust's standard input and output module,
///     used for `io::Result` and `io::Error`.
/// Why:
///     A page completes a handful of packets that the reader returns one at a time,
///     and every clock error travels through the same `io::Error` type as a read failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Array.shift()` on a list behaves like VecDeque.pop_front().
/// ```
use std::{
    collections::VecDeque,
    io,
};

/// What:
///     `Clock` carries the Ogg Opus sample clock from page to page.
///     Decoded positions include pre-skip;
///     the `audible` position counts only frames the listener keeps,
///     and `skip` is how much of pre-skip still has to be removed from later packets.
/// Why:
///     RFC 7845 section 4 defines one page position and one stream-wide pre-skip,
///     so every packet trim and reported timestamp comes from one shared state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Clock {
///   #previousGranule: bigint | undefined;
///   #audible: bigint;
///   #skip: number;
/// }
/// ```
pub(super) struct Clock {
    /// What:
    ///     `previous_granule: Option<u64>` is the granule position of the last page that carried packets,
    ///     or absent before the first audio page.
    ///     `Option<T>` is Rust's `T | undefined`,
    ///     with variants `Some` and `None`;
    ///     its sibling `Result<T, E>` carries a value or an error instead.
    ///     `u64` is an unsigned 64-bit integer;
    ///     its siblings are `u32`,
    ///     `usize` and `i64`.
    /// Why:
    ///     RFC 7845 section 4 treats a page's position as the end of its last packet,
    ///     so the next page starts where the previous page ended.
    ///     `u64` holds frame positions of long recordings without the 32-bit wrap
    ///     and matches the non-negative granule value after conversion;
    ///     `u32` would overflow and `usize` changes size on a 32-bit machine.
    pub(super) previous_granule: Option<u64>,
    /// What:
    ///     `audible: u64` is the next output frame number the listener would hear,
    ///     counted from the start of the audible track after cropping and pre-skip.
    /// Why:
    ///     Each packet's timestamp is this value before the packet's kept frames are added,
    ///     and it is the anchor for later seeks and duration.
    ///     `u64` holds the running frame count on long streams;
    ///     `u32` overflows after about a day at 48 kHz.
    pub(super) audible: u64,
    /// What:
    ///     `skip: u32` is how many decoded frames at the front of upcoming packets
    ///     still belong to the stream's pre-skip and must not be heard.
    /// Why:
    ///     Pre-skip is declared once in the identification header,
    ///     and a packet may end before the whole delay has been consumed,
    ///     so the remainder is carried to the next packet.
    ///     `u32` matches the identification header's pre-skip field and per-packet frame count;
    ///     its siblings `u64`,
    ///     `i64` and `usize` are wider,
    ///     signed or platform-sized.
    pub(super) skip: u32,
}

/// What:
///     The `impl Clock` block holds the page-stamping operation.
/// Why:
///     The Ogg reader calls it once per page before releasing that page's packets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on the Clock type.
/// ```
impl Clock {
    /// What:
    ///     Assign all timestamps on one page,
    ///     including any final discard.
    ///     `page` supplies the reported granule position and end flag,
    ///     `packets` is the page's queue in stream order,
    ///     and `play_through_drift` says playback may keep decoded frames
    ///     when a reported position disagrees with the packets.
    /// Why:
    ///     RFC 7845 sections 4.4 and 4.5 distinguish cropping from end padding.
    ///     On a one-page stream,
    ///     a large timestamp means cropping.
    ///     A small one means padding and still must include all of pre-skip.
    ///     Playback also keeps intact packets from streams whose page clocks drift.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stamp(page: Page, packets: Packet[], playThroughDrift: boolean): void;
    /// // base = previous ?? max(0n, granule - duration)
    /// ```
    ///
    /// # Errors
    /// A page with a position or end but no packet,
    /// a backward position,
    /// a position that disagrees with packet durations outside playback drift,
    /// a final page shorter than pre-skip or a timestamp overflow fails.
    pub(super) fn stamp(
        &mut self,
        page: &Page,
        packets: &mut VecDeque<Packet>,
        play_through_drift: bool,
    ) -> io::Result<()> {
        // What:
        //     `packets.is_empty()` checks whether the page completed no packets.
        // Why:
        //     RFC 7845 section 4 allows an empty page only with no position and no end,
        //     so a position or end flag here would describe packets that do not exist.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (packets.length === 0) { ... }
        // ```
        if packets.is_empty() {
            // What:
            //     `page.granule != -1 || page.last` compares the Ogg sentinel position
            //     and the page's end-of-stream flag.
            // Why:
            //     A page that completes no packet must carry -1 as its position
            //     and cannot be the final page of the stream.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (page.granule !== -1n || page.last) {
            //   throw invalid("Ogg page has a position or end without a packet");
            // }
            // ```
            if page.granule != -1 || page.last {
                // Return a fixed `InvalidData` error through the shared page helper.
                return Err(invalid("Ogg page has a position or end without a packet"));
            }
            // `Ok(())` reports success with Rust's unit value, so the reader keeps this page's state.
            return Ok(());
        }
        // What:
        //     `u64::try_from(page.granule)` converts the signed Ogg granule to an unsigned frame count.
        //     `let Ok(granule) = ... else { ... }` is a pattern that runs the else branch
        //     when the conversion returns `Err`, here for the -1 sentinel on a page with packets.
        // Why:
        //     A page with a completed packet must carry a real non-negative position,
        //     and a failed conversion must become the same `io::Error` as other clock faults.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (page.granule < 0n) throw invalid("Ogg audio page has no valid sample position");
        // const granule = page.granule;
        // ```
        let Ok(granule) = u64::try_from(page.granule) else {
            return Err(invalid("Ogg audio page has no valid sample position"));
        };
        // What:
        //     The loop adds every packet's `decoded_frames` to `duration: u64`.
        //     `packets.iter()` borrows the queue read-only,
        //     and `for packet in packets.iter()` visits each packet without removing it.
        //     `duration` uses `u64` because a page's sum is compared with the unsigned granule;
        //     the siblings `u32` and `usize` are too narrow or platform-sized.
        // Why:
        //     RFC 7845 section 4 derives the base position of a cropped first page
        //     from the total frame duration of the packets completed on that page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let duration = 0n;
        // for (const packet of packets) duration += BigInt(packet.decodedFrames);
        // ```
        // At most 255 completions of 5,760 frames each fit on one page.
        let mut duration: u64 = 0;
        for packet in packets.iter() {
            // Add this packet's full decoded length before its trims are applied.
            duration += u64::from(packet.decoded_frames);
        }
        // What:
        //     `match self.previous_granule` branches on the optional previous position.
        //     `Some(previous)` extracts the stored `u64`; `None` is the absent variant.
        // Why:
        //     The first page must work backward from its granule to find the cropped origin,
        //     while later pages simply start where the preceding page ended.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let base: bigint;
        // if (this.previousGranule !== undefined) base = this.previousGranule;
        // else { this.audible = max(0n, granule - duration); base = this.audible; }
        // ```
        let base = match self.previous_granule {
            // A later page's base is the previous page's reported position.
            Some(previous) => previous,
            // The first page infers its origin from the page's total packet duration.
            None => {
                // Work backwards even on the last page when an initial offset exists.
                // `saturating_sub` returns zero instead of wrapping below zero when the
                // reported position is smaller than the packet duration, as end padding
                // or cropping can make it.
                self.audible = granule.saturating_sub(duration);
                // Return the newly established base position as this match arm's value.
                self.audible
            }
        };
        // What:
        //     `granule.checked_sub(base)` subtracts the base position and returns
        //     `Some(difference)` or `None` when it would go below zero.
        //     `let Some(available) = ... else` extracts the difference or runs the error branch.
        // Why:
        //     A page position must not move backwards; reporting that fault here
        //     keeps every later trim arithmetic non-negative.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (granule < base) throw invalid("Ogg sample position moved backwards");
        // const available = granule - base;
        // ```
        let Some(available) = granule.checked_sub(base) else {
            return Err(invalid("Ogg sample position moved backwards"));
        };
        // RFC 7845 section 4 requires agreement before the last page.
        // In the desktop library 37 streams drifted by one frame, and a
        // consecutive page advanced by 1,254 extra frames in another stream.
        // With valid checksums, lacing, packet sizes and sequence numbers we
        // can keep all decoded frames without guessing any missing sound.
        // What:
        //     The first branch keeps the reported length when it matches the decoded
        //     duration, or when the final page trims less than its packets decoded.
        //     The second branch keeps every decoded frame on a later page when playback
        //     allows clock drift and the position advanced at all.
        //     The final branch refuses a mismatched page.
        // Why:
        //     RFC 7845 requires exact agreement,
        //     but the measured desktop streams had small timestamp drift with intact packets,
        //     and dropping those frames would lose sound. A final page may shorten the end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let retained: bigint;
        // if (available === duration || (page.last && available < duration)) retained = available;
        // else if (playThroughDrift && previous !== undefined && available !== 0n) retained = duration;
        // else throw invalid("Ogg sample position disagrees with packet durations");
        // ```
        let retained = if available == duration || (page.last && available < duration) {
            // Keep the page's reported length, which may trim the final packet.
            available
        } else if play_through_drift && self.previous_granule.is_some() && available != 0 {
            // Keep all decoded packets on a drifting playback stream.
            duration
        } else {
            return Err(invalid(
                "Ogg sample position disagrees with packet durations",
            ));
        };
        // What:
        //     `page.last && retained < u64::from(self.skip)` checks whether the
        //     final page ends before the remaining pre-skip frames are consumed.
        // Why:
        //     A track whose final page is shorter than its encoder delay has no
        //     audible frames to start with, so the header and stream disagree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (page.last && retained < BigInt(this.skip)) {
        //   throw invalid("Ogg stream ends before Opus pre-skip is complete");
        // }
        // ```
        if page.last && retained < u64::from(self.skip) {
            return Err(invalid("Ogg stream ends before Opus pre-skip is complete"));
        }
        // The reported timestamp can now differ from the output clock.
        // Check the whole page once before adding individual packet lengths.
        // What:
        //     `self.audible.checked_add(retained)` checks that adding this page's
        //     kept frame count cannot overflow the 64-bit playback clock.
        // Why:
        //     The check runs once for the whole page because the per-packet loop adds
        //     only portions of `retained`, and an overflow must become a fixed error.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.audible + retained > 0xFFFFFFFFFFFFFFFFn) {
        //   throw invalid("Ogg Opus samples exceed the playback clock");
        // }
        // ```
        if self.audible.checked_add(retained).is_none() {
            return Err(invalid("Ogg Opus samples exceed the playback clock"));
        }
        // What:
        //     `keep_through` is a `u32` count of frames from this page that are
        //     still available to assign to packets, starting at `retained`.
        //     The page holds at most 255 packets of at most 5,760 frames each,
        //     so `u32` is wide enough and its siblings `u64`, `i64` and `usize` are unnecessary.
        // Why:
        //     The loop consumes this budget packet by packet and trims each packet's end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let keepThrough = Number(retained);
        // ```
        let mut keep_through = retained as u32;
        // What:
        //     `for packet in packets` with `packets: &mut VecDeque<Packet>` borrows
        //     the queue mutably and yields each `&mut Packet`, so the loop can set
        //     its timestamp and trims.
        // Why:
        //     The reader needs every packet stamped before it can hand any to playback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const packet of packets) {
        //   // ...
        // }
        // ```
        for packet in packets {
            // Read this packet's full decoded frame count before any trim.
            let decoded = packet.decoded_frames;
            // What:
            //     `keep_through.min(decoded)` takes the smaller of the page's remaining
            //     frame budget and this packet's decoded length.
            // Why:
            //     Only that many leading frames of this packet are part of the page's kept range.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const usable = Math.min(keepThrough, decoded);
            // ```
            let usable = keep_through.min(decoded);
            // Subtract the frames just assigned so later packets get the remainder.
            keep_through -= usable;
            // What:
            //     `packet.start_frame = self.audible` records the absolute audible frame
            //     before the first kept frame of this packet.
            // Why:
            //     The playback layer subtracts the stream's origin to get track-relative timestamps.
            packet.start_frame = self.audible;
            // What:
            //     `self.skip.min(usable)` is how many of this packet's frames the
            //     remaining pre-skip removes, capped by the frames this page kept.
            // Why:
            //     The packet's front discard may be smaller than the stream-wide delay
            //     when this packet ends before pre-skip does.
            packet.trim_start = self.skip.min(usable);
            // Consume the pre-skip frames that this packet's trim just removed.
            self.skip -= packet.trim_start;
            // What:
            //     `decoded - usable` is the count of decoded frames beyond the page's
            //     kept range, which the packet drops from its back.
            // Why:
            //     The container owns end padding and a final page may end inside a packet.
            packet.trim_end = decoded - usable;
            // Add only frames that survive both trims to the audible clock.
            self.audible += u64::from(usable - packet.trim_start);
        }
        // A valid end trim is relative to the preceding reported position,
        // even when that position disagrees with the number of decoded frames.
        // What:
        //     `Some(granule)` wraps this page's reported position as the present
        //     optional variant for the next page to use as its base.
        // Why:
        //     The next page's granule is compared with this reported value,
        //     not with the audible clock that may have diverged during drift.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.previousGranule = granule;
        // ```
        self.previous_granule = Some(granule);
        // Return the success variant of `io::Result<()>` after stamping every packet.
        return Ok(());
    }
}
