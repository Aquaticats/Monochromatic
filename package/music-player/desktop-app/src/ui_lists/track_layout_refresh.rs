//! Refreshing the wrapped marker and tooltip cut flags of the track rows in view.
//!
//! What:
//! `refresh_visible_rows` updates the rows in view in the window's model,
//! and `schedule_visible_cut_refresh` does it after an idle pause following a resize.
//! Why:
//! only a row in view asks Parley whether its second line was cut for the tooltip,
//! and a resize keeps its own cost to comparing numbers.

/// Imports the component handle and model trait that reach and update the window's rows.
use slint::{
    ComponentHandle,
    Model,
};

/// Imports the published state,
/// visible range and timer delay.
use super::track_layout_state::{
    REFINEMENT_FIRST_DELAY_MS,
    published,
};
/// Imports the visible row range.
use super::track_layout_visible::visible_row_range;
/// Imports the width measurement helpers that find cut flags.
use super::track_line_measurer::{
    TrackLineMeasurer,
    add_cut_flags,
};
/// Imports the width types and line comparison.
use super::track_lines::{
    LineStyle,
    RowTextWidths,
    row_lines_from_widths,
};
/// Imports the plain track-list row type.
use crate::ui_screen_rows::ListRow;
/// Imports the row geometry and metrics.
use crate::ui_screen_scroll::{
    RowLines,
    TrackTextMetrics,
    track_text_metrics,
};
/// Imports the window and its layout global.
use crate::{
    AppWindow,
    TrackLayout,
};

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
    if rows.is_empty() || count == 0 {
        return;
    }
    // What:
    // `schedule_font_family_record` starts the idle timer that remembers the families drawing the
    // visible names.
    // Why:
    // a script first scrolled into view is recorded after the scroll stops.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // scheduleFontFamilyRecord(window);
    // ```
    schedule_font_family_record(window);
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
        let text_width: f32 = stored.fold_layout.text_width(stored.pane_width);
        for (index, row) in rows.iter().enumerate().take(end).skip(start) {
            let widths: RowTextWidths = stored.widths[index];
            let mut lines: RowLines = row_lines_from_widths(row, widths, text_width);
            if lines.title >= 2 || lines.supporting >= 2 {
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
        if row.title_wrapped == title_wrapped
            && row.title_cut == lines.title_cut
            && row.supporting_cut == lines.supporting_cut
        {
            continue;
        }
        row.title_wrapped = title_wrapped;
        row.title_cut = lines.title_cut;
        row.supporting_cut = lines.supporting_cut;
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

thread_local! {
    /// What:
    /// the one-shot timer that records the font families drawing the visible names.
    /// Why:
    /// a Slint timer runs on the event loop,
    /// and restarting this one coalesces a burst of
    /// viewport changes into one walk after the list rests.
    static FONT_FAMILY_RECORD_TIMER: &'static slint::Timer =
        Box::leak(Box::new(slint::Timer::default()));
}

/// What:
/// `schedule_font_family_record` records the families drawing the visible names after an idle pause.
/// Why:
/// the recording walk must come after the first picture,
/// when nothing waits and the font files are
/// already open,
/// and never during a moving scroll.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scheduleFontFamilyRecord(window: AppWindow): void {
///   timer.start(TimerMode.SingleShot, 80, () => {
///     const rows = readScreen().shownRows;
///     const offset = Math.max(0, -window.trackLayout.scrollY);
///     const [first, count] = visibleRowRange(window, rows.length, offset);
///     rememberFamiliesThatDrawTexts(rows.slice(first, first + count).flatMap(r => [r.title, r.supporting]));
///   });
/// }
/// ```
pub(crate) fn schedule_font_family_record(window: &AppWindow) {
    // What:     `weak` is a non-owning handle to the window for the timer's callback.
    // Why:      the timer outlives this call and must not keep the window alive.
    let weak: slint::Weak<AppWindow> = window.as_weak();
    // What:     `.with(Clone::clone)` copies the reference to this thread's timer out of its place.
    // Why:      the timer is started again by every scroll, and only the last start runs.
    let timer: &'static slint::Timer = FONT_FAMILY_RECORD_TIMER.with(Clone::clone);
    timer.start(
            slint::TimerMode::SingleShot,
            std::time::Duration::from_millis(REFINEMENT_FIRST_DELAY_MS),
            move || {
                // What:     `upgraded` is the window while it still exists.
                // Why:      a closed window needs no font recording.
                let Some(upgraded) = weak.upgrade() else {
                    return;
                };
                // What:     `state` is the screen state holding the shown rows.
                // Why:      the visible rows' texts are what the recording walk reads.
                let state = crate::ui_screen::read_screen();
                let rows = &state.shown_rows;
                // What:     `offset` is how far the track list is scrolled, never negative.
                // Why:      the visible row range starts at this offset.
                let offset: f32 =
                    (-upgraded.global::<TrackLayout>().get_scroll_y()).max(0.0);
                // What:     `first` and `count` are the first visible row and its count.
                // Why:      only rows in view name visible characters.
                let (first, count): (usize, usize) =
                    visible_row_range(&upgraded, rows.len(), offset);
                let mut texts: Vec<&str> = Vec::new();
                for row in rows.iter().skip(first).take(count) {
                    texts.push(row.title.as_str());
                    if !row.supporting.is_empty() {
                        texts.push(row.supporting.as_str());
                    }
                }
                music_player::fallback_families_for_missing_characters::remember_families_that_draw_texts(&texts);
            },
        );
}

/// What:
/// `schedule_visible_cut_refresh` refreshes the visible rows' tooltip cut flags after an idle delay.
/// Why:
/// a resize keeps its own cost to comparing numbers,
/// while the rows in view still get their tooltip cut flags once the pointer rests.
pub(crate) fn schedule_visible_cut_refresh(window: &AppWindow) {
    let weak: slint::Weak<AppWindow> = window.as_weak();
    slint::Timer::single_shot(
        std::time::Duration::from_millis(REFINEMENT_FIRST_DELAY_MS),
        move || {
            if let Some(upgraded) = weak.upgrade() {
                let offset: f32 = (-upgraded.global::<TrackLayout>().get_scroll_y()).max(0.0);
                let state = crate::ui_screen::read_screen();
                refresh_rows_in_view(&upgraded, &state.shown_rows, offset);
            }
        },
    );
}
