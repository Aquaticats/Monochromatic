//! Window binding for the track menu:
//! opens it for a row,
//! and runs the chosen action.
//!
//! What:
//! `wire` registers the menu request and selection callbacks;
//! `run_action` performs one action.
//! Why:
//! the menu's actions map onto engine commands,
//! platform file actions,
//! and feedback messages in one place.

/// Imports the path type that names the track the menu is open for.
use std::path::Path;
/// Imports the shared ownership type that shares the engine and host with the callbacks.
use std::rc::Rc;

/// Imports the command that the menu sends to the engine.
use music_player::command::Command;
/// Imports what the menu's Play asks of the row.
use music_player::row_activation::RowActivation;
/// Imports the engine that receives the commands.
use music_player::engine::Engine;
/// Imports the title that a menu shows for its track.
use search_core::track_entries::track_title_for;
/// Imports the menu actions and the list of them for a track.
use music_player::track_menu::{
    TrackMenuAction,
    track_menu_actions_for,
    track_menu_actions_for_lent_song,
};
/// Imports the component handle that reaches the window.
use slint::ComponentHandle;

/// Imports the file actions and their error type.
use crate::ui_files::{
    FileActionError,
    copy_text,
    show_in_file_manager,
};
/// Imports the host through which actions leave the window.
use crate::ui_host::Host;
/// Imports the pure menu texts and rows.
use crate::ui_menu_model::{
    copied_text,
    human_size,
    menu_items,
    menu_items_for_actions,
    moved_to_trash_text,
    shown_in_file_manager_text,
};
/// Imports the overlays that report the outcome of an action.
use crate::ui_overlays::{
    show_error,
    show_file_error,
    show_notice,
    show_undo,
};
/// Imports the model builder and the state accessors of the screen.
use crate::ui_screen::{
    model_of,
    read_screen,
    write_screen,
};
/// Imports the window and the generated menu row type.
use crate::{
    AppWindow,
    TrackMenuItem,
};

/// What:
/// `menu_dismissed` clears the menu highlight when the menu closes without an action.
/// Why:
/// the next opening of the menu must not start on the row that was highlighted before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function menuDismissed(): void { state.menuRing = null; }
/// ```
fn menu_dismissed() {
    tracing::debug!("track menu dismissed without an action");
    write_screen().menu_ring = None;
}

/// What:
/// `wire` registers the track menu callbacks on the window.
/// Why:
/// the list reports a menu request for a row,
/// and the menu reports the chosen row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wireMenu(app: AppWindow, engine: Engine): void { ... };
/// ```
pub(crate) fn wire(
    app: &AppWindow,
    engine: &Rc<Engine>,
) {
    wire_request(app);
    let select_weak = app.as_weak();
    let select_engine = engine.clone();
    app.on_menu_select(move |position| {
        if let Some(window) = select_weak.upgrade() {
            let chosen = match usize::try_from(position) {
                Ok(at) => {
                    let target = read_screen().menu_target();
                    let actions = menu_actions_of_target(target.as_ref());
                    actions.get(at).copied()
                }
                Err(_error) => None,
            };
            if let Some(action) = chosen {
                run_action(&window, select_engine.as_ref(), action);
            }
        }
    });
}

/// What:
/// `wire_request` registers the menu request and dismiss callbacks,
/// which need no engine.
/// Why:
/// the window tests open the menu from the keyboard and need the same request path without an engine.
pub(crate) fn wire_request(app: &AppWindow) {
    let request_weak = app.as_weak();
    app.on_menu_request(move |index| {
        if let Some(window) = request_weak.upgrade() {
            fill_menu(&window, usize::try_from(index).ok());
        }
    });
    app.on_menu_dismiss(menu_dismissed);
}

