//! The published row layout of the track list:
//! where every row of the whole list starts,
//! handed to the window so its pane builds only the rows on screen.
//!
//! What:
//! `publish_track_layout` measures the lines each row's names wrap onto,
//! gives Slint the line-height factors they are drawn at,
//! and stores the row tops and heights the two layout callbacks answer from.
//! Why:
//! the list can hold a whole library's worth of rows while the pane builds a screenful,
//! and a row's height follows the lines its title and second line take,
//! so the layout crosses as plain numbers instead of a window model,
//! and the probes cost no copy of the list.

/// What:
///      `use std::cell::RefCell;`.
///  The single-threaded mutable cell that lets the layout callbacks answer from memory.
/// Why:
///       The tops belong to the window thread,
///  so a lock would add only a failure path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const published = { value: { tops: [], heights: [], paneWidth: 0 } };
/// ```
use std::cell::RefCell;

/// What:
///      `use slint::ComponentHandle;`.
///  The trait that gives a window handle its generated `global::<T>()` accessor.
/// Why:
///       `publish_track_layout` reaches the window's `TrackLayout` global through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent: the global is part of the generated component
/// ```
use slint::ComponentHandle;

/// Imports the name line measurement that uses Slint's fonts.
use super::track_lines::{
    RowLineFactors,
    measure_row_lines,
};
/// Imports the window whose layout global the row tops are published to.
use crate::AppWindow;
/// Imports the generated track layout global that the callbacks are installed on.
use crate::TrackLayout;
/// Imports the row type whose names give the row lines.
use crate::ui_screen_rows::ListRow;
/// Imports the geometry calculations of the track list.
use crate::ui_screen_scroll::{
    RowLines,
    TrackTextMetrics,
    row_at_px,
    row_heights_with_lines,
    row_tops_with_lines,
    text_height_px,
    top_of_px,
    track_text_metrics,
};

/// Width of the window at and above which the unfolded two-pane layout is used,
/// matching `unfold-width` in `ui/app_window.slint`.
const UNFOLD_WIDTH_PX: f32 = 600.0;

/// What:
/// `FoldLayout` holds what the fold answer adds to the track list geometry.
/// Why:
/// a fold that moves can change the text width and the tabletop band without changing the pane width,
/// so the published state must remember these to measure again.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct FoldLayout {
    /// Distance row text keeps from the pane's start edge,
    /// in logical pixels.
    start_inset: f32,
    /// Distance row text keeps from the pane's end edge,
    /// in logical pixels.
    end_inset: f32,
    /// The lying fold's band in the track list's own pixels,
    /// or None.
    band: Option<(f32, f32)>,
}

/// What:
/// `Published` holds the geometry of the whole track list that the window's callbacks answer from.
/// Why:
/// the pane builds only the rows on screen and asks for the row at a scroll offset,
/// for where a row starts,
/// and for the height and offset of the ringed or menu row;
/// one stored copy answers all of them.
struct Published {
    /// The distance from the top of the list to the top of every row,
    /// and one more entry for the end of the content.
    tops: Vec<f32>,
    /// The height of every row.
    heights: Vec<f32>,
    /// The pane width in logical pixels the geometry was measured at.
    pane_width: f32,
    /// The fold layout the geometry was measured with.
    fold_layout: FoldLayout,
}

thread_local! {
    /// What:
    /// the geometry of the whole track list the window shows.
    /// Why:
    /// the pane's pure callbacks must answer from plain memory,
    /// and the window's own model would cost a copy of the row per probe.
    static PUBLISHED: &'static RefCell<Published> = Box::leak(Box::new(RefCell::new(Published {
        tops: Vec::new(),
        heights: Vec::new(),
        pane_width: 0.0,
        fold_layout: FoldLayout {
            start_inset: 0.0,
            end_inset: 0.0,
            band: None,
        },
    })));
}

/// What:
/// `published` returns this thread's published layout cell.
/// Why:
/// the callbacks and the ring code read it for every probe,
/// so they borrow it directly instead of copying the whole vector.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const published = (): Cell<Published> => PUBLISHED;
/// ```
fn published() -> &'static RefCell<Published> {
    return PUBLISHED.with(Clone::clone);
}

/// What:
/// `row_at_offset` answers the layout's question which row sits at a scroll offset.
/// Why:
/// the pane builds only the rows on screen,
/// and asks through this callback that answers from the published row tops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rowAtOffset = (offset: number, _generation: number): number =>
///   rowAtPx(published().tops, offset);
/// ```
fn row_at_offset(
    offset: f32,
    _generation: i32,
) -> i32 {
    return i32::try_from(row_at_px(&published().borrow().tops, offset)).unwrap_or(i32::MAX);
}

/// What:
/// `top_of_row` answers the layout's question where a row starts.
/// Why:
/// the pane places each row it builds from the published row tops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const topOfRow = (index: number, _generation: number): number =>
///   topOfPx(published().tops, index);
/// ```
fn top_of_row(
    index: i32,
    _generation: i32,
) -> f32 {
    return top_of_px(
        &published().borrow().tops,
        usize::try_from(index).unwrap_or(0),
    );
}

