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

/// The pages of the list,
/// whose labels are the folder names.
use music_player::page_index::PageIndex;
/// Files the folder names into rail cells.
use music_player::folder_rail::rail_for;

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
    /// and measures each name with `width_of`.
    pub(crate) fn build(
        pages: &PageIndex,
        width_of: &mut dyn FnMut(&str) -> f32,
    ) -> Self {
        let mut labels: Vec<&str> = Vec::with_capacity(pages.page_count());
        for page in pages.pages() {
            labels.push(page.label.as_str());
        }
        let built = picker(&rail_for(&labels), "");
        let mut data = Self {
            cells: built.cells,
            rows: built.names,
            ..Self::default()
        };
        data.widths.reserve(data.rows.len());
        for (at, row) in data.rows.iter().enumerate() {
            let position: u32 = u32::try_from(at).unwrap_or(u32::MAX);
            if row.section_start {
                data.heading_rows.entry(row.heading.clone()).or_insert(position);
                data.widths.push(0.0);
                continue;
            }
            let ordinal: u32 = u32::try_from(data.name_rows.len()).unwrap_or(u32::MAX);
            data.name_rows.push(position);
            data.ordinal_of.entry(row.name.clone()).or_insert(ordinal);
            // The first cell that lists a name is its cell.
            data.cell_of.entry(row.name.clone()).or_insert_with(|| return row.heading.clone());
            if let Some(first) = row.name.chars().next().and_then(|letter| return letter.to_lowercase().next()) {
                data.first_of_letter.entry(first).or_insert(ordinal);
            }
            data.widths.push(width_of(&row.name));
        }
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
        return self.name_rows.get(ordinal).map(|row| return *row as usize);
    }

    /// The name with this ordinal.
    pub(crate) fn name_at(
        &self,
        ordinal: usize,
    ) -> Option<&str> {
        return self.row_of(ordinal).map(|row| return self.rows[row].name.as_str());
    }

    /// The ordinal of a folder name.
    pub(crate) fn ordinal_of(
        &self,
        name: &str,
    ) -> Option<usize> {
        return self.ordinal_of.get(name).map(|ordinal| return *ordinal as usize);
    }

    /// The ordinal of the name a row holds,
    /// or `None` for a heading row.
    pub(crate) fn ordinal_of_row(
        &self,
        row: usize,
    ) -> Option<usize> {
        return self.name_rows.binary_search(&u32::try_from(row).unwrap_or(u32::MAX)).ok();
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
        return self.heading_rows.get(key).map(|row| return *row as usize);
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
        return (found..self.name_count()).find(|ordinal| {
            return self.name_at(*ordinal).is_some_and(|name| return name.to_lowercase().starts_with(&wanted));
        });
    }
}

/// Unit tests in `data_tests.rs`.
#[cfg(test)]
#[path = "data_tests.rs"]
mod tests;
