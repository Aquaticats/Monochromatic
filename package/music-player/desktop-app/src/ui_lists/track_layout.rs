//! The published row layout of the track list:
//! where every row of the whole list starts,
//! handed to the window so its pane builds only the rows on screen.
//!
//! What:
//! `publish_track_layout` keeps one width per text beside the rows,
//! turns those widths into each row's lines and heights at the pane width,
//! gives Slint the line-height factors they are drawn at,
//! and stores the row tops and heights the two layout callbacks answer from.
//! Why:
//! the list can hold a whole library's worth of rows while the pane builds a screenful,
//! and a row's height follows the lines its title and second line take,
//! so a resize compares stored widths and adds heights instead of shaping every name again,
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
///      `use slint::{ComponentHandle, Model};`.
///  The traits that reach the window's generated globals and read or replace model rows.
/// Why:
///       `publish_track_layout` writes the `TrackLayout` global,
///  and the visible-row refresh touches only the rows the pane built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent: the global is part of the generated component
/// ```
use slint::{
    ComponentHandle,
    Model,
};

/// Imports the width measurement,
/// line comparison and cut-flag helpers that use Slint's fonts.
use super::track_lines::{
    DEFAULT_ROW_LINE_FACTORS,
    LineStyle,
    RowLineFactors,
    RowTextWidths,
    TrackLineMeasurer,
    add_cut_flags,
    estimate_width,
    measure_playing_title_width,
    measure_row_widths,
    row_lines_from_widths,
    text_width_for_pane,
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
    ScrollRequest,
    TrackTextMetrics,
    row_at_px,
    row_height_with_lines,
    scroll_offset_for_heights,
    top_of_px,
    track_text_metrics,
};

/// Width of the window at and above which the unfolded two-pane layout is used,
/// matching `unfold-width` in `ui/app_window.slint`.
const UNFOLD_WIDTH_PX: f32 = 600.0;
/// How many leading rows are refreshed before the pane has reported how many rows it built.
/// Why:
/// the first frame has no built row count yet,
/// and refreshing a few rows lets the first screen ask for its tooltips.
const ROWS_BEFORE_THE_PANE_REPORTS: usize = 4;
/// Most rows a list may hold before its first widths come from character counts instead of shaping.
/// Why:
/// shaping every name of a hundred thousand songs before the first frame is a pause a person sees.
const EXACT_WIDTH_LIMIT: usize = 2_000;
/// Rows whose exact widths one idle step measures.
/// Why:
/// a small batch keeps each step within a frame while the rest of the list fills in.
const REFINEMENT_BATCH_ROWS: usize = 512;
/// How long the list is shown before the first refinement step starts.
/// Why:
/// the first frame is drawn with the estimated widths before any background shaping
/// runs on the window thread.
const REFINEMENT_FIRST_DELAY_MS: u64 = 80;
/// Pause between refinement steps.
/// Why:
/// a pause yields the window thread to drawing and input between batches.
const REFINEMENT_NEXT_DELAY_MS: u64 = 8;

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
struct BoldTitleWidth {
    /// Position of the playing row in the shown rows.
    row: usize,
    /// One-line width of that row's title at weight 700.
    width: f32,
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
    /// The text sizes the stored widths were measured at,
    /// or None before any measurement.
    style: Option<LineStyle>,
    /// The line-height factors the drawn texts use at those sizes.
    factors: RowLineFactors,
    /// One-line widths of every row's title and supporting line,
    /// beside the rows and without copies of the texts.
    widths: Vec<RowTextWidths>,
    /// Whether each stored width is exact rather than a character-count estimate.
    exact_widths: Vec<bool>,
    /// The running exact-width measurement of a large list,
    /// or None once every row has its exact width.
    refinement: Option<Refinement>,
    /// Identifies the current refinement so a timer from an older list does nothing.
    refinement_epoch: u64,
    /// Whether a refinement timer is already scheduled for this epoch.
    refinement_timer_running: bool,
    /// The playing row's bold title width,
    /// or None when no row plays.
    bold_title: Option<BoldTitleWidth>,
}

