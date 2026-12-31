// SPDX-License-Identifier: LGPL-3.0-or-later
//! Open Matroska over the caller's seekable input,
//! preserving it on a failed probe.

/// The player and fixture readers use the same buffered parser.
use std::io::{
    self,
    BufReader,
    Read,
    Seek,
};

/// The header locates the first Cluster and the selected audio track.
use super::{
    Clock,
    Cluster,
    Input,
    OpusReader,
    layout,
    seeking::Index,
};

/// Opening reads metadata at the front of the segment.
/// Cues are deferred.
impl<R: Read + Seek> OpusReader<R> {
    /// Read the headers and return a reader positioned at the first Cluster.
    pub fn open(source: R) -> io::Result<Self> {
        return Self::try_open(source).map_err(|(_, error)| return error);
    }

    /// What:
    ///     On failure the caller regains the original source alongside the error.
    /// Why:
    ///     A fallback probe can rewind the same held file,
    ///     including after buffered reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// try { return open(input); } catch (error) { return { input, error }; }
    /// ```
    pub fn try_open(mut source: R) -> Result<Self, (R, io::Error)> {
        let at = match source.stream_position() {
            Ok(offset) => offset,
            Err(error) => return Err((source, error)),
        };
        // Four of the largest 454-byte packets measured in tone.mka fit in 2 KiB.
        // Keep the window small when skipping the interleaved VP9 blocks in stretch.webm.
        const BUFFER: usize = 2 * 1024;
        let mut input = Input {
            source: BufReader::with_capacity(BUFFER, source),
            at,
            read: 0,
            budget: None,
        };
        let layout = match layout::layout(&mut input) {
            Ok(found) => found,
            Err(error) => return Err((input.source.into_inner(), error)),
        };
        let clock = Clock::new(layout.scale, layout.track.delay);
        let cluster = Cluster {
            end: layout.cluster.end,
            time: None,
        };
        let index = Index::new(&layout, input.at, cluster, clock);
        return Ok(Self {
            index,
            input,
            end: layout.end,
            track: layout.track,
            cluster: Some(cluster),
            clock,
            ready: Default::default(),
            ended: false,
        });
    }

    /// Return the caller's input.
    /// Its position includes buffered bytes,
    /// so rewind before reuse.
    pub fn into_inner(self) -> R {
        return self.input.source.into_inner();
    }

    /// True for moving video,
    /// whether its TrackEntry preceded or followed the selected sound.
    pub fn has_video(&self) -> bool {
        return self.index.video;
    }
}
