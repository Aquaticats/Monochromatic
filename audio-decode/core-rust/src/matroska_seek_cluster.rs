// SPDX-License-Identifier: LGPL-3.0-or-later
//! Choose the cluster to inspect using its real timestamp.
//! A cue is a hint.
//! Its reference to video must never become a packet offset for audio.

/// Move among headers on the seekable source,
/// without reading intervening payloads.
use std::io::{
    self,
    Read,
    Seek,
};

/// Segment and block identifiers come from the ordinary sequential parser.
use super::super::{
    BLOCK_GROUP,
    CLUSTER,
    Clock,
    Cluster,
    Reader,
    SIMPLE_BLOCK,
    TIMESTAMP,
    cues,
    elements::Element,
    timing::position,
};
/// The byte and sample state needed to restart a packet reader.
use super::Mark;

/// Resolve a seek against the best known offset and scan forward by Cluster size.
impl<R: Read + Seek> Reader<R> {
    /// Load Cues once,
    /// only when a seek reaches beyond the cached packet neighborhood.
    fn read_index(&mut self) -> io::Result<()> {
        if let Some(at) = self.index.cues_at {
            if self.end.is_none_or(|end| return at < end) {
                self.input.jump(at)?;
                let found = cues::read(
                    &mut self.input,
                    self.index.base,
                    self.end,
                    self.track.number,
                    self.index.scale,
                    self.track.codec.rate(),
                )?;
                self.index.cues = found;
            }
            self.index.cues_at = None;
        }
        return Ok(());
    }

    /// Validate the cluster time before accepting a jump.
    /// An audio CueRelativePosition
    /// must name a block wholly within this cluster.
    fn cluster_start(
        &mut self,
        cluster: Element,
        relative: Option<u64>,
        target: u64,
        origin: u64,
    ) -> io::Result<Option<Mark>> {
        let body = self.input.at;
        let limit = cluster.end.or(self.end);
        let time = loop {
            let Some(child) = self.input.next(limit)? else {
                return Ok(None);
            };
            if child.id == TIMESTAMP {
                break self.input.integer(child.limit()?, false)?;
            }
            if matches!(child.id, SIMPLE_BLOCK | BLOCK_GROUP | CLUSTER) {
                return Ok(None);
            }
            self.input.skip(child.limit()?)?;
        };
        let scale = self.index.scale;
        let raw = position(i128::from(time), scale, self.track.codec.rate())?;
        if raw - i128::from(self.track.delay) > i128::from(target) {
            return Ok(None);
        }
        let first_block = self.input.at;
        let mut at = first_block;
        if let Some(offset) = relative.and_then(|delta| return body.checked_add(delta))
            && offset > at
            && limit.is_some_and(|end| return offset < end)
        {
            self.input.jump(offset)?;
            if let Some(block) = self.input.next(limit)?
                && matches!(block.id, SIMPLE_BLOCK | BLOCK_GROUP)
            {
                at = offset;
            }
        }
        if body == self.index.first.at && at == first_block {
            return Ok(Some(self.index.first));
        }
        return Ok(Some(Mark {
            at,
            cluster: Some(Cluster {
                time: Some(time),
                end: cluster.end,
            }),
            clock: Clock::at_cluster(scale, self.track.delay, origin, &self.track.codec),
        }));
    }

    /// What:
    ///     Binary search the cue times and start with the closest preceding known block.
    /// Why:
    ///     Uncued files and video-only cue tables still have reliable cluster boundaries.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const point = lastCueAtOrBefore(target); return advanceByClusterSize(point, target);
    /// ```
    pub(super) fn nearby(
        &mut self,
        target: u64,
        start: u64,
        known: Mark,
        origin: u64,
    ) -> io::Result<Mark> {
        // Within one Opus packet's maximum 120 ms, a direct checkpoint is sufficient.
        // Unindexed unfinished recordings can end halfway through a cluster.
        // Keep their last complete block instead of jumping into the cut-off tail.
        let unfinished =
            self.end.is_none() && self.index.cues_at.is_none() && self.index.cues.is_empty();
        if target - start <= u64::from(self.track.codec.rate()) * 120 / 1000 || unfinished {
            return Ok(known);
        }
        self.read_index()?;
        let cut = self
            .index
            .cues
            .partition_point(|cue| return cue.frame <= target);
        let mut best = known;
        if let Some(cue) = self.index.cues[..cut].last().copied()
            && cue.frame > start.saturating_add(u64::from(self.track.delay))
        {
            self.input.jump(cue.cluster)?;
            if let Some(header) = self.input.next(self.end)?
                && header.id == CLUSTER
                && let Some(mark) = self.cluster_start(header, cue.relative, target, origin)?
                && mark.at > best.at
            {
                best = mark;
            }
        }
        // Skip intervening clusters in constant work per cluster. Unknown-size clusters
        // can only be traversed by their bounded children, using the ordinary packet loop.
        while let Some(after) = best.cluster.and_then(|cluster| return cluster.end) {
            self.input.jump(after)?;
            let next = loop {
                let Some(element) = self.input.next(self.end)? else {
                    return Ok(best);
                };
                if element.id == CLUSTER {
                    break element;
                }
                self.input.skip(element.limit()?)?;
            };
            let Some(mark) = self.cluster_start(next, None, target, origin)? else {
                break;
            };
            best = mark;
        }
        return Ok(best);
    }
}
