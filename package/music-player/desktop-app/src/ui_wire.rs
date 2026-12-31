//! Window callbacks for the library screen:
//! each user action becomes engine commands.
//!
//! What:
//! `wire` registers the transport,
//! row,
//! mode,
//! folder picker and open-folder callbacks on `AppWindow`.
//! Why:
//! `main` stays a startup sequence,
//! and the mapping from user action to `Command` lives in one place.
//! The folder chooser that the Open callback starts lives in `ui_wire/folder_dialog.rs`.

/// What:
/// `mod folder_dialog;` the folder chooser and the messages it may post to the window
/// (`src/ui_wire/folder_dialog.rs`).
/// Why:
/// the chooser blocks on a worker thread and posts its answer back,
/// which is a different concern from the callbacks registered here,
/// and it is started from the Open callback below.
mod folder_dialog;

/// `mod row_press;` what a press on a shown row sends to the engine (`src/ui_wire/row_press.rs`).
mod row_press;

/// Re-exports the row presses,
/// which the keys,
/// the menu and Search call through this module's path.
pub(crate) use self::row_press::{
    play_row,
    play_row_now,
    send_shown_page,
};

/// Re-exports the chooser entry,
/// which the window's host and overlays start through this module's path.
pub(crate) use self::folder_dialog::open_folder_dialog;

/// Imports the shared ownership type that shares the engine and host with the callbacks.
use std::rc::Rc;

/// Imports the command that callbacks send to the engine.
use music_player::command::Command;
/// Imports the engine that receives the commands.
use music_player::engine::Engine;
/// Imports the focus zones that the window reports as integers.
use music_player::keymap::FocusZone;
/// Imports the component handle that reaches the window.
use slint::{
    ComponentHandle,
    SharedString,
};

/// Imports the host through which actions leave the window.
use crate::ui_host::Host;

/// Imports the window that the callbacks are registered on.
use crate::AppWindow;
/// Imports the conversion of the window's integer to a playback mode.
use crate::ui_playback::int_to_playback_mode;
/// Imports the projection and the state accessors of the screen.
use crate::ui_screen::{
    project,
    read_screen,
    write_screen,
};
/// Imports the folder selection and the page scope lookup.
use crate::ui_screen_view::select_folder_label;

thread_local! {
    /// What:
    /// the main window,
    /// for messages raised from a worker thread through the event loop.
    /// Why:
    /// the folder chooser runs off the UI thread and,
    /// when none exists,
    /// must show a message in the window.
    static MAIN_WINDOW: std::cell::RefCell<Option<slint::Weak<AppWindow>>> = const { std::cell::RefCell::new(None) };
}

/// What:
/// `wire` registers every library-screen callback on the window.
/// Why:
/// the callbacks share the engine handle,
/// so they are registered together after the engine starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wire(app: AppWindow, engine: Engine): void { ... }
/// ```
pub(crate) fn wire(
    app: &AppWindow,
    engine: &Rc<Engine>,
) {
    MAIN_WINDOW.set(Some(app.as_weak()));
    let host: Rc<dyn Host> = Rc::clone(engine) as Rc<dyn Host>;
    wire_host_callbacks(app, &host);
    wire_track_viewport(app, &host);
    let open_sender = engine.sender();
    app.on_open_files(move || {
        open_folder_dialog(open_sender.clone());
    });
    crate::ui_overlays::wire(app, engine);
    crate::ui_trash::wire(engine.sender());
    crate::ui_menu::wire(app, engine);
    // What:     Pass the engine handle to the Settings wiring. Comment on the changed call.
    // Why:      The memory setting sends a new limit to the peak cache actor directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // uiSettings.wire(app, engine);
    // ```
    crate::ui_settings::wire(app, engine);
    crate::ui_search::wire(app, engine);
    crate::keystore_notices::wire(app, engine);
    crate::ui_folder_write_notice::wire(
        app,
        music_player::folder_write_notification::open_help_page,
    );
}

