//! The songs a walk has found,
//! put on the window's list while the walk goes on.
//!
//! What:
//! The first rows are listed as soon as the walk reports them,
//! and again each time the walk has found twice as many as the list holds,
//! or says that it waits for a folder while rows are not listed.
//! The walk says so at most once a second,
//! less often the longer its list is (`held_songs_due_at` in `scan_stream.rs`).
//! A row pressed meanwhile is answered by `controller_press_during_the_walk`.
//! Why:
//! on a distant share one folder takes half a second to read,
//! so a whole walk takes from half a minute up,
//! and the list stood empty for all of it.
//! Listing at each doubling makes every list cost,
//! in all,
//! about two walks' worth of names.

/// Import the message to the window.
/// What:
///     `Update` is this crate's tagged union of everything the engine tells the window.
/// Why:
///     The list goes to the window as one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Update } from "./command";
/// ```
use crate::command::Update;
/// Import the playback state machine.
/// What:
///     `Controller` is the type the methods below belong to.
/// Why:
///     It owns the queue and the rows of the walk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Controller } from "./controller";
/// ```
use crate::controller::Controller;
/// Import a list together with its pages.
/// What:
///     `PreparedList` is made on one thread and read on another.
/// Why:
///     Naming a long list takes long,
/// and the controller's thread also feeds the sound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedList } from "./prepared_track_list";
/// ```
use crate::prepared_track_list::PreparedList;
/// Import the atomically counted shared pointer.
/// What:
///     `Arc<T>` gives one value several owners on several threads;
/// `Rc<T>` is for one thread.
/// Why:
///     The window gets the list's names and pages without copying them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: two variables holding the same array.
/// ```
use std::sync::Arc;
/// Import the channel between two threads.
/// What:
///     `mpsc` is the standard library's queue with many senders and one receiver;
///     `Receiver<T>` is its reading end.
/// Why:
///     The naming thread hands the list back,
/// and the controller never waits for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MessageChannel } from "node:worker_threads";
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
};

/// What the window's list holds of a walk that is still running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListOfTheWalk = { asked: number; listed: boolean; making?: Promise<PreparedList> };
/// ```
// What:     `#[derive(Default)]` makes the compiler write an empty starting value.
// Why:      A new walk starts with nothing listed.
//
// In TS you'd write (pseudocode):
// ```ts
// const nothing = { asked: 0, listed: false, making: undefined };
// ```
#[derive(Default)]
pub(crate) struct ListOfTheWalk {
    /// How many rows the newest list asked for holds.
    /// `usize` (not `u32`) is the type a list is counted in.
    asked: usize,
    /// How many rows the list is to hold although they have not doubled,
    /// since the walk waits for a folder.
    owed: usize,
    /// Whether the window's list is rows of the walk now.
    pub(crate) listed: bool,
    /// The list being named,
    /// if one is.
    /// `Option` is "a value or nothing".
    making: Option<Receiver<PreparedList>>,
}

/// The methods that list the rows of a walk.
impl Controller {
    /// Let the list get every row there is now,
    /// doubled or not:
    /// the walk waits for a folder and may wait long.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// oweTheListTheWalkedRows(): void
    /// ```
    pub(crate) fn owe_the_list_the_walked_rows(&mut self) {
        self.folder_questions.list_of_the_walk.owed = self.folder_questions.rows.len();
    }

    /// Whether the walk that is running may put its rows on the window's list:
    /// the walk of a folder that is being opened,
    /// or of a restart that has no saved song to show before them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// walkRowsMayBeListed(): boolean
    /// ```
    fn walk_rows_may_be_listed(&self) -> bool {
        // What:     `if let Some(run) = ...` runs the block when a restart's walk is there; `.as_ref()` only looks.
        // Why:      A restart with a saved song shows that song and its folder first, in another order than the walk's;
        //           a sealed song's name may still come from the keyring.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.restoreRun) return !run.early && !run.selectedPlain && (!run.sealed || run.keystoreAnswered);
        // ```
        if let Some(run) = self.restore_run.as_ref() {
            return !run.cached_start
                && !run.early
                && run.selected_plain.is_none()
                && (!run.sealed || run.keystore_answered);
        }
        // Otherwise only an opening's walk: a walk after a change already has its list.
        return self.folder_questions.is_opening();
    }

