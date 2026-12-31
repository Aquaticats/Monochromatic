// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Open Matroska over the caller's seekable input,
//!     preserving the original source when the probe fails.
//!     A Matroska file starts with an EBML header and a Segment element whose children hold the timestamp scale,
//!     the tracks and the first Cluster.
//! Why:
//!     The player tries several container readers over the same held byte handle.
//!     A reader that declines the file must return that handle rewound by the caller
//!     instead of consuming it or leaving buffered bytes unread.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Reader<R extends ReadSeek> {
//!   static tryOpen(source: R): Reader<R> | [R, Error];
//!   intoInner(): R;
//!   hasVideo(): boolean;
//! }
//! ```

/// What:
///     `std::io` is Rust's standard input and output module.
///     `BufReader` wraps a byte source and buffers small reads,
///     `Read` is the trait for reading bytes and `Seek` is the trait for moving a cursor,
///     while `io` is the module path used as `io::Result` and `io::Error`.
///     `BufReader`'s siblings `Vec<u8>` and `Cursor<T>` store all bytes in memory instead of buffering a source.
/// Why:
///     The player supplies any `Read + Seek` handle,
///     and a single `BufReader` keeps EBML header reads to a few system or host calls.
///     `Read` and `Seek` let the same reader work on a file,
///     a memory cursor or a held download.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a buffered wrapper around an object
/// // that has `read(max: number): Uint8Array` and `seek(offset: number): void`.
/// ```
use std::io::{
    self,
    BufReader,
    Read,
    Seek,
};

/// What:
///     `super` names the parent `matroska` module.
///     From it this file imports `Clock` (packet timing and trims),
///     `Cluster` (a cluster's byte end and timestamp),
///     `Input` (the EBML cursor),
///     `Reader` (the selected track and packet queue),
///     the `layout` module that locates the Segment and first Cluster,
///     and `seeking::Index`,
///     the lazy packet index used by duration and seek queries.
/// Why:
///     Opening builds the same reader state the sequential packet loop and seek path use,
///     so the track layout and index must come from the same modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Clock, Cluster, Input, Reader } from './matroska.ts';
/// import * as layout from './matroska_layout.ts';
/// import { Index } from './matroska_seek.ts';
/// ```
use super::{
    Clock,
    Cluster,
    Input,
    Reader,
    layout,
    seeking::Index,
};

/// What:
///     The `impl<R: Read + Seek> Reader<R>` block opens and describes one Matroska stream.
///     `R: Read + Seek` is a generic source type that implements both reading and seeking.
/// Why:
///     `try_open` and `into_inner` need the source back intact,
///     and `has_video` answers the player's read-ahead policy from the header already parsed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Reader<R> { /* static tryOpen and instance methods */ }
/// ```
impl<R: Read + Seek> Reader<R> {
    /// What:
    ///     `try_open` reads only the front of the Segment and returns the initialized reader.
    ///     On failure it returns the original source alongside the error,
    ///     as a `(R, io::Error)` tuple so the caller can rewind and try another reader.
    /// Why:
    ///     A fallback probe can rewind the same held file,
    ///     including after buffered reads have consumed bytes from the handle.
    ///     Opening defers Cue tables until an explicit seek asks for them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tryOpen(source: R): Reader<R> | [R, Error] {
    ///   try { return openSource(source); } catch (error) { return [source, error]; }
    /// }
    /// ```
    pub fn try_open(mut source: R) -> Result<Self, (R, io::Error)> {
        // Remember the start offset so the reader works on a source that begins mid-file.
        let at = match source.stream_position() {
            Ok(offset) => offset,
            Err(error) => return Err((source, error)),
        };
        /// What:
        ///     `BUFFER` is the byte capacity of the buffered reader,
        ///     2 KiB.
        ///     `usize` matches `BufReader::with_capacity`;
        ///     its siblings `u32` and `u64` would need casts,
        ///     and `u16` cannot hold larger chosen capacities.
        /// Why:
        ///     Four of the largest 454-byte packets measured in tone.mka fit in 2 KiB.
        ///     Keep the window small when skipping the interleaved VP9 blocks of a file with moving pictures.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const BUFFER = 2 * 1024;
        /// ```
        const BUFFER: usize = 2 * 1024;
        // `BufReader::with_capacity` borrows the source into a buffer of the chosen capacity.
        let mut input = Input {
            source: BufReader::with_capacity(BUFFER, source),
            at,
            read: 0,
            budget: None,
        };
        // `layout::layout` reads metadata up to the first Cluster and never seeks to Cues.
        let layout = match layout::layout(&mut input) {
            Ok(found) => found,
            Err(error) => {
                // `into_inner` recovers the caller's source from the buffer on failure.
                return Err((input.source.into_inner(), error));
            }
        };
        let clock = Clock::new(layout.scale, layout.track.delay, &layout.track.codec);
        // `Cluster` copies the header's end and leaves its Timestamp unset until read.
        let cluster = Cluster {
            end: layout.cluster.end,
            time: None,
        };
        // `Index` starts with the first cluster mark and no packet marks yet.
        let index = Index::new(&layout, input.at, cluster, clock);
        // `Self` builds the reader struct whose fields were all checked by `layout`.
        return Ok(Self {
            index,
            input,
            end: layout.end,
            track: layout.track,
            cluster: Some(cluster),
            clock,
            // `Default::default()` makes an empty `VecDeque` without importing the type.
            ready: Default::default(),
            ended: false,
        });
    }

    /// What:
    ///     `into_inner` returns the caller's original source and discards the buffered cursor.
    /// Why:
    ///     When playback is finished or another reader takes over,
    ///     the caller owns the handle again.
    ///     The returned position includes buffered bytes,
    ///     so the caller must seek before reusing it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// intoInner(): R { return this.source; }
    /// ```
    pub fn into_inner(self) -> R {
        // `into_inner` unwraps the buffer and hands back the original source value.
        return self.input.source.into_inner();
    }

    /// What:
    ///     `has_video` is true when the file has a moving-picture track.
    ///     A still cover image is excluded so a picture-only file does not shrink the read-ahead window.
    /// Why:
    ///     The player reserves a smaller buffer for files containing moving video,
    ///     and the answer must hold whether the video TrackEntry came before or after the audio track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hasVideo(): boolean { return this.index.video; }
    /// ```
    pub fn has_video(&self) -> bool {
        // `index.video` was filled in by the track scan during layout.
        return self.index.video;
    }
}
