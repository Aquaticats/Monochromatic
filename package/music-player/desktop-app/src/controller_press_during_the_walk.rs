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
//! the end of the track and what the window says about its page wait for the list,
//! which is the only thing that can answer them.

/// Import the owned and borrowed file path types.
/// What:
///     `PathBuf` is the standard library's owned file path.
///     `&Path` is its borrowed sibling.
/// Why:
///     The pressed row's folder and file are kept after the press returns,
///     and a visit names its song by a borrowed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the atomically counted shared pointer.
/// What:
///     `Arc<T>` gives one value several owners on several threads;
///     `Rc<T>` is for one thread.
/// Why:
///     The one-file list is told from any later list by being the same value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: two variables holding the same array, compared with ===.
/// ```
use std::sync::Arc;
/// Import the channel between two threads.
/// What:
///     `mpsc` is the standard library's queue with many senders and one receiver.
///     `Receiver<T>` is its reading end and `TryRecvError` says why nothing could be read without waiting.
/// Why:
///     The thread that makes the list hands it to the controller's thread,
///     which never waits for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MessageChannel } from "node:worker_threads";
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
    TryRecvError,
};

/// Import the window's requests to the engine.
/// What:
///     `Command` is this crate's tagged union of everything the window can ask for.
/// Why:
///     Some requests are kept until the list is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Command } from "./command";
/// ```
use crate::command::Command;
/// Import the playback state machine.
/// What:
///     `Controller` is the type the methods below belong to.
/// Why:
///     A press changes what it plays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controller } from "./controller";
/// ```
use crate::controller::Controller;
/// Import a list together with its pages.
/// What:
///     `PreparedList` is made on one thread and installed on another.
/// Why:
///     Making it is the work a press must not do on the controller's thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedList } from "./prepared_track_list";
/// ```
use crate::prepared_track_list::PreparedList;

/// What waits for the list of the rows shown at the press.
// What:     `#[derive(Default)]` makes the compiler write an empty starting value.
// Why:      A new press starts with nothing held.
//
// In TS you'd write (pseudocode):
// ```ts
// const held = { pageScope: undefined, visible: undefined, moves: [], ended: false };
// ```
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
    /// which is its place in the list to come;
    /// `None` for a visit's song the walk has not shown,
    /// whose list is the walk's own.
    row: Option<usize>,
    /// The folder the rows are of.
    root: Option<PathBuf>,
    /// The one-file list that stands in;
    /// the list to come takes its place and no other's.
    stand_in: Arc<Vec<PathBuf>>,
    /// Where the list arrives;
    /// `None` when only the walk's own list answers.
    ready: Option<Receiver<PreparedList>>,
    /// What the window asked meanwhile that only the list can answer.
    held: Held,
}

/// What a press waits for.
impl ListOfThePress {
    /// Whether this press waits for the walk's own list,
    /// as a visit's song does when the walk has not shown it yet.
    pub(crate) fn waits_for_the_walk(&self) -> bool {
        return self.ready.is_none();
    }

    /// Hand over what waited for the list.
    pub(crate) fn take_held(self) -> Held {
        return self.held;
    }

    /// How many moves wait for the list.
    #[cfg(test)]
    pub(crate) fn held_moves(&self) -> usize {
        return self.held.moves.len();
    }
}

