// SPDX-License-Identifier: LGPL-3.0-or-later
//! Recover a Segment header after invalid bytes in an unfinished Matroska file.
//! Follow the bounded policy of the player's pinned Symphonia reader,
//! symphonia-format-mkv/src/ebml.rs next_header_resyncing at bf59f2e.
//! Only known Segment children are synchronization points.
//! Child parsers,
//! including
//! the mandatory fields of a TrackEntry,
//! always keep their own validation errors.

use super::{
    ATTACHMENTS,
    CHAPTERS,
    CLUSTER,
    CUES,
    INFO,
    SEEK_HEAD,
    TAGS,
    TRACKS,
    elements::{
        Element,
        Input,
    },
};
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
};

/// Keep the fork's RESYNC_MAX_BYTES bound even without a declared Segment end.
pub(super) const RESYNC_MAX_BYTES: u64 = 1_048_576;

impl<R: Read + Seek> Input<R> {
    /// What:
    ///     Read a top-level child as usual,
    ///     recovering only after a malformed header
    ///     in an unknown-size Segment.
    /// Why:
    ///     A recorder may leave unused bytes before Tracks.
    ///     Looking only for valid
    ///     Segment IDs prevents accepting a tag,
    ///     block or other nested structure.
    ///     Device and cancellation errors must propagate immediately.
    ///
    /// In TS you would write:
    /// `return parseHeader() ?? scanForKnownSegmentChild(boundedPrefix);`
    pub fn next_segment_child(
        &mut self,
        limit: Option<u64>,
    ) -> io::Result<Option<Element>> {
        let start = self.at;
        let reason = match self.next(limit) {
            Err(error) if limit.is_none() && error.kind() == ErrorKind::InvalidData => error,
            result => return result,
        };
        let stop = start.saturating_add(RESYNC_MAX_BYTES);
        self.jump(start.saturating_add(1))?;
        let mut id = 0_u32;
        while self.at < stop {
            let mut byte = [0];
            if let Err(error) = self.fill(&mut byte, None) {
                return if error.kind() == ErrorKind::UnexpectedEof {
                    Err(reason)
                } else {
                    Err(error)
                };
            }
            // Every ordinary Segment child has a four-byte identifier. Keep a rolling
            // window so garbage never causes a seek for each rejected byte.
            id = (id << u8::BITS) | u32::from(byte[0]);
            if !matches!(
                id,
                INFO | TRACKS | CLUSTER | TAGS | CHAPTERS | ATTACHMENTS | CUES | SEEK_HEAD
            ) {
                continue;
            }
            let candidate = self.at - size_of::<u32>() as u64;
            self.jump(candidate)?;
            match self.next(None) {
                Ok(Some(child)) if child.end.is_some() || child.id == CLUSTER => {
                    return Ok(Some(child));
                }
                Err(error) if error.kind() != ErrorKind::InvalidData => return Err(error),
                _ => {}
            }
            self.jump(candidate + 1)?;
            id = 0;
        }
        return Err(reason);
    }
}
