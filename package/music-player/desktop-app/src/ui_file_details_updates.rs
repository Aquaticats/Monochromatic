//! Updates to the open File details dialog model:
//! one value changed,
//! the measure refreshed,
//! the playback level changed,
//! the width relaid out,
//! and the close dropping what was read.

/// Imports the cell kinds of the layout.
use super::cells::{
    BELOW,
    CELLS,
};
/// Imports the app wording of the playback level.
use super::text::format_playback_level;
/// Imports the dialog state and its dialog builder.
/// Imports the test counters of the parent module.
#[cfg(test)]
use super::{
    DETAILS_LEVEL_UPDATES,
    DETAILS_REFRESHES,
};
use super::{
    build_model,
    current_groups,
    state_cell,
};
/// Imports the window and its generated row details.
use crate::AppWindow;
/// Imports the screen state accessors.
use crate::ui_screen::{
    model_of,
    read_screen,
    write_screen,
};
/// Imports the Slint model and window handle traits.
use slint::{
    ComponentHandle,
    Model,
};
/// Imports the borrowed path type.
use std::path::Path;

/// Updates one fact's value inside the existing model rows.
pub(super) fn update_fact_value(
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

/// Takes a playback level update for the open dialog when its file matches.
pub(crate) fn apply_playback_level_update(
    window: &AppWindow,
    path: &Path,
    gain: Option<f32>,
) {
    if read_screen().details_target.as_deref() != Some(path) {
        return;
    }
    let changed = {
        let mut screen = write_screen();
        if screen.details_playback_level != gain {
            screen.details_playback_level = gain;
            true
        } else {
            false
        }
    };
    if changed {
        refresh_playback_level(window);
    }
}

/// Updates only the playback level cell from the watched decision gain.
fn refresh_playback_level(window: &AppWindow) {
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