/// What:
/// `active_pane_width` gives the logical width of the track pane that is on screen.
/// Why:
/// the folded layout gives the list the whole window,
/// while the unfolded right pane takes half of it,
/// and a name's line count depends on which width it is drawn at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const activePaneWidth = (window: AppWindow): number => {
///   const logical = window.size().width / window.scaleFactor();
///   return logical >= 600 ? logical / 2 : logical;
/// };
/// ```
pub(crate) fn active_pane_width(window: &AppWindow) -> f32 {
    let logical_width: f32 = window.window().size().width as f32 / window.window().scale_factor();
    let logical_height: f32 = window.window().size().height as f32 / window.window().scale_factor();
    let answer = crate::ui_fold::answer_of(window);
    let split: f32 = music_player::fold::pane_split_x(
        &answer,
        logical_width,
        logical_height,
        logical_width / 2.0,
    );
    return if logical_width >= UNFOLD_WIDTH_PX {
        logical_width - split
    } else {
        logical_width
    };
}

/// What:
/// `fold_layout_for` reads the window's fold answer into the track list's insets and band.
/// Why:
/// the list measures wrapped lines with the inset the pane draws,
/// and moves rows out of a lying fold's band in the list's own coordinates.
fn fold_layout_for(window: &AppWindow) -> FoldLayout {
    let logical_width: f32 = window.window().size().width as f32 / window.window().scale_factor();
    let logical_height: f32 = window.window().size().height as f32 / window.window().scale_factor();
    let answer = crate::ui_fold::answer_of(window);
    let start_inset: f32 = if logical_width >= UNFOLD_WIDTH_PX {
        music_player::fold::upright_crease(&answer, logical_width, logical_height)
            .map(|fold| return music_player::fold::crease_half_clearance(&fold))
            .unwrap_or(0.0)
    } else {
        0.0
    };
    let pane_top: f32 = window.get_track_pane_top();
    let band: Option<(f32, f32)> =
        music_player::fold::lying_band(&answer, logical_width, logical_height)
            .map(|(top, bottom)| return (top - pane_top, bottom - pane_top));
    return FoldLayout {
        start_inset,
        end_inset: 0.0,
        band,
    };
}

/// What:
/// `row_text_bounds` gives each row's text top and bottom in the track list's own pixels.
/// Why:
/// E3 and Android's tabletop rule measure where a row's glyphs lie,
/// not its box,
/// so the first row whose text touches the band is the one that hops with those after it.
fn row_text_bounds(
    rows: &[ListRow],
    lines: &[RowLines],
    metrics: &TrackTextMetrics,
    heights: &[f32],
    tops: &[f32],
) -> Vec<(f32, f32)> {
    let mut bounds: Vec<(f32, f32)> = Vec::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        let row_lines: RowLines = lines.get(index).copied().unwrap_or(RowLines {
            title: 1,
            supporting: u8::from(!row.supporting.is_empty()),
            title_cut: false,
            supporting_cut: false,
        });
        let base_top: f32 = tops.get(index).copied().unwrap_or(0.0);
        let row_height: f32 = heights.get(index).copied().unwrap_or(0.0);
        if row.kind == 1 {
            let name_height: f32 = text_height_px(row_lines.title.max(1), metrics.label_line);
            let count_height: f32 = if row.supporting.is_empty() {
                0.0
            } else {
                text_height_px(row_lines.supporting.max(1), metrics.small_line)
            };
            let text_top: f32 = base_top + 16.0;
            let text_bottom: f32 = text_top
                + name_height
                + if row.supporting.is_empty() {
                    0.0
                } else {
                    2.0 + count_height
                };
            bounds.push((text_top, text_bottom));
            continue;
        }
        let title_height: f32 = text_height_px(row_lines.title.max(1), metrics.title_line);
        let supporting_height: f32 = if row.supporting.is_empty() {
            0.0
        } else {
            text_height_px(row_lines.supporting.max(1), metrics.small_line)
        };
        if row.supporting.is_empty() && row_lines.title <= 1 {
            let text_top: f32 = base_top + (row_height - title_height) / 2.0;
            bounds.push((text_top, text_top + title_height));
        } else {
            let text_top: f32 = base_top + 12.0;
            let text_bottom: f32 = text_top
                + title_height
                + if row.supporting.is_empty() {
                    0.0
                } else {
                    2.0 + supporting_height
                };
            bounds.push((text_top, text_bottom));
        }
    }
    return bounds;
}