    /// Name the walk's rows on another thread,
    /// when the window should get them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// listTheWalkedRows(): void
    /// ```
    pub(crate) fn list_the_walked_rows(&mut self) {
        let count: usize = self.folder_questions.rows.len();
        let walk: &ListOfTheWalk = &self.folder_questions.list_of_the_walk;
        // `||` leaves at the first reason: one list at a time,
        // and only once the rows have doubled or a waiting walk has more than the list holds.
        let due: bool = count >= walk.asked * 2 || walk.owed > walk.asked;
        if walk.making.is_some() || count == 0 || !due || !self.walk_rows_may_be_listed() {
            return;
        }
        // What:     `let Some(root) = ... else` takes the folder out of the "value or nothing", or leaves.
        // Why:      Without an open folder there is no walk to list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const root = this.sourceRoot; if (root === undefined) return;
        // ```
        let Some(root) = self.source_root.clone() else {
            return;
        };
        // A folder that is opened again keeps its whole list: a shorter one would take songs away.
        // `as_path()` lends the owned path as a borrowed one, for the comparison.
        if walk.asked == 0
            && self.folder_questions.pressed.is_none()
            && !self.queue.is_empty()
            && self.queue.list_root() == Some(root.as_path())
        {
            return;
        }
        // `.clone()` copies one pointer for each batch of rows, never a path.
        let rows = self.folder_questions.rows.clone();
        // `channel()` makes the two ends: the thread sends into `made`, the controller reads `ready`.
        let (made, ready) = mpsc::channel::<PreparedList>();
        // `current()` is the controller's own thread, to be woken when the list is there.
        let controller_thread: std::thread::Thread = std::thread::current();
        // What:     `move || { ... }` is a closure that takes what it names with it to a new thread.
        // Why:      Naming the list takes as long as the list is long.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // worker.run(() => made.send(prepare(rows.toPaths(), root)));
        // ```
        let _detached = std::thread::spawn(move || {
            // `Some(&root)` lends the folder, which the names are relative to.
            let list: PreparedList = PreparedList::prepare(rows.to_paths(), Some(&root));
            // `is_ok()` is false when the walk ended meanwhile and nobody listens any more.
            if made.send(list).is_ok() {
                controller_thread.unpark();
            }
        });
        self.folder_questions.list_of_the_walk.asked = count;
        self.folder_questions.list_of_the_walk.making = Some(ready);
    }

    /// Give the window a named list of rows that has arrived.
    /// Answers `true` when it did.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pollTheListOfTheWalk(): boolean
    /// ```
    pub(crate) fn poll_the_list_of_the_walk(&mut self) -> bool {
        // `let ... else` leaves when no list is being named.
        let Some(making) = self.folder_questions.list_of_the_walk.making.as_ref() else {
            return false;
        };
        // `try_recv` never waits; `Err` means it is not there yet.
        let Ok(list) = making.try_recv() else {
            return false;
        };
        self.folder_questions.list_of_the_walk.making = None;
        // A saved song may have come to be shown while the list was named.
        if !self.walk_rows_may_be_listed() {
            crate::prepared_track_list::free_elsewhere(list);
            return false;
        }
        self.folder_questions.list_of_the_walk.listed = true;
        // What:     `if let Some(shown) = ...` takes the names and pages out of the list; `prepare` always makes them.
        // Why:      The window needs them with the paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (list.shown) emit(...)
        // ```
        if let Some(shown) = list.index.shown.as_ref() {
            // The pressed row is the current one; what still plays from the folder that was left has no row here.
            let current: Option<usize> = self.shown_row();
            // `Arc::clone` makes a second owner of the same paths, names and pages: nothing is copied.
            self.emit(Update::WalkedList {
                paths: Arc::clone(&list.tracks),
                names: crate::queue_names::QueueNames::prepared(
                    Arc::clone(&shown.names),
                    Arc::clone(&shown.pages),
                ),
                current,
                walking: true,
            });
        }
        // The rest of the list, its pages among it, is freed on another thread.
        crate::prepared_track_list::free_elsewhere(list);
        // The walk may have doubled the rows while this list was named.
        self.list_the_walked_rows();
        return true;
    }

    /// Put the queue's own list back in the window,
    /// for a walk that is given up while its rows are listed.
    /// A press on such a row would otherwise reach the song that stands at its place in the queue.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// takeTheWalkedRowsBack(): void
    /// ```
    pub(crate) fn take_the_walked_rows_back(&mut self) {
        if !self.folder_questions.list_of_the_walk.listed {
            return;
        }
        self.folder_questions.list_of_the_walk.listed = false;
        self.emit(Update::WalkedList {
            paths: self.queue.shared_tracks(),
            names: self.queue.names(),
            current: self.queue.current_index(),
            walking: false,
        });
    }
}

/// The songs on the list before the walk has ended.
#[cfg(test)]
#[path = "controller_rows_of_a_walk_tests.rs"]
mod tests;
