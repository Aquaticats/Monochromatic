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
/// Imports the engine that receives the commands.
use music_player::engine::Engine;
/// Imports what the menu's Play asks of the row.
use music_player::row_activation::RowActivation;
/// Imports the menu actions and the list of them for a track.
use music_player::track_menu::{
    TrackMenuAction,
    track_menu_actions_for_lent_song,
    track_menu_actions_offering,
};
/// Imports the title that a menu shows for its track.
use search_core::track_entries::track_title_for;
/// Imports the component handle that reaches the window.
use slint::ComponentHandle;

/// Imports the file actions and their error type.
use crate::ui_files::{
    FileActionError,
    copy_text,
};
/// Imports the host through which actions leave the window.
use crate::ui_host::Host;
/// Imports the pure menu texts and rows.
use crate::ui_menu_model::{
    copied_text,
    menu_items_for_actions,
    moved_to_trash_text,
    opened_folder_in_file_manager_text,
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
/// Imports the package that opens the file manager with the file selected.
use monochromatic_show_in_file_manager::{
    Answer as ShowInFileManagerAnswer,
    ShowError as ShowInFileManagerError,
    Shown as ShowInFileManagerShown,
    show_in_file_manager as package_show_in_file_manager,
};

/// Whether the trash entry is offered for the track at `path`.
/// What:
///     in an opened-songs list it reads the answer the drive's thread gave for the song's folder,
///     offering the entry until that answer says no;
/// in an ordinary folder it always offers the entry.
/// Why:
///     the window thread never asks the disk,
/// so a silent share cannot hold the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offeredTrashFor(path: string): boolean {
///   const s = readScreen();
///   return s.openedSongs ? (s.openedFolderWritable.get(dirname(path)) ?? true) : true;
/// }
/// ```
fn offered_trash_for(path: &Path) -> bool {
    let state = read_screen();
    if !state.opened_songs {
        return true;
    }
    let Some(folder) = path.parent() else {
        return true;
    };
    return state
        .opened_folder_writable
        .get(folder)
        .copied()
        .unwrap_or(true);
}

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
                Ok(at) => read_screen().menu_actions.get(at).copied(),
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
    let actions = actions_offered_for(&path);
    write_screen().menu_actions = actions.to_vec();
    let mut rows: Vec<TrackMenuItem> = Vec::new();
    for row in menu_items_for_actions(size.as_deref(), crate::ui_keys::platform(), actions) {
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

/// The menu actions offered for the track at `path`:
/// a lent song has neither the file manager nor the trash,
/// and a song whose folder may not be written has no trash.
/// Why:
/// one place decides it;
/// the open menu keeps the answer in `menu_actions`,
/// which its rows,
/// its keys and a click read,
/// and a shortcut without a menu asks here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actionsOfferedFor = (path: string): readonly TrackMenuAction[] =>
///   isLentTarget(path) ? trackMenuActionsForLentSong() : trackMenuActionsOffering(offeredTrashFor(path));
/// ```
pub(crate) fn actions_offered_for(path: &Path) -> &'static [TrackMenuAction] {
    if is_lent_target(path) {
        return track_menu_actions_for_lent_song();
    }
    return track_menu_actions_offering(offered_trash_for(path));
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
    /// `show_in_file_manager` opens the file manager on a track's folder with the file selected
    /// and calls `answer` later with what happened.
    fn show_in_file_manager(
        &self,
        path: &Path,
        activation_token: Option<&str>,
        answer: Box<dyn FnOnce(ShowInFileManagerAnswer) + Send + 'static>,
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
    /// `show_in_file_manager` starts the platform file manager and hands the package's answer on.
    fn show_in_file_manager(
        &self,
        path: &Path,
        activation_token: Option<&str>,
        answer: Box<dyn FnOnce(ShowInFileManagerAnswer) + Send + 'static>,
    ) -> Result<(), FileActionError> {
        return package_show_in_file_manager(path, activation_token, answer)
            .map_err(file_action_error_of_show);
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
    if !actions_offered_for(&path).contains(&action) {
        tracing::info!(path = %path.display(), ?action, "the action is not offered for this song");
        return;
    }
    match action {
        TrackMenuAction::Play => crate::ui_wire::play_row_now(host, index, &path),
        TrackMenuAction::ShuffleFromHere => shuffle_from_here(host, index, &path),
        TrackMenuAction::Details => {
            crate::ui_file_details::show_details(window, host, &name, &path)
        }
        TrackMenuAction::ShowInFileManager => {
            let file_name = file_name_of(&name);
            let weak = window.as_weak();
            let activation_token = activation_token_for_the_file_manager(window);
            let answer = Box::new(move |outcome: ShowInFileManagerAnswer| {
                let said: Result<String, FileActionError> = match outcome {
                    Ok(ShowInFileManagerShown::Selected) => {
                        Ok(shown_in_file_manager_text(&file_name))
                    }
                    Ok(ShowInFileManagerShown::FolderOpened) => {
                        Ok(opened_folder_in_file_manager_text(&file_name))
                    }
                    Err(error) => Err(file_action_error_of_show(error)),
                };
                show_file_manager_answer(&weak, said);
            });
            if let Err(error) =
                effects.show_in_file_manager(&path, activation_token.as_deref(), answer)
            {
                show_file_error(window, &error);
            }
        }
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
/// `show_file_manager_answer` shows in the window what the file manager did.
/// Why:
/// the answer can come from the package's worker thread,
/// and on the window's own thread it is shown at once without waiting for an event loop turn.
fn show_file_manager_answer(
    weak: &slint::Weak<AppWindow>,
    said: Result<String, FileActionError>,
) {
    if let Some(shown_window) = weak.upgrade() {
        show_said(&shown_window, said);
        return;
    }
    if let Err(error) = weak.upgrade_in_event_loop(move |queued_window| {
        show_said(&queued_window, said);
    }) {
        tracing::debug!(%error, "the window was gone when the file manager answered");
    }
}

/// What:
/// `show_said` puts a file manager answer on screen as its notice or its error.
fn show_said(
    window: &AppWindow,
    said: Result<String, FileActionError>,
) {
    match said {
        Ok(text) => show_notice(window, &text),
        Err(error) => show_file_error(window, &error),
    }
}

/// What:
/// `file_action_error_of_show` words a package failure as this window's file action error.
/// Why:
/// the window keeps its own plain sentences for failures.
fn file_action_error_of_show(error: ShowInFileManagerError) -> FileActionError {
    return match error {
        ShowInFileManagerError::NoFolder(path) => FileActionError::NoParent(path),
        ShowInFileManagerError::CouldNotStart(detail) => FileActionError::Spawn(detail),
        ShowInFileManagerError::NoAnswer(detail) => FileActionError::NoAnswer(detail),
    };
}

/// What:
/// `activation_token_for_the_file_manager` asks Wayland for a token for this window,
/// or answers `None` on a system or session without Wayland activation.
/// Why:
/// the token lets the file manager's window come to the front.
#[cfg(target_os = "linux")]
fn activation_token_for_the_file_manager(window: &AppWindow) -> Option<String> {
    use i_slint_backend_winit::WinitWindowAccessor;
    return window
        .window()
        .with_winit_window(crate::wayland_activation::activation_token)
        .flatten();
}

/// Other systems raise their file manager without an activation token.
#[cfg(not(target_os = "linux"))]
fn activation_token_for_the_file_manager(_window: &AppWindow) -> Option<String> {
    return None;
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
/// not the folder path,
/// and the file details dialog shows it as the track's name.
pub(super) fn file_name_of(display_path: &str) -> String {
    return search_core::display_path::last_segment(display_path).to_string();
}