/// The controller's methods for a press during a walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Controller { pressWalkedRow(row: number): boolean; pollTheListOfAPress(): boolean }
/// ```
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
    pub(crate) fn press_walked_row(
        &mut self,
        row: usize,
    ) -> bool {
        // `.cloned()` copies the path, so the rows are free to change.
        let Some(path) = self.folder_questions.rows.get(row).cloned() else {
            return false;
        };
        return self.press_a_song_at_once(path, Some(row));
    }

    /// Load a song a visit named before the walk has shown it:
    /// the one-file stand-in becomes current,
    /// and Next,
    /// Previous and the track's end wait for the walk's own list.
    /// With `play`,
    /// it starts as a press's Play does.
    pub(crate) fn press_the_song_while_the_list_comes(
        &mut self,
        path: &Path,
        play: bool,
    ) {
        if !self.press_a_song_at_once(path.to_path_buf(), None) {
            return;
        }
        if play && self.waiting_failures.chosen.is_none() {
            self.set_playing(self.source.is_some());
        }
    }

    /// Choose a song by its path as the current one,
    /// with a one-file stand-in list,
    /// and hold what only the walk's list can answer.
    /// `in_walked_rows` is its row among the rows the walk showed,
    /// or `None` for a song the walk has not shown yet.
    fn press_a_song_at_once(
        &mut self,
        path: PathBuf,
        in_walked_rows: Option<usize>,
    ) -> bool {
        // What:     `Option<PathBuf>` is "a path or nothing"; `.clone()` copies it.
        // Why:      The folder is named again to the thread that makes the list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root: string | undefined = this.sourceRoot;
        // ```
        let root: Option<PathBuf> = self.source_root.clone();
        self.queue.set_display_root(root.clone());
        // What:     `vec![..]` makes a growable list of one item; `path.clone()` copies the path into it.
        // Why:      Loading and showing a track asks the queue for it, and a list of one is made at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.queue.setTracks([path]);
        // ```
        self.queue.set_tracks(vec![path.clone()]);
        self.queue.play_index(0);
        self.folder_questions.pressed = Some(path.clone());
        self.folder_questions.pressed_in_walked_rows = in_walked_rows.is_some();
        match in_walked_rows {
            Some(row) => self.make_the_list_of_the_press(row, root),
            None => {
                // A second press keeps what the window said about its page; the moves made before it are passed by.
                let held: Held = match self.folder_questions.press_list.take() {
                    Some(before) => Held {
                        moves: Vec::new(),
                        ended: false,
                        ..before.held
                    },
                    None => Held::default(),
                };
                // The walk's own list answers this song, so no second list is made.
                self.folder_questions.press_list = Some(ListOfThePress {
                    row: None,
                    root,
                    stand_in: self.queue.shared_tracks(),
                    ready: None,
                    held,
                });
            }
        }
        let loaded: bool = self.load_selected();
        if self.open_given_up {
            return true;
        }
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
    pub(crate) fn make_the_list_of_the_press(
        &mut self,
        row: usize,
        root: Option<PathBuf>,
    ) {
        // A second press keeps what the window said about its page; the moves made before it are passed by.
        // What:     `Held { moves: .., ended: .., ..before.held }` builds a record taking the fields not named from `before.held`.
        // Why:      The page and the rows in view still hold for the new press.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = before ? { ...before.held, moves: [], ended: false } : emptyHeld();
        // ```
        let held: Held = match self.folder_questions.press_list.take() {
            Some(before) => Held {
                moves: Vec::new(),
                ended: false,
                ..before.held
            },
            None => Held::default(),
        };
        self.make_the_list_of_the_press_holding(row, root, held);
    }

    /// Make the list of the rows shown so far for a press whose held commands go on waiting.
    pub(crate) fn make_the_list_of_the_press_holding(
        &mut self,
        row: usize,
        root: Option<PathBuf>,
        held: Held,
    ) {
        // Copies a pointer for each batch.
        let rows = self.folder_questions.rows.clone();
        // What:     `mpsc::channel` makes a sending end and a receiving end; `::<PreparedList>` names what travels through.
        // Why:      The list comes back through it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { port1, port2 } = new MessageChannel();
        // ```
        let (made, ready) = mpsc::channel::<PreparedList>();
        // A second copy of the folder, for the thread to own.
        let list_root: Option<PathBuf> = root.clone();
        // What:     `std::thread::current()` is a handle to the thread running this line.
        // Why:      The controller's thread sleeps between events and is woken when the list is there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // No equivalent: a message to a port wakes its event loop by itself.
        // ```
        let controller_thread: std::thread::Thread = std::thread::current();
        // What:     `std::thread::spawn` starts a thread running the closure; `move ||` gives the closure what it names; `_detached` is never waited for.
        // Why:      Making the list takes seconds for a million rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // new Worker(() => port.postMessage(prepare(rows.toPaths(), listRoot)));
        // ```
        let _detached = std::thread::spawn(move || {
            let list: PreparedList = PreparedList::prepare(rows.to_paths(), list_root.as_deref());
            // A list nobody waits for any more is freed here.
            if made.send(list).is_ok() {
                controller_thread.unpark();
            }
        });
        self.folder_questions.press_list = Some(ListOfThePress {
            row: Some(row),
            root,
            stand_in: self.queue.shared_tracks(),
            ready: Some(ready),
            held,
        });
    }

    /// The press whose list is still to come,
    /// while its one file still stands in for it.
    fn waiting_press(&self) -> Option<&ListOfThePress> {
        // What:     `.as_ref()?` lends the press when there is one and leaves with `None` otherwise.
        // Why:      Most of the time no press waits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const press = this.pressList; if (!press) return undefined;
        // ```
        let press = self.folder_questions.press_list.as_ref()?;
        // What:     `Arc::ptr_eq` asks whether two shared pointers point at the same list; `&` lends each to the question.
        // Why:      Another list in the stand-in's place, or another folder, ends the wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return press.standIn === this.queue.tracks && press.root === this.sourceRoot ? press : undefined;
        // ```
        if Arc::ptr_eq(&press.stand_in, &self.queue.shared_tracks())
            && press.root == self.source_root
        {
            // `Some(press)` is "there is one".
            return Some(press);
        }
        return None;
    }

    /// Whether the list of a press is still being made.
    pub(crate) fn a_press_waits_for_its_list(&self) -> bool {
        return self.waiting_press().is_some();
    }

    /// How many moves wait for the list of a press,
    /// for a test.
    #[cfg(test)]
    pub(crate) fn held_moves_of_a_press(&self) -> usize {
        return self
            .folder_questions
            .press_list
            .as_ref()
            .map_or(0, ListOfThePress::held_moves);
    }

    /// The row the window shows for the queue's current track.
    /// While one file stands in for the list,
    /// that is the row that was pressed,
    /// not the first one.
    pub(crate) fn shown_row(&self) -> Option<usize> {
        // What:     `?` leaves the method with `None` when there is no current track.
        // Why:      With nothing chosen there is no row to show.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (current === undefined) return undefined;
        // ```
        // While the window lists the rows of a walk, only a pressed song has a row there:
        // what still plays from the folder that was left stands in another list.
        if self.folder_questions.list_of_the_walk.listed && self.folder_questions.pressed.is_none()
        {
            return None;
        }
        // A visit's song loaded before the walk showed it has no row on the window's walked list yet.
        if self.folder_questions.pressed.is_some() && !self.folder_questions.pressed_in_walked_rows
        {
            return None;
        }
        let current: usize = self.queue.current_index()?;
        return match self.waiting_press() {
            Some(press) => press.row,
            None => Some(current),
        };
    }

    /// Keep a command that only the whole list can answer until it is there.
    /// A command that need not wait comes back.
    pub(crate) fn hold_for_the_list(
        &mut self,
        command: Command,
    ) -> Option<Command> {
        if !self.a_press_waits_for_its_list() {
            return Some(command);
        }
        let Some(press) = self.folder_questions.press_list.as_mut() else {
            return Some(command);
        };
        // What:     `match` picks by the kind of command; `|` joins two kinds; `other` takes every remaining one and names it.
        // Why:      Only these can be answered by the whole list alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (command.kind) { case "next": case "prev": held.moves.push(command); break; default: return command; }
        // ```
        match command {
            Command::Next | Command::Prev => press.held.moves.push(command),
            Command::SetPageScope(_) | Command::SelectPage(_) => {
                press.held.page_scope = Some(command)
            }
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
        // A visit's named song waits for the walk's own list.
        let Some(ready) = press.ready.as_ref() else {
            return false;
        };
        // What:     `.try_recv()` reads without waiting: `Ok` with the list, `Err(Empty)` for not yet, `Err(Disconnected)` when the sender is gone.
        // Why:      The controller's thread also feeds the sound, so it never waits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const list = receiveMessageOnPort(port)?.message;
        // ```
        let list: PreparedList = match ready.try_recv() {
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
            // Freed on another thread: freeing a long list takes time too.
            crate::prepared_track_list::free_elsewhere(list);
            self.ask_next_folder_question();
            return true;
        }
        // `.take()` moves the press out and leaves none.
        let Some(made) = self.folder_questions.press_list.take() else {
            return false;
        };
        let Some(row) = made.row else {
            crate::prepared_track_list::free_elsewhere(list);
            tracing::error!("the list of a press arrived with no row");
            self.ask_next_folder_question();
            return false;
        };
        self.queue.install(list);
        self.queue.restore_index_preserving_page(row);
        self.answer_what_was_held(made.held);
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
    pub(crate) fn answer_what_was_held(
        &mut self,
        held: Held,
    ) {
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
