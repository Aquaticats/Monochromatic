//! The File details dialog:
//! shows every tag and header fact in D188's order,
//! waits a short moment for a quick drive,
//! keeps the card still on a slow one,
//! and keeps later measured peaks and playback levels current.

/// Imports the facts package's stored facts and group types.
use monochromatic_audio_file_facts::{
    AudioFileFacts,
    FactGroup,
    ordered_groups,
};
/// Imports the command that tells the engine which file details is open.
use music_player::command::Command;
/// Imports the Slint model and window handle traits.
use slint::{
    ComponentHandle,
    Model,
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

/// Imports the host that carries the watch command to the engine.
use crate::ui_host::Host;
/// Imports the wait the menu uses for the file size.
use crate::ui_menu_size::FIRST_PICTURE_WAIT;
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
/// The pure text and app-known values (`src/ui_file_details_text.rs`).
#[path = "ui_file_details_text.rs"]
mod text;
/// Imports what the dialog asks of those modules.
use self::cells::{
    BELOW,
    CELLS,
};
use self::text::{
    format_local_time,
    format_playback_level,
    known_for,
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

/// Builds the package groups of the current facts with the app's latest values.
fn current_groups() -> Option<Vec<FactGroup>> {
    let state = state_cell().borrow();
    let loaded = state.loaded.as_ref()?;
    let screen = read_screen();
    let known = known_for(
        &screen,
        loaded.size_bytes,
        &loaded.modified,
        &loaded.created,
    );
    return Some(ordered_groups(loaded.facts.as_ref(), &known));
}

/// Rebuilds the list model at the window's current width.
fn build_model(
    window: &AppWindow,
    reading: bool,
) {
    let details = window.get_file_details();
    let groups = if reading {
        Vec::new()
    } else {
        current_groups().unwrap_or_default()
    };
    let (columns, rows) = measure::rows_for_window(
        window,
        details.name.as_str(),
        details.folder.as_str(),
        reading,
        groups,
    );
    window.set_file_fact_columns(i32::try_from(columns).unwrap_or(1));
    window.set_file_facts(model_of(rows));
}

/// Updates one fact's value inside the existing model rows.
fn update_fact_value(
    window: &AppWindow,
    label: &str,
    value: &str,
) {
    let model = window.get_file_facts();
    for index in 0..model.row_count() {
        let Some(mut row) = model.row_data(index) else {
            continue;
        };
        if row.kind == CELLS {
            let mut found = false;
            for slot in 0..5 {
                let (cell_label, cell_value, set) = match slot {
                    0 => (row.cell1_label.clone(), row.cell1_value.clone(), 0),
                    1 => (row.cell2_label.clone(), row.cell2_value.clone(), 1),
                    2 => (row.cell3_label.clone(), row.cell3_value.clone(), 2),
                    3 => (row.cell4_label.clone(), row.cell4_value.clone(), 3),
                    _ => (row.cell5_label.clone(), row.cell5_value.clone(), 4),
                };
                if cell_label.as_str() != label {
                    continue;
                }
                if cell_value.as_str() == value {
                    return;
                }
                match set {
                    0 => row.cell1_value = value.into(),
                    1 => row.cell2_value = value.into(),
                    2 => row.cell3_value = value.into(),
                    3 => row.cell4_value = value.into(),
                    _ => row.cell5_value = value.into(),
                }
                found = true;
                break;
            }
            if found {
                model.set_row_data(index, row);
                return;
            }
        } else if row.kind == BELOW && row.label.as_str() == label {
            if row.value.as_str() == value {
                return;
            }
            row.value = value.into();
            model.set_row_data(index, row);
            return;
        }
    }
}

/// What:
/// Fill in the measure of the inspected track,
/// including later analysis results.
/// Why:
/// Measurements arrive by path even when playback or the queue moves elsewhere.
pub(crate) fn refresh_details(window: &AppWindow) {
    if !window.get_details_open() {
        return;
    }
    let Some(groups) = current_groups() else {
        return;
    };
    #[cfg(test)]
    DETAILS_REFRESHES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    for group in groups {
        if group.heading != "Sound" {
            continue;
        }
        for row in group.rows {
            if matches!(row.label.as_str(), "Bit rate" | "Duration" | "True peak") {
                update_fact_value(window, &row.label, &row.value);
            }
        }
    }
}

/// Updates only the playback level cell from the watched decision gain.
pub(crate) fn refresh_playback_level(window: &AppWindow) {
    if !window.get_details_open() {
        return;
    }
    let level = format_playback_level(read_screen().details_playback_level);
    #[cfg(test)]
    DETAILS_LEVEL_UPDATES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    update_fact_value(window, "Playback level", &level);
}

/// Rebuilds the rows when the window width or text scale changes.
pub(crate) fn layout_changed(window: &AppWindow) {
    if !window.get_details_open() {
        return;
    }
    build_model(window, window.get_file_details().reading);
}

/// Drops the read facts and target when the dialog closes.
pub(crate) fn dialog_closed(window: &AppWindow) {
    {
        let mut state = state_cell().borrow_mut();
        state.awaited = None;
        state.loaded = None;
    }
    {
        let mut screen = write_screen();
        screen.details_target = None;
        screen.details_playback_level = None;
    }
    window.set_file_facts(model_of(Vec::new()));
    window.set_file_fact_columns(1);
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
        let Ok(answer) = answers.try_recv() else {
            return;
        };
        state.awaited = None;
        answer
    };
    if !window.get_details_open() {
        return;
    }
    state_cell().borrow_mut().loaded = Some(loaded);
    let mut details = window.get_file_details();
    details.reading = false;
    window.set_file_details(details);
    build_model(window, false);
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
    let file_name = crate::ui_menu::file_name_of(name);
    let quick = ask(window, path);
    let reading = quick.is_none();
    if let Some(loaded) = quick {
        state_cell().borrow_mut().loaded = Some(loaded);
    }
    window.set_file_details(FileDetails {
        name: file_name.as_str().into(),
        folder: folder.as_str().into(),
        reading,
        tall: reading,
    });
    build_model(window, reading);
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
