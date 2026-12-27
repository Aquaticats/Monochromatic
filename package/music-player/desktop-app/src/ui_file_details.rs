//! The File details dialog:
//! shows every tag and header fact in D188's order,
//! opens when the facts arrive or after a short wait,
//! keeps the card still on a slow drive,
//! and keeps later measured peaks and playback levels current.

/// Imports the facts package's stored facts and group types.
use monochromatic_audio_file_facts::{
    AudioFileFacts,
    FactGroup,
    ordered_groups,
};
/// Imports the command that tells the engine which file details is open.
use music_player::command::Command;
/// Imports the Slint window handle traits and its timer.
use slint::{
    ComponentHandle,
    Timer,
    TimerMode,
};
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

/// Imports the cancellation of a facts read in flight.
use music_player::audio_file_facts::FactsStop;
/// Imports the host that carries the watch command to the engine.
use crate::ui_host::Host;
/// Imports the screen state accessors.
use crate::ui_screen::{
    model_of,
    read_screen,
    write_screen,
};
/// Imports the window and the generated row details.
use crate::{
    AppWindow,
    FileDetails,
};

/// The row-of-cells layout (`src/ui_file_details_cells.rs`).
#[path = "ui_file_details_cells.rs"]
mod cells;
/// The Slint font-context measure (`src/ui_file_details_measure.rs`).
#[path = "ui_file_details_measure.rs"]
mod measure;
/// The long-text row splitting (`src/ui_file_details_split.rs`).
#[path = "ui_file_details_split.rs"]
mod split;
/// The pure text and app-known values (`src/ui_file_details_text.rs`).
#[path = "ui_file_details_text.rs"]
mod text;
/// The row value updates (`src/ui_file_details_updates.rs`).
#[path = "ui_file_details_updates.rs"]
mod updates;
/// Imports what the dialog asks of those modules.
use self::text::{
    format_local_time,
    known_for,
};
/// Re-exports the updates of the open dialog and its close.
pub(crate) use self::updates::{
    apply_playback_level_update,
    dialog_closed,
    layout_changed,
    refresh_details,
};

/// How long an opening waits for facts before the reading dialog opens.
/// The owner chose 120 ms:
/// over the owner's real library 99.8 of 100 files are read within 66 ms.
const DETAILS_WAIT: Duration = Duration::from_millis(120);

/// What one worker read:
/// the file facts and what metadata the drive gave.
/// Why:
/// they arrive together and the dialog keeps them so later measurements only change their own rows.
#[derive(Clone)]
struct Loaded {
    /// Everything the shared package read,
    /// or `None` for an unreadable file.
    facts: Option<AudioFileFacts>,
    /// The sound track's bit rate in kbps when FFmpeg stated one.
    sound_bit_rate: Option<String>,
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
type FactsReader = Arc<dyn Fn(&Path, &FactsStop) -> Loaded + Send + Sync>;

/// One opening whose facts are still being read.
struct Pending {
    /// The dialog's file name when the wait opens it first.
    name: String,
    /// The dialog's folder when the wait opens it first.
    folder: String,
    /// The receiver the worker answers on,
    /// so an earlier opening's answer cannot reach this one.
    answers: Receiver<Loaded>,
    /// Ends the running facts read and its FFmpeg child.
    stop: FactsStop,
}

/// The window thread's File details state.
struct State {
    /// How facts are read:
    /// the drive in the app,
    /// a held one in tests.
    reader: FactsReader,
    /// How long an opening waits for a quick drive.
    wait: Duration,
    /// The opening still waiting for its facts,
    /// whether the dialog has not opened yet or shows its reading row.
    pending: Option<Pending>,
    /// What the open dialog already received,
    /// for later measure updates.
    loaded: Option<Loaded>,
}

// Declares the window thread's dialog state and its single-shot wait timer.
thread_local! {
    /// This thread's state;
    /// only the window thread opens dialogs,
    /// so no lock is needed.
    static STATE: &'static RefCell<State> = Box::leak(Box::new(RefCell::new(State {
        reader: Arc::new(read_everything),
        wait: DETAILS_WAIT,
        pending: None,
        loaded: None,
    })));
    /// The one-shot timer that opens the reading dialog after the wait.
    static WAIT_TIMER: &'static Timer = Box::leak(Box::new(Timer::default()));
}

