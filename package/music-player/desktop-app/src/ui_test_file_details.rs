//! File details model helpers shared by its window tests.

/// Imports the window under test.
use crate::AppWindow;
/// Imports the window and its row model trait.
use slint::{
    ComponentHandle,
    Model,
};

/// What:
/// `file_details_rows` returns every row the File details model holds.
/// Why:
/// the File details tests find a fact's cell and compare rows through this one helper.
pub(crate) fn file_details_rows(app: &AppWindow) -> Vec<crate::FileFact> {
    let rows = app.get_file_facts();
    let mut out: Vec<crate::FileFact> = Vec::with_capacity(rows.row_count());
    for index in 0..rows.row_count() {
        if let Some(row) = rows.row_data(index) {
            out.push(row);
        }
    }
    return out;
}

/// What:
/// `file_details_value` finds the value of the fact whose label is `label`.
/// Why:
/// a fact cell is one of a row's cells or a full-width row's value.
pub(crate) fn file_details_value(
    app: &AppWindow,
    label: &str,
) -> Option<String> {
    for row in file_details_rows(app) {
        if row.kind == 2 && row.label.as_str() == label {
            return Some(row.value.to_string());
        }
        if row.kind != 1 {
            continue;
        }
        for (cell_label, cell_value) in [
            (row.cell1_label.as_str(), row.cell1_value.as_str()),
            (row.cell2_label.as_str(), row.cell2_value.as_str()),
            (row.cell3_label.as_str(), row.cell3_value.as_str()),
            (row.cell4_label.as_str(), row.cell4_value.as_str()),
            (row.cell5_label.as_str(), row.cell5_value.as_str()),
        ] {
            if cell_label == label {
                return Some(cell_value.to_owned());
            }
        }
    }
    return None;
}
