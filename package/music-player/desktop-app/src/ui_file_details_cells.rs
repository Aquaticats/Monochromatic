//! The cell layout of the File details list.
//!
//! What:
//! `dialog_rows` measures labels and values,
//! chooses how many equal-width columns fit,
//! and turns the package's groups into rows of cells,
//! full-width values,
//! headings and chapters.
//! Why:
//! the list builds rows one at a time,
//! and where a value wraps depends on text measured by Slint's font context.

/// Imports the Slint list-model wrapper for a row's cells.
use crate::ui_screen::model_of;
/// Imports the Slint row and cell types the window list draws.
use crate::{
    FactCell,
    FileFact,
};
/// Imports the facts package's group and row types.
use monochromatic_audio_file_facts::FactGroup;

/// A heading row.
pub(super) const HEADING: i32 = 0;
/// A row of equal-width cells.
pub(super) const CELLS: i32 = 1;
/// A full-width fact text row.
pub(super) const BELOW: i32 = 2;
/// The file name row.
pub(super) const NAME: i32 = 3;
/// The folder row.
pub(super) const FOLDER: i32 = 4;
/// A hairline divider row.
pub(super) const DIVIDER: i32 = 5;
/// The reading text row.
pub(super) const READING: i32 = 6;
/// A chapter row:
/// time in a narrow column and title beside it.
pub(super) const CHAPTER: i32 = 7;
/// A full-width long text row,
/// drawn at regular weight.
pub(super) const LONG_TEXT: i32 = 8;

/// The gap between two cells and between a chapter time and its title.
pub(super) const CELL_GAP: f32 = 16.0;
/// The least columns the layout chooses.
const MIN_COLUMNS: usize = 1;
/// The most columns the layout chooses.
const MAX_COLUMNS: usize = 5;
/// The longest text a label still fits without wrapping,
/// the width probe that sizes the columns.
const LABEL_WIDTH_PROBE: &str = "Encoder settings";
/// A safe upper width for one ASCII glyph at the body size,
/// so a short value needs no shaping call.
const ASCII_GLYPH_MAX_PX: f32 = 14.0;
/// A safe lower width for one glyph,
/// so a value clearly wider than its cell needs no shaping call.
const GLYPH_MIN_PX: f32 = 2.0;

/// Measures text widths in the font Slint draws the dialog with.
pub(super) trait FactMeasure {
    /// Width of `text` in logical pixels;
    /// `bold` selects the value weight 600 instead of the label weight 400.
    fn width(
        &mut self,
        text: &str,
        bold: bool,
    ) -> f32;
}

/// One row of the facts list with empty cells.
fn empty_row(kind: i32) -> FileFact {
    return FileFact {
        kind,
        heading: "".into(),
        cells: slint::ModelRc::default(),
        label: "".into(),
        value: "".into(),
        label_width: 0.0,
    };
}

/// Whether the value of this label must always keep its cell,
/// because the measurement that fills it arrives while the dialog is open.
fn keeps_its_cell(label: &str) -> bool {
    return matches!(
        label,
        "Duration" | "Bit rate" | "Bit rate with the picture" | "True peak" | "Playback level"
    );
}

/// Whether `value` fits its cell on one line.
fn fits_cell(
    value: &str,
    cell_width: f32,
    measure: &mut dyn FactMeasure,
) -> bool {
    if value.is_empty() {
        return true;
    }
    let count = value.chars().count() as f32;
    // A glyph can grow with the system text scale, so the quick bound follows the same table.
    let glyph_max: f32 = crate::ui_text_scale::scaled_px_at_factor(ASCII_GLYPH_MAX_PX);
    if value.is_ascii() && count * glyph_max <= cell_width {
        return true;
    }
    if count * GLYPH_MIN_PX > cell_width {
        return false;
    }
    return measure.width(value, true).ceil() <= cell_width;
}

