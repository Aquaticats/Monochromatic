//! The File details dialog:
//! shows every tag and header fact in D188's order,
//! waits a short moment for a quick drive,
//! keeps the card still on a slow one,
//! and keeps later measured peaks and playback levels current.

/// Imports the cell that holds this thread's dialog state.
use std::cell::RefCell;
/// Imports the borrowed path type that names the inspected file.
use std::path::Path;
/// Imports the shared ownership type that identifies one opening and the reader.
use std::sync::Arc;
/// Imports the channel's receiving end and maker for a late answer.
use std::sync::mpsc::{
    Receiver,
    channel,
};
/// Imports the span the opening waits for a quick drive.
use std::time::Duration;
/// Imports the facts package and its ordered rows.
use monochromatic_audio_file_facts::{
    AudioFileFacts,
    FactGroup,
    KnownByTheApp,
    ordered_groups,
};
/// Imports the command that tells the engine which file details is open.
use music_player::command::Command;
/// Imports the peak text and sign the app already uses.
use music_player::track_measure::{
    MINUS_SIGN,
    TrackMeasure,
    format_peak_dbtp,
};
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
    read_screen,
    write_screen,
};
/// Imports the screen state that holds the measures.
use crate::ui_screen_view::ScreenState;

/// How long the opening waits for the facts,
/// matching the menu's wait for the file size.
use crate::ui_menu_size::FIRST_PICTURE_WAIT;

/// What one worker read:
/// the file facts and what metadata the drive gave.
/// Why:
/// they arrive together and the dialog keeps them so later measurements only change their own rows.
#[derive(Clone)]
struct Loaded {
    facts: Option<AudioFileFacts>,
    size_bytes: Option<u64>,
    modified: Option<String>,
    created: Option<String>,
}

/// A reader of one file's facts and metadata;
/// the drive in the app,
/// a held one in tests.
type FactsReader = Arc<dyn Fn(&Path) -> Loaded + Send + Sync>;

/// The window thread's File details state.
struct State {
    reader: FactsReader,
    wait: Duration,
    awaited: Option<Receiver<Loaded>>,
    loaded: Option<Loaded>,
}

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

/// Formats one timestamp in the person's own time zone as "17 Mar 2024,
/// 14:05".
fn format_local_time(time: std::time::SystemTime) -> Option<String> {
    let timestamp = jiff::Timestamp::try_from(time).ok()?;
    return Some(format_in_zone(timestamp, jiff::tz::TimeZone::system()));
}

/// Formats a timestamp in `zone` with an English month word and a fixed field order.
fn format_in_zone(
    timestamp: jiff::Timestamp,
    zone: jiff::tz::TimeZone,
) -> String {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let zoned = timestamp.to_zoned_datetime(zone);
    let month = MONTHS[usize::try_from(zoned.month() - 1).unwrap_or(0)];
    return format!(
        "{:02} {} {:04}, {:02}:{:02}",
        zoned.day(),
        month,
        zoned.year(),
        zoned.hour(),
        zoned.minute()
    );
}

/// Formats how much the player turns a song down from its linear decision gain.
fn format_playback_level(gain: Option<f32>) -> String {
    let Some(gain) = gain else {
        return "Not measured yet".to_owned();
    };
    // The player never turns up and silence leaves unity gain.
    if gain <= 0.0 || !gain.is_finite() {
        return "Not measured yet".to_owned();
    }
    let db = 20.0 * f64::from(gain).log10();
    let tenths = (db * 10.0 + 0.5).floor() as i64;
    if tenths >= 0 {
        return "0 dB".to_owned();
    }
    let magnitude = tenths.unsigned_abs();
    return format!("{MINUS_SIGN}{}.{} dB", magnitude / 10, magnitude % 10);
}

/// Formats the true peak row from the app's measure.
fn true_peak_text(measure: Option<&TrackMeasure>) -> String {
    let Some(measure) = measure else {
        return "Not measured yet".to_owned();
    };
    let Some(peak) = measure.peak_dbtp else {
        return "Not measured yet".to_owned();
    };
    let value = format_peak_dbtp(peak);
    if measure.peak_exact {
        return value;
    }
    return format!("{value} (sampled)");
}

/// Builds what the app knows beyond the file facts.
fn known_for(
    screen: &ScreenState,
    loaded: &Loaded,
) -> KnownByTheApp {
    let measure = screen
        .details_target
        .as_deref()
        .and_then(|path| screen.measures.get(path));
    return KnownByTheApp {
        size_bytes: loaded.size_bytes,
        modified: loaded.modified.clone(),
        created: loaded.created.clone(),
        duration_secs: measure.and_then(|found| found.duration_secs),
        true_peak: true_peak_text(measure.as_ref()),
        playback_level: format_playback_level(screen.details_playback_level),
    };
}

/// Turns the package's groups into one flat model of heading,
/// row and below-label lines.
fn lines(groups: Vec<FactGroup>) -> Vec<FileFact> {
    let mut lines: Vec<FileFact> = Vec::new();
    for group in groups {
        if !group.heading.is_empty() {
            lines.push(FileFact {
                heading: group.heading.as_str().into(),
                label: "".into(),
                value: "".into(),
                stands_below_its_label: false,
            });
        }
        for row in group.rows {
            lines.push(FileFact {
                heading: "".into(),
                label: row.label.as_str().into(),
                value: row.value.as_str().into(),
                stands_below_its_label: row.stands_below_its_label,
            });
        }
    }
    return lines;
}

/// The lines of the current opening with the app's latest measures.
fn current_lines(
    screen: &ScreenState,
    loaded: &Loaded,
) -> Vec<FileFact> {
    let known = known_for(screen, loaded);
    return lines(ordered_groups(loaded.facts.as_ref(), &known));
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
        window.set_file_facts(crate::ui_screen_projection::model_of(new_lines));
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
        current_lines(&screen, loaded)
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
pub(crate) fn deliver(window: &AppWindow) {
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
    if let Some(loaded) = ask(window, path) {
        {
            let mut state = state_cell().borrow_mut();
            state.loaded = Some(loaded);
        }
        window.set_file_details(FileDetails {
            name: name.as_str().into(),
            folder: folder.as_str().into(),
            reading: false,
            tall: false,
        });
        let new_lines = {
            let state = state_cell().borrow();
            let loaded = state.loaded.as_ref();
            let screen = read_screen();
            loaded.map(|found| current_lines(&screen, found)).unwrap_or_default()
        };
        window.set_file_facts(crate::ui_screen_projection::model_of(new_lines));
        window.set_details_open(true);
        tracing::info!("file details shown");
    } else {
        window.set_file_details(FileDetails {
            name: name.as_str().into(),
            folder: folder.as_str().into(),
            reading: true,
            tall: true,
        });
        window.set_file_facts(crate::ui_screen_projection::model_of(Vec::new()));
        window.set_details_open(true);
        tracing::info!("file details reading");
    }
    refresh_details(window);
}

/// Replace how facts are read and how long an opening waits,
/// for this test thread.
#[cfg(test)]
pub(crate) fn replace_reader(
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
