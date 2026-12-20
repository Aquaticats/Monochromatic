//! Read-ahead window lookups around one screen on a page too wide for one read.
//!
//! The actor thread owns every field here.
//! A page request answers its screen rows first and queues the read-ahead window here;
//! the actor loop runs one slice between queued requests so a screen request always goes first,
//! and a newer screen position replaces a read-ahead that has not finished.

/// Import the decision type stored in one looked-up row.
use truepeak_core::Decision;
/// Import the listed row type carried across the JNI boundary.
use truepeak_core::PrivacyCacheListed;
/// Import the looked-up track type that carries one row's content ID and decision.
use truepeak_core::cache_flow::Track;

/// Import the bounded reply channel used by a read-ahead request.
use std::sync::mpsc::SyncSender;

/// Import the actor state this module extends.
use super::{
    ActorState,
    dirty_key,
};
/// Import the page answer type sent over the reply channel.
use crate::service::PageReply;

/// Screens read ahead in the scroll direction.
const AHEAD_SCREENS: usize = 2;
/// Screens read behind the scroll direction.
const BEHIND_SCREENS: usize = 1;

/// Work waiting for the actor thread to be idle.
pub(crate) struct PendingReadAhead {
    /// Unit view the page belongs to.
    pub(crate) unit: String,
    /// Screen window the read-ahead was planned for.
    pub(crate) anchor: Option<(usize, usize)>,
    /// Read-ahead rows in lookup order.
    pub(crate) rows: Vec<PrivacyCacheListed>,
    /// Cluster keys paired with `rows`.
    pub(crate) clusters: Vec<u64>,
    /// Original page positions paired with `rows`.
    pub(crate) indices: Vec<usize>,
    /// Offset of the next row to look up.
    pub(crate) next: usize,
    /// Rows looked up in one actor step.
    pub(crate) step_rows: usize,
    /// Total rows of the page the reply maps onto.
    pub(crate) page_len: usize,
    /// Decisions found for the rows looked up so far.
    pub(crate) found: Vec<Option<Decision>>,
    /// Reply channel waiting for the read-ahead answer,
    /// or `None` when this work only warms the cache.
    pub(crate) reply: Option<SyncSender<PageReply>>,
    /// Whether the page fit one read,
    /// in which case no read-ahead rows exist.
    pub(crate) whole_page: bool,
}

/// Build an empty page answer that only carries whether the page fit one read.
fn empty_page_reply(whole_page: bool) -> PageReply {
    return PageReply {
        decisions: Vec::new(),
        whole_page,
    };
}

/// Ranges of page rows to read ahead around one screen window.
pub(super) fn read_ahead_ranges(
    track_count: usize,
    screen_start: usize,
    screen_count: usize,
    down: bool,
) -> Vec<(usize, usize)> {
    if track_count == 0 || screen_count == 0 {
        return Vec::new();
    }
    let start = screen_start.min(track_count);
    let end = start.saturating_add(screen_count).min(track_count);
    let behind_rows = screen_count.saturating_mul(BEHIND_SCREENS);
    let ahead_rows = screen_count.saturating_mul(AHEAD_SCREENS);
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    if down {
        let ahead_end = end.saturating_add(ahead_rows).min(track_count);
        if end < ahead_end {
            ranges.push((end, ahead_end));
        }
        let behind_start = start.saturating_sub(behind_rows);
        if behind_start < start {
            ranges.push((behind_start, start));
        }
    } else {
        let ahead_start = start.saturating_sub(ahead_rows);
        if ahead_start < start {
            ranges.push((ahead_start, start));
        }
        let behind_end = end.saturating_add(behind_rows).min(track_count);
        if end < behind_end {
            ranges.push((end, behind_end));
        }
    }
    return ranges;
}

/// Build one pending read-ahead from the page rows in `ranges`.
#[allow(clippy::too_many_arguments)]
pub(super) fn build_pending(
    unit: &str,
    listed: &[PrivacyCacheListed],
    clusters: &[u64],
    ranges: &[(usize, usize)],
    step_rows: usize,
    page_len: usize,
    anchor: Option<(usize, usize)>,
    reply: Option<SyncSender<PageReply>>,
) -> Option<PendingReadAhead> {
    let mut rows: Vec<PrivacyCacheListed> = Vec::new();
    let mut picked_clusters: Vec<u64> = Vec::new();
    let mut indices: Vec<usize> = Vec::new();
    for &(lo, hi) in ranges {
        for index in lo..hi {
            if index >= listed.len() || index >= clusters.len() {
                continue;
            }
            indices.push(index);
            rows.push(listed[index].clone());
            picked_clusters.push(clusters[index]);
        }
    }
    if rows.is_empty() {
        return None;
    }
    let count = rows.len();
    return Some(PendingReadAhead {
        unit: unit.to_owned(),
        anchor,
        rows,
        clusters: picked_clusters,
        indices,
        next: 0,
        step_rows: step_rows.max(1),
        page_len,
        found: vec![None; count],
        reply,
        whole_page: false,
    });
}

/// Read-ahead scheduling and stepping performed on the actor thread.
impl ActorState {
    /// Queue a read-ahead for a page answer that was too wide for one read.
    pub(super) fn schedule_read_ahead(
        &mut self,
        unit: &str,
        listed: &[PrivacyCacheListed],
        clusters: &[u64],
        screen: Option<(usize, usize)>,
        down: bool,
    ) {
        let Some((screen_start, screen_count)) = screen else {
            self.pending_read_ahead = None;
            return;
        };
        let ranges = read_ahead_ranges(listed.len(), screen_start, screen_count, down);
        let anchor = Some((screen_start, screen_count));
        let pending = build_pending(
            unit,
            listed,
            clusters,
            &ranges,
            screen_count,
            listed.len(),
            anchor,
            None,
        );
        self.pending_read_ahead = pending;
    }

