//! A press on a row while the walk of the folder is still running.
//!
//! What:
//! The pressed file is loaded by its path at once,
//! with a list of that one file standing in.
//! The list of every row shown at the press is made on another thread and installed when it is ready.
//! Why:
//! the controller's thread also feeds the sound,
//! and making a list costs what its length costs:
//! seconds for a library of a million tracks.
//!
//! "Next",
//! "Previous",
//! the end of the track and what the window says about its page
//! wait for the list,
//! which is the only thing that can answer them.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use crate::command::Command;
use crate::controller::Controller;
use crate::prepared_track_list::PreparedList;

/// What waits for the list of the rows shown at the press.
#[derive(Default)]
pub(crate) struct Held {
    /// The page the window said it shows.
    page_scope: Option<Command>,
    /// The rows the window said are in view.
    visible: Option<Command>,
    /// Every "Next" and "Previous",
    /// in order.
    moves: Vec<Command>,
    /// Whether the pressed track played to its end.
    pub(crate) ended: bool,
}

/// A press whose list is still being made.
pub(crate) struct ListOfThePress {
    /// The pressed row,
    /// which is its place in the list to come.
    row: usize,
    /// The folder the rows are of.
    root: Option<PathBuf>,
    /// The one-file list that stands in;
    /// the list to come takes its place and no other's.
    stand_in: Arc<Vec<PathBuf>>,
    /// Where the list arrives.
    ready: Receiver<PreparedList>,
    held: Held,
}

impl Controller {
    /// Choose a row of a walk that is still running:
    /// the list becomes the rows shown so far,
    /// and the pressed one is loaded at once.
    /// Nothing is chosen,
    /// and `false` comes back,
    /// when no walk is showing rows.
    ///
    /// The walk goes on behind it:
    /// the whole list takes the place of these rows when it arrives.
    pub(crate) fn press_walked_row(&mut self, row: usize) -> bool {
        // `.cloned()` copies the path, so the rows are free to change.
        let Some(path) = self.folder_questions.rows.get(row).cloned() else {
            return false;
        };
        let root: Option<PathBuf> = self.source_root.clone();
        self.queue.set_display_root(root.clone());
        self.queue.set_tracks(vec![path.clone()]);
        self.queue.play_index(0);
        self.folder_questions.pressed = Some(path);
        self.make_the_list_of_the_press(row, root);
        let loaded: bool = self.load_selected();
        // The restart's page and its walk keep the pressed row from here on.
        if let Some(run) = self.restore_run.as_mut() {
            run.early = true;
            run.loaded = loaded;
            run.cached_start = false;
            run.position = 0.0;
        }
        // A file that would not open waits for the look at the folder, as a press in a listed library does.
        if self.waiting_failures.chosen.is_none() {
            self.set_playing(false);
        }
        return true;
    }

    /// Make the list of the rows shown so far on a thread of its own.
    fn make_the_list_of_the_press(&mut self, row: usize, root: Option<PathBuf>) {
        // Copies a pointer for each batch.
        let rows = self.folder_questions.rows.clone();
        let (made, ready) = mpsc::channel::<PreparedList>();
        let list_root: Option<PathBuf> = root.clone();
        let controller_thread: std::thread::Thread = std::thread::current();
        let _detached = std::thread::spawn(move || {
            let list: PreparedList = PreparedList::prepare(rows.to_paths(), list_root.as_deref());
            // A list nobody waits for any more is freed here.
            if made.send(list).is_ok() {
                controller_thread.unpark();
            }
        });
        // A second press keeps what the window said about its page; the moves made before it are passed by.
        let held: Held = match self.folder_questions.press_list.take() {
            Some(before) => Held { moves: Vec::new(), ended: false, ..before.held },
            None => Held::default(),
        };
        self.folder_questions.press_list = Some(ListOfThePress {
            row,
            root,
            stand_in: self.queue.shared_tracks(),
            ready,
            held,
        });
    }

    /// The press whose list is still to come,
    /// while its one file still stands in for it.
    fn waiting_press(&self) -> Option<&ListOfThePress> {
        return self.folder_questions.press_list.as_ref().filter(|press| {
            return Arc::ptr_eq(&press.stand_in, &self.queue.shared_tracks()) && press.root == self.source_root;
        });
    }

    /// Whether the list of a press is still being made.
    pub(crate) fn a_press_waits_for_its_list(&self) -> bool {
        return self.waiting_press().is_some();
    }

    /// The row the window shows for the queue's current track.
    /// While one file stands in for the list,
    /// that is the row that was pressed,
    /// not the first one.
    pub(crate) fn shown_row(&self) -> Option<usize> {
        let current: usize = self.queue.current_index()?;
        return match self.waiting_press() {
            Some(press) => Some(press.row),
            None => Some(current),
        };
    }

    /// Keep a command that only the whole list can answer until it is there.
    /// A command that need not wait comes back.
    pub(crate) fn hold_for_the_list(&mut self, command: Command) -> Option<Command> {
        if !self.a_press_waits_for_its_list() {
            return Some(command);
        }
        let Some(press) = self.folder_questions.press_list.as_mut() else {
            return Some(command);
        };
        match command {
            Command::Next | Command::Prev => press.held.moves.push(command),
            Command::SetPageScope(_) => press.held.page_scope = Some(command),
            Command::SetVisibleTracks(_) => press.held.visible = Some(command),
            other => return Some(other),
        }
        return None;
    }

    /// The pressed track played to its end before there was a list to go on in.
    pub(crate) fn hold_the_end_of_the_track(&mut self) {
        if let Some(press) = self.folder_questions.press_list.as_mut() {
            press.held.ended = true;
        }
    }

    /// Install the list of a press once it is made.
    pub(crate) fn poll_the_list_of_a_press(&mut self) -> bool {
        let Some(press) = self.folder_questions.press_list.as_ref() else {
            return false;
        };
        let list: PreparedList = match press.ready.try_recv() {
            Ok(list) => list,
            Err(TryRecvError::Empty) => return false,
            Err(TryRecvError::Disconnected) => {
                tracing::error!("the list of a press was never made");
                self.folder_questions.press_list = None;
                self.ask_next_folder_question();
                return false;
            }
        };
        // Another list has taken the stand-in's place, or another folder was opened.
        if !self.a_press_waits_for_its_list() {
            self.folder_questions.press_list = None;
            crate::prepared_track_list::free_elsewhere(list);
            self.ask_next_folder_question();
            return true;
        }
        let Some(press) = self.folder_questions.press_list.take() else {
            return false;
        };
        self.queue.install(list);
        self.queue.restore_index_preserving_page(press.row);
        self.answer_what_was_held(press.held);
        return true;
    }

    /// Take what waits for the list of a press,
    /// for a caller that installs a whole list itself.
    pub(crate) fn take_what_was_held(&mut self) -> Held {
        return match self.folder_questions.press_list.take() {
            Some(press) => press.held,
            None => Held::default(),
        };
    }

    /// Do what waited,
    /// now that the list is there.
    pub(crate) fn answer_what_was_held(&mut self, held: Held) {
        if let Some(command) = held.page_scope {
            self.handle_command(command);
        }
        if let Some(command) = held.visible {
            self.handle_command(command);
        }
        if held.ended {
            self.on_track_end();
        }
        for command in held.moves {
            self.handle_command(command);
        }
        // A change reported meanwhile is planned against the whole list.
        self.ask_next_folder_question();
    }
}
