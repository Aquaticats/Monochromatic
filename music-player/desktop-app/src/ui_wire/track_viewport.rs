//! Window callbacks for the track list's visible rows:
//! what the engine is told is on screen and which rows ask for their tooltip cut flags.
//!
//! What:
//! `wire_track_viewport` reports the on-screen track rows' queue indices to the engine as the pane builds or
//! scrolls its rows,
//! and `refresh_track_row_flags` refreshes the cut flags of the rows in view.
//! Why:
//! the engine looks up only the visible rows of a page too wide for one read,
//! and only a row in view asks Parley whether its second line was cut for the tooltip.

/// Imports the shared ownership type that shares the host with the callbacks.
use std::rc::Rc;

/// Imports the command that callbacks send to the engine.
use music_player::command::Command;
/// Imports the component handle that reaches the window's globals.
use slint::ComponentHandle;

/// Imports the window that the callbacks are registered on.
use crate::AppWindow;
/// Imports the host through which actions leave the window.
use crate::ui_host::Host;
/// Imports the screen state accessor.
use crate::ui_screen::read_screen;

/// What:
///     `wire_track_viewport` reports the on-screen track rows' queue indices to the engine as the pane builds or
///     scrolls its rows.
/// Why:
///     A page wider than one read looks up the rows on screen and stops there,
///     so the engine needs the visible window the pane actually built,
///     not a guessed row count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// wireTrackViewport(app, host) {
///   app.trackLayout.onViewportChanged((first, count) => {
///     const rows = readScreen().shownRows;
///     const indices = rows.slice(first, first + count).filter((r) => r.kind === 0).map((r) => r.index);
///     if (indices.length > 0) host.send({ kind: "setVisibleTracks", indices });
///   });
/// }
/// ```
pub(super) fn wire_track_viewport(
    app: &AppWindow,
    host: &Rc<dyn Host>,
) {
    // What:     Keep a clone of the host for the callback closure.
    // Why:      The callback outlives this function and sends commands through the same host.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const viewportHost = host;
    // ```
    let viewport_host: Rc<dyn Host> = Rc::clone(host);
    // What:     Keep a weak window handle for the cut-flag refresh in the viewport callback.
    // Why:      The callback outlives this function and touches only the rows the pane built.
    let viewport_window = app.as_weak();
    // What:     Register the pane's viewport callback on the shared track layout global.
    // Why:      The pane reports its first list position and built row count through this one callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // app.trackLayout.onViewportChanged((first, count) => { ... });
    // ```
    app.global::<crate::TrackLayout>()
        .on_viewport_changed(move |first, count| {
            if let Some(window) = viewport_window.upgrade() {
                refresh_track_row_flags(&window, first, count);
            }
            // What:     Convert the pane's integer positions to unsigned indices, defaulting malformed values to zero.
            // Why:      Slint passes signed integers and the screen row list is indexed with `usize`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const firstRow = Math.max(0, first);
            // const rowCount = Math.max(0, count);
            // ```
            let first_row: usize = usize::try_from(first).unwrap_or(0);
            let row_count: usize = usize::try_from(count).unwrap_or(0);
            // What:     Map the visible list positions to queue indices of track rows, skipping headers and bounds.
            // Why:      The engine's page lookup takes queue indices so it can find each track's path and page listing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const rows = readScreen().shownRows;
            // const indices: number[] = [];
            // for (let p = firstRow; p < firstRow + rowCount; p++) {
            //   const row = rows[p];
            //   if (row && row.kind === 0 && row.index >= 0) indices.push(row.index);
            // }
            // ```
            let indices: Vec<usize> = {
                let state = read_screen();
                let mut out: Vec<usize> = Vec::new();
                for position in first_row..first_row.saturating_add(row_count) {
                    if let Some(row) = state.shown_rows.get(position)
                        && row.kind == 0
                        && row.index >= 0
                    {
                        out.push(row.index as usize);
                    }
                }
                out
            };
            // What:     Send the visible track indices when the window holds at least one track row.
            // Why:      An empty or header-only window has nothing to look up.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (indices.length > 0) viewportHost.send({ kind: "setVisibleTracks", indices });
            // ```
            if !indices.is_empty() {
                viewport_host.send(Command::SetVisibleTracks(indices));
            }
        });
}

/// What:
/// `refresh_track_row_flags` refreshes the cut flags of the track rows in view.
/// Why:
/// only a row in view asks Parley whether its second line was cut for the tooltip.
pub(super) fn refresh_track_row_flags(
    app: &AppWindow,
    first: i32,
    count: i32,
) {
    let first_row: usize = usize::try_from(first).unwrap_or(0);
    let row_count: usize = usize::try_from(count).unwrap_or(0);
    let state = read_screen();
    crate::ui_lists::refresh_visible_rows(app, &state.shown_rows, first_row, row_count);
}