/// Counts measure refreshes made for the open dialog in tests.
#[cfg(test)]
pub(crate) static DETAILS_REFRESHES: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

/// Counts playback-level cell updates made for the open dialog in tests.
#[cfg(test)]
pub(crate) static DETAILS_LEVEL_UPDATES: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

/// This thread's state cell.
fn state_cell() -> &'static RefCell<State> {
    return STATE.with(Clone::clone);
}

/// This thread's opening wait timer.
fn wait_timer() -> &'static Timer {
    return WAIT_TIMER.with(Clone::clone);
}

/// Drops a read still waiting for its facts and stops the opening wait.
pub(crate) fn cancel_pending() {
    wait_timer().stop();
    let mut state = state_cell().borrow_mut();
    if let Some(pending) = state.pending.take() {
        pending.stop.cancel();
    }
}

/// Builds the package groups of the current facts with the app's latest values.
pub(super) fn current_groups() -> Option<Vec<FactGroup>> {
    let state = state_cell().borrow();
    let loaded = state.loaded.as_ref()?;
    let screen = read_screen();
    let known = known_for(
        &screen,
        loaded.size_bytes,
        &loaded.modified,
        &loaded.created,
    );
    let mut groups = ordered_groups(loaded.facts.as_ref(), &known);
    if let Some(rate) = loaded.sound_bit_rate.as_deref() {
        for group in groups.iter_mut() {
            if group.heading != "Sound" {
                continue;
            }
            for row in group.rows.iter_mut() {
                if row.label == "Bit rate" {
                    row.value = rate.to_owned();
                }
            }
        }
    }
    return Some(groups);
}

/// Rebuilds the list model at the window's current width.
pub(super) fn build_model(
    window: &AppWindow,
    reading: bool,
) {
    let details = window.get_file_details();
    let groups = if reading {
        Vec::new()
    } else {
        current_groups().unwrap_or_default()
    };
    let (columns, cell_width, rows) = measure::rows_for_window(
        window,
        details.name.as_str(),
        details.folder.as_str(),
        reading,
        groups,
    );
    window.set_file_fact_columns(i32::try_from(columns).unwrap_or(1));
    window.set_file_fact_cell_width(cell_width);
    window.set_file_facts(model_of(rows));
}

/// Local modification date words of `meta`,
/// or `None` when the system does not give one.
fn modified_words(meta: &std::fs::Metadata) -> Option<String> {
    return meta.modified().ok().and_then(format_local_time);
}

/// Local creation date words of `meta`,
/// or `None` when the system does not give one.
fn created_words(meta: &std::fs::Metadata) -> Option<String> {
    return meta.created().ok().and_then(format_local_time);
}

/// Reads the metadata and every fact of one file on the worker thread.
fn read_everything(
    path: &Path,
    stop: &FactsStop,
) -> Loaded {
    let metadata = music_player::peakcache::metadata_while_the_drive_stays(path);
    let size_bytes = metadata.as_ref().map(std::fs::Metadata::len);
    let modified = metadata.as_ref().and_then(modified_words);
    let created = metadata.as_ref().and_then(created_words);
    let read = music_player::audio_file_facts::read_with_stop(path, stop);
    return Loaded {
        facts: read.facts,
        sound_bit_rate: read.sound_bit_rate,
        size_bytes,
        modified,
        created,
    };
}

/// `deliver` for a window handed over by the event loop.
fn deliver_to(window: AppWindow) {
    deliver(&window);
}

