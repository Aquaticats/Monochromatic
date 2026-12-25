//! The file size of the track menu,
//! read away from the window thread
//!
//! What:
//! `ask` starts the read and answers the size when the drive has it at once;
//! `deliver` writes a later answer into the menu that asked.
//! Why:
//! asking a file's size waits for the drive,
//! without end on a hung one,
//! and the menu opens whatever the drive does.

/// Import the cell type that lets the window thread change its own state.
/// What:
///     `std::cell::RefCell` holds a value that may be changed through a shared handle;
///     its sibling `Cell` only swaps whole values.
/// Why:
///     The reader and the awaited answer are changed by callbacks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object may be changed.
/// ```
use std::cell::RefCell;
/// Import the borrowed path type.
/// What:
///     `Path` is a read-only view of a file path;
///     its sibling `PathBuf` owns one.
/// Why:
///     The menu only lends the path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;
/// Import the shared ownership type that may cross threads.
/// What:
///     `std::sync::Arc` is a counted shared handle;
///     its sibling `Rc` may not leave its thread.
/// Why:
///     The window thread keeps the reader and each read's thread uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is a shared reference.
/// ```
use std::sync::Arc;
/// Import the channel's receiving end.
/// What:
///     `std::sync::mpsc::Receiver` takes out what the other end of a channel (a queue between threads) put in.
/// Why:
///     Each opening of the menu has a channel of its own,
///     so an answer for an earlier opening cannot reach a later one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A promise of one value.
/// ```
use std::sync::mpsc::Receiver;
/// Import the maker of a channel.
/// What:
///     `std::sync::mpsc::channel` answers a sender and a receiver joined to each other.
/// Why:
///     The read's thread sends one size back through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { port1, port2 } = new MessageChannel();
/// ```
use std::sync::mpsc::channel;
/// Import the length of time type.
/// What:
///     `std::time::Duration` is a span such as half a second.
/// Why:
///     The menu waits this long for an ordinary drive and no longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// Import the window handle and list methods.
/// What:
///     `slint::ComponentHandle` gives a window its `as_weak`,
///     a handle that does not keep the window alive.
/// Why:
///     The read's thread wakes the window thread through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `new WeakRef(window)`.
/// ```
use slint::ComponentHandle;
/// Import the list trait of the window's row models.
/// What:
///     `slint::Model` gives a row list its `row_data` and `set_row_data`.
/// Why:
///     A late size changes one row and leaves the others as they are drawn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `rows[i] = row`.
/// ```
use slint::Model;

/// Imports the menu actions,
/// to find the File details row.
use music_player::track_menu::{
    TrackMenuAction,
    track_menu_actions_for,
};
/// Imports the window that shows the menu.
use crate::AppWindow;
/// Imports the wording of a size.
use crate::ui_menu_model::human_size;

/// How long the opening of the menu waits for the size.
///
/// A drive that answers in this time shows the size from the first picture,
/// so nothing pops in on an ordinary drive.
/// It is two pictures of a 60 Hz screen:
/// long enough for an ordinary drive,
/// short enough that a hung one does not hold the menu noticeably.
pub(crate) const FIRST_PICTURE_WAIT: Duration = Duration::from_millis(32);

/// What:
///     `type` gives a long type a short name:
///     a shared handle to any function from a path to "a number of bytes or nothing",
///     which may be called from any thread.
/// Why:
///     The drive in the app,
///     a held one in tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SizeReader = (path: string) => number | undefined;
/// ```
pub(crate) type SizeReader = Arc<dyn Fn(&Path) -> Option<u64> + Send + Sync>;

/// What the window thread knows about the size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type State = { reader: SizeReader; wait: number; awaited?: Promise<string> };
/// ```
struct State {
    /// How a size is read.
    reader: SizeReader,
    /// How long the opening waits.
    wait: Duration,
    /// The answer the open menu still waits for.
    /// `Option` is "one or none".
    awaited: Option<Receiver<Option<String>>>,
}

/// What:
///     `size_on_the_drive` asks the file system for the length of the file.
///     `Option<u64>` is a whole number of bytes (not `u32`,
///     which ends at 4 GB) or nothing.
/// Why:
///     It is the reader of the app.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sizeOnTheDrive = (path: string) => statSync(path, { throwIfNoEntry: false })?.size;
/// ```
fn size_on_the_drive(path: &Path) -> Option<u64> {
    // `match` takes the two outcomes: `Ok` is the file's facts, `Err` says why there are none.
    return match std::fs::metadata(path) {
        // `Some(..)`: here is a length.
        Ok(facts) => Some(facts.len()),
        Err(error) => {
            tracing::debug!(%error, "no size for the track menu");
            // `None`: there is none.
            None
        }
    };
}

// What:     `thread_local!` declares a value of which each thread has its own.
// Why:      Only the window thread opens menus, so no lock is needed.
//
// In TS you'd write (pseudocode):
// ```ts
// const state: State = { reader: sizeOnTheDrive, wait: 32 };
// ```
thread_local! {
    /// The window thread's state.
    static STATE: &'static RefCell<State> = Box::leak(Box::new(RefCell::new(State {
        // `Arc::new` puts the function behind a shared handle.
        reader: Arc::new(size_on_the_drive),
        wait: FIRST_PICTURE_WAIT,
        // `None`: nothing awaited yet.
        awaited: None,
    })));
}

