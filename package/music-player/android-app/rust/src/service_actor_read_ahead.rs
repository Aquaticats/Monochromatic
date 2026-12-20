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

/// Import the bounded reply channel used by a read-ahead request.
use std::sync::mpsc::SyncSender;

/// Import the actor state this module extends.
use super::{
    ActorState,
    dirty_key,
};
/// Import the read-ahead window building helpers.
use super::read_ahead_window::{
    PendingReadAhead,
    build_pending,
    read_ahead_ranges,
};
/// Import the unit view's scroll direction reader.
use crate::service_views::UnitView;
/// Import the page answer type sent over the reply channel.
use crate::service::PageReply;

/// Build an empty page answer that only carries whether the page fit one read.
fn empty_page_reply(whole_page: bool) -> PageReply {
    return PageReply {
        decisions: Vec::new(),
        whole_page,
    };
}

/// Return the offset of the next row a pending read-ahead looks up.
fn pending_next(pending: &PendingReadAhead) -> usize {
    return pending.next;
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
        let down = self
            .views
            .get(unit)
            .is_none_or(UnitView::scroll_down);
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
                .map(pending_next);
            self.run_read_ahead_step();
            let after = self
                .pending_read_ahead
                .as_ref()
                .map(pending_next);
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
                    self.observe_lookup(&unit, item, found);
                    value
                }
                None => match found {
                    Some(track) => {
                        let value = track.measured;
                        self.observe_lookup(&unit, item, Some(track));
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

    /// Send the finished read-ahead answer to its waiter when there is one.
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