/// What:
/// `fill_menu` writes the title and rows of the menu for the library row `index`.
/// Why:
/// the details row shows the file size,
/// which `ui_menu_size` asks the drive for away from this thread.
fn fill_menu(
    window: &AppWindow,
    index: Option<usize>,
) {
    {
        let mut state = write_screen();
        state.aim_menu(index);
        // A menu the keyboard asked for opens with its first row highlighted; a pointer menu has no highlight until a
        // key moves it.
        state.menu_ring = if state.menu_by_key { Some(0) } else { None };
        state.menu_by_key = false;
    }
    let menu_ring = read_screen().menu_ring;
    window.set_menu_ring(match menu_ring {
        Some(row) => i32::try_from(row).unwrap_or(-1),
        None => -1,
    });
    let target = read_screen().menu_target();
    let Some((_index, name, path)) = target else {
        return;
    };
    // The size when the drive has it at once; a later answer fills its row by itself.
    let size = crate::ui_menu_size::ask(window, &path);
    let menu_rows = if is_lent_target(&path) {
        menu_items_for_actions(
            size.as_deref(),
            crate::ui_keys::platform(),
            track_menu_actions_for_lent_song(),
        )
    } else {
        menu_items(size.as_deref(), crate::ui_keys::platform())
    };
    let mut rows: Vec<TrackMenuItem> = Vec::new();
    for row in menu_rows {
        rows.push(TrackMenuItem {
            label: row.label.as_str().into(),
            label_before: row.label_before.as_str().into(),
            access: row.access.as_str().into(),
            label_after: row.label_after.as_str().into(),
            icon: row.icon,
            destructive: row.destructive,
            divider_before: row.divider_before,
            value: row.value.as_str().into(),
            shortcut: row.shortcut.as_str().into(),
        });
    }
    window.set_menu_title(track_title_for(&name).as_str().into());
    window.set_menu_items(model_of(rows));
    tracing::debug!("track menu filled");
}

/// Whether `path` is a song the document portal lent the player.
/// Why:
/// a lent song has no host folder to show and nothing may be written beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isLentTarget = (path: string): boolean => hasLentSong([path], process.env.XDG_RUNTIME_DIR);
/// ```
pub(crate) fn is_lent_target(path: &Path) -> bool {
    let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from);
    let owned = path.to_path_buf();
    return music_player::named_paths::has_lent_song(
        std::slice::from_ref(&owned),
        runtime_dir.as_deref(),
    );
}

/// The menu actions offered for the track at `path`,
/// or the full list when no path is open.
/// Why:
/// the menu rows and the keyboard shortcuts read the same list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const menuActionsForTarget = (path: string | undefined): TrackMenuAction[] =>
///   path !== undefined && isLentTarget(path) ? trackMenuActionsForLentSong() : trackMenuActionsFor();
/// ```
pub(crate) fn menu_actions_for_target(path: Option<&Path>) -> &'static [TrackMenuAction] {
    return match path {
        Some(one) if is_lent_target(one) => track_menu_actions_for_lent_song(),
        _ => track_menu_actions_for(),
    };
}

/// The menu actions offered for a saved menu target.
/// Why:
/// the menu code keeps its target as the row number,
/// name and path together,
/// and reads the path from it without a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const menuActionsOfTarget = (target: [number, string, string] | undefined): TrackMenuAction[] =>
///   menuActionsForTarget(target?.[2]);
/// ```
pub(crate) fn menu_actions_of_target(
    target: Option<&(usize, String, std::path::PathBuf)>,
) -> &'static [TrackMenuAction] {
    return match target {
        Some(one) => menu_actions_for_target(Some(one.2.as_path())),
        None => menu_actions_for_target(None),
    };
}

/// What:
/// `FileEffects` is the two actions of the menu that reach outside the window and that the user cannot see happen:
/// the clipboard write and the file manager.
/// Why:
/// both report success only through feedback,
/// so a window test swaps in effects that answer at once and reads the feedback,
/// and no test writes the real clipboard or starts a file manager.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface FileEffects { copyText(text: string): void; showInFileManager(path: string): void }
/// ```
pub(crate) trait FileEffects {
    /// What:
    /// `copy_text` writes text to the clipboard.
    fn copy_text(
        &self,
        text: &str,
    ) -> Result<(), FileActionError>;

    /// What:
    /// `show_in_file_manager` opens the file manager on a track's folder.
    fn show_in_file_manager(
        &self,
        path: &Path,
    ) -> Result<(), FileActionError>;
}

/// What:
/// `SystemFileEffects` is the production pair of file effects.
/// Why:
/// it forwards to the platform functions of `ui_files`.
struct SystemFileEffects;

/// The production effects.
impl FileEffects for SystemFileEffects {
    /// What:
    /// `copy_text` writes to the system clipboard.
    fn copy_text(
        &self,
        text: &str,
    ) -> Result<(), FileActionError> {
        return copy_text(text);
    }

