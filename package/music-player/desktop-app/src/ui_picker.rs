//! The folder picker's models on the window thread.
//!
//! What:
//! `show` builds the rail cells and the name rows for the list the window holds,
//! and only while the picker is on screen,
//! once per list.
//! Why:
//! the picker names every folder of the library,
//! so building it walks them all:
//! a projection with the picker closed,
//! and a projection of an unchanged list,
//! cost the same at any number of folders.

/// Imports the map from a folder's name to the rail cell that lists it.
use std::collections::HashMap;
/// Imports the shared handles that say which list was built from,
/// without keeping it.
use std::sync::{
    Arc,
    Weak,
};

/// Imports the builder that files folder names into rail cells.
use music_player::folder_rail::rail_for;

/// Imports the model wrapper and the guards of the screen state.
use crate::ui_screen::{
    model_of,
    read_screen,
    write_screen,
};
/// Imports the rows the rail and the names are made from.
use crate::ui_screen_rows::picker;
/// Imports the window and the types its picker properties hold.
use crate::{
    AppWindow,
    FolderName,
    FolderRailCell,
};

/// Which list the picker's models were built from,
/// and which rail cell lists each folder.
#[derive(Clone, Debug, Default)]
pub struct PickerBuilt {
    /// The names of that list;
    /// a weak handle keeps its address from being taken by a later list.
    of: Weak<Vec<String>>,
    /// The rail cell of each folder name.
    cell_of: Arc<HashMap<String, String>>,
}

/// Two records are the same when they were built from the same list.
impl PartialEq for PickerBuilt {
    /// Compares which list each was built from.
    fn eq(
        &self,
        other: &Self,
    ) -> bool {
        return self.of.ptr_eq(&other.of);
    }
}

/// True while the picker is drawn:
/// always on the two-pane layout,
/// and as the open overlay on the folded one.
pub(crate) fn on_screen(app: &AppWindow) -> bool {
    return app.get_unfolded() || read_screen().picker_open;
}

/// Baseline stub for the cost test.
#[cfg(test)]
pub(crate) fn building() -> bool {
    return false;
}

/// Brings the window's picker up to the shown list and folder;
/// does nothing while the picker is closed.
pub(crate) fn show(app: &AppWindow) {
    if !on_screen(app) {
        return;
    }
    let built: bool = {
        let state = read_screen();
        state.picker_built.of.ptr_eq(&Arc::downgrade(&state.names))
    };
    if !built {
        build(app);
    }
    let state = read_screen();
    let cell: &str = match state.picker_built.cell_of.get(&state.shown_folder) {
        Some(key) => key.as_str(),
        None => "",
    };
    app.set_current_cell(cell.into());
}

/// Writes the rail cells and the name rows of the held list to the window.
fn build(app: &AppWindow) {
    let started = std::time::Instant::now();
    let (names, rows) = {
        let state = read_screen();
        let pages = state.current_pages();
        let mut labels: Vec<&str> = Vec::with_capacity(pages.page_count());
        for page in pages.pages() {
            labels.push(page.label.as_str());
        }
        (Arc::downgrade(&state.names), picker(&rail_for(&labels), ""))
    };
    let mut rail_cells: Vec<FolderRailCell> = Vec::with_capacity(rows.cells.len());
    for cell in &rows.cells {
        rail_cells.push(FolderRailCell {
            key: cell.key.as_str().into(),
            label: cell.label.as_str().into(),
            section_start: cell.section_start,
        });
    }
    let mut folder_names: Vec<FolderName> = Vec::with_capacity(rows.names.len());
    let mut cell_of: HashMap<String, String> = HashMap::with_capacity(rows.names.len());
    for row in &rows.names {
        if !row.section_start {
            // The first cell that lists a name is its cell.
            cell_of.entry(row.name.clone()).or_insert(row.heading.clone());
        }
        folder_names.push(FolderName {
            name: row.name.as_str().into(),
            section_start: row.section_start,
            heading: row.heading.as_str().into(),
        });
    }
    app.set_rail_cells(model_of(rail_cells));
    app.set_folder_names(model_of(folder_names));
    tracing::debug!(
        rows = rows.names.len(),
        total_ms = started.elapsed().as_millis(),
        "the folder picker was built"
    );
    let mut state = write_screen();
    state.shown_names = Arc::new(rows.names);
    state.picker_built = PickerBuilt {
        of: names,
        cell_of: Arc::new(cell_of),
    };
}
