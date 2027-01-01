//! Rebuilding the window's view models from the screen state.
//!
//! What:
//! `project` writes every list and deck value from one read of the state,
//! has `ui_picker` bring the folder picker up to it,
//! `track_row` converts one plain row into the window's row type,
//! `apply_scroll_request` moves the track list for one pending request,
//! and `model_of` wraps a vector in a shared Slint model.
//! Why:
//! the window must never mix models from two projections,
//! so every write goes through one function,
//! split from `src/ui_screen.rs` to stay within the line budget.

/// What:
///      `use std::rc::Rc` brings the shared ownership type that a Slint model is held in.
/// Why:
///      A model is shared between the window and Rust,
///  so it cannot be a plain `Box`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS objects are garbage collected; no reference-counted box is needed.
/// ```
use std::rc::Rc;

/// What:
///      `use music_player::track_supporting_line::supporting_line_from_template` brings
///           the evaluation of a row's supporting line.
/// Why:
///      The projection shows each track's length and peak through that one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { supporting_line_from_template } from "music_player/track_supporting_line";
/// ```
use music_player::track_supporting_line::supporting_line_from_template;
/// What:
///      `use row_templates::template_model::DEFAULT_TRACK_TEMPLATE` brings the template a track row falls back to.
/// Why:
///      A row's supporting line is evaluated from the open template,
///  or from this default when none applies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_TRACK_TEMPLATE } from "music_player/template_model";
/// ```
use row_templates::template_model::DEFAULT_TRACK_TEMPLATE;

/// What:
///      `use slint::{...}` brings the model types and the shared string that fill the window.
/// Why:
///      A Slint list property takes a model of shared strings,
///  so the projection builds exactly those values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Model, ModelRc, SharedString, VecModel } from "slint";
/// ```
use slint::{
    Model,
    ModelRc,
    SharedString,
    VecModel,
};

/// What:
///      `use crate::ui_screen_scroll::{...}` brings the scroll request and its decision.
/// Why:
///      The projection is where a pending scroll request is finally applied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScrollRequest, next_scroll_request, scroll_offset_for_heights } from "./ui_screen_scroll";
/// ```
use crate::ui_screen_scroll::{
    ScrollRequest,
    next_scroll_request,
};
/// What:
///      `use crate::ui_screen_view::{...}` brings the screen state and the view it projects.
/// Why:
///      The projection reads the state,
///  asks the pure module for the view,
///  and writes that view into the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ScreenState, ScreenView, view } from "./ui_screen_view";
/// ```
use crate::ui_screen_view::{
    ScreenState,
    ScreenView,
    view,
};
/// What:
///      `use crate::{...}` brings the window and the generated row and deck types.
/// Why:
///      Every written property is typed by one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppWindow, DeckState, TrackListRow } from "./main";
/// ```
use crate::{
    AppWindow,
    DeckState,
    TrackListRow,
};
/// What:
///      `use slint::ComponentHandle` brings the trait whose methods reach the window's global values.
/// Why:
///      The deck state is a Slint global,
///  and `global` is a trait method,
///  so the trait must be in scope although no line names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ComponentHandle } from "slint";
/// ```
use slint::ComponentHandle;

/// What:
///      `use super::{read_screen, read_state, write_screen}` brings the state accessors of the parent module.
/// Why:
///      A projection reads the state twice and writes it once,
///  and those three accessors are the parent's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { read_screen, read_state, write_screen } from "./ui_screen";
/// ```
use super::{
    read_screen,
    read_state,
    write_screen,
};

/// What:
/// `mod song_change;` updates a shown list for one now-playing change without rebuilding its page.
/// Why:
/// the projection keeps its line budget,
/// and the two-row update is read beside it.
#[path = "ui_screen_projection_song_change.rs"]
mod song_change;
/// Re-export the two-row song-change projection.
pub(crate) use song_change::project_song_change;

/// What:
/// `apply_scroll_request` moves the track list for one pending request by writing its offset and bumping the tick,
/// or carries the place of the row at the top over a change of the rows' heights.
/// Why:
/// the offset is written before the tick,
/// so the list reads the new offset when the tick changes;
/// without a request the same row stays where the listener was looking,
/// even when a wrapped line changed the heights above it.
fn apply_scroll_request(
    app: &AppWindow,
    pending: Option<ScrollRequest>,
    rows: &[crate::ui_screen_rows::ListRow],
    anchor: Option<(usize, f32)>,
) {
    if let Some(request) = pending {
        app.set_scroll_offset(crate::ui_lists::scroll_offset_for_published(request, rows));
        app.set_scroll_tick(app.get_scroll_tick() + 1);
        return;
    }
    let Some((index, delta)) = anchor else {
        return;
    };
    if rows.is_empty() {
        return;
    }
    let at: usize = index.min(rows.len() - 1);
    let offset: f32 = (crate::ui_lists::row_offset_at(at) + delta).max(0.0);
    let current: f32 = -app.global::<crate::TrackLayout>().get_scroll_y();
    if (offset - current).abs() <= 0.1 {
        return;
    }
    app.set_scroll_offset(offset);
    app.set_scroll_tick(app.get_scroll_tick() + 1);
}