    /// What:
    /// `show_in_file_manager` starts the platform file manager.
    fn show_in_file_manager(
        &self,
        path: &Path,
    ) -> Result<(), FileActionError> {
        return show_in_file_manager(path);
    }
}

/// What:
/// `run_action` performs one menu action on the track the menu was opened for,
/// with the platform's file effects.
/// Why:
/// the target is read from the state at selection time,
/// so the action uses the row the user saw.
pub(crate) fn run_action(
    window: &AppWindow,
    host: &dyn Host,
    action: TrackMenuAction,
) {
    run_action_with(window, host, &SystemFileEffects, action);
}

/// What:
/// `run_action_with` performs one menu action with the given file effects.
/// Why:
/// every action answers on screen:
/// a confirmation for the ones that change nothing visible (copy,
/// show) and an error for the ones that failed,
/// and a test checks that with effects that answer at once.
pub(crate) fn run_action_with(
    window: &AppWindow,
    host: &dyn Host,
    effects: &dyn FileEffects,
    action: TrackMenuAction,
) {
    let target = read_screen().menu_target();
    let Some((index, name, path)) = target else {
        show_error(window, "The track is no longer in the library.");
        return;
    };
    if is_lent_target(&path)
        && matches!(
            action,
            TrackMenuAction::ShowInFileManager | TrackMenuAction::MoveToTrash
        )
    {
        tracing::debug!(path = %path.display(), ?action, "the action is not offered for a lent song");
        return;
    }
    match action {
        TrackMenuAction::Play => crate::ui_wire::play_row_now(host, index, &path),
        TrackMenuAction::ShuffleFromHere => shuffle_from_here(host, index, &path),
        TrackMenuAction::Details => show_details(window, &name, &path),
        TrackMenuAction::ShowInFileManager => match effects.show_in_file_manager(&path) {
            Ok(()) => show_notice(window, &shown_in_file_manager_text(&file_name_of(&name))),
            Err(error) => show_file_error(window, &error),
        },
        TrackMenuAction::CopyFilename => {
            let file_name = file_name_of(&name);
            match effects.copy_text(&file_name) {
                Ok(()) => show_notice(window, &copied_text(&file_name)),
                Err(error) => show_error(window, &error.to_string()),
            }
        }
        // The trash is asked on its own thread, and the message comes with its answer.
        TrackMenuAction::MoveToTrash => crate::ui_trash::ask_to_move(window, &name, &path),
    }
}

/// What:
/// Fill in the measure of the inspected track,
/// including later analysis results.
/// Why:
/// Measurements arrive by path even when playback or the queue moves elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refreshDetails(window: Window) { window.details.update(measures.get(detailsTarget.path)); }
/// ```
pub(crate) fn refresh_details(window: &AppWindow) {
    if !window.get_details_open() {
        return;
    }
    let state = read_screen();
    // Borrow the path the menu captured without copying the library or the file name.
    let Some(path) = state.details_target.as_deref() else {
        return;
    };
    // Leave any length read from the header in place until a measured one arrives.
    let Some(measure) = state.measures.get(path) else {
        return;
    };
    let mut details = window.get_file_details();
    // Render the duration with the same clock as playback.
    if let Some(seconds) = measure.duration_secs {
        details.duration = crate::format_time(seconds).into();
    }
    // Keep the distinction between sampled estimates and exact true peaks.
    if let Some(peak) = measure.peak_dbtp {
        let value = music_player::track_measure::format_peak_dbtp(peak);
        details.peak = if measure.peak_exact {
            value.into()
        } else {
            format!("{value} (sampled)").into()
        };
    }
    window.set_file_details(details);
}

