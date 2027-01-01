//! File details model helpers shared by its window tests.

/// Imports the window under test.
use crate::AppWindow;
/// Imports the window and its row model trait.
use slint::Model;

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
        if (row.kind == 2 || row.kind == 8) && row.label.as_str() == label {
            return Some(row.value.to_string());
        }
        if row.kind != 1 {
            continue;
        }
        for index in 0..row.cells.row_count() {
            let Some(cell) = row.cells.row_data(index) else {
                continue;
            };
            if cell.label.as_str() == label {
                return Some(cell.value.to_string());
            }
        }
    }
    return None;
}