/// What:
/// `Refinement` measures the exact widths of a large list in batches after its first frame.
/// Why:
/// the rows far from view show character-count estimates until nobody waits for them.
struct Refinement {
    /// Position of the next row whose exact width is measured.
    next: usize,
    /// The shaping context shared by the batches.
    measurer: TrackLineMeasurer,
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
    let logical: f32 = window.window().size().width as f32 / window.window().scale_factor();
    return if logical >= UNFOLD_WIDTH_PX {
        logical / 2.0
    } else {
        logical
    };
}

/// What:
/// `write_layout_to_window` writes the stored factors and total height to the window and bumps the generation.
/// Why:
/// both a projection and a resize publish the same geometry to the pane,
/// so the pane asks again for its first row.
fn write_layout_to_window(window: &AppWindow) {
    let (total, factors): (f32, RowLineFactors) = {
        let stored = published().borrow();
        (
            stored.tops.last().copied().unwrap_or(0.0),
            stored.factors,
        )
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
fn recompute_geometry(
    stored: &mut Published,
    rows: &[ListRow],
    metrics: &TrackTextMetrics,
) {
    let text_width: f32 = text_width_for_pane(stored.pane_width);
    stored.heights.clear();
    stored.tops.clear();
    stored.tops.reserve(rows.len() + 1);
    let mut top: f32 = 0.0;
    stored.tops.push(top);
    for (index, row) in rows.iter().enumerate() {
        let widths: RowTextWidths = stored.widths[index];
        let bold_title: Option<f32> = match stored.bold_title {
            Some(bold) if bold.row == index && row.current => Some(bold.width),
            _ => None,
        };
        let lines: RowLines = row_lines_from_widths(row, widths, bold_title, text_width);
        let height: f32 = row_height_with_lines(row, lines, metrics);
        top += height;
        stored.heights.push(height);
        stored.tops.push(top);
    }
}

/// What:
/// `current_row_position` finds the shown row that is the playing row.
/// Why:
/// the bold title width belongs to that one row.
fn current_row_position(rows: &[ListRow]) -> Option<usize> {
    for (index, row) in rows.iter().enumerate() {
        if row.current {
            return Some(index);
        }
    }
    return None;
}

/// What:
/// `estimate_row_widths` gives a row's rough widths from the lengths of its texts.
/// Why:
/// a large list shows its first frame with these estimates before exact shaping fills them in.
fn estimate_row_widths(
    row: &ListRow,
    metrics: &TrackTextMetrics,
) -> RowTextWidths {
    let heading: bool = row.kind == 1;
    let title_size: f32 = if heading {
        metrics.label_size
    } else {
        metrics.title_size
    };
    let title: f32 = estimate_width(row.title.as_str(), title_size);
    let supporting: f32 = if row.supporting.is_empty() {
        0.0
    } else {
        estimate_width(row.supporting.as_str(), metrics.small_size)
    };
    return RowTextWidths {
        title,
        supporting,
    };
}

/// What:
/// `update_widths` keeps each text's width beside its row and measures only new or changed texts.
/// Why:
/// a projection repeats the same names at the same text size,
/// and a resize changes neither text nor size,
/// so only a changed name or a changed text size pays for shaping;
/// a large list shows character-count estimates first and fills exact widths in while nobody waits.
fn update_widths(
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
    let defer_changed: bool = large
        && !style_changed
        && !length_changed
        && changed_count > EXACT_WIDTH_LIMIT;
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
        let measurer: TrackLineMeasurer = measurer_slot
            .take()
            .unwrap_or_else(TrackLineMeasurer::new);
        stored.refinement = Some(Refinement {
            next: 0,
            measurer,
        });
    }
}

/// What:
/// `publish_track_layout` measures any new name widths,
/// computes every row's lines and heights at `pane_width`,
/// and gives the geometry and line-height factors to the window.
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
/// function publishTrackLayout(win: AppWindow, rows: ListRow[], previousRows: ListRow[] | null, paneWidth: number): RowLines[]
/// ```
pub(crate) fn publish_track_layout(
    window: &AppWindow,
    rows: &[ListRow],
    previous_rows: Option<&[ListRow]>,
    pane_width: f32,
) -> Vec<RowLines> {
    let metrics: TrackTextMetrics = track_text_metrics();
    let mut measurer_slot: Option<TrackLineMeasurer> = None;
    let mut lines: Vec<RowLines> = Vec::with_capacity(rows.len());
    {
        let mut stored = published().borrow_mut();
        update_widths(
            &mut stored,
            rows,
            previous_rows,
            &metrics,
            &mut measurer_slot,
        );
        stored.pane_width = pane_width;
        recompute_geometry(&mut stored, rows, &metrics);
        let text_width: f32 = text_width_for_pane(pane_width);
        for (index, row) in rows.iter().enumerate() {
            let widths: RowTextWidths = stored.widths[index];
            let bold_title: Option<f32> = match stored.bold_title {
                Some(bold) if bold.row == index && row.current => Some(bold.width),
                _ => None,
            };
            lines.push(row_lines_from_widths(row, widths, bold_title, text_width));
        }
    }
    write_layout_to_window(window);
    {
        let stored = published().borrow();
        tracing::debug!(
            rows = rows.len(),
            total_height = stored.tops.last().copied().unwrap_or(0.0),
            pane_width,
            "the track layout was published"
        );
    }
    schedule_refinement(window, REFINEMENT_FIRST_DELAY_MS);
    return lines;
}

/// What:
/// `republish_layout_for_width` recomputes heights and tops at a new pane width from the stored widths.
/// Why:
/// a resize changes no text and no text size,
/// so it compares numbers and adds heights and shapes nothing for the whole list.
fn republish_layout_for_width(
    window: &AppWindow,
    rows: &[ListRow],
    pane_width: f32,
) {
    let metrics: TrackTextMetrics = track_text_metrics();
    let needs_measurement: bool = {
        let stored = published().borrow();
        stored.style != Some(LineStyle::of(&metrics)) || stored.widths.len() != rows.len()
    };
    if needs_measurement {
        let _lines: Vec<RowLines> = publish_track_layout(window, rows, None, pane_width);
        return;
    }
    {
        let mut stored = published().borrow_mut();
        stored.pane_width = pane_width;
        recompute_geometry(&mut stored, rows, &metrics);
    }
    write_layout_to_window(window);
    {
        let stored = published().borrow();
        tracing::debug!(
            rows = rows.len(),
            total_height = stored.tops.last().copied().unwrap_or(0.0),
            pane_width,
            "the track layout was republished for a new width"
        );
    }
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
/// `visible_row_range` gives the first visible row at `offset` and how many rows fill the pane.
/// Why:
/// only the rows in view ask Parley whether their second line was cut off.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const visibleRowRange = (window: AppWindow, rowCount: number, offset: number): [number, number] => { ... };
/// ```
pub(crate) fn visible_row_range(
    window: &AppWindow,
    row_count: usize,
    offset: f32,
) -> (usize, usize) {
    if row_count == 0 {
        return (0, 0);
    }
    let first: usize = {
        let stored = published().borrow();
        if stored.tops.len() <= 1 {
            0
        } else {
            row_at_px(&stored.tops, offset.max(0.0))
        }
    };
    let built: usize = usize::try_from(window.global::<TrackLayout>().get_built_rows())
        .unwrap_or(0)
        .max(ROWS_BEFORE_THE_PANE_REPORTS);
    let count: usize = built.min(row_count.saturating_sub(first));
    return (first, count);
}

/// What:
/// `refresh_visible_rows` fills the tooltip cut flags and wrapped marker of the rows in view in the window's model.
/// Why:
/// whether a second line was cut needs Parley's line breaking,
/// and only a row in view shows a tooltip;
/// the rest of the list keeps its numbers without being shaped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refreshVisibleRows(window: AppWindow, rows: ListRow[], first: number, count: number): void { ... }
/// ```
pub(crate) fn refresh_visible_rows(
    window: &AppWindow,
    rows: &[ListRow],
    first: usize,
    count: usize,
) {
    refresh_visible_rows_mode(window, rows, first, count, true);
}

/// What:
/// `refresh_visible_rows_mode` updates the visible rows' wrapped marker and,
/// when `include_cuts`,
/// their tooltip cut flags.
/// Why:
/// a resize keeps its immediate cost to comparing stored widths,
/// and asks Parley for the tooltip cut flags after an idle pause instead.
fn refresh_visible_rows_mode(
    window: &AppWindow,
    rows: &[ListRow],
    first: usize,
    count: usize,
    include_cuts: bool,
) {
    if rows.is_empty() || count == 0 {
        return;
    }
    let start: usize = first.min(rows.len());
    let end: usize = start.saturating_add(count).min(rows.len());
    let metrics: TrackTextMetrics = track_text_metrics();
    let style: LineStyle = LineStyle::of(&metrics);
    let mut visible: Vec<(usize, RowLines)> = Vec::with_capacity(end - start);
    let mut measurer_slot: Option<TrackLineMeasurer> = None;
    {
        let stored = published().borrow();
        if stored.style != Some(style) || stored.widths.len() != rows.len() {
            return;
        }
        let text_width: f32 = text_width_for_pane(stored.pane_width);
        for (index, row) in rows.iter().enumerate().take(end).skip(start) {
            let widths: RowTextWidths = stored.widths[index];
            let bold_title: Option<f32> = match stored.bold_title {
                Some(bold) if bold.row == index && row.current => Some(bold.width),
                _ => None,
            };
            let mut lines: RowLines =
                row_lines_from_widths(row, widths, bold_title, text_width);
            if include_cuts && (lines.title >= 2 || lines.supporting >= 2) {
                let measurer: &mut TrackLineMeasurer =
                    measurer_slot.get_or_insert_with(TrackLineMeasurer::new);
                add_cut_flags(measurer, row, &metrics, text_width, &mut lines);
            }
            visible.push((index, lines));
        }
    }
    let model = window.get_track_rows();
    if model.row_count() != rows.len() {
        return;
    }
    for (index, lines) in visible {
        let Some(mut row) = model.row_data(index) else {
            continue;
        };
        let title_wrapped: bool = lines.title > 1;
        if include_cuts {
            if row.title_wrapped == title_wrapped
                && row.title_cut == lines.title_cut
                && row.supporting_cut == lines.supporting_cut
            {
                continue;
            }
            row.title_wrapped = title_wrapped;
            row.title_cut = lines.title_cut;
            row.supporting_cut = lines.supporting_cut;
        } else {
            if row.title_wrapped == title_wrapped {
                continue;
            }
            row.title_wrapped = title_wrapped;
        }
        model.set_row_data(index, row);
    }
}

/// What:
/// `refresh_rows_in_view` refreshes the rows in view at a given scroll offset.
/// Why:
/// a projection or resize knows the offset the list is heading to,
/// so it refreshes the rows the listener will see without waiting for the pane's callback.
pub(crate) fn refresh_rows_in_view(
    window: &AppWindow,
    rows: &[ListRow],
    offset: f32,
) {
    let (first, count): (usize, usize) = visible_row_range(window, rows.len(), offset);
    refresh_visible_rows(window, rows, first, count);
}

/// What:
/// `refresh_rows_in_view_without_cuts` updates only the wrapped marker of the rows in view at a scroll offset.
/// Why:
/// a resize compares numbers first and leaves the tooltip cut flags for an idle step.
fn refresh_rows_in_view_without_cuts(
    window: &AppWindow,
    rows: &[ListRow],
    offset: f32,
) {
    let (first, count): (usize, usize) = visible_row_range(window, rows.len(), offset);
    refresh_visible_rows_mode(window, rows, first, count, false);
}

/// What:
/// `schedule_visible_cut_refresh` refreshes the visible rows' tooltip cut flags after an idle delay.
/// Why:
/// a resize keeps its own cost to comparing numbers,
/// while the rows in view still get their tooltip cut flags once the pointer rests.
fn schedule_visible_cut_refresh(window: &AppWindow) {
    let weak: slint::Weak<AppWindow> = window.as_weak();
    slint::Timer::single_shot(
        std::time::Duration::from_millis(REFINEMENT_FIRST_DELAY_MS),
        move || {
            if let Some(upgraded) = weak.upgrade() {
                let offset: f32 =
                    (-upgraded.global::<TrackLayout>().get_scroll_y()).max(0.0);
                let state = crate::ui_screen::read_screen();
                refresh_rows_in_view(&upgraded, &state.shown_rows, offset);
            }
        },
    );
}

/// What:
/// `measure_visible_rows_exact` measures the exact widths of the rows in view when a large list is still estimated.
/// Why:
/// the first screen a listener sees needs true line breaks and row heights immediately,
/// while the rows far away stay estimated until their refinement step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function measureVisibleRowsExact(window: AppWindow, rows: ListRow[], offset: number): number | null { ... }
/// ```
pub(crate) fn measure_visible_rows_exact(
    window: &AppWindow,
    rows: &[ListRow],
    offset: f32,
) -> Option<f32> {
    let refinement_active: bool = published().borrow().refinement.is_some();
    if !refinement_active {
        return None;
    }
    let metrics: TrackTextMetrics = track_text_metrics();
    let style: LineStyle = LineStyle::of(&metrics);
    let (first, count): (usize, usize) = visible_row_range(window, rows.len(), offset);
    let anchor: Option<(usize, f32)> = top_row_and_delta(offset);
    let mut changed: bool = false;
    {
        let mut stored = published().borrow_mut();
        if stored.style != Some(style)
            || stored.widths.len() != rows.len()
            || stored.refinement.is_none()
        {
            return None;
        }
        let end: usize = first.saturating_add(count).min(rows.len());
        let text_width: f32 = text_width_for_pane(stored.pane_width);
        for index in first..end {
            if stored.exact_widths.get(index).copied().unwrap_or(true) {
                continue;
            }
            let old_widths: RowTextWidths = stored.widths[index];
            let bold_title: Option<f32> = match stored.bold_title {
                Some(bold) if bold.row == index && rows[index].current => Some(bold.width),
                _ => None,
            };
            let old_lines: RowLines =
                row_lines_from_widths(&rows[index], old_widths, bold_title, text_width);
            let widths: RowTextWidths = {
                let refinement = stored.refinement.as_mut()?;
                measure_row_widths(&mut refinement.measurer, &rows[index], &metrics)
            };
            let new_lines: RowLines =
                row_lines_from_widths(&rows[index], widths, bold_title, text_width);
            if old_lines.title != new_lines.title || old_lines.supporting != new_lines.supporting {
                changed = true;
            }
            stored.widths[index] = widths;
            stored.exact_widths[index] = true;
        }
        if changed {
            recompute_geometry(&mut stored, rows, &metrics);
        }
    }
    if !changed {
        return None;
    }
    write_layout_to_window(window);
    let new_offset: f32 = match anchor {
        Some((top, delta)) => {
            let new_top: f32 = {
                let stored = published().borrow();
                top_of_px(&stored.tops, top.min(rows.len().saturating_sub(1)))
            };
            (new_top + delta).max(0.0)
        }
        None => offset.max(0.0),
    };
    window.set_scroll_offset(new_offset);
    window.set_scroll_tick(window.get_scroll_tick() + 1);
    return Some(new_offset);
}

/// What:
/// `schedule_refinement` queues one exact-width batch after `delay_ms`.
/// Why:
/// shaping the rest of a large list runs on the window thread without holding up the first frame or input.
fn schedule_refinement(
    window: &AppWindow,
    delay_ms: u64,
) {
    let epoch: u64 = {
        let mut stored = published().borrow_mut();
        if stored.refinement.is_none() || stored.refinement_timer_running {
            return;
        }
        stored.refinement_timer_running = true;
        stored.refinement_epoch
    };
    let weak: slint::Weak<AppWindow> = window.as_weak();
    slint::Timer::single_shot(
        std::time::Duration::from_millis(delay_ms),
        move || {
            if let Some(upgraded) = weak.upgrade() {
                refine_step(&upgraded, epoch);
            }
        },
    );
}

/// What:
/// `refine_step` measures the exact widths of one batch of a large list and keeps the top row where it was.
/// Why:
/// the geometry changes as estimates become exact,
/// and no list may jump under the reader while that happens.
fn refine_step(
    window: &AppWindow,
    epoch: u64,
) {
    let active: bool = {
        let mut stored = published().borrow_mut();
        if stored.refinement_epoch != epoch {
            return;
        }
        stored.refinement_timer_running = false;
        stored.refinement.is_some()
    };
    if !active {
        return;
    }
    let state = crate::ui_screen::read_screen();
    let rows: &[ListRow] = &state.shown_rows;
    let metrics: TrackTextMetrics = track_text_metrics();
    let style: LineStyle = LineStyle::of(&metrics);
    let offset: f32 = (-window.global::<TrackLayout>().get_scroll_y()).max(0.0);
    let anchor: Option<(usize, f32)> = top_row_and_delta(offset);
    let mut changed: bool = false;
    {
        let mut stored = published().borrow_mut();
        if stored.refinement_epoch != epoch
            || stored.style != Some(style)
            || stored.widths.len() != rows.len()
        {
            return;
        }
        let start: usize = match stored.refinement.as_ref() {
            Some(refinement) => refinement.next,
            None => return,
        };
        if start >= rows.len() {
            stored.refinement = None;
            return;
        }
        let end: usize = start.saturating_add(REFINEMENT_BATCH_ROWS).min(rows.len());
        let text_width: f32 = text_width_for_pane(stored.pane_width);
        for index in start..end {
            if stored.exact_widths.get(index).copied().unwrap_or(true) {
                continue;
            }
            let old_widths: RowTextWidths = stored.widths[index];
            let bold_title: Option<f32> = match stored.bold_title {
                Some(bold) if bold.row == index && rows[index].current => Some(bold.width),
                _ => None,
            };
            let old_lines: RowLines =
                row_lines_from_widths(&rows[index], old_widths, bold_title, text_width);
            let widths: RowTextWidths = match stored.refinement.as_mut() {
                Some(refinement) => {
                    measure_row_widths(&mut refinement.measurer, &rows[index], &metrics)
                }
                None => return,
            };
            let new_lines: RowLines =
                row_lines_from_widths(&rows[index], widths, bold_title, text_width);
            if old_lines.title != new_lines.title || old_lines.supporting != new_lines.supporting {
                changed = true;
            }
            stored.widths[index] = widths;
            stored.exact_widths[index] = true;
        }
        if let Some(refinement) = stored.refinement.as_mut() {
            refinement.next = end;
        }
        if end >= rows.len() {
            stored.refinement = None;
        }
        if changed {
            recompute_geometry(&mut stored, rows, &metrics);
        }
    }
    let mut scroll_offset: f32 = offset;
    if changed {
        write_layout_to_window(window);
        if let Some((top, delta)) = anchor {
            let new_top: f32 = {
                let stored = published().borrow();
                top_of_px(&stored.tops, top.min(rows.len().saturating_sub(1)))
            };
            scroll_offset = (new_top + delta).max(0.0);
            window.set_scroll_offset(scroll_offset);
            window.set_scroll_tick(window.get_scroll_tick() + 1);
        }
        refresh_rows_in_view(window, rows, scroll_offset);
    }
    let more: bool = published().borrow().refinement.is_some();
    if more {
        schedule_refinement(window, REFINEMENT_NEXT_DELAY_MS);
    }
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
    let already_measured: bool = (published().borrow().pane_width - width).abs() < 0.01;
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
    let scroll_offset: f32 = match top_row {
        Some(index) => {
            let new_offset: f32 = {
                let stored = published().borrow();
                top_of_px(&stored.tops, index)
            };
            window.set_scroll_offset(new_offset);
            window.set_scroll_tick(window.get_scroll_tick() + 1);
            new_offset
        }
        None => old_offset,
    };
    refresh_rows_in_view_without_cuts(window, rows, scroll_offset);
    schedule_visible_cut_refresh(window);
}
