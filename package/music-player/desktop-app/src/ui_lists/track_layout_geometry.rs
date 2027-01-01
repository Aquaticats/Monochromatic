//! The stored track-list geometry that the scroll,
//! ring and resize code read.
//!
//! What:
//! `row_offset_at`,
//! `row_height_at` and the published tops and heights answer from memory,
//! and `pane_width_changed` republishes the geometry at a new pane width.
//! Why:
//! the ring,
//! the track menu and a resize ask where rows sit without measuring the list again.

/// Imports the republished layout.
use super::track_layout::republish_layout_for_width;
/// Imports the fold layout the window's fold answer gives the list.
use super::track_layout_fold::fold_layout_for;
/// Imports the idle cut refresh scheduler.
use super::track_layout_refresh::schedule_visible_cut_refresh;
/// Imports the published state.
use super::track_layout_state::published;
/// Imports the plain track-list row type.
use crate::ui_screen_rows::ListRow;
/// Imports the scroll geometry.
use crate::ui_screen_scroll::{
    ScrollRequest,
    row_at_px,
    scroll_offset_for_heights,
    top_of_px,
};
/// Imports the window and generated layout global.
use crate::{
    AppWindow,
    TrackLayout,
};
/// Imports the component handle that reaches the window.
use slint::ComponentHandle;

/// What:
/// `row_offset_at` gives the distance from the top of the list to the top of the row at `position`.
/// Why:
/// the ring and the track menu are placed from the row's top,
/// and the Rust side asks for that position without measuring the rows again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rowOffsetAt = (position: number): number => published().tops[position] ?? 0;
/// ```
pub(crate) fn row_offset_at(position: usize) -> f32 {
    return published()
        .borrow()
        .tops
        .get(position)
        .copied()
        .unwrap_or(0.0);
}

/// What:
/// `row_height_at` gives the height of the row at `position`,
/// or the least track height before any layout is published.
/// Why:
/// the list keys scroll a ringed row into view by its top and height.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rowHeightAt = (position: number): number => published().heights[position] ?? 48;
/// ```
pub(crate) fn row_height_at(position: usize) -> f32 {
    return published()
        .borrow()
        .heights
        .get(position)
        .copied()
        .unwrap_or(48.0);
}

/// What:
/// `published_tops` copies the row tops of the whole list for the Rust side's own anchoring.
/// Why:
/// tests read where rows start without a window callback for every index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const publishedTops = (): number[] => published().tops.slice();
/// ```
pub(crate) fn published_tops() -> Vec<f32> {
    return published().borrow().tops.clone();
}

/// What:
/// `published_heights` copies the row heights of the whole list.
/// Why:
/// the window tests compare the drawn rows' heights with the measured ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const publishedHeights = (): number[] => published().heights.slice();
/// ```
#[cfg(test)]
pub(crate) fn published_heights() -> Vec<f32> {
    return published().borrow().heights.clone();
}

/// What:
/// `scroll_offset_for_published` gives the offset of a scroll request from the published row heights.
/// Why:
/// a scroll request brings a row to the top without copying the whole height list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scrollOffsetForPublished = (request: ScrollRequest, rows: ListRow[]): number =>
///   scrollOffsetForHeights(request, rows, published().heights);
/// ```
pub(crate) fn scroll_offset_for_published(
    request: ScrollRequest,
    rows: &[ListRow],
) -> f32 {
    let stored = published().borrow();
    return scroll_offset_for_heights(request, rows, &stored.heights);
}

/// What:
/// `pane_width_changed` recomputes the rows at the new pane width from their stored widths and keeps the top row in view.
/// Why:
/// a wider or narrower pane wraps names onto different lines,
/// so the row heights and tops change,
/// and the same row should stay at the top of the pane when the window is resized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paneWidthChanged(window: AppWindow, width: number): void {
///   const rows = readScreen().shownRows;
///   const oldTops = publishedTops();
///   const top = rowAtPx(oldTops, -window.trackLayout.scrollY);
///   republishLayoutForWidth(window, rows, width);
///   window.scrollOffset = publishedTops()[top] ?? 0;
///   window.scrollTick += 1;
/// }
/// ```
pub(crate) fn pane_width_changed(
    window: &AppWindow,
    width: f32,
) {
    let state = crate::ui_screen::read_screen();
    let rows: &[ListRow] = &state.shown_rows;
    let fold_layout = fold_layout_for(window);
    let already_measured: bool = {
        let stored = published().borrow();
        (stored.pane_width - width).abs() < 0.01 && stored.fold_layout == fold_layout
    };
    if already_measured && !rows.is_empty() {
        return;
    }
    // What:
    // `top_row` is the row that was at the top before the new geometry, or None when the view was at the top.
    // Why:
    // a row's top changes with the lines the narrower pane takes, and keeping the row keeps the listener's place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const topRow = rows.length ? rowAtPx(oldTops, -scrollY) : undefined;
    // ```
    let old_offset: f32 = (-window.global::<TrackLayout>().get_scroll_y()).max(0.0);
    let top_row: Option<usize> = {
        let stored = published().borrow();
        if rows.is_empty() || stored.tops.len() <= 1 {
            None
        } else {
            Some(row_at_px(&stored.tops, old_offset))
        }
    };
    republish_layout_for_width(window, rows, width);
    if let Some(index) = top_row {
        let new_offset: f32 = {
            let stored = published().borrow();
            top_of_px(&stored.tops, index)
        };
        window.set_scroll_offset(new_offset);
        window.set_scroll_tick(window.get_scroll_tick() + 1);
    }
    schedule_visible_cut_refresh(window);
}
