// SPDX-License-Identifier: LGPL-3.0-or-later
//! Advance a seek by reading only block headers for unpriced payload formats.
//! PCM,
//! ALAC and MPEG blocks can be counted from their headers without allocating
//! or decoding their compressed bytes.

/// A malformed block or clock overflow ends the bounded header scan.
use super::super::elements::invalid;
/// The saved seek position type and the reading mode share the parent seek module.
use super::{
    Mark,
    Reader,
    Reading,
};
/// Read and seek the caller's source during the bounded scan.
use std::io::{
    self,
    Read,
    Seek,
};

/// Header-only scanning for the seek path.
impl<R: Read + Seek> Reader<R> {
    /// What:
    ///     Scan packet timing from the header without reading sample data.
    /// Why:
    ///     Even a single second of stereo PCM can exceed the entire seek budget.
    ///     Restore the start of the selected block so playback rereads its real bytes,
    ///     including all laces and any DiscardPadding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// while (block.end <= target) skipPayload(block);
    /// rewind(block.start);
    /// ```
    pub(super) fn locate_by_header(
        &mut self,
        target: u64,
        mut exact: Option<Mark>,
    ) -> io::Result<()> {
        let mut previous = None;
        loop {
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
                return self.resume(previous.unwrap_or(mark));
            }
            if self.clock.end() > target {
                return self.resume(mark);
            }
            previous = Some(mark);
            self.ready.clear();
        }
    }
}
