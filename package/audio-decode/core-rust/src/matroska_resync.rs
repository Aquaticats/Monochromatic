// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Recover a Segment child header after invalid bytes in an unfinished Matroska file.
//!     The reader scans a bounded window after a malformed header,
//!     looking only for the known top-level Segment child identifiers.
//! Why:
//!     A recorder may leave unused or partially written bytes before Tracks,
//!     and the player's pinned Symphonia reader accepts such files.
//!     This follows that reader's bounded policy in `symphonia-format-mkv/src/ebml.rs`
//!     `next_header_resyncing` at `bf59f2e`.
//!     Child parsers,
//!     including the mandatory fields of a TrackEntry,
//!     keep their own validation errors.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const RESYNC_MAX_BYTES = 1_048_576n;
//! function nextSegmentChild(input: Input, limit: bigint | undefined): Element | undefined;
//! ```

/// What:
///     `super` names the parent `matroska` module.
///     It supplies the eight recognized top-level Segment child identifiers `INFO`,
///     `TRACKS`,
///     `CLUSTER`,
///     `TAGS`,
///     `CHAPTERS`,
///     `ATTACHMENTS`,
///     `CUES` and `SEEK_HEAD`,
///     and the `Element` and `Input` types with `Input::next`,
///     `Input::fill` and `Input::jump`.
/// Why:
///     Only these identifiers can mark the start of a new Segment child during recovery,
///     and the ordinary EBML cursor owns the bounded reads and seeks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ATTACHMENTS, CHAPTERS, CLUSTER, CUES, INFO, SEEK_HEAD, TAGS, TRACKS } from './matroska.ts';
/// import { Element, Input } from './matroska_elements.ts';
/// ```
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
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`,
///     `ErrorKind` names broad error categories such as `InvalidData` and `UnexpectedEof`,
///     and `Read` and `Seek` are the traits of the caller's byte source.
/// Why:
///     Recovery must tell malformed input from a drive or cancellation error,
///     and it propagates the latter immediately.
///     `ErrorKind` is Rust's enum of error categories;
///     a TypeScript `Error` has no built-in category field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: compare `error.code` or a custom `kind` field
/// // with a string such as 'InvalidData'.
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
};

/// What:
///     `RESYNC_MAX_BYTES` is how far past a malformed header the reader scans before giving up.
///     The value is one mebibyte,
///     the fork's bound even when the Segment has no declared end.
///     `u64` is the unsigned 64-bit integer type used by byte positions and lengths;
///     its siblings `usize` and `u32` vary by machine width or cannot hold large file offsets,
///     and `i64` is signed.
/// Why:
///     A damaged or unfinished file must not make the reader scan gigabytes
///     when it could instead return the original header error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RESYNC_MAX_BYTES = 1_048_576n;
/// ```
pub(super) const RESYNC_MAX_BYTES: u64 = 1_048_576;

/// What:
///     The `impl<R: Read + Seek> Input<R>` block adds Matroska recovery to the EBML cursor.
///     `R` is the underlying byte source,
///     and `Input` tracks its absolute offset and read budget.
/// Why:
///     Recovery still honors the cursor's declared boundaries and read counter,
///     so the bounded lookup budget applies to the scan as well.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Input<R> { /* method below */ }
/// ```
impl<R: Read + Seek> Input<R> {
    /// What:
    ///     `next_segment_child` reads a top-level child as usual,
    ///     and recovers only after a malformed header inside an unknown-size Segment.
    ///     `limit: Option<u64>` is the calling parent's end byte,
    ///     or `None` when open-ended.
    ///     `Option<T>` is Rust's `T | undefined` with `Some(value)` and `None`.
    ///     Its sibling `Result<T, E>` carries either a value or an error.
    /// Why:
    ///     A recorder may leave unused bytes before Tracks,
    ///     and looking only for valid Segment IDs prevents accepting a tag,
    ///     block or other nested structure as a synchronization point.
    ///     Device errors and cancellation must propagate immediately instead of starting a scan.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextSegmentChild(limit?: bigint): Element | undefined {
    ///   try { return this.next(limit); }
    ///   catch (error) { if (limit !== undefined || error.kind !== 'InvalidData') throw error; return scanKnownChild(); }
    /// }
    /// ```
    pub fn next_segment_child(
        &mut self,
        limit: Option<u64>,
    ) -> io::Result<Option<Element>> {
        let start = self.at;
        // Only an InvalidData header error in an open-ended parent starts recovery.
        let reason = match self.next(limit) {
            Err(error) if limit.is_none() && error.kind() == ErrorKind::InvalidData => error,
            // Any other result already is the final answer, including EOF and device errors.
            result => return result,
        };
        // `saturating_add` stops at `u64::MAX` if a corrupt offset is near the top of the range.
        let stop = start.saturating_add(RESYNC_MAX_BYTES);
        // Skip the first bad byte; the header it belonged to is already known malformed.
        self.jump(start.saturating_add(1))?;
        let mut id = 0_u32;
        while self.at < stop {
            let mut byte = [0];
            if let Err(error) = self.fill(&mut byte, None) {
                // Running out of input ends recovery with the original malformed-header error.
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
            // Four matched bytes end at the current offset, so the candidate starts four bytes back.
            let candidate = self.at - size_of::<u32>() as u64;
            self.jump(candidate)?;
            match self.next(None) {
                // A known child with a finite end, or a Cluster, is a valid sync point.
                Ok(Some(child)) if child.end.is_some() || child.id == CLUSTER => {
                    return Ok(Some(child));
                }
                // Any real I/O failure stops the scan at once.
                Err(error) if error.kind() != ErrorKind::InvalidData => return Err(error),
                // A malformed candidate or an unexpected child shape advances one byte and keeps looking.
                _ => {}
            }
            self.jump(candidate + 1)?;
            id = 0;
        }
        // No valid child appeared within the bounded window, so report the original header error.
        return Err(reason);
    }
}