/// What:
/// `mark_user_acted` records that the user has started to drive the player.
/// Why:
/// the one-time reveal of the restored playing track must not fire for a track the user starts themselves,
/// which would scroll the list under them.
pub(crate) fn mark_user_acted() {
    {
        let mut state = write_screen();
        state.startup_reveal_done = true;
    }
}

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
fn wire_track_viewport(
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
fn refresh_track_row_flags(
    app: &AppWindow,
    first: i32,
    count: i32,
) {
    let first_row: usize = usize::try_from(first).unwrap_or(0);
    let row_count: usize = usize::try_from(count).unwrap_or(0);
    let state = read_screen();
    crate::ui_lists::refresh_visible_rows(app, &state.shown_rows, first_row, row_count);
}

/// What:
/// `wire_host_callbacks` registers the callbacks that only send commands to a host:
/// the transport deck,
/// row play,
/// folder pick,
/// the picker toggle and the keyboard.
/// Why:
/// the window tests register the same callbacks with a recording host,
/// so a click or a key reaches the same code as in the application.
pub(crate) fn wire_host_callbacks(
    app: &AppWindow,
    host: &Rc<dyn Host>,
) {
    crate::ui_deck_labels::wire_deck_labels(app.global::<crate::DeckLabels>());
    // The track pane reports its width when the window is resized, so the Rust side measures the names again at that
    // width and keeps the same row at the top.
    let pane_width_weak = app.as_weak();
    app.global::<crate::TrackLayout>()
        .on_pane_width_changed(move |width| {
            if let Some(window) = pane_width_weak.upgrade() {
                crate::ui_lists::pane_width_changed(&window, width);
            }
        });
    // Test windows install the cut-flag refresh alone; the application's own viewport callback below also reports
    // the visible track rows to the engine.
    let viewport_weak = app.as_weak();
    app.global::<crate::TrackLayout>()
        .on_viewport_changed(move |first, count| {
            if let Some(window) = viewport_weak.upgrade() {
                refresh_track_row_flags(&window, first, count);
            }
        });
    wire_transport(app, host);
    wire_library(app, host);
    wire_keys(app, host);
    let details_host = Rc::clone(host);
    let closed_weak = app.as_weak();
    app.on_details_closed(move || {
        details_host.send(Command::WatchFileDetails(None));
        if let Some(window) = closed_weak.upgrade() {
            crate::ui_file_details::dialog_closed(&window);
        }
    });
    let layout_weak = app.as_weak();
    app.on_details_layout_changed(move || {
        if let Some(window) = layout_weak.upgrade() {
            crate::ui_file_details::layout_changed(&window);
        }
    });
    end_stale_hover(app);
}

/// Ends the pointer's hover when controls went from under it without it moving (the round button's deck,
/// D162),
/// so no tooltip of a control that is gone stays on screen.
/// The next move of the pointer hovers again.
fn end_stale_hover(app: &AppWindow) {
    let weak = app.as_weak();
    app.on_hover_is_stale(move || {
        let later = weak.clone();
        // After the event that said so has been handled: a window takes no event while it handles one.
        slint::Timer::single_shot(std::time::Duration::ZERO, move || {
            if let Some(window) = later.upgrade() {
                window
                    .window()
                    .dispatch_event(slint::platform::WindowEvent::PointerExited);
            }
        });
    });
}

/// What:
/// `wire_transport` registers play,
/// previous,
/// next,
/// seek and mode callbacks.
/// Why:
/// the transport deck and the mode group send these without knowing the engine.
fn wire_transport(
    app: &AppWindow,
    host: &Rc<dyn Host>,
) {
    let toggle_host = Rc::clone(host);
    app.on_toggle_play(move || {
        mark_user_acted();
        toggle_play(toggle_host.as_ref());
    });
    let prev_host = Rc::clone(host);
    app.on_prev(move || {
        mark_user_acted();
        crate::keystore_notices::note_track_picked();
        prev_host.send(Command::Prev);
    });
    let next_host = Rc::clone(host);
    app.on_next(move || {
        mark_user_acted();
        crate::keystore_notices::note_track_picked();
        next_host.send(Command::Next);
    });
    let seek_host = Rc::clone(host);
    app.on_seek(move |secs| seek_host.send(Command::Seek(f64::from(secs))));
    let reveal_weak = app.as_weak();
    app.on_reveal_playing(move || {
        if let Some(window) = reveal_weak.upgrade() {
            crate::ui_keys_actions::reveal_playing(&window);
        }
    });
    let folder_reveal_weak = app.as_weak();
    app.on_reveal_folder(move || {
        if let Some(window) = folder_reveal_weak.upgrade() {
            crate::ui_keys_actions::reveal_playing_folder(&window);
        }
    });
    let mode_host = Rc::clone(host);
    let mode_weak = app.as_weak();
    app.on_select_mode(move |mode| {
        if mode_weak.upgrade().is_some() {
            send_shown_page(mode_host.as_ref());
            mode_host.send(Command::SetPlaybackMode(int_to_playback_mode(mode)));
        }
    });
}

/// What:
/// `wire_library` registers row play and the folder picker callbacks.
/// Why:
/// these change the selected folder or start a track,
/// and each one ends with a window projection.
fn wire_library(
    app: &AppWindow,
    host: &Rc<dyn Host>,
) {
    let row_host = Rc::clone(host);
    let row_weak = app.as_weak();
    app.on_select_index(move |index| {
        if let Some(window) = row_weak.upgrade() {
            mark_user_acted();
            // Resume keyboard navigation from the clicked track without issuing a reveal.
            write_screen().ring_track = Some(index);
            play_row(
                row_host.as_ref(),
                usize::try_from(index).unwrap_or(usize::MAX),
            );
            project(&window);
        }
    });
    let picker_weak = app.as_weak();
    app.on_toggle_picker(move |by_key| {
        if let Some(window) = picker_weak.upgrade() {
            crate::ui_keys_actions::toggle_folder_button(&window, by_key);
        }
    });
    let folder_host = Rc::clone(host);
    let folder_weak = app.as_weak();
    app.on_name_pointer_event(log_folder_pointer_event);
    app.on_select_folder(move |label| {
        if let Some(window) = folder_weak.upgrade() {
            mark_user_acted();
            // Resume keyboard navigation from the clicked folder without issuing a reveal.
            write_screen().ring_folder = Some(label.to_string());
            select_folder(folder_host.as_ref(), label.as_str());
            project(&window);
            // What:
            // `ui_state_log::emit` writes one line naming the folder the click opened.
            // Why:
            // the `project` call in this closure already shows that folder, and the end-to-end run reads the
            // click's effect from this line. Without it the run waited for whatever line came next: measured on
            // 2026-11-08, a click that reached the name row in 0.15 ms was reported opened 2.4 s later under the
            // run's CPU quota, and 14.5 s later on a loaded host, so the check called the click lost.
            crate::ui_state_log::emit(&window, "folder-select");
        }
    });
}

/// What:
/// `log_folder_pointer_event` writes one debug line per press and release over a folder name.
/// Why:
/// the end-to-end run keeps the app's log beside a failing click,
/// and that log must say whether a press reached the picker at all and which name row it landed on:
/// a click that changed nothing is otherwise the same silence as a click the compositor never sent.
/// A hover writes a move per frame,
/// so only the press and the release are written.
fn log_folder_pointer_event(
    label: SharedString,
    kind: SharedString,
) {
    if kind.as_str() == "move" {
        return;
    }
    tracing::debug!(
        folder = label.as_str(),
        kind = kind.as_str(),
        "a pointer event reached a folder name",
    );
}

/// What:
/// `wire_keys` routes each key press and release from the window's key scope to the shortcut handler,
/// and the focus zone and list focus reports to the list rings.
/// Why:
/// the window answers true when a shortcut used the key,
/// so the focused field keeps every other key.
fn wire_keys(
    app: &AppWindow,
    host: &Rc<dyn Host>,
) {
    crate::ui_hints::install_texts(app);
    let key_weak = app.as_weak();
    let press_host = Rc::clone(host);
    app.on_key_pressed(move |text, ctrl, meta, alt, shift, repeat, in_popup| {
        let Some(window) = key_weak.upgrade() else {
            return false;
        };
        let key = crate::ui_keys::RawKey {
            text: text.to_string(),
            ctrl,
            meta,
            alt,
            shift,
            repeat,
            in_popup,
        };
        return crate::ui_keys::on_key_pressed(&window, press_host.as_ref(), &key);
    });
    let release_weak = app.as_weak();
    app.on_key_released(move |text, ctrl, meta, alt, shift| {
        if let Some(window) = release_weak.upgrade() {
            let key = crate::ui_keys::RawKey {
                text: text.to_string(),
                ctrl,
                meta,
                alt,
                shift,
                repeat: false,
                in_popup: false,
            };
            crate::ui_keys::on_key_released(&window, &key);
        }
    });
    let list_weak = app.as_weak();
    app.on_list_focused(move |zone| {
        if let Some(window) = list_weak.upgrade() {
            crate::ui_lists::list_focused(&window, FocusZone::from_int(zone));
        }
    });
    let zone_weak = app.as_weak();
    app.global::<crate::Focus>().on_zone_changed(move |zone| {
        tracing::debug!(zone, "the focus zone changed");
        if let Some(window) = zone_weak.upgrade() {
            crate::ui_state_log::emit(&window, "focus");
        }
    });
}

/// What:
/// `select_folder` selects the folder named `label`,
/// closes the picker,
/// and scopes the engine to it.
/// Why:
/// the selection and the engine scope come from the same state write.
pub(crate) fn select_folder(
    engine: &dyn Host,
    label: &str,
) {
    crate::ui_file_details::cancel_pending();
    let chosen: bool = select_folder_label(&mut write_screen(), label).is_some();
    if chosen {
        send_shown_page(engine);
    }
}

/// What:
/// `toggle_play` is the play and pause button and key:
/// with nothing selected it first sends the shown page's scope,
/// so the engine starts the first track of the folder on screen.
/// Why:
/// the engine knows no shown page until it is told one,
/// and Play with nothing selected must start the first row of the page the user is looking at (EM2).
pub(crate) fn toggle_play(engine: &dyn Host) {
    crate::keystore_notices::note_track_picked();
    show_the_page_when_nothing_is_chosen(engine);
    // What:     ask the engine to start or stop.
    engine.send(Command::TogglePlay);
}

/// What:
///     `press_play` is the start half of `toggle_play`:
///     it asks to play,
///     and never to pause.
/// Why:
///     A system's Play button is not a toggle;
///     pressed twice before the window heard that the player plays,
///     a toggle would pause again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pressPlay(engine: Host): void
/// ```
pub(crate) fn press_play(engine: &dyn Host) {
    crate::keystore_notices::note_track_picked();
    show_the_page_when_nothing_is_chosen(engine);
    engine.send(Command::Play);
}

/// What:
///     With tracks listed and none chosen,
///     send the shown page before a press that starts the player.
/// Why:
///     The engine then starts in the page the person sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showThePageWhenNothingIsChosen(engine: Host): void
/// ```
fn show_the_page_when_nothing_is_chosen(engine: &dyn Host) {
    let nothing_selected: bool = {
        let state = read_screen();
        state.current_index.is_none() && !state.names.is_empty()
    };
    if nothing_selected {
        send_shown_page(engine);
    }
}