/// What:
/// `publish_track_layout` measures the whole track list at `pane_width` and gives its geometry to the window.
/// Why:
/// the pane builds only the rows that are on screen,
/// so it needs where every row starts,
/// how tall the content is,
/// and the factors its texts draw their lines at.
/// The callbacks are installed on the first call,
/// and each call bumps the generation so a pane asks again after the rows changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function publishTrackLayout(win: AppWindow, rows: ListRow[], paneWidth: number): void {
///   const { lines, factors } = measureRowLines(rows, trackTextMetrics(), paneWidth);
///   ...
/// }
/// ```
pub(crate) fn publish_track_layout(
    window: &AppWindow,
    rows: &[ListRow],
    pane_width: f32,
) -> Vec<RowLines> {
    let metrics: TrackTextMetrics = track_text_metrics();
    let fold_layout: FoldLayout = fold_layout_for(window);
    let text_width: f32 = (pane_width
        - fold_layout.start_inset.max(16.0)
        - fold_layout.end_inset.max(16.0))
        .max(0.0);
    let (lines, factors): (Vec<RowLines>, RowLineFactors) =
        measure_row_lines(rows, &metrics, text_width);
    let base_tops: Vec<f32> = row_tops_with_lines(rows, &lines, &metrics);
    let heights: Vec<f32> = row_heights_with_lines(rows, &lines, &metrics);
    let tops: Vec<f32> = if let Some(band) = fold_layout.band {
        let texts: Vec<(f32, f32)> = row_text_bounds(rows, &lines, &metrics, &heights, &base_tops);
        match music_player::fold::tabletop_row_hop(&texts, band) {
            Some((insert_before, height)) => {
                music_player::fold::apply_tabletop_hop(&base_tops, insert_before, height)
            }
            None => base_tops,
        }
    } else {
        base_tops
    };
    let total: f32 = tops.last().copied().unwrap_or(0.0);
    {
        let mut stored = published().borrow_mut();
        stored.tops = tops;
        stored.heights = heights;
        stored.pane_width = pane_width;
        stored.fold_layout = fold_layout;
    }
    let layout = window.global::<TrackLayout>();
    if !layout.get_wired() {
        layout.on_row_at(row_at_offset);
        layout.on_top_of(top_of_row);
        layout.set_wired(true);
        tracing::debug!("the track layout callbacks are installed");
    }
    layout.set_title_line_factor(factors.title);
    layout.set_small_line_factor(factors.small);
    layout.set_label_line_factor(factors.label);
    layout.set_total_height(total);
    layout.set_generation(layout.get_generation().wrapping_add(1));
    tracing::debug!(
        rows = rows.len(),
        total_height = total,
        pane_width,
        "the track layout was published"
    );
    return lines;
}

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
/// a text-size change and a width change read where the top row is before measuring again,
/// and the window's callbacks answer only one offset at a time.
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
/// a pending scroll request lands on a row's top,
/// and the projection reads it from these heights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const publishedHeights = (): number[] => published().heights.slice();
/// ```
pub(crate) fn published_heights() -> Vec<f32> {
    return published().borrow().heights.clone();
}

/// What:
/// `pane_width_changed` measures the rows again at the new pane width and keeps the top row in view.
/// Why:
/// a wider or narrower pane wraps names onto different lines,
/// so the row heights and tops change,
/// and the same row should stay at the top of the pane when the window is resized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paneWidthChanged(window: AppWindow, width: number): void {
///   const rows = readScreen().shownRows.slice();
///   const oldTops = publishedTops();
///   const top = rowAtPx(oldTops, -window.trackLayout.scrollY);
///   publishTrackLayout(window, rows, width);
///   window.scrollOffset = publishedTops()[top] ?? 0;
///   window.scrollTick += 1;
/// }
/// ```
pub(crate) fn pane_width_changed(
    window: &AppWindow,
    width: f32,
) {
    let rows: Vec<ListRow> = crate::ui_screen::read_state(|state| return state.shown_rows.clone());
    let fold_layout: FoldLayout = fold_layout_for(window);
    let already_measured: bool = {
        let held = published().borrow();
        (held.pane_width - width).abs() < 0.01 && held.fold_layout == fold_layout
    };
    if already_measured && !rows.is_empty() {
        return;
    }
    let old_tops: Vec<f32> = published().borrow().tops.clone();
    // What:
    // `top_row` is the row that was at the top before the new measurement, or None when the view was at the top.
    // Why:
    // a row's top changes with the lines the narrower pane takes, and keeping the row keeps the listener's place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const topRow = rows.length ? rowAtPx(oldTops, -scrollY) : undefined;
    // ```
    let top_row: Option<usize> = if rows.is_empty() || old_tops.len() <= 1 {
        None
    } else {
        let offset: f32 = -window.global::<TrackLayout>().get_scroll_y();
        Some(row_at_px(&old_tops, offset.max(0.0)))
    };
    let lines: Vec<RowLines> = publish_track_layout(window, &rows, width);
    let updated_rows = crate::ui_screen::track_rows_with_lines(&rows, &lines);
    window.set_track_rows(crate::ui_screen::rows_in_the_shown_model(
        window.get_track_rows(),
        updated_rows,
    ));
    if let Some(index) = top_row {
        let new_tops: Vec<f32> = published().borrow().tops.clone();
        let new_offset: f32 = top_of_px(&new_tops, index);
        window.set_scroll_offset(new_offset);
        window.set_scroll_tick(window.get_scroll_tick() + 1);
    }
}
