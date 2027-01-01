//! Everything the folder picker knows about one list of folders.
//!
//! What:
//! `PickerData::build` files the folder names into rail cells,
//! lays the heading and name rows out in one run,
//! measures every name,
//! and keeps the lookups the keys need.
//! Why:
//! all of it grows with the number of folders,
//! so it is made off the window's thread for a large library,
//! and the window only looks things up in it.

/// The maps from a name,
/// a cell and a first letter to a row.
use std::collections::HashMap;

/// Says how wide a name is drawn.
pub(crate) trait Measure {
    /// The width of `name` in logical pixels.
    fn width(
        &mut self,
        name: &str,
    ) -> f32;
}

/// Files the folder names into rail cells.
use folder_rail::rail_for;
/// The pages of the list,
/// whose labels are the folder names.
use music_player::page_index::PageIndex;

/// The rows the rail and the names are made from.
use crate::ui_screen_rows::{
    PickerCell,
    PickerName,
    picker,
};

/// One list of folders as the picker shows it.
/// Rows are the headings and the names in display order;
/// an ordinal counts the names only,
/// from 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PickerData {
    /// The rail cells in rail order.
    pub(crate) cells: Vec<PickerCell>,
    /// Heading rows and name rows in display order.
    pub(crate) rows: Vec<PickerName>,
    /// The measured width of each row's name,
    /// without its padding;
    /// 0 for a heading.
    pub(crate) widths: Vec<f32>,
    /// The row of each name,
    /// by ordinal.
    name_rows: Vec<u32>,
    /// The ordinal of each folder name.
    ordinal_of: HashMap<String, u32>,
    /// The rail cell that lists each folder name.
    cell_of: HashMap<String, String>,
    /// The heading row of each rail cell.
    heading_rows: HashMap<String, u32>,
    /// The first ordinal whose lowercase name starts with each letter.
    first_of_letter: HashMap<char, u32>,
}

/// The lookups of one list.
impl PickerData {
    /// Files the pages' labels into cells and rows,
    /// and measures each name.
    pub(crate) fn build(
        pages: &PageIndex,
        widths: &mut dyn Measure,
    ) -> Self {
        let started = std::time::Instant::now();
        let mut labels: Vec<&str> = Vec::with_capacity(pages.page_count());
        for page in pages.pages() {
            labels.push(page.label.as_str());
        }
        let labels_time = started.elapsed();
        let built = picker(&rail_for(&labels), "");
        let rail_time = started.elapsed() - labels_time;
        let mut data = Self {
            cells: built.cells,
            rows: built.names,
            ..Self::default()
        };
        data.widths.reserve(data.rows.len());
        for (at, row) in data.rows.iter().enumerate() {
            let position: u32 = u32::try_from(at).unwrap_or(u32::MAX);
            if row.section_start {
                data.heading_rows
                    .entry(row.heading.clone())
                    .or_insert(position);
                data.widths.push(0.0);
                continue;
            }
            let ordinal: u32 = u32::try_from(data.name_rows.len()).unwrap_or(u32::MAX);
            data.name_rows.push(position);
            data.ordinal_of.entry(row.name.clone()).or_insert(ordinal);
            // The first cell that lists a name is its cell.
            if !data.cell_of.contains_key(&row.name) {
                data.cell_of.insert(row.name.clone(), row.heading.clone());
            }
            if let Some(letter) = row.name.chars().next()
                && let Some(first) = letter.to_lowercase().next()
            {
                data.first_of_letter.entry(first).or_insert(ordinal);
            }
            data.widths.push(widths.width(&row.name));
        }
        eprintln!(
            "PICKERDATA rows={} labels={:?} rail={:?} widths={:?} total={:?}",
            data.rows.len(),
            labels_time,
            rail_time,
            started.elapsed() - labels_time - rail_time,
            started.elapsed()
        );
        return data;
    }

    /// How many folder names the list has.
    pub(crate) fn name_count(&self) -> usize {
        return self.name_rows.len();
    }

    /// The row of the name with this ordinal.
    pub(crate) fn row_of(
        &self,
        ordinal: usize,
    ) -> Option<usize> {
        return self.name_rows.get(ordinal).copied().map(widened);
    }

    /// The name with this ordinal.
    pub(crate) fn name_at(
        &self,
        ordinal: usize,
    ) -> Option<&str> {
        let row: usize = self.row_of(ordinal)?;
        return Some(self.rows[row].name.as_str());
    }

    /// The ordinal of a folder name.
    pub(crate) fn ordinal_of(
        &self,
        name: &str,
    ) -> Option<usize> {
        return self.ordinal_of.get(name).copied().map(widened);
    }

    /// The ordinal of the name a row holds,
    /// or `None` for a heading row.
    pub(crate) fn ordinal_of_row(
        &self,
        row: usize,
    ) -> Option<usize> {
        return self
            .name_rows
            .binary_search(&u32::try_from(row).unwrap_or(u32::MAX))
            .ok();
    }

    /// The key of the rail cell that lists a folder.
    pub(crate) fn cell_of(
        &self,
        name: &str,
    ) -> Option<&str> {
        return self.cell_of.get(name).map(String::as_str);
    }

    /// The heading row of a rail cell.
    pub(crate) fn heading_row(
        &self,
        key: &str,
    ) -> Option<usize> {
        return self.heading_rows.get(key).copied().map(widened);
    }

    /// The ordinal of the first folder in rail order whose name starts with `letter`,
    /// ignoring case.
    pub(crate) fn first_starting_with(
        &self,
        letter: char,
    ) -> Option<usize> {
        let wanted: String = letter.to_lowercase().collect();
        let first: char = wanted.chars().next()?;
        let found: usize = *self.first_of_letter.get(&first)? as usize;
        // A letter whose lowercase form is two characters (a dotted capital I) needs the names compared.
        for ordinal in found..self.name_count() {
            if let Some(name) = self.name_at(ordinal)
                && name.to_lowercase().starts_with(&wanted)
            {
                return Some(ordinal);
            }
        }
        return None;
    }
}

/// A stored position as an index.
fn widened(position: u32) -> usize {
    return position as usize;
}

/// Unit tests in `data_tests.rs`.
#[cfg(test)]
#[path = "data_tests.rs"]
mod tests;
