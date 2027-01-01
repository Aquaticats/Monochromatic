//! The kept widths,
//! geometry and refinement state of the track list.
//!
//! What:
//! `Published` holds the row tops and heights,
//! one width per text,
//! and the running exact-width refinement;
//! `update_widths` keeps those widths beside their rows.
//! Why:
//! a projection and a resize both read one stored copy of the list geometry,
//! and a resize compares stored widths instead of shaping names.

/// Imports the Slint component handle that reaches the window's layout global.
use slint::ComponentHandle;
/// Imports the single-threaded cell that holds the published layout.
use std::cell::RefCell;

/// Imports the width measurement,
/// line comparison and cut-flag helpers.
use super::track_line_measurer::{
    DEFAULT_ROW_LINE_FACTORS,
    RowLineFactors,
    TrackLineMeasurer,
    measure_playing_title_width,
    measure_row_widths,
};
/// Imports the fold's text insets and lying band.
use super::track_layout_fold::{
    FoldLayout,
    row_text_bounds,
};
/// Imports the width types and line comparison.
use super::track_lines::{
    LineStyle,
    RowTextWidths,
    current_row_position,
    estimate_row_widths,
    row_lines_from_widths,
};
/// Imports the window whose layout global the callbacks are installed on.
use crate::AppWindow;
/// Imports the generated track layout global.
use crate::TrackLayout;
/// Imports the plain track-list row type.
use crate::ui_screen_rows::ListRow;
/// Imports the row geometry calculations.
use crate::ui_screen_scroll::{
    RowLines,
    TrackTextMetrics,
    row_at_px,
    row_height_with_lines,
    top_of_px,
};

/// How many leading rows are refreshed before the pane has reported how many rows it built.
/// Why:
/// the first frame has no built row count yet,
/// and refreshing a few rows lets the first screen ask for its tooltips.
pub(crate) const ROWS_BEFORE_THE_PANE_REPORTS: usize = 4;
/// Most rows a list may hold before its first widths come from character counts instead of shaping.
/// Why:
/// shaping every name of a hundred thousand songs before the first frame is a pause a person sees.
pub(crate) const EXACT_WIDTH_LIMIT: usize = 2_000;
/// Rows whose exact widths one idle step measures.
/// Why:
/// a small batch keeps each step within a frame while the rest of the list fills in.
pub(crate) const REFINEMENT_BATCH_ROWS: usize = 512;
/// How long the list is shown before the first refinement step starts.
/// Why:
/// the first frame is drawn with the estimated widths before any background shaping
/// runs on the window thread.
pub(crate) const REFINEMENT_FIRST_DELAY_MS: u64 = 80;
/// Pause between refinement steps.
/// Why:
/// a pause yields the window thread to drawing and input between batches.
pub(crate) const REFINEMENT_NEXT_DELAY_MS: u64 = 8;

/// What:
/// `BoldTitleWidth` is the width of the playing row's bold title and which row it belongs to.
/// Why:
/// Inter's bold title is wider than the regular one (D218),
/// so the playing row needs one extra number until the desktop has Roboto Flex's grade.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BoldTitleWidth = { row: number; width: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct BoldTitleWidth {
    /// Position of the playing row in the shown rows.
    pub(crate) row: usize,
    /// One-line width of that row's title at weight 700.
    pub(crate) width: f32,
}

/// What:
/// `Published` holds the geometry of the whole track list that the window's callbacks answer from.
/// Why:
/// the pane builds only the rows on screen and asks for the row at a scroll offset,
/// for where a row starts,
/// and for the height and offset of the ringed or menu row;
/// one stored copy answers all of them.
pub(crate) struct Published {
    /// The distance from the top of the list to the top of every row,
    /// and one more entry for the end of the content.
    pub(crate) tops: Vec<f32>,
    /// The height of every row.
    pub(crate) heights: Vec<f32>,
    /// The pane width in logical pixels the geometry was measured at.
    pub(crate) pane_width: f32,
    /// The fold's text insets and lying band the geometry was computed with.
    pub(crate) fold_layout: FoldLayout,
    /// The text sizes the stored widths were measured at,
    /// or None before any measurement.
    pub(crate) style: Option<LineStyle>,
    /// The line-height factors the drawn texts use at those sizes.
    pub(crate) factors: RowLineFactors,
    /// One-line widths of every row's title and supporting line,
    /// beside the rows and without copies of the texts.
    pub(crate) widths: Vec<RowTextWidths>,
    /// Whether each stored width is exact rather than a character-count estimate.
    pub(crate) exact_widths: Vec<bool>,
    /// The running exact-width measurement of a large list,
    /// or None once every row has its exact width.
    pub(crate) refinement: Option<Refinement>,
    /// Identifies the current refinement so a timer from an older list does nothing.
    pub(crate) refinement_epoch: u64,
    /// Whether a refinement timer is already scheduled for this epoch.
    pub(crate) refinement_timer_running: bool,
    /// The playing row's bold title width,
    /// or None when no row plays.
    pub(crate) bold_title: Option<BoldTitleWidth>,
}

