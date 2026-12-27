//! The File details dialog:
//! shows every tag and header fact in D188's order,
//! waits a short moment for a quick drive,
//! keeps the card still on a slow one,
//! and keeps later measured peaks and playback levels current.

/// Imports the cell that holds this thread's dialog state.
use std::cell::RefCell;
/// Imports the borrowed path type that names the inspected file.
use std::path::Path;
/// Imports the shared ownership type that identifies the reader.
use std::sync::Arc;
/// Imports the channel's receiving end and maker for a late answer.
use std::sync::mpsc::{
    Receiver,
    channel,
};
/// Imports the span the opening waits for a quick drive.
use std::time::Duration;
/// Imports the facts package's stored facts type.
use monochromatic_audio_file_facts::AudioFileFacts;
/// Imports the command that tells the engine which file details is open.
use music_player::command::Command;
/// Imports the Slint model and window handle traits.
use slint::{
    ComponentHandle,
    Model,
};

/// Imports the window and the generated row types.
use crate::{
    AppWindow,
    FileDetails,
    FileFact,
};
/// Imports the host that carries the watch command to the engine.
use crate::ui_host::Host;
/// Imports the screen state accessors.
use crate::ui_screen::{
    model_of,
    read_screen,
    write_screen,
};
/// Imports the wait the menu uses for the file size.
use crate::ui_menu_size::FIRST_PICTURE_WAIT;

/// The pure text and row model of the dialog (`src/ui_file_details_text.rs`).
#[path = "ui_file_details_text.rs"]
mod text;
/// Imports what the dialog asks of that text.
use self::text::{
    current_lines,
    format_local_time,
};

/// What one worker read:
/// the file facts and what metadata the drive gave.
/// Why:
/// they arrive together and the dialog keeps them so later measurements only change their own rows.
#[derive(Clone)]
struct Loaded {
    /// Everything the shared package read,
    /// or `None` for an unreadable file.
    facts: Option<AudioFileFacts>,
    /// File length in bytes,
    /// or `None` when metadata could not be read.
    size_bytes: Option<u64>,
    /// Local modification date words,
    /// or `None`.
    modified: Option<String>,
    /// Local creation date words,
    /// or `None`.
    created: Option<String>,
}

/// A reader of one file's facts and metadata;
/// the drive in the app,
/// a held one in tests.
type FactsReader = Arc<dyn Fn(&Path) -> Loaded + Send + Sync>;

/// The window thread's File details state.
struct State {
    /// How facts are read:
    /// the drive in the app,
    /// a held one in tests.
    reader: FactsReader,
    /// How long an opening waits for a quick drive.
    wait: Duration,
    /// The receiver a slow answer still needs,
    /// when one waits.
    awaited: Option<Receiver<Loaded>>,
    /// What the open dialog already received,
    /// for later measure updates.
    loaded: Option<Loaded>,
}

/// Declares the window thread's dialog state.
thread_local! {
    /// This thread's state;
    /// only the window thread opens dialogs,
    /// so no lock is needed.
    static STATE: &'static RefCell<State> = Box::leak(Box::new(RefCell::new(State {
        reader: Arc::new(read_everything),
        wait: FIRST_PICTURE_WAIT,
        awaited: None,
        loaded: None,
    })));
}

/// This thread's state cell.
fn state_cell() -> &'static RefCell<State> {
    return STATE.with(Clone::clone);
}

/// Writes the lines into the model,
/// changing only rows whose text changed when the shape is unchanged.
fn show_lines(
    window: &AppWindow,
    new_lines: Vec<FileFact>,
) {
    let model = window.get_file_facts();
    let same_shape = model.row_count() == new_lines.len()
        && new_lines.iter().enumerate().all(|(index, line)| {
            return model.row_data(index).is_some_and(|old| {
                return old.heading == line.heading
                    && old.label == line.label
                    && old.stands_below_its_label == line.stands_below_its_label;
            });
        });
    if !same_shape {
        window.set_file_facts(model_of(new_lines));
        return;
    }
    for (index, line) in new_lines.into_iter().enumerate() {
        let changed = model.row_data(index).is_some_and(|old| {
            return old.value != line.value;
        });
        if changed {
            model.set_row_data(index, line);
        }
    }
}

/// The lines of the open dialog from its loaded facts.
fn lines_for_dialog(
    screen: &crate::ui_screen_view::ScreenState,
    loaded: &Loaded,
) -> Vec<FileFact> {
    return current_lines(
        screen,
        loaded.facts.as_ref(),
        loaded.size_bytes,
        &loaded.modified,
        &loaded.created,
    );
}

/// What:
/// Fill in the measure of the inspected track,
/// including later analysis results and their playback level.
/// Why:
/// Measurements arrive by path even when playback or the queue moves elsewhere.
pub(crate) fn refresh_details(window: &AppWindow) {
    if !window.get_details_open() {
        return;
    }
    let new_lines = {
        let state = state_cell().borrow();
        let Some(loaded) = state.loaded.as_ref() else {
            return;
        };
        let screen = read_screen();
        lines_for_dialog(&screen, loaded)
    };
    show_lines(window, new_lines);
}

