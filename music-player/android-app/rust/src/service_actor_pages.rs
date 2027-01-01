//! Page lookups for the Android service actor.
//!
//! A page lookup computes the page's clusters once,
//! remembers them on the unit view for later writes and single-track pickups,
//! and reads the page's records together when they fit the configured read size.
//! A page too wide for one read falls back to the visible screen rows when the caller supplies them,
//! then queues a read-ahead window around that screen for the actor's idle time.

/// Import the actor state this module extends.
use super::{
    ActorState,
    dirty_key,
    read_ahead_window::PendingReadAhead,
    track_measured,
};
/// Import the page answer sent over the service handle.
use crate::service::PageReply;
/// Import the shared cache's listed row type.
use truepeak_core::PrivacyCacheListed;

/// Report whether a screen window holds at least one row.
fn screen_has_rows(screen: &(usize, usize)) -> bool {
    return screen.1 > 0;
}

/// Page lookups performed on the actor thread.
impl ActorState {
    /// Look up one page's cached decisions and report whether the page fit one read.
    pub(crate) fn get_page_reply(
        &mut self,
        unit: &str,
        listed: &[PrivacyCacheListed],
        screen: Option<(usize, usize)>,
    ) -> PageReply {
        // What:     Mark the first screen seen on the first page read so preload runs after it.
        // Why:      Preload is scheduled once after the first screen, not after every startable message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.noteFirstScreen();
        // ```
        self.note_first_screen();
        let count = listed.len();
        let mut out: Vec<Option<truepeak_core::Decision>> = vec![None; count];
        if count == 0 {
            self.pending_read_ahead = None;
            return PageReply {
                decisions: out,
                whole_page: false,
            };
        }
        // What:     Take a pending read-ahead only when this request repeats the same screen window.
        // Why:      The actor loop runs it when idle; a direct host call repeats the window to take that
        //           idle step, while a newer screen position replaces the unstarted read-ahead instead.
        let same_anchor_pending: Option<PendingReadAhead> = match self.pending_read_ahead.take() {
            Some(pending)
                if pending.unit == unit
                    && pending.anchor == screen
                    && pending.reply.is_none()
                    && screen.is_some() =>
            {
                Some(pending)
            }
            Some(_) => None,
            None => None,
        };
        if !self.ensure_unlocked(Some(unit), listed) {
            return PageReply {
                decisions: out,
                whole_page: false,
            };
        }
        let clusters = {
            let Some(lib) = self.library.as_ref() else {
                return PageReply {
                    decisions: out,
                    whole_page: false,
                };
            };
            lib.clusters(listed)
        };
        let fits = {
            let Some(lib) = self.library.as_mut() else {
                return PageReply {
                    decisions: out,
                    whole_page: false,
                };
            };
            match lib.prefetch_page(&clusters) {
                Ok(value) => value,
                Err(error) => {
                    tracing::warn!(%error, "android page prefetch failed; using point reads");
                    false
                }
            }
        };
        if let Some(unit_view) = self.views.get_mut(unit) {
            unit_view.note_page_clusters(listed, &clusters);
        }
        let (start, end) = match screen {
            Some((screen_start, screen_count)) if !fits => {
                let start = screen_start.min(count);
                let end = start.saturating_add(screen_count).min(count);
                (start, end)
            }
            _ => (0, count),
        };
        let found = if start < end {
            let Some(lib) = self.library.as_mut() else {
                return PageReply {
                    decisions: out,
                    whole_page: fits,
                };
            };
            match lib.lookup(&listed[start..end], &clusters[start..end]) {
                Ok(found) => found,
                Err(error) => {
                    tracing::warn!(%error, "android page lookup failed");
                    vec![None; end - start]
                }
            }
        } else {
            Vec::new()
        };
        for (offset, found_track) in found.into_iter().enumerate() {
            let index = start + offset;
            let item = &listed[index];
            let key = dirty_key(item);
            let dirty_value = match self.dirty.get(&key) {
                Some((size, mtime_ns, decision))
                    if *size == item.size && *mtime_ns == item.mtime_ns =>
                {
                    Some(*decision)
                }
                _ => None,
            };
            if let Some(decision) = dirty_value {
                out[index] = decision;
                continue;
            }
            self.observe_lookup(unit, item, found_track);
            out[index] = found_track.and_then(track_measured);
        }
        if let Some(pending) = same_anchor_pending {
            self.pending_read_ahead = Some(pending);
            self.run_pending_read_ahead_all();
        }
        if fits {
            // A page that came in whole reads nothing further.
            self.pending_read_ahead = None;
        } else if let Some((screen_start, screen_count)) = screen.filter(screen_has_rows) {
            let page_key = dirty_key(&listed[0]);
            let down = match self.views.get_mut(unit) {
                Some(view) => view.note_screen_window(&page_key, screen_start),
                None => true,
            };
            self.schedule_read_ahead(
                unit,
                listed,
                &clusters,
                Some((screen_start, screen_count)),
                down,
            );
        } else {
            self.pending_read_ahead = None;
        }
        return PageReply {
            decisions: out,
            whole_page: fits,
        };
    }

    /// Look up one page's cached decisions and return only those decisions.
    #[cfg(test)]
    pub(crate) fn get_page(
        &mut self,
        unit: &str,
        listed: &[PrivacyCacheListed],
        screen: Option<(usize, usize)>,
    ) -> Vec<Option<truepeak_core::Decision>> {
        return self.get_page_reply(unit, listed, screen).decisions;
    }
}