/// What:
///     `state_cell` answers this thread's cell.
///     `&'static` is a borrow that lasts for the whole program,
///     which `Box::leak` gives.
/// Why:
///     Each function borrows it directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stateCell = (): Cell<State> => STATE;
/// ```
fn state_cell() -> &'static RefCell<State> {
    // `Clone::clone` copies the borrow out, not the state.
    return STATE.with(Clone::clone);
}

/// What:
///     `deliver_to` is `deliver` for a caller that hands the window over instead of lending it.
/// Why:
///     The event loop hands the upgraded window over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deliverTo = (window: AppWindow) => deliver(window);
/// ```
fn deliver_to(window: AppWindow) {
    deliver(&window);
}

/// Whether `action` is the one whose row shows the size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDetails = (action: TrackMenuAction) => action === 'details';
/// ```
fn is_details(action: &TrackMenuAction) -> bool {
    // `*action` reads the value behind the borrowed one.
    return *action == TrackMenuAction::Details;
}

/// What:
///     `ask` reads the size of `path` on a thread of its own and answers its words
///     when the drive had them within the wait;
///     otherwise nothing,
///     and `deliver` writes them later.
///     Asking again forgets the answer awaited before.
/// Why:
///     The menu opens at once whatever the drive does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ask(window: AppWindow, path: string): string | undefined
/// ```
pub(crate) fn ask(
    window: &AppWindow,
    path: &Path,
) -> Option<String> {
    let (reader, wait) = {
        // `borrow_mut` lends the state for changing until the end of this block.
        let mut state = state_cell().borrow_mut();
        state.awaited = None;
        // `Arc::clone` makes a second handle to the same reader.
        (Arc::clone(&state.reader), state.wait)
    };
    // `channel::<..>()` answers both ends of a queue of answers.
    let (answering, answers) = channel::<Option<String>>();
    // `to_path_buf` copies the borrowed path into one the thread keeps.
    let owned = path.to_path_buf();
    let weak = window.as_weak();
    // What:     `Builder::new().name(..).spawn(move || { .. })` starts a named thread; `move` hands it the values.
    // Why:      A hung drive holds this thread and nothing else.
    let spawned = std::thread::Builder::new()
        // `to_owned` makes the text the builder keeps.
        .name("menu-size".to_owned())
        .spawn(move || {
            // `.map(human_size)` words a number that is there and leaves nothing as nothing.
            let words: Option<String> = reader(&owned).map(human_size);
            // `is_err` says nobody listens: another menu was opened meanwhile.
            if answering.send(words).is_err() {
                tracing::debug!("the size came for a menu that is no longer the newest");
                return;
            }
            // `upgrade_in_event_loop` runs the closure on the window thread with the window, if it still exists.
            if let Err(error) = weak.upgrade_in_event_loop(deliver_to) {
                tracing::debug!(%error, "the window was gone when the size came");
            }
        });
    // `if let Err(..)` runs only when the system gave no thread.
    if let Err(error) = spawned {
        tracing::warn!(%error, "no thread could be started to read a file size");
        return None;
    }
    // `recv_timeout` waits at most this long for the one answer.
    return match answers.recv_timeout(wait) {
        Ok(words) => words,
        Err(_not_yet) => {
            state_cell().borrow_mut().awaited = Some(answers);
            None
        }
    };
}

/// What:
///     `deliver` writes an answer that has arrived into the File details row of the open menu.
///     A menu that was closed drops it.
/// Why:
///     The size fills its place;
///     nothing else of the menu is built again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deliver(window: AppWindow): void
/// ```
pub(crate) fn deliver(window: &AppWindow) {
    let words: String = {
        let mut state = state_cell().borrow_mut();
        // `let Some(..) = .. else` leaves when nothing is awaited; `.as_ref()` looks without taking.
        let Some(answers) = state.awaited.as_ref() else {
            return;
        };
        if !window.get_menu_open() {
            state.awaited = None;
            return;
        }
        // `try_recv` never waits: `Err` here is "not yet".
        let Ok(answer) = answers.try_recv() else {
            return;
        };
        state.awaited = None;
        // A file that could not be asked leaves the row without a size.
        let Some(words) = answer else {
            return;
        };
        words
    };
    // `.iter().position(..)` finds the index of the first action that passes the test.
    let found = track_menu_actions_for().iter().position(is_details);
    let Some(row) = found else {
        return;
    };
    let items = window.get_menu_items();
    let Some(mut details) = items.row_data(row) else {
        return;
    };
    // `.into()` makes the window's own kind of text.
    details.value = words.into();
    items.set_row_data(row, details);
    tracing::debug!("the track menu got its file size");
}

/// Replace how sizes are read and how long an opening waits,
/// for this test thread.
#[cfg(test)]
pub(crate) fn replace_reader(
    reader: SizeReader,
    wait: Duration,
) {
    let mut state = state_cell().borrow_mut();
    state.reader = reader;
    state.wait = wait;
    state.awaited = None;
}

/// Window tests of the size in the track menu,
/// in the sidecar file `ui_menu_size_tests.rs`.
#[cfg(test)]
#[path = "ui_menu_size_tests.rs"]
mod tests;
