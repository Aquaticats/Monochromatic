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

/// Imports the Slint row type the window list draws.
use crate::FileFact;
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

/// The gap between two cells and between a chapter time and its title.
pub(super) const CELL_GAP: f32 = 16.0;
/// The least columns the layout chooses.
const MIN_COLUMNS: usize = 1;
/// The most columns the layout chooses.
const MAX_COLUMNS: usize = 5;
/// The longest below-label paragraph kept in one row,
/// so no row lays out a huge text when only one row is in view.
pub(super) const BELOW_TEXT_LIMIT_CHARS: usize = 256;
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

/// One row of the facts list before its cell fields are filled.
fn empty_row(kind: i32) -> FileFact {
    return FileFact {
        kind,
        heading: "".into(),
        cell1_label: "".into(),
        cell1_value: "".into(),
        cell2_label: "".into(),
        cell2_value: "".into(),
        cell3_label: "".into(),
        cell3_value: "".into(),
        cell4_label: "".into(),
        cell4_value: "".into(),
        cell5_label: "".into(),
        cell5_value: "".into(),
        label: "".into(),
        value: "".into(),
        label_width: 0.0,
    };
}

/// Sets one cell of a cell row.
fn set_cell(
    row: &mut FileFact,
    index: usize,
    label: &str,
    value: &str,
) {
    match index {
        0 => {
            row.cell1_label = label.into();
            row.cell1_value = value.into();
        }
        1 => {
            row.cell2_label = label.into();
            row.cell2_value = value.into();
        }
        2 => {
            row.cell3_label = label.into();
            row.cell3_value = value.into();
        }
        3 => {
            row.cell4_label = label.into();
            row.cell4_value = value.into();
        }
        _ => {
            row.cell5_label = label.into();
            row.cell5_value = value.into();
        }
    }
}

/// Whether the value of this label must always keep its cell,
/// because the measurement that fills it arrives while the dialog is open.
fn keeps_its_cell(label: &str) -> bool {
    return matches!(
        label,
        "Duration" | "Bit rate" | "True peak" | "Playback level"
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
    if value.is_ascii() && count * ASCII_GLYPH_MAX_PX <= cell_width {
        return true;
    }
    if count * GLYPH_MIN_PX > cell_width {
        return false;
    }
    return measure.width(value, true).ceil() <= cell_width;
}

/// Splits a long below-label text into bounded paragraphs.
fn split_below_text(text: &str) -> Vec<String> {
    if text.chars().count() <= BELOW_TEXT_LIMIT_CHARS {
        return vec![text.to_string()];
    }
    let mut parts: Vec<String> = Vec::new();
    for paragraph in text.split("\n\n") {
        if paragraph.chars().count() <= BELOW_TEXT_LIMIT_CHARS {
            if !paragraph.is_empty() {
                parts.push(paragraph.to_string());
            }
            continue;
        }
        let mut current = String::new();
        for line in paragraph.split_inclusive('\n') {
            if line.chars().count() > BELOW_TEXT_LIMIT_CHARS {
                if !current.is_empty() {
                    parts.push(std::mem::take(&mut current).trim_end().to_string());
                }
                let mut chunk = String::new();
                for character in line.chars() {
                    chunk.push(character);
                    if chunk.chars().count() >= BELOW_TEXT_LIMIT_CHARS {
                        parts.push(std::mem::take(&mut chunk));
                    }
                }
                current = chunk;
                continue;
            }
            if current.chars().count() + line.chars().count() > BELOW_TEXT_LIMIT_CHARS {
                parts.push(std::mem::take(&mut current).trim_end().to_string());
            }
            current.push_str(line);
        }
        let tail = current.trim_end().to_string();
        if !tail.is_empty() {
            parts.push(tail);
        }
    }
    if parts.is_empty() {
        parts.push(text.to_string());
    }
    return parts;
}

/// Appends full-width rows for one fact text,
/// keeping its label on the first row only.
fn push_below(
    rows: &mut Vec<FileFact>,
    label: &str,
    value: &str,
) {
    for (index, part) in split_below_text(value).into_iter().enumerate() {
        let mut row = empty_row(BELOW);
        if index == 0 {
            row.label = label.into();
        }
        row.value = part.as_str().into();
        rows.push(row);
    }
}

/// Closes a cell row with empty cells up to `columns`.
fn flush_cells(
    rows: &mut Vec<FileFact>,
    batch: &mut Vec<(String, String)>,
    columns: usize,
) {
    if batch.is_empty() {
        return;
    }
    let mut row = empty_row(CELLS);
    for index in 0..columns {
        let (label, value) = batch
            .get(index)
            .map(|(label, value)| return (label.as_str(), value.as_str()))
            .unwrap_or(("", ""));
        set_cell(&mut row, index, label, value);
    }
    batch.clear();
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
) -> (usize, Vec<FileFact>) {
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
        return (MIN_COLUMNS, rows);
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
                push_below(&mut rows, &row.label, &row.value);
                continue;
            }
            if !keeps_its_cell(&row.label) && !fits_cell(&row.value, cell_width, measure) {
                flush_cells(&mut rows, &mut batch, columns);
                push_below(&mut rows, &row.label, &row.value);
                continue;
            }
            batch.push((row.label, row.value));
            if batch.len() == columns {
                flush_cells(&mut rows, &mut batch, columns);
            }
        }
        flush_cells(&mut rows, &mut batch, columns);
    }
    return (columns, rows);
}
