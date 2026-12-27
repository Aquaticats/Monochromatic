//! Window side of the show-in-file-manager package:
//! the words for its two answers,
//! the error mapping,
//! the notice on the window thread,
//! and the Wayland activation token.
//!
//! What:
//! `show_answer` shows the package's outcome in the window,
//! `said_of` turns that outcome into its notice or error,
//! and `activation_token_for_the_file_manager` asks Wayland for a token for this window.
//! Why:
//! the track menu calls one package action;
//! its answer arrives on a worker thread and needs the window's own plain words.

/// Imports the component handle trait that reaches the window behind the component,
/// which only the Wayland token on Linux asks for.
#[cfg(target_os = "linux")]
use slint::ComponentHandle;
/// Imports the window handle type the answer queue borrows.
use slint::Weak;

/// Imports the window component.
use crate::AppWindow;
/// Imports the file action error type the window shows.
use crate::ui_files::FileActionError;
/// Imports the two notice wordings of the menu model.
use crate::ui_menu_model::{
    opened_folder_in_file_manager_text,
    shown_in_file_manager_text,
};
/// Imports the overlays that report an outcome or an error on the window.
use crate::ui_overlays::{
    show_file_error,
    show_notice,
};
/// Imports the package answer types.
use monochromatic_show_in_file_manager::{
    Answer as ShowInFileManagerAnswer,
    ShowError as ShowInFileManagerError,
    Shown as ShowInFileManagerShown,
};

/// What:
/// `said_of` turns the package's outcome into the text of its notice or its error.
/// Why:
/// `Shown::Selected` and `Shown::FolderOpened` have different sentences,
/// and a failure keeps the window's file-action wording.
pub(crate) fn said_of(
    outcome: ShowInFileManagerAnswer,
    file_name: &str,
) -> Result<String, FileActionError> {
    return match outcome {
        Ok(ShowInFileManagerShown::Selected) => Ok(shown_in_file_manager_text(file_name)),
        Ok(ShowInFileManagerShown::FolderOpened) => {
            Ok(opened_folder_in_file_manager_text(file_name))
        }
        Err(error) => Err(file_action_error_of_show(error)),
    };
}

/// What:
/// `show_answer` shows in the window what the file manager did.
/// Why:
/// the answer can come from the package's worker thread,
/// and on the window's own thread it is shown at once without waiting for an event loop turn.
pub(crate) fn show_answer(
    weak: &Weak<AppWindow>,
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
pub(crate) fn file_action_error_of_show(error: ShowInFileManagerError) -> FileActionError {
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
pub(crate) fn activation_token_for_the_file_manager(window: &AppWindow) -> Option<String> {
    /// Imports winit's accessor for reading winit's window.
    use i_slint_backend_winit::WinitWindowAccessor;
    return window
        .window()
        .with_winit_window(crate::wayland_activation::activation_token)
        .flatten();
}

/// Other systems raise their file manager without an activation token.
#[cfg(not(target_os = "linux"))]
pub(crate) fn activation_token_for_the_file_manager(_window: &AppWindow) -> Option<String> {
    return None;
}
