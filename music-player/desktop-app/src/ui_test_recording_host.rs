//! A recording host for the window tests.
//!
//! What:
//! `RecordingHost` is a host that records what the shortcuts ask for and does nothing else.
//! Why:
//! a test must see the request without playing audio,
//! opening a dialog,
//! trashing a file or ending the process.

/// Imports the cell types that the recording host keeps its log in.
use std::cell::{
    Cell,
    RefCell,
};

/// Imports the command that the recording host logs.
use music_player::command::Command;
/// Imports the activation a row press carries.
use music_player::row_activation::RowActivation;
/// Imports the menu action that the recording host logs.
use music_player::track_menu::TrackMenuAction;

/// Imports the window under test.
use crate::AppWindow;
/// Imports the host trait that the recording host implements.
use crate::ui_host::Host;

/// What:
/// `RecordingHost` is a host that records what the shortcuts ask for and does nothing else.
/// Why:
/// a test must see the request without playing audio,
/// opening a dialog,
/// trashing a file or ending the process.
#[derive(Default)]
pub(crate) struct RecordingHost {
    /// The engine commands sent,
    /// in order,
    /// described as short texts.
    pub sent: RefCell<Vec<String>>,
    /// How many times the system folder dialog was requested.
    pub dialogs: Cell<u32>,
    /// How many times quitting was requested.
    pub quits: Cell<u32>,
    /// The track menu actions run on a row,
    /// in order.
    pub row_actions: RefCell<Vec<TrackMenuAction>>,
}

/// Methods of `RecordingHost`.
impl RecordingHost {
    /// What:
    /// `describe` writes a command as a short text a test can compare.
    /// Why:
    /// `Command` is not `Debug`,
    /// and the tests need only its kind and a number or two.
    fn describe(command: &Command) -> String {
        return match command {
            Command::TogglePlay => "toggle".to_owned(),
            Command::Prev => "prev".to_owned(),
            Command::Next => "next".to_owned(),
            Command::Play => "play".to_owned(),
            Command::Pause => "pause".to_owned(),
            Command::Seek(seconds) => format!("seek {seconds}"),
            Command::SetPlaybackMode(mode) => format!("mode {mode:?}"),
            Command::SetPageScope(indices) => format!("scope {}", indices.len()),
            Command::SelectIndex(index) => format!("select {index}"),
            Command::SelectPage(identity) => format!("page {identity}"),
            Command::PressRow {
                activation: RowActivation::TogglePlay,
                ..
            } => "toggle".to_owned(),
            Command::PressRow {
                row,
                ..
            } => format!("select {row}"),
            Command::WatchFileDetails(Some(path)) => format!("watch-details {}", path.display()),
            Command::WatchFileDetails(None) => "watch-details none".to_owned(),
            _ => "other".to_owned(),
        };
    }

    /// What:
    /// `sent_texts` lists the commands sent so far.
    /// Why:
    /// tests compare the whole list.
    pub(crate) fn sent_texts(&self) -> Vec<String> {
        return self.sent.borrow().clone();
    }

    /// What:
    /// `clear` forgets everything recorded so far.
    /// Why:
    /// a test checks one key at a time.
    pub(crate) fn clear(&self) {
        self.sent.borrow_mut().clear();
        self.row_actions.borrow_mut().clear();
        self.dialogs.set(0);
        self.quits.set(0);
    }
}

/// The recording host.
impl Host for RecordingHost {
    /// What:
    /// `send` records the command.
    fn send(
        &self,
        command: Command,
    ) {
        self.sent.borrow_mut().push(Self::describe(&command));
        // A press that starts the row reads as the selection and the start it asks for.
        if matches!(
            command,
            Command::PressRow {
                activation: RowActivation::SelectAndPlay,
                ..
            }
        ) {
            self.sent.borrow_mut().push("play".to_owned());
        }
    }

    /// What:
    /// `pick_folder` counts the request instead of opening a dialog.
    fn pick_folder(&self) {
        self.dialogs.set(self.dialogs.get() + 1);
    }

    /// What:
    /// `quit` counts the request instead of ending the process.
    fn quit(&self) {
        crate::ui_file_details::cancel_pending();
        self.quits.set(self.quits.get() + 1);
    }

    /// What:
    /// `run_row_action` records the action instead of touching a file.
    fn run_row_action(
        &self,
        _window: &AppWindow,
        action: TrackMenuAction,
    ) {
        self.row_actions.borrow_mut().push(action);
    }
}
