//! The read-ahead window around one screen and the pending work that carries it.

/// Import the decision type stored in one looked-up row.
use truepeak_core::Decision;
/// Import the listed row type carried across the JNI boundary.
use truepeak_core::PrivacyCacheListed;

/// Import the bounded reply channel used by a read-ahead request.
use std::sync::mpsc::SyncSender;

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
