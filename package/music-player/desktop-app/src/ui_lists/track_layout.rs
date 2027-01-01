//! The published row layout of the track list:
//! where every row of the whole list starts,
//! handed to the window so its pane builds only the rows on screen.
//!
//! What:
//! `publish_track_layout` keeps one width per text beside the rows,
//! turns those widths into each row's lines and heights at the pane width and fold clearance,
//! gives Slint the line-height factors they are drawn at,
//! and stores the row tops and heights the two layout callbacks answer from.
//! Why:
//! the list can hold a whole library's worth of rows while the pane builds a screenful,
//! so a resize or a moved fold compares stored widths and adds heights instead of shaping every name again,
//! and the probes cost no copy of the list.

/// Imports the fold layout the window's fold answer gives the list.
use super::track_layout_fold::{
    UNFOLD_WIDTH_PX,
    fold_layout_for,
};
/// Imports the published state and geometry helpers.
use super::track_layout_state::{
    REFINEMENT_FIRST_DELAY_MS,
    published,
    recompute_geometry,
    update_widths,
    write_layout_to_window,
};
/// Imports the refinement scheduler.
use super::track_layout_visible::schedule_refinement;
/// Imports the width measurement helpers.
use super::track_line_measurer::TrackLineMeasurer;
/// Imports the width types and line comparison.
use super::track_lines::{
    LineStyle,
    RowTextWidths,
    row_lines_from_widths,
};
/// Imports the window.
use crate::AppWindow;
/// Imports the plain track-list row type.
use crate::ui_screen_rows::ListRow;
/// Imports the row geometry and metrics.
use crate::ui_screen_scroll::{
    RowLines,
    TrackTextMetrics,
    track_text_metrics,
};
/// Imports the component handle that reaches the window.
use slint::ComponentHandle;

/// What:
/// `active_pane_width` gives the logical width of the track pane that is on screen.
/// Why:
/// the folded layout gives the list the whole window,
/// while the unfolded right pane takes the rest of the upright fold split,
/// and a name's line count depends on which width it is drawn at.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const activePaneWidth = (window: AppWindow): number => {
///   const logical = window.size().width / window.scaleFactor();
///   const height = window.size().height / window.scaleFactor();
///   const split = paneSplitX(answerOf(window), logical, height, logical / 2);
///   return logical >= 600 ? logical - split : logical;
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
/// `publish_track_layout` measures any new name widths,
/// computes every row's lines and heights at `pane_width` and the fold's clearance,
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
    let fold_layout = fold_layout_for(window);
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
        stored.fold_layout = fold_layout;
        recompute_geometry(&mut stored, rows, &metrics);
        let text_width: f32 = stored.fold_layout.text_width(pane_width);
        for (index, row) in rows.iter().enumerate() {
            let widths: RowTextWidths = stored.widths[index];
            lines.push(row_lines_from_widths(row, widths, text_width));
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
    // What:
    // `super::track_layout_refresh::schedule_font_family_record` schedules the idle recording of
    // the families drawing the visible names.
    // Why:
    // the first picture shows before the walk reads the visible characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // scheduleFontFamilyRecord(window);
    // ```
    super::track_layout_refresh::schedule_font_family_record(window);
    return lines;
}

/// What:
/// `republish_layout_for_width` recomputes heights and tops at a new pane width or fold from the stored widths.
/// Why:
/// a resize or a moved fold changes no text and no text size,
/// so it compares numbers and adds heights and shapes nothing for the whole list.
pub(crate) fn republish_layout_for_width(
    window: &AppWindow,
    rows: &[ListRow],
    pane_width: f32,
) {
    let metrics: TrackTextMetrics = track_text_metrics();
    let fold_layout = fold_layout_for(window);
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
        stored.fold_layout = fold_layout;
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
