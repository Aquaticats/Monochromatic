//! The file details dialog:
//! shows a track's name,
//! folder and placeholders at once,
//! fills in its size and audio header once a worker has read them,
//! and keeps later measured peaks current.

/// Import the borrowed path type that names the track.
/// What:
///     `Path` is a borrowed file path,
///     the sibling of the owned `PathBuf`.
/// Why:
///     the details target is borrowed from the screen state and compared by address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::Path;

/// Import the window whose file-details fields are written.
/// What:
///     `AppWindow` is the window Slint generates.
/// Why:
///     the dialog is a set of fields and a flag on that window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AppWindow } from "./app_window";
/// ```
use crate::AppWindow;

/// Import the size formatter the details row shows.
/// What:
///     `human_size` turns a byte count into text with a unit.
/// Why:
///     the size row shows the same format as the library rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { humanSize } from "./ui_menu_model";
/// ```
use crate::ui_menu_model::human_size;

/// Import the screen state accessors.
/// What:
///     `read_screen` borrows the state to read;
///     `write_screen` borrows it to change it.
/// Why:
///     the dialog remembers its target and reads the measured peak from that state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readScreen, writeScreen } from "./ui_screen";
/// ```
use crate::ui_screen::{
    read_screen,
    write_screen,
};

/// Import the Slint component-handle trait.
/// What:
///     `ComponentHandle` gives `as_weak`,
///     `get_*` and `set_*` methods on the window.
/// Why:
///     the header read moves to a worker that checks the window is still alive before posting back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a reference to the window object.
/// ```
use slint::ComponentHandle;

/// What:
/// Fill in the measure of the inspected track,
/// including later analysis results.
/// Why:
/// Measurements arrive by path even when playback or the queue moves elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refreshDetails(window: Window) { window.details.update(measures.get(detailsTarget.path)); }
/// ```
pub(crate) fn refresh_details(window: &AppWindow) {
    if !window.get_details_open() {
        return;
    }
    let state = read_screen();
    // Borrow the path the menu captured without copying the library or the file name.
    let Some(path) = state.details_target.as_deref() else {
        return;
    };
    // Leave any length read from the header in place until a measured one arrives.
    let Some(measure) = state.measures.get(path) else {
        return;
    };
    let mut details = window.get_file_details();
    // Render the duration with the same clock as playback.
    if let Some(seconds) = measure.duration_secs {
        details.duration = crate::format_time(seconds).into();
    }
    // Keep the distinction between sampled estimates and exact true peaks.
    if let Some(peak) = measure.peak_dbtp {
        let value = music_player::track_measure::format_peak_dbtp(peak);
        details.peak = if measure.peak_exact {
            value.into()
        } else {
            format!("{value} (sampled)").into()
        };
    }
    window.set_file_details(details);
}

/// What:
/// Open on the requested row immediately and read its header away from the window thread.
/// Why:
/// A slow file must leave Close responsive and a late reply must never replace another file's facts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const target = { path }; showDetails(name, target);
/// const header = await readHeader(path);
/// if (isOpen && currentTarget === target) fillIn(header);
/// ```
pub(super) fn show_details(
    window: &AppWindow,
    name: &str,
    path: &Path,
) {
    // The shared path is the identity of this opening, independent of the row's position.
    let target = std::sync::Arc::<Path>::from(path);
    // Keep one reference on the screen and move the other to the reader.
    write_screen().details_target = Some(std::sync::Arc::clone(&target));
    // Keep every folder, including the filesystem root.
    let folder = path.parent().unwrap_or(path).display().to_string();
    // Named placeholders keep the rows stable while a read or the peak analysis is pending.
    window.set_file_details(crate::FileDetails {
        name: crate::ui_menu::file_name_of(name).into(),
        folder: folder.into(),
        size: "Reading…".into(),
        duration: "Unknown".into(),
        sample_rate: "Reading…".into(),
        channels: "Reading…".into(),
        peak: "Not measured yet".into(),
    });
    window.set_details_open(true);
    refresh_details(window);
    tracing::info!("file details shown");

    // A weak reference lets the window close before the read finishes.
    let weak = window.as_weak();
    // What: Move the target and window reference to a worker, returning only plain data.
    // Why: Even asking for the size can block on a remote folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // worker.read(target).then(result => window?.show(result));
    // ```
    std::thread::spawn(move || {
        // A missing file still has a location the user may need.
        let size = match music_player::peakcache::metadata_while_the_drive_stays(&target) {
            Some(meta) => human_size(meta.len()),
            None => {
                tracing::debug!("file details size unavailable");
                "Unknown".to_owned()
            }
        };
        // An unreadable header leaves each field independently unknown.
        let header = music_player::duration_probe::probe_audio_header(&target).unwrap_or_default();
        // Post back to the window thread where it is safe to change Slint properties.
        let posted = weak.upgrade_in_event_loop(move |app| {
            // Compare the opening itself, so even reopening a replaced file rejects its previous read.
            let current = read_screen().details_target.clone();
            // Closed details have no target, so nothing waits for this read any more.
            let is_the_same_opening = match &current {
                Some(active) => std::sync::Arc::ptr_eq(active, &target),
                None => false,
            };
            if !app.get_details_open() || !is_the_same_opening {
                return;
            }
            let mut details = app.get_file_details();
            details.size = size.into();
            // Measured lengths take precedence over a container estimate.
            if let Some(seconds) = header.duration_secs {
                details.duration = crate::format_time(seconds).into();
            }
            // Give the rate its unit only when the header reported one.
            details.sample_rate = match header.sample_rate {
                Some(rate) => format!("{rate} Hz").into(),
                None => "Unknown".into(),
            };
            // Report the original count, including multichannel files.
            details.channels = match header.channels {
                Some(count) => count.to_string().into(),
                None => "Unknown".into(),
            };
            app.set_file_details(details);
            refresh_details(&app);
            tracing::debug!("file details header read");
        });
        // The window can have closed during the read.
        if let Err(error) = posted {
            tracing::debug!(%error, "file details window closed before the header arrived");
        }
    });
}