/// What:
/// `Refinement` measures the exact widths of a large list in batches after its first frame.
/// Why:
/// the rows far from view show character-count estimates until nobody waits for them.
pub(crate) struct Refinement {
    /// Position of the next row whose exact width is measured.
    pub(crate) next: usize,
    /// The shaping context shared by the batches.
    pub(crate) measurer: TrackLineMeasurer,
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
        fold_layout: FoldLayout::default(),
        style: None,
        factors: DEFAULT_ROW_LINE_FACTORS,
        widths: Vec::new(),
        exact_widths: Vec::new(),
        refinement: None,
        refinement_epoch: 0,
        refinement_timer_running: false,
        bold_title: None,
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
pub(crate) fn published() -> &'static RefCell<Published> {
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
/// `write_layout_to_window` writes the stored factors and total height to the window and bumps the generation.
/// Why:
/// both a projection and a resize publish the same geometry to the pane,
/// so the pane asks again for its first row.
pub(crate) fn write_layout_to_window(window: &AppWindow) {
    let (total, factors): (f32, RowLineFactors) = {
        let stored = published().borrow();
        (stored.tops.last().copied().unwrap_or(0.0), stored.factors)
    };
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
}

/// What:
/// `recompute_geometry` fills the stored row heights and tops in place from the stored widths.
/// Why:
/// a resize compares numbers and adds heights without allocating new vectors or shaping names.
pub(crate) fn recompute_geometry(
    stored: &mut Published,
    rows: &[ListRow],
    metrics: &TrackTextMetrics,
) {
    let text_width: f32 = stored.fold_layout.text_width(stored.pane_width);
    stored.heights.clear();
    stored.tops.clear();
    stored.tops.reserve(rows.len() + 1);
    let mut top: f32 = 0.0;
    stored.tops.push(top);
    // What:
    // `texts` holds each row's text top and bottom while a lying band needs the rows that touch it.
    // Why:
    // the hop measures glyphs,
    // and moving rows without reshaping names keeps a fold that moves cheap on a long list.
    let mut texts: Option<Vec<(f32, f32)>> = match stored.fold_layout.band {
        Some(_) => Some(Vec::with_capacity(rows.len())),
        None => None,
    };
    for (index, row) in rows.iter().enumerate() {
        let widths: RowTextWidths = stored.widths[index];
        let bold_title: Option<f32> = match stored.bold_title {
            Some(bold) if bold.row == index && row.current => Some(bold.width),
            _ => None,
        };
        let lines: RowLines = row_lines_from_widths(row, widths, bold_title, text_width);
        let height: f32 = row_height_with_lines(row, lines, metrics);
        if let Some(bounds) = texts.as_mut() {
            bounds.push(row_text_bounds(row, lines, metrics, height, top));
        }
        top += height;
        stored.heights.push(height);
        stored.tops.push(top);
    }
    if let (Some(band), Some(bounds)) = (stored.fold_layout.band, texts)
        && let Some((insert_before, height)) = music_player::fold::tabletop_row_hop(&bounds, band)
    {
        for row_top in stored.tops.iter_mut().skip(insert_before) {
            *row_top += height;
        }
    }
}

/// What:
/// `update_widths` keeps each text's width beside its row and measures only new or changed texts.
/// Why:
/// a projection repeats the same names at the same text size,
/// and a resize changes neither text nor size,
/// so only a changed name or a changed text size pays for shaping;
/// a large list shows character-count estimates first and fills exact widths in while nobody waits.
pub(crate) fn update_widths(
    stored: &mut Published,
    rows: &[ListRow],
    previous_rows: Option<&[ListRow]>,
    metrics: &TrackTextMetrics,
    measurer_slot: &mut Option<TrackLineMeasurer>,
) {
    let style: LineStyle = LineStyle::of(metrics);
    let style_changed: bool = stored.style != Some(style);
    let length_changed: bool = stored.widths.len() != rows.len();
    if style_changed {
        let measurer: &mut TrackLineMeasurer =
            measurer_slot.get_or_insert_with(TrackLineMeasurer::new);
        stored.factors = measurer.line_factors(metrics);
        stored.style = Some(style);
        stored.bold_title = None;
        stored.refinement = None;
        stored.refinement_epoch = stored.refinement_epoch.wrapping_add(1);
    }
    if length_changed {
        stored.widths.resize(rows.len(), RowTextWidths::default());
        stored.exact_widths.resize(rows.len(), false);
    }
    let large: bool = rows.len() > EXACT_WIDTH_LIMIT;
    let mut changed_count: usize = 0;
    if large
        && !style_changed
        && !length_changed
        && let Some(previous) = previous_rows
    {
        for (index, row) in rows.iter().enumerate() {
            let changed: bool = match previous.get(index) {
                Some(old_row) => {
                    old_row.kind != row.kind
                        || old_row.title != row.title
                        || old_row.supporting != row.supporting
                }
                None => true,
            };
            if changed {
                changed_count += 1;
            }
        }
    }
    let defer_all: bool = large && (style_changed || length_changed);
    let defer_changed: bool =
        large && !style_changed && !length_changed && changed_count > EXACT_WIDTH_LIMIT;
    let defer: bool = defer_all || defer_changed;
    if defer {
        for (index, row) in rows.iter().enumerate() {
            stored.widths[index] = estimate_row_widths(row, metrics);
            stored.exact_widths[index] = false;
        }
        stored.refinement_epoch = stored.refinement_epoch.wrapping_add(1);
        stored.refinement_timer_running = false;
        let _measurer: &mut TrackLineMeasurer =
            measurer_slot.get_or_insert_with(TrackLineMeasurer::new);
    } else if style_changed || length_changed {
        stored.refinement = None;
        stored.refinement_timer_running = false;
        stored.refinement_epoch = stored.refinement_epoch.wrapping_add(1);
        let measurer: &mut TrackLineMeasurer =
            measurer_slot.get_or_insert_with(TrackLineMeasurer::new);
        for (index, row) in rows.iter().enumerate() {
            stored.widths[index] = measure_row_widths(measurer, row, metrics);
            stored.exact_widths[index] = true;
        }
    } else if let Some(previous) = previous_rows {
        for (index, row) in rows.iter().enumerate() {
            let changed: bool = match previous.get(index) {
                Some(old_row) => {
                    old_row.kind != row.kind
                        || old_row.title != row.title
                        || old_row.supporting != row.supporting
                }
                None => true,
            };
            if !changed {
                continue;
            }
            let measurer: &mut TrackLineMeasurer =
                measurer_slot.get_or_insert_with(TrackLineMeasurer::new);
            stored.widths[index] = measure_row_widths(measurer, row, metrics);
            stored.exact_widths[index] = true;
        }
    }
    let current_position: Option<usize> = current_row_position(rows);
    match current_position {
        Some(index) => {
            let row: &ListRow = &rows[index];
            let previous_row: Option<&ListRow> = match previous_rows {
                Some(previous) => previous.get(index),
                None => None,
            };
            let title_changed: bool = match previous_row {
                Some(old_row) => old_row.kind != row.kind || old_row.title != row.title,
                None => false,
            };
            let reusable: bool = stored.style == Some(style)
                && !style_changed
                && !length_changed
                && !title_changed
                && matches!(stored.bold_title, Some(bold) if bold.row == index);
            if !reusable {
                let measurer: &mut TrackLineMeasurer =
                    measurer_slot.get_or_insert_with(TrackLineMeasurer::new);
                let width: f32 = measure_playing_title_width(measurer, row.title.as_str(), metrics);
                stored.bold_title = Some(BoldTitleWidth {
                    row: index,
                    width,
                });
            }
        }
        None => {
            stored.bold_title = None;
        }
    }
    if defer {
        let measurer: TrackLineMeasurer =
            measurer_slot.take().unwrap_or_else(TrackLineMeasurer::new);
        stored.refinement = Some(Refinement {
            next: 0,
            measurer,
        });
    }
}

/// What:
/// `top_row_and_delta` gives the row at a scroll offset and how far into that row the offset sits.
/// Why:
/// a projection that scrolls nowhere keeps the listener on the same row without copying the row tops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const topRowAndDelta = (offset: number): [number, number] | null => { ... };
/// ```
pub(crate) fn top_row_and_delta(offset: f32) -> Option<(usize, f32)> {
    let stored = published().borrow();
    if stored.tops.len() <= 1 {
        return None;
    }
    let scroll: f32 = offset.max(0.0);
    let top: usize = row_at_px(&stored.tops, scroll);
    let top_offset: f32 = stored.tops.get(top).copied().unwrap_or(0.0);
    return Some((top, scroll - top_offset));
}
