//! The window's list:
//! the whole queue,
//! the rows a walk that still runs has found,
//! or the queue's own list put back.

/// Import the window.
/// What:
///     `AppWindow` is the window Slint generates.
/// Why:
///     The list is shown on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AppWindow } from "./app_window";
/// ```
use crate::AppWindow;
/// Import what redraws the screen and reaches its state.
/// What:
///     `project` redraws from the state;
///     `write_screen` borrows the state to change it.
/// Why:
///     A new list is stored and then drawn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { project, writeScreen } from "./ui_screen";
/// ```
use crate::ui_screen::{
    project,
    write_screen,
};
/// Import the frees done off the window's thread.
/// What:
///     `free_elsewhere` drops a value on a thread of its own.
/// Why:
///     Freeing a million paths is a pause a person sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The garbage collector does this.
/// ```
use music_player::prepared_track_list::free_elsewhere;
/// Import a list's names and pages.
/// What:
///     `QueueNames` is the display names with the folder pages made from them.
/// Why:
///     The window takes both from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type QueueNames } from "./queue_names";
/// ```
use music_player::queue_names::QueueNames;
/// Import the file path type.
/// What:
///     `PathBuf` is the standard library's owned file path.
/// Why:
///     The rows name their files by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;
/// Import the atomically counted shared pointer.
/// What:
///     `Arc<T>` gives one value several owners on several threads;
///     `Rc<T>` is for one thread.
/// Why:
///     The window shares the engine's list without copying it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: two variables holding the same array.
/// ```
use std::sync::Arc;

/// Show the rows a walk has found,
/// or with `walking` false the queue's own list again.
/// The folder on screen stays while rows arrive.
/// Search is not fed here:
/// it takes each batch of the walk as it comes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// listTheRowsOfAWalk(app: AppWindow, paths: string[], names: QueueNames, current: number | undefined, walking: boolean): void
/// ```
pub(super) fn list_the_rows_of_a_walk(
    app: &AppWindow,
    paths: &Arc<Vec<PathBuf>>,
    names: &QueueNames,
    current: Option<usize>,
    walking: bool,
) {
    // What:     The braces end the borrow of the state before `project` borrows it again.
    // Why:      Two borrows at once would stop the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows = updateState();
    // ```
    let rows: usize = {
        let mut state = write_screen();
        // `mem::replace` puts the new list in and hands back the old one, to be freed elsewhere.
        free_elsewhere(state.paths_to_come.replace(Arc::clone(paths)));
        // `.clone()` copies two pointers: names and pages are shared.
        let shown = state.set_names_keeping_place(names.clone());
        state.walked = walking;
        state.current_index = current;
        // A list put back leaves alone what another folder's opening has said meanwhile.
        if walking {
            state.loaded = true;
            state.reading = false;
        }
        shown.len()
    };
    tracing::info!(rows, walking, "the rows of a walk are listed");
    project(app);
}

/// Show the whole list of an opened folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// listTheWholeQueue(app: AppWindow, names: QueueNames): void
/// ```
pub(super) fn list_the_whole_queue(
    app: &AppWindow,
    names: &QueueNames,
) {
    // The braces end the borrow of the state before `project` borrows it again.
    let library = {
        let mut state = write_screen();
        // What:     `std::mem::take` reads the flag and leaves `false` in its place.
        // Why:      After the rows of a walk this is the same folder's whole list, so the folder on screen stays.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const walked = state.walked; state.walked = false;
        // ```
        let library = if std::mem::take(&mut state.walked) {
            state.set_names_keeping_place(names.clone())
        } else {
            let library = state.set_names(names.clone());
            // `String::new()` is the empty string: the first folder is shown.
            state.selected_key = String::new();
            library
        };
        state.loaded = true;
        state.reading = false;
        state.unplayable.clear();
        library
    };
    tracing::info!(
        names = library.len(),
        "queue applied; the library rows are projected next"
    );
    crate::ui_search::feed_library_names(library);
    project(app);
    tracing::info!("queue projected");
}
