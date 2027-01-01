//! Window binding for the shared system text scale table:
//! writes the `Sp` global's `to` side from one scale factor and keeps that factor for the Rust measurements.
//!
//! What:
//! `set_text_scale` stores the factor on the UI thread and writes the table Android's font scale gives into the `Sp`
//! global,
//! and `scaled_px_at_factor` applies the same table to a base pixel size for the folder-name width measurement.
//! Why:
//! the window's `Theme` and `TextSize` sizes and the Rust width measurement must follow one factor and one table,
//! so a larger system text scale grows the drawn names and the measured boxes together.

/// Imports the single-value UI-thread cell that holds the factor.
use std::cell::Cell;

/// Imports the table,
/// the default factor of 100 percent and the size conversion through that table.
use music_player::text_scale::{
    DEFAULT_FACTOR,
    scaled_px,
    table_for_factor,
};
/// Imports the component handle that reaches the window's globals.
use slint::ComponentHandle;
/// Imports the trait that ties the generated text scale global to every component of this crate.
use slint::Global;
/// Imports the model wrapper that carries the table into the window.
use slint::ModelRc;
/// Imports the growable list model behind that wrapper.
use slint::VecModel;

/// Imports the window and its generated text scale global.
use crate::{
    AppWindow,
    Sp,
};

thread_local! {
    /// What:
    /// `FACTOR` is the system text scale factor on the window's thread,
    /// 1.0 until another module reads the system's setting.
    /// Why:
    /// the `Sp` global and the folder-name measurement must use one factor,
    /// and both run on the UI thread,
    /// so no lock is needed.
    static FACTOR: Cell<f32> = const { Cell::new(DEFAULT_FACTOR) };
}

/// What:
/// `factor` gives the system text scale factor in force on the window's thread.
/// Why:
/// the picker measurement asks for the same factor the `Sp` global was filled from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function factor(): number { return FACTOR; }
/// ```
pub(crate) fn factor() -> f32 {
    return FACTOR.with(Cell::get);
}

/// What:
/// `reset_factor` puts the UI-thread factor back to 100 percent.
/// Why:
/// a window test starts from the default sizes and must not inherit a scale set by an earlier test on the same thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resetFactor(): void { FACTOR = DEFAULT_FACTOR; }
/// ```
#[cfg(test)]
pub(crate) fn reset_factor() {
    FACTOR.set(DEFAULT_FACTOR);
}

/// What:
/// `shown_rows` copies the last projected track rows from the screen state.
/// Why:
/// a text scale change measures those rows again and keeps the top one in view.
fn shown_rows(state: &crate::ui_screen_view::ScreenState) -> Vec<crate::ui_screen_rows::ListRow> {
    return state.shown_rows.clone();
}

/// What:
/// `set_text_scale` stores `text_scale` as the UI-thread factor and writes its table into `Sp.to`.
/// Why:
/// the running app calls it once with 100 percent,
/// and the module that reads the system's text setting calls it whenever that setting changes,
/// so every text size and every folder-name measurement follows the one factor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setTextScale(app: AppWindow, scale: number): void {
///   FACTOR = scale;
///   app.sp.to = tableForFactor(scale);
/// }
/// ```
pub(crate) fn set_text_scale(
    app: &AppWindow,
    text_scale: f32,
) {
    let previous_factor: f32 = factor();
    // What:
    // `top_row` is the index of the track list row that sits at the top of the view before the scale changes,
    // or None when no rows are shown or the view sits at the top.
    // Why:
    // the row heights grow with the scale, so keeping the same pixel scroll offset would bring another row to
    // the top; remembering the row and scrolling to its new top keeps what the listener was looking at.
    let rows: Vec<crate::ui_screen_rows::ListRow> = crate::ui_screen::read_state(shown_rows);
    let top_row: Option<usize> = if previous_factor != text_scale && !rows.is_empty() {
        let offset: f32 = -app.global::<crate::TrackLayout>().get_scroll_y();
        let old_tops: Vec<f32> = crate::ui_lists::published_tops();
        Some(crate::ui_screen_scroll::row_at_px(
            &old_tops,
            offset.max(0.0),
        ))
    } else {
        None
    };
    FACTOR.set(text_scale);
    set_text_scale_on(app, text_scale);
    crate::ui_search_apply::relayout(app);
    // An open File details dialog measures its cells and columns again at the new text size.
    crate::ui_file_details::layout_changed(app);
    if let Some(index) = top_row {
        let lines = crate::ui_lists::publish_track_layout(
            app,
            &rows,
            None,
            crate::ui_lists::active_pane_width(app),
        );
        app.set_track_rows(crate::ui_screen::track_rows_in_the_shown_model(
            app.get_track_rows(),
            &rows,
            &lines,
        ));
        let new_offset: f32 =
            crate::ui_lists::row_offset_at(index.min(rows.len().saturating_sub(1)));
        app.set_scroll_offset(new_offset);
        app.set_scroll_tick(app.get_scroll_tick() + 1);
        let measured_offset: f32 =
            crate::ui_lists::measure_visible_rows_exact(app, &rows, new_offset)
                .unwrap_or(new_offset);
        crate::ui_lists::refresh_rows_in_view(app, &rows, measured_offset);
    }
}

/// What:
/// `set_text_scale_on` stores `text_scale` and writes its table into the `Sp` global of `app`.
/// Why:
/// a window test of a standalone component window (the tip and badge window,
/// the deck window)
/// follows the same table as the app window without building the whole app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setTextScaleOn<C>(app: C, scale: number): void {
///   if (app instanceof AppWindow) FACTOR = scale;
///   app.sp.to = tableForFactor(scale);
/// }
/// ```
pub(crate) fn set_text_scale_on<C>(
    app: &C,
    text_scale: f32,
) where
    C: ComponentHandle,
    for<'a> Sp<'a>: Global<'a, C>,
{
    let table: [f32; 9] = table_for_factor(text_scale);
    let values: Vec<f32> = table.to_vec();
    app.global::<Sp>()
        .set_to(ModelRc::new(VecModel::from(values)));
}

/// What:
/// `scaled_px_at_factor` gives one base pixel size at the current UI-thread factor,
/// through the same table and interpolation as `Sp.of`.
/// Why:
/// `NameWidths` measures folder names before Slint draws them,
/// and without the scaled size longer names would run into each other at a larger scale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function scaledPx(size: number): number {
///   return scaledPxInTable(size, tableForFactor(factor()));
/// }
/// ```
pub(crate) fn scaled_px_at_factor(size: f32) -> f32 {
    let table: [f32; 9] = table_for_factor(factor());
    return scaled_px(size, &table);
}
