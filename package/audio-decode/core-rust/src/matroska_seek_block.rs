// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Advance a seek by reading only block headers for formats whose frame count is in the header.
//!     PCM,
//!     ALAC and MPEG blocks can be counted from their headers without allocating or decoding compressed bytes.
//! Why:
//!     Even one second of stereo PCM can exceed the seek budget,
//!     so a seek must be able to scan block timing without reading sample data.
//!     The block is later restored to its header so playback rereads real bytes including laces and padding.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function locateByHeader(reader: Reader, target: bigint, exact?: Mark): void {
//!   while (blockEnd <= target) skipPayload(block);
//!   rewind(blockStart);
//! }
//! ```

/// What:
///     `super` names the parent `matroska_seek` module.
///     From it this file imports `Mark` (a restorable seek position),
///     `Reader` (the stream state) and `Reading` (the header-only scan mode).
/// Why:
///     Header-only scanning saves and restores the same `Mark` the rest of the seek path uses,
///     and runs through the reader's `fill` in `Reading::HeaderSeek` mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reader, Reading } from './matroska.ts';
/// import { Mark } from './matroska_seek.ts';
/// ```
use super::{
    Mark,
    Reader,
    Reading,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` supplies `io::Result` and `io::Error`,
///     while `Read` and `Seek` are the source traits.
/// Why:
///     A failed header read propagates the same error type as the normal packet reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the scan throws an Error.
/// ```
use std::io::{
    self,
    Read,
    Seek,
};

/// What:
///     The `impl<R: Read + Seek> Reader<R>` block adds header-only seeking.
/// Why:
///     The scan needs the reader's input cursor,
///     clock,
///     ready queue and track codec together,
///     so it belongs on `Reader` as a private method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Reader<R> { /* method below */ }
/// ```
impl<R: Read + Seek> Reader<R> {
    /// What:
    ///     `locate_by_header` scans packet timing from block headers without reading sample data.
    ///     `target` is the absolute frame being sought and `exact` is an optional known checkpoint
    ///     used to verify that PCM packet geometry did not change.
    /// Why:
    ///     Even a single second of stereo PCM can exceed the entire seek budget,
    ///     so this scan advances over blocks by header alone and restores the start of the block
    ///     that contains the target,
    ///     letting playback reread its bytes including all laces and DiscardPadding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// locateByHeader(target: bigint, exact?: Mark): void {
    ///   // loop: save mark, fill in HeaderSeek mode, inspect ready front, stop and resume the right mark
    /// }
    /// ```
    pub(super) fn locate_by_header(
        &mut self,
        target: u64,
        mut exact: Option<Mark>,
    ) -> io::Result<()> {
        let mut previous = None;
        loop {
            // Save the cursor before filling so the selected block can be reread in full.
            let mark = Mark {
                at: self.input.at,
                cluster: self.cluster,
                clock: self.clock,
            };
            if exact.is_some() {
                // Do not index a provisional position before validating its geometry.
                self.index.next_mark = u64::MAX;
            }
            let inspected = self.fill(Reading::HeaderSeek);
            if exact.is_some() {
                self.index.next_mark = 0;
            }
            // `?` returns a read error before any provisional position is accepted.
            inspected?;
            if let Some(known) = exact.take()
                && let super::super::codec::Codec::Pcm(pcm) = &self.track.codec
                && matches!(
                    self.ready.front(),
                    Some(first) if first.decoded_frames != pcm.step
                )
            {
                // A resampler can alternate block sizes. Count from the closest
                // exact checkpoint under the same bounded lookup allowance.
                self.resume(known)?;
                continue;
            }
            let Some(first) = self.ready.front() else {
                if let Some(last) = previous {
                    self.resume(last)?;
                }
                return Ok(());
            };
            if first.start_frame > target {
                // The target lies in the gap before this block, so restore the previous block.
                return self.resume(previous.unwrap_or(mark));
            }
            if self.clock.end() > target {
                // This block ends after the target, so restore its start for normal playback.
                return self.resume(mark);
            }
            previous = Some(mark);
            self.ready.clear();
        }
    }
}
