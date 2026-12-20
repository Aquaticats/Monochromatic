//! Page lookups for the Android service actor.
//!
//! A page lookup computes the page's clusters once,
//! remembers them on the unit view for later writes and single-track pickups,
//! and reads the page's records together when they fit the configured read size.
//! A page too wide for one read falls back to the visible screen rows when the caller supplies them.

/// Import the actor state this module extends.
use super::{
    ActorState,
    dirty_key,
    track_measured,
};
/// Import shared cache types used by a page request.
use truepeak_core::PrivacyCacheListed;

/// Page lookups performed on the actor thread.
impl ActorState {
    /// Look up one page's cached decisions,
    /// reading the whole page when it fits the read size and the screen rows when it is wider.
    pub(crate) fn get_page(
        &mut self,
        unit: &str,
        listed: &[PrivacyCacheListed],
        screen: Option<(usize, usize)>,
    ) -> Vec<Option<truepeak_core::Decision>> {
        let count = listed.len();
        let mut out: Vec<Option<truepeak_core::Decision>> = vec![None; count];
        if count == 0 {
            return out;
        }
        if !self.ensure_unlocked(Some(unit), listed) {
            return out;
        }
        let clusters = {
            let Some(lib) = self.library.as_ref() else {
                return out;
            };
            lib.clusters(listed)
        };
        let fits = {
            let Some(lib) = self.library.as_mut() else {
                return out;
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
                return out;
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
        return out;
    }
}
