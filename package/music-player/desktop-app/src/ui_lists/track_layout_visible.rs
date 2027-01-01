//! Measuring the visible rows of a large list and refining its exact widths after its first frame.
//!
//! What:
//! `measure_visible_rows_exact` measures the visible rows of a large list immediately,
//! and `refine_step` fills exact widths in batches while keeping the top row where it was.
//! Why:
//! shaping a hundred thousand names before the first frame is a pause a person sees,
//! so the rows far from view show character-count estimates until their refinement step.

/// Imports the component handle and model trait that reach the window.
use slint::ComponentHandle;

/// Imports the width measurement helpers.
use super::track_line_measurer::{
    TrackLineMeasurer,
    measure_row_widths,
};
/// Imports the width types and line comparison.
use super::track_lines::{
    LineStyle,
    RowTextWidths,
    row_lines_from_widths,
    text_width_for_pane,
};
/// Imports the published state,
/// geometry helpers and refinement constants.
use super::track_layout_state::{
    REFINEMENT_BATCH_ROWS,
    REFINEMENT_NEXT_DELAY_MS,
    ROWS_BEFORE_THE_PANE_REPORTS,
    published,
    recompute_geometry,
    top_row_and_delta,
    write_layout_to_window,
};
/// Imports the visible-row refresh.
use super::track_layout_refresh::refresh_rows_in_view;
/// Imports the window and its layout global.
use crate::{
    AppWindow,
    TrackLayout,
};
/// Imports the plain track-list row type.
use crate::ui_screen_rows::ListRow;
/// Imports the row geometry and metrics.
use crate::ui_screen_scroll::{
    RowLines,
    TrackTextMetrics,
    row_at_px,
    top_of_px,
    track_text_metrics,
};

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
pub(crate) fn schedule_refinement(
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