/// What:
/// Open on the requested row immediately and read its header away from the window thread.
/// Why:
/// A slow file must leave Close responsive and a late reply must never replace another file's facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const target = { path }; showDetails(name, target);
/// const header = await readHeader(path);
/// if (isOpen && currentTarget === target) fillIn(header);
/// ```
fn show_details(
    window: &AppWindow,
    name: &str,
    path: &Path,
) {
    // The shared path is the identity of this opening, independent of the row's position.
    let target = std::sync::Arc::<Path>::from(path);
    // Keep one reference on the screen and move the other to the reader.
    write_screen().details_target = Some(std::sync::Arc::clone(&target));
    // Keep every folder, including the filesystem root.
    let folder = path.parent().unwrap_or(path).display().to_string();
    // Named placeholders keep the rows stable while a read or the peak analysis is pending.
    window.set_file_details(crate::FileDetails {
        name: file_name_of(name).into(),
        folder: folder.into(),
        size: "Reading…".into(),
        duration: "Unknown".into(),
        sample_rate: "Reading…".into(),
        channels: "Reading…".into(),
        peak: "Not measured yet".into(),
    });
    window.set_details_open(true);
    refresh_details(window);
    tracing::info!("file details shown");

    // A weak reference lets the window close before the read finishes.
    let weak = window.as_weak();
    // What: Move the target and window reference to a worker, returning only plain data.
    // Why: Even asking for the size can block on a remote folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // worker.read(target).then(result => window?.show(result));
    // ```
    std::thread::spawn(move || {
        // A missing file still has a location the user may need.
        let size = match std::fs::metadata(&target) {
            Ok(meta) => human_size(meta.len()),
            Err(error) => {
                tracing::debug!(%error, "file details size unavailable");
                "Unknown".to_owned()
            }
        };
        // An unreadable header leaves each field independently unknown.
        let header = music_player::duration_probe::probe_audio_header(&target).unwrap_or_default();
        // Post back to the window thread where it is safe to change Slint properties.
        let posted = weak.upgrade_in_event_loop(move |app| {
            // Compare the opening itself, so even reopening a replaced file rejects its previous read.
            let current = read_screen().details_target.clone();
            // Closed details have no target, so nothing waits for this read any more.
            let is_the_same_opening = match &current {
                Some(active) => std::sync::Arc::ptr_eq(active, &target),
                None => false,
            };
            if !app.get_details_open() || !is_the_same_opening {
                return;
            }
            let mut details = app.get_file_details();
            details.size = size.into();
            // Measured lengths take precedence over a container estimate.
            if let Some(seconds) = header.duration_secs {
                details.duration = crate::format_time(seconds).into();
            }
            // Give the rate its unit only when the header reported one.
            details.sample_rate = match header.sample_rate {
                Some(rate) => format!("{rate} Hz").into(),
                None => "Unknown".into(),
            };
            // Report the original count, including multichannel files.
            details.channels = match header.channels {
                Some(count) => count.to_string().into(),
                None => "Unknown".into(),
            };
            app.set_file_details(details);
            refresh_details(&app);
            tracing::debug!("file details header read");
        });
        // The window can have closed during the read.
        if let Err(error) = posted {
            tracing::debug!(%error, "file details window closed before the header arrived");
        }
    });
}

/// What:
/// `show_moved_to_trash` says that the file moved,
/// with Undo only when there is a way back.
/// Why:
/// the move is done either way,
/// and an Undo known to fail is not offered.
pub(crate) fn show_moved_to_trash(
    window: &AppWindow,
    name: &str,
    path: &Path,
    way_back: bool,
) {
    let message = moved_to_trash_text(&file_name_of(name));
    if way_back {
        show_undo(window, &message, path.to_path_buf());
    } else {
        show_notice(window, &message);
    }
}

/// What:
/// `shuffle_from_here` shuffles the selected page and starts the track at `index`.
/// Why:
/// Android's shuffle-from-here sets the page scope,
/// then the shuffle mode,
/// then plays the index (D7).
fn shuffle_from_here(
    host: &dyn Host,
    index: usize,
    path: &Path,
) {
    crate::keystore_notices::note_track_picked();
    crate::ui_wire::send_shown_page(host);
    host.send(Command::SetPlaybackMode(
        music_player::command::PlaybackMode::ShufflePage,
    ));
    host.send(Command::PressRow {
        row: index,
        path: path.to_path_buf(),
        activation: RowActivation::SelectAndPlay,
    });
}

/// What:
/// `file_name_of` drops the folders from a display path,
/// keeping the file name with its extension.
/// Why:
/// Copy filename copies the file name,
/// not the folder path.
fn file_name_of(display_path: &str) -> String {
    return search_core::display_path::last_segment(display_path).to_string();
}