/// Reads the metadata and every fact of one file on the worker thread.
fn read_everything(path: &Path) -> Loaded {
    let metadata = music_player::peakcache::metadata_while_the_drive_stays(path);
    let size_bytes = metadata.as_ref().map(std::fs::Metadata::len);
    let modified = metadata
        .as_ref()
        .and_then(|meta| meta.modified().ok())
        .and_then(format_local_time);
    let created = metadata
        .as_ref()
        .and_then(|meta| meta.created().ok())
        .and_then(format_local_time);
    let facts = music_player::audio_file_facts::read_from_file(path);
    return Loaded {
        facts,
        size_bytes,
        modified,
        created,
    };
}

/// `deliver` for a window handed over by the event loop.
fn deliver_to(window: AppWindow) {
    deliver(&window);
}

/// Writes a late answer into the open dialog that asked for it.
fn deliver(window: &AppWindow) {
    let loaded = {
        let mut state = state_cell().borrow_mut();
        let Some(answers) = state.awaited.as_ref() else {
            return;
        };
        if !window.get_details_open() {
            state.awaited = None;
            return;
        }
        let Ok(loaded) = answers.try_recv() else {
            return;
        };
        state.awaited = None;
        loaded
    };
    if !window.get_details_open() {
        return;
    }
    {
        let mut state = state_cell().borrow_mut();
        state.loaded = Some(loaded);
    }
    let mut details = window.get_file_details();
    details.reading = false;
    window.set_file_details(details);
    refresh_details(window);
    tracing::debug!("file details facts arrived");
}

/// Answers the facts at once when the drive is quick,
/// or leaves a receiver for `deliver`.
fn ask(
    window: &AppWindow,
    path: &Path,
) -> Option<Loaded> {
    let (reader, wait) = {
        let mut state = state_cell().borrow_mut();
        state.awaited = None;
        state.loaded = None;
        (Arc::clone(&state.reader), state.wait)
    };
    let (answering, answers) = channel::<Loaded>();
    let owned = path.to_path_buf();
    let weak = window.as_weak();
    let spawned = std::thread::Builder::new()
        .name("file-details".to_owned())
        .spawn(move || {
            let loaded = reader(&owned);
            if answering.send(loaded).is_err() {
                return;
            }
            if let Err(error) = weak.upgrade_in_event_loop(deliver_to) {
                tracing::debug!(%error, "file details window closed before facts arrived");
            }
        });
    if let Err(error) = spawned {
        tracing::warn!(%error, "no thread could be started to read file details");
        return None;
    }
    return match answers.recv_timeout(wait) {
        Ok(loaded) => Some(loaded),
        Err(_not_yet) => {
            state_cell().borrow_mut().awaited = Some(answers);
            None
        }
    };
}

/// The lines of a quick opening,
/// after `show_details` stored what it read.
fn quick_lines() -> Vec<FileFact> {
    let state = state_cell().borrow();
    let Some(loaded) = state.loaded.as_ref() else {
        return Vec::new();
    };
    let screen = read_screen();
    return lines_for_dialog(&screen, loaded);
}

/// What:
/// Open on the requested row and read its facts away from the window thread.
/// Why:
/// A quick drive opens with every row present,
/// a slow one opens tall with reading text and fills without moving the card.
pub(super) fn show_details(
    window: &AppWindow,
    host: &dyn Host,
    name: &str,
    path: &Path,
) {
    let target = Arc::<Path>::from(path);
    write_screen().details_target = Some(Arc::clone(&target));
    write_screen().details_playback_level = None;
    host.send(Command::WatchFileDetails(Some(path.to_path_buf())));
    let folder = path.parent().unwrap_or(path).display().to_string();
    let name = crate::ui_menu::file_name_of(name);
    let quick = ask(window, path);
    let reading = quick.is_none();
    if let Some(loaded) = quick {
        state_cell().borrow_mut().loaded = Some(loaded);
    }
    window.set_file_details(FileDetails {
        name: name.as_str().into(),
        folder: folder.as_str().into(),
        reading,
        tall: reading,
    });
    let new_lines = if reading {
        Vec::new()
    } else {
        quick_lines()
    };
    window.set_file_facts(model_of(new_lines));
    window.set_details_open(true);
    if reading {
        tracing::info!("file details reading");
    } else {
        tracing::info!("file details shown");
    }
}

/// Replace how facts are read and how long an opening waits,
/// for this test thread.
#[cfg(test)]
fn replace_reader(
    reader: FactsReader,
    wait: Duration,
) {
    let mut state = state_cell().borrow_mut();
    state.reader = reader;
    state.wait = wait;
    state.awaited = None;
    state.loaded = None;
}

/// Window tests of the File details dialog,
/// in the sidecar file `ui_file_details_tests.rs`.
#[cfg(test)]
#[path = "ui_file_details_tests.rs"]
mod tests;
