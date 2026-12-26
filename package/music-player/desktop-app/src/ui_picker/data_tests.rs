//! Tests of the lookups of one list of folders.

use music_player::page_index::PageIndex;

use super::{
    Measure,
    PickerData,
};

/// Each name as wide as its length.
struct ByLength;

/// A stand-in for the fonts.
impl Measure for ByLength {
    /// The length of the name.
    fn width(
        &mut self,
        name: &str,
    ) -> f32 {
        return name.len() as f32;
    }
}

/// The data of a list with one track in each of these folders,
/// each name as wide as its length.
fn data(folders: &[&str]) -> PickerData {
    let names: Vec<String> = folders
        .iter()
        .map(|folder| return format!("{folder}/track.flac"))
        .collect();
    return PickerData::build(&PageIndex::build(&names), &mut ByLength);
}

#[test]
fn a_name_is_found_by_its_ordinal_its_row_and_its_cell() {
    let data = data(&["Bowie", "Abba", "beck"]);
    assert_eq!(data.name_count(), 3);
    assert_eq!(data.name_at(0), Some("Abba"));
    assert_eq!(data.ordinal_of("Abba"), Some(0));
    assert_eq!(data.cell_of("beck"), Some("B"));
    assert_eq!(data.cell_of("Cher"), None);
    let row = data.row_of(0).expect("the first name has a row");
    assert_eq!(data.ordinal_of_row(row), Some(0));
    assert_eq!(data.ordinal_of_row(0), None, "a heading is no name");
    assert_eq!(data.heading_row("B"), Some(row + 1));
}

#[test]
fn a_letter_finds_the_first_name_in_rail_order_that_starts_with_it_ignoring_case() {
    let data = data(&["Cher", "Abba", "beck", "Bowie", "10cc"]);
    let found = |letter: char| {
        return data
            .first_starting_with(letter)
            .and_then(|at| return data.name_at(at));
    };
    assert_eq!(found('b'), Some("beck"));
    assert_eq!(found('B'), Some("beck"));
    assert_eq!(found('c'), Some("Cher"));
    assert_eq!(found('1'), Some("10cc"));
    assert_eq!(found('z'), None);
}