/// What:
/// `project` rebuilds the window's view models from the state and writes them to the window.
/// Why:
/// every list,
/// picker and deck value comes from one projection,
/// so the window never mixes stale models.
pub(crate) fn project(app: &AppWindow) {
    let started = std::time::Instant::now();
    let stage_on = std::env::var_os("MUSIC_PLAYER_STAGE_TIMING").is_some();
    let stage = |label: &str, at: std::time::Instant| {
        if stage_on {
            eprintln!("[stage] {label} micros={}", at.elapsed().as_micros());
        }
    };
    let (screen, request): (ScreenView, Option<ScrollRequest>) = {
        let mut state = write_screen();
        // The template text is copied so the supporting line does not keep `state` borrowed while the
        // scroll decision below needs it mutably.
        let template = match state.track_rows_template.clone() {
            Some(text) => text,
            None => DEFAULT_TRACK_TEMPLATE.to_string(),
        };
        let screen = {
            let supporting_line = supporting_line_from_template(template.as_str());
            view(&state, &supporting_line)
        };
        let request = next_scroll_request(&mut state, &screen);
        (screen, request)
    };
    stage("project.view_and_scroll", started);
    // With no folder page (reading, empty or without audio) the folded header would show only a caret (EM5): it shows
    // the library's name instead. The two-pane layout keeps its own heading, which names the library already.
    let header_title: String = if screen.folder_title.is_empty() {
        read_screen().library_heading()
    } else {
        screen.folder_title.clone()
    };
    app.set_folded_title(header_title.as_str().into());
    app.set_folder_title(screen.folder_title.as_str().into());
    let view_ms = started.elapsed().as_millis();
    // What:     Store the projected rows before publishing the layout so the viewport callback maps them at once.
    // Why:      Publishing the layout bumps its generation and can fire the viewport callback before projection ends.
    // The rows the last projection showed move out whole, so their texts are compared with the new rows and freed
    // without copying them or keeping a second copy beside the widths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const previousRows = screenState.shownRows;
    // screenState.shownRows = screen.rows.slice();
    // ```
    let previous_rows: Vec<crate::ui_screen_rows::ListRow> = {
        let mut state = write_screen();
        let previous: Vec<crate::ui_screen_rows::ListRow> =
            std::mem::replace(&mut state.shown_rows, screen.rows.clone());
        let mut row_of_index: std::collections::HashMap<i32, (usize, usize)> =
            std::collections::HashMap::with_capacity(screen.rows.len());
        let mut track_ordinal: usize = 0;
        for (position, row) in screen.rows.iter().enumerate() {
            if row.kind != 0 {
                continue;
            }
            row_of_index.insert(row.index, (position, track_ordinal));
            track_ordinal += 1;
        }
        state.shown_row_of_index = row_of_index;
        previous
    };
    stage("project.store_rows", started);
    // What:
    // `anchor` is the row at the top of the list and how far into it the view sat before this projection.
    // Why:
    // a projection that scrolls nowhere keeps the listener at the same row when a name wrapped or unwrapped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const anchor = request === null
    //   ? topRowAndDelta(-window.trackLayout.scrollY)
    //   : null;
    // ```
    let anchor: Option<(usize, f32)> = if request.is_none() {
        let scroll: f32 = (-app.global::<crate::TrackLayout>().get_scroll_y()).max(0.0);
        crate::ui_lists::top_row_and_delta(scroll)
    } else {
        None
    };
    let lines: Vec<crate::ui_screen_scroll::RowLines> = crate::ui_lists::publish_track_layout(
        app,
        &screen.rows,
        Some(&previous_rows),
        crate::ui_lists::active_pane_width(app),
    );
    drop(previous_rows);
    stage("project.publish_layout", started);
    app.set_track_rows(track_rows_in_the_shown_model(
        app.get_track_rows(),
        &screen.rows,
        &lines,
    ));
    stage("project.track_rows_model", started);
    apply_scroll_request(app, request, &screen.rows, anchor);
    let requested_offset: f32 = if request.is_some() {
        app.get_scroll_offset()
    } else {
        (-app.global::<crate::TrackLayout>().get_scroll_y()).max(0.0)
    };
    let visible_offset: f32 =
        crate::ui_lists::measure_visible_rows_exact(app, &screen.rows, requested_offset)
            .unwrap_or(requested_offset);
    crate::ui_lists::refresh_rows_in_view(app, &screen.rows, visible_offset);
    stage("project.visible_refresh", started);
    app.set_current_folder(screen.folder_title.as_str().into());
    write_screen().shown_folder = screen.folder_title.clone();
    crate::ui_picker::show(app);
    stage("project.picker_show", started);
    crate::ui_lists::sync_rings(app);
    stage("project.sync_rings", started);
    app.set_library_name(read_screen().library_heading().into());
    app.set_deck_title(screen.deck_title.as_str().into());
    app.set_deck_folder(screen.deck_folder.as_str().into());
    app.set_deck_subtitle(screen.deck_subtitle.as_str().into());
    app.set_shuffle_folder_label(screen.shuffle_folder_label.as_str().into());
    app.global::<DeckState>()
        .set_disabled(read_state(ScreenState::deck_disabled));
    app.set_picker_open(read_screen().picker_open);
    app.set_route(read_screen().route.to_int());
    crate::keystore_notices::refresh(app);
    crate::ui_overlays::project(app);
    crate::ui_settings::project_pages(app);
    stage("project.tail", started);
    tracing::debug!(
        rows = screen.rows.len(),
        view_ms,
        total_ms = started.elapsed().as_millis(),
        "the library screen was projected"
    );
}