/// Writes an answer into the dialog that asked for it,
/// opening it when the facts arrive before the wait ends.
pub(crate) fn deliver(window: &AppWindow) {
    let (name, folder, loaded) = {
        let mut state = state_cell().borrow_mut();
        let received = match state.pending.as_ref() {
            Some(pending) => match pending.answers.try_recv() {
                Ok(loaded) => Some(loaded),
                Err(_) => None,
            },
            None => None,
        };
        let Some(loaded) = received else {
            return;
        };
        let Some(pending) = state.pending.take() else {
            return;
        };
        (pending.name, pending.folder, loaded)
    };
    wait_timer().stop();
    state_cell().borrow_mut().loaded = Some(loaded);
    let tall = window.get_details_open() && window.get_file_details().tall;
    window.set_file_details(FileDetails {
        name: name.as_str().into(),
        folder: folder.as_str().into(),
        reading: false,
        tall,
    });
    build_model(window, false);
    window.set_details_open(true);
    tracing::info!("file details shown");
}

/// Opens the reading dialog when the facts have not arrived by the wait.
fn open_reading(window: &AppWindow) {
    let (name, folder) = {
        let state = state_cell().borrow();
        let Some(pending) = state.pending.as_ref() else {
            return;
        };
        (pending.name.clone(), pending.folder.clone())
    };
    window.set_file_details(FileDetails {
        name: name.as_str().into(),
        folder: folder.as_str().into(),
        reading: true,
        tall: true,
    });
    build_model(window, true);
    window.set_details_open(true);
    tracing::info!("file details reading");
}

/// What:
/// Open on the requested row and read its facts away from the window thread.
/// Why:
/// The window keeps running while the read and its wait do their work off its thread;
/// facts open the dialog at once,
/// and the wait opens it tall with reading text and fills without moving the card.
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
    let file_name = crate::ui_menu::file_name_of(name);
    wait_timer().stop();
    let (reader, wait) = {
        let mut state = state_cell().borrow_mut();
        if let Some(previous) = state.pending.take() {
            previous.stop.cancel();
        }
        state.loaded = None;
        (Arc::clone(&state.reader), state.wait)
    };
    let (answering, answers) = channel::<Loaded>();
    let owned = path.to_path_buf();
    let worker_weak = window.as_weak();
    let stop = FactsStop::new();
    let worker_stop = stop.clone();
    let spawned = std::thread::Builder::new()
        .name("file-details".to_owned())
        .spawn(move || {
            let loaded = reader(&owned, &worker_stop);
            if worker_stop.is_cancelled() || answering.send(loaded).is_err() {
                return;
            }
            if let Err(error) = worker_weak.upgrade_in_event_loop(deliver_to) {
                tracing::debug!(%error, "file details window closed before facts arrived");
            }
        });
    if let Err(error) = spawned {
        tracing::warn!(%error, "no thread could be started to read file details");
        window.set_file_details(FileDetails {
            name: file_name.as_str().into(),
            folder: folder.as_str().into(),
            reading: true,
            tall: true,
        });
        build_model(window, true);
        window.set_details_open(true);
        tracing::info!("file details reading");
        return;
    }
    state_cell().borrow_mut().pending = Some(Pending {
        name: file_name,
        folder,
        answers,
        stop,
    });
    let timer_weak = window.as_weak();
    wait_timer().start(TimerMode::SingleShot, wait, move || {
        if let Some(timer_window) = timer_weak.upgrade() {
            open_reading(&timer_window);
        }
    });
}

/// Replace how facts are read and how long an opening waits,
/// for this test thread.
#[cfg(test)]
fn replace_reader(
    reader: FactsReader,
    wait: Duration,
) {
    wait_timer().stop();
    let mut state = state_cell().borrow_mut();
    state.reader = reader;
    state.wait = wait;
    if let Some(previous) = state.pending.take() {
        previous.stop.cancel();
    }
    state.loaded = None;
}

/// Window tests of the File details dialog,
/// in the sidecar file `ui_file_details_tests.rs`.
#[cfg(test)]
#[path = "ui_file_details_tests.rs"]
mod tests;