    /// Queue one read-ahead request from Kotlin and reply when its window is read.
    pub(crate) fn queue_read_ahead(
        &mut self,
        unit: &str,
        listed: &[PrivacyCacheListed],
        screen: Option<(usize, usize)>,
        reply: SyncSender<PageReply>,
    ) {
        if listed.is_empty() || !self.ensure_unlocked(Some(unit), listed) {
            let _ = reply.send(empty_page_reply(false));
            return;
        }
        let clusters = match self.library.as_ref() {
            Some(lib) => lib.clusters(listed),
            None => {
                let _ = reply.send(empty_page_reply(false));
                return;
            }
        };
        let fits = match self.library.as_mut() {
            Some(lib) => match lib.prefetch_page(&clusters) {
                Ok(value) => value,
                Err(error) => {
                    tracing::warn!(%error, "android read-ahead prefetch failed");
                    false
                }
            },
            None => {
                let _ = reply.send(empty_page_reply(false));
                return;
            }
        };
        if let Some(view) = self.views.get_mut(unit) {
            view.note_page_clusters(listed, &clusters);
        }
        let Some((screen_start, screen_count)) = screen else {
            let _ = reply.send(empty_page_reply(fits));
            return;
        };
        if fits || screen_count == 0 {
            let _ = reply.send(empty_page_reply(fits));
            return;
        }
        let down = self.views.get(unit).is_none_or(|view| return view.scroll_down());
        let ranges = read_ahead_ranges(listed.len(), screen_start, screen_count, down);
        if ranges.is_empty() {
            let _ = reply.send(empty_page_reply(false));
            return;
        }
        let pending = build_pending(
            unit,
            listed,
            &clusters,
            &ranges,
            screen_count,
            listed.len(),
            Some((screen_start, screen_count)),
            Some(reply),
        );
        if let Some(work) = pending {
            self.pending_read_ahead = Some(work);
        }
    }

    /// Report whether any read-ahead work waits for the actor thread.
    pub(crate) fn has_pending_read_ahead(&self) -> bool {
        return self.pending_read_ahead.is_some();
    }

    /// Run every slice of the pending read-ahead to completion.
    pub(super) fn run_pending_read_ahead_all(&mut self) {
        while self.pending_read_ahead.is_some() {
            let before = self
                .pending_read_ahead
                .as_ref()
                .map(|pending| return pending.next);
            self.run_read_ahead_step();
            let after = self
                .pending_read_ahead
                .as_ref()
                .map(|pending| return pending.next);
            if before == after {
                break;
            }
        }
    }

    /// Look up the next slice of the pending read-ahead,
    /// finishing it and answering its waiter on the first slice.
    pub(crate) fn run_read_ahead_step(&mut self) {
        let Some(mut pending) = self.pending_read_ahead.take() else {
            return;
        };
        if pending.next >= pending.rows.len() {
            self.finish_read_ahead(pending);
            return;
        }
        let start = pending.next;
        let end = start.saturating_add(pending.step_rows).min(pending.rows.len());
        let batch_rows: Vec<PrivacyCacheListed> = pending.rows[start..end].to_vec();
        let batch_clusters: Vec<u64> = pending.clusters[start..end].to_vec();
        let looked = match self.library.as_mut() {
            Some(lib) => match lib.lookup(&batch_rows, &batch_clusters) {
                Ok(found) => found,
                Err(error) => {
                    tracing::warn!(%error, "android read-ahead lookup failed");
                    vec![None; batch_rows.len()]
                }
            },
            None => vec![None; batch_rows.len()],
        };
        let unit = pending.unit.clone();
        for (offset, found) in looked.into_iter().enumerate() {
            let index = start + offset;
            let item = &batch_rows[offset];
            let key = dirty_key(item);
            let dirty_value = match self.dirty.get(&key) {
                Some((size, mtime_ns, decision))
                    if *size == item.size && *mtime_ns == item.mtime_ns =>
                {
                    Some(*decision)
                }
                _ => None,
            };
            let decision = match dirty_value {
                Some(value) => {
                    let observed = found.map(|track| return Track {
                        content: track.content,
                        measured: track.measured,
                    });
                    self.observe_lookup(&unit, item, observed);
                    value
                }
                None => match found {
                    Some(track) => {
                        let value = track.measured;
                        let observed = Track {
                            content: track.content,
                            measured: track.measured,
                        };
                        self.observe_lookup(&unit, item, Some(observed));
                        value
                    }
                    None => {
                        self.observe_lookup(&unit, item, None);
                        None
                    }
                },
            };
            pending.found[index] = decision;
        }
        pending.next = end;
        if pending.next >= pending.rows.len() {
            self.finish_read_ahead(pending);
        } else {
            self.pending_read_ahead = Some(pending);
        }
    }

    /// Send the finished read-ahead answer to its waiter, when there is one.
    fn finish_read_ahead(
        &mut self,
        pending: PendingReadAhead,
    ) {
        let Some(reply) = pending.reply else {
            return;
        };
        let mut decisions: Vec<Option<Decision>> = vec![None; pending.page_len];
        for (index, found) in pending.indices.iter().zip(pending.found.into_iter()) {
            if *index < decisions.len() {
                decisions[*index] = found;
            }
        }
        let _ = reply.send(PageReply {
            decisions,
            whole_page: pending.whole_page,
        });
    }
}