/// What:
/// `track_rows_with_lines` converts the plain list rows and their measured lines into the window's `TrackListRow` values.
/// Why:
/// the window struct carries Slint strings and whether a text was cut at two lines,
/// which the pure row model does not,
/// and a width or text-size change re-measures the lines so the tooltips follow.
pub(crate) fn track_rows_with_lines(
    rows: &[crate::ui_screen_rows::ListRow],
    lines: &[crate::ui_screen_scroll::RowLines],
) -> Vec<TrackListRow> {
    let mut out: Vec<TrackListRow> = Vec::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        // What:
        // `row_lines` is the measured lines of this row, or the default when a row was not measured.
        // Why:
        // every drawn row carries the cut flags of its own measured lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rowLines = lines[index] ?? { title: 1, supporting: 0, titleCut: false, supportingCut: false };
        // ```
        let row_lines: crate::ui_screen_scroll::RowLines =
            lines.get(index).copied().unwrap_or_default();
        out.push(TrackListRow {
            kind: row.kind,
            title: SharedString::from(row.title.as_str()),
            supporting: SharedString::from(row.supporting.as_str()),
            current: row.current,
            index: row.index,
            title_wrapped: row_lines.title > 1,
            title_cut: row_lines.title_cut,
            supporting_cut: row_lines.supporting_cut,
        });
    }
    return out;
}

/// What:
/// `track_rows_in_the_shown_model` puts the track rows `rows` and their measured lines into the model the list
/// already shows,
/// touching only the rows whose text,
/// place or wrapped marker differ,
/// and returns that same model;
/// a model of another length gets a new one.
/// Why:
/// an unchanged update,
/// a playing change and a resize keep the model and the rows they did not change,
/// so they ask the allocator for no per-row text and keep the keyboard where it was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trackRowsInTheShownModel(shown: Model<TrackListRow>, rows: ListRow[], lines: RowLines[]): Model<TrackListRow> { ... }
/// ```
pub(crate) fn track_rows_in_the_shown_model(
    shown: ModelRc<TrackListRow>,
    rows: &[crate::ui_screen_rows::ListRow],
    lines: &[crate::ui_screen_scroll::RowLines],
) -> ModelRc<TrackListRow> {
    if shown.row_count() != rows.len() {
        return model_of(track_rows_with_lines(rows, lines));
    }
    for (position, row) in rows.iter().enumerate() {
        let Some(existing) = shown.row_data(position) else {
            continue;
        };
        let row_lines: crate::ui_screen_scroll::RowLines =
            lines.get(position).copied().unwrap_or_default();
        let title_wrapped: bool = row_lines.title > 1;
        if existing.kind == row.kind
            && existing.title.as_str() == row.title.as_str()
            && existing.supporting.as_str() == row.supporting.as_str()
            && existing.current == row.current
            && existing.index == row.index
            && existing.title_wrapped == title_wrapped
        {
            continue;
        }
        shown.set_row_data(
            position,
            TrackListRow {
                kind: row.kind,
                title: SharedString::from(row.title.as_str()),
                supporting: SharedString::from(row.supporting.as_str()),
                current: row.current,
                index: row.index,
                title_wrapped,
                title_cut: false,
                supporting_cut: false,
            },
        );
    }
    return shown;
}

/// What:
/// `model_of` wraps a vector in a shared Slint model.
/// Why:
/// Slint list properties take `ModelRc` values,
/// and the rows are rebuilt on every projection.
pub(crate) fn model_of<T: Clone + 'static>(items: Vec<T>) -> ModelRc<T> {
    return Rc::new(VecModel::from(items)).into();
}

/// What:
/// `rows_in_the_shown_model` puts the rows `coming` into the model a list already shows,
/// touching only the rows that differ,
/// and returns that same model;
/// a list of another length gets a new one.
/// Why:
/// a new model makes Slint build every row again,
/// and the row that had the keyboard takes it along,
/// which leaves the window with no focused element and every key but Tab dead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const rowsInTheShownModel = <T>(shown: Model<T>, coming: T[]): Model<T> => { ... };
/// ```
pub(crate) fn rows_in_the_shown_model<T: Clone + PartialEq + 'static>(
    shown: ModelRc<T>,
    coming: Vec<T>,
) -> ModelRc<T> {
    if shown.row_count() != coming.len() {
        return model_of(coming);
    }
    for (position, row) in coming.into_iter().enumerate() {
        if shown.row_data(position).as_ref() != Some(&row) {
            shown.set_row_data(position, row);
        }
    }
    return shown;
}