/// Appends full-width rows for one fact text,
/// keeping its label on the first row only.
fn push_below(
    rows: &mut Vec<FileFact>,
    label: &str,
    value: &str,
    kind: i32,
) {
    for (index, part) in super::split::split_below_text(value)
        .into_iter()
        .enumerate()
    {
        let mut row = empty_row(kind);
        if index == 0 {
            row.label = label.into();
        }
        row.value = part.as_str().into();
        rows.push(row);
    }
}

/// Closes a cell row with the cells `batch` holds,
/// leaving out empty filler cells.
/// A filler cell only fills a column for the layout;
/// an empty one would add an empty accessible text.
fn flush_cells(
    rows: &mut Vec<FileFact>,
    batch: &mut Vec<(String, String)>,
    columns: usize,
) {
    if batch.is_empty() {
        return;
    }
    let mut row = empty_row(CELLS);
    let mut cells: Vec<FactCell> = Vec::with_capacity(columns);
    for (label, value) in batch.drain(..) {
        cells.push(FactCell {
            label: label.as_str().into(),
            value: value.as_str().into(),
        });
    }
    row.cells = model_of(cells);
    rows.push(row);
}

/// How many equal-width columns fit `list_width` at this text size.
fn columns_for(
    list_width: f32,
    measure: &mut dyn FactMeasure,
) -> usize {
    let probe = measure.width(LABEL_WIDTH_PROBE, false).ceil();
    if probe <= 0.0 {
        return MIN_COLUMNS;
    }
    let fit = ((list_width + CELL_GAP) / (probe + CELL_GAP)).floor() as usize;
    return fit.clamp(MIN_COLUMNS, MAX_COLUMNS);
}

/// Builds the rows of the dialog for the current width,
/// facts and app-known values.
pub(super) fn dialog_rows(
    name: &str,
    folder: &str,
    reading: bool,
    groups: Vec<FactGroup>,
    list_width: f32,
    measure: &mut dyn FactMeasure,
) -> (usize, f32, Vec<FileFact>) {
    let mut rows: Vec<FileFact> = Vec::new();
    let mut name_row = empty_row(NAME);
    name_row.value = name.into();
    rows.push(name_row);
    let mut folder_row = empty_row(FOLDER);
    folder_row.value = folder.into();
    rows.push(folder_row);
    rows.push(empty_row(DIVIDER));
    if reading {
        let mut reading_row = empty_row(READING);
        reading_row.value = "Reading the file…".into();
        rows.push(reading_row);
        return (MIN_COLUMNS, list_width, rows);
    }
    let columns = columns_for(list_width, measure);
    let cell_width = (list_width - CELL_GAP * (columns.saturating_sub(1) as f32)) / columns as f32;
    for group in groups {
        if !group.heading.is_empty() {
            let mut heading = empty_row(HEADING);
            heading.heading = group.heading.as_str().into();
            rows.push(heading);
        }
        if group.heading == "Chapters" {
            let mut time_width: f32 = 0.0;
            for row in &group.rows {
                time_width = time_width.max(measure.width(&row.label, false).ceil());
            }
            for row in group.rows {
                let mut chapter = empty_row(CHAPTER);
                chapter.label = row.label.as_str().into();
                chapter.value = row.value.as_str().into();
                chapter.label_width = time_width;
                rows.push(chapter);
            }
            continue;
        }
        let mut batch: Vec<(String, String)> = Vec::new();
        for row in group.rows {
            if row.stands_below_its_label {
                flush_cells(&mut rows, &mut batch, columns);
                push_below(&mut rows, &row.label, &row.value, LONG_TEXT);
                continue;
            }
            if !keeps_its_cell(&row.label) && !fits_cell(&row.value, cell_width, measure) {
                flush_cells(&mut rows, &mut batch, columns);
                push_below(&mut rows, &row.label, &row.value, BELOW);
                continue;
            }
            batch.push((row.label, row.value));
            if batch.len() == columns {
                flush_cells(&mut rows, &mut batch, columns);
            }
        }
        flush_cells(&mut rows, &mut batch, columns);
    }
    return (columns, cell_width, rows);
}
