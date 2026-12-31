//! Tests of the UniFFI surface of the shared folder rail model,
//! folding rule and follow rule.

/// Import everything from the parent module.
/// What:
///     `use super::*;` brings the exported wrappers and their records into the test scope.
/// Why:
///     the tests compare each wrapper's answer with the crate functions it wraps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as surface from "./uniffi_ffi";
/// ```
use super::*;

/// What:
///     `#[test]` marks the next function as a test case.
/// Why:
///     the Android rail must receive the same sections,
///     cells,
///     keys and labels the desktop crate builds,
///     with each cell's members named by their positions in the input instead of copied strings.
#[test]
fn rail_indices_match_the_crate_rail_with_positions_instead_of_names() {
    let names: Vec<String> = vec![
        "Ếmilie".to_string(),
        "あいさつ".to_string(),
        "Echo".to_string(),
        "漢字".to_string(),
        "한국".to_string(),
        "Бор".to_string(),
        "Αλφα".to_string(),
        "123".to_string(),
        "Øystein".to_string(),
    ];
    let expected = crate::folder_rail::rail_for(&names);
    let actual = rail_indices_for(names.clone());
    assert_eq!(actual.len(), expected.len());
    for (section, wanted) in actual.iter().zip(expected.iter()) {
        assert_eq!(section.script, wanted.script);
        assert_eq!(section.label, wanted.label);
        assert_eq!(section.cells.len(), wanted.cells.len());
        for (cell, wanted_cell) in section.cells.iter().zip(wanted.cells.iter()) {
            assert_eq!(cell.key, wanted_cell.key);
            assert_eq!(cell.label, wanted_cell.label);
            let got_names: Vec<String> = cell
                .name_indices
                .chunks_exact(4)
                .map(|bytes| {
                    let at = usize::try_from(u32::from_le_bytes([
                        bytes[0], bytes[1], bytes[2], bytes[3],
                    ]))
                    .unwrap_or(0);
                    return names[at].clone();
                })
                .collect();
            assert_eq!(got_names, wanted_cell.names);
        }
    }
}

/// What:
///     `#[test]` marks the next function as a test case.
/// Why:
///     the packed-initials call Android uses must build exactly the same sections,
///     cells and positions as the
///     names-taking call the desktop uses,
///     including for an empty name.
#[test]
fn packed_initials_match_the_names_call() {
    let names: Vec<String> = vec![
        "Ếmilie".to_string(),
        "あいさつ".to_string(),
        "Echo".to_string(),
        "漢字".to_string(),
        "한국".to_string(),
        "Бор".to_string(),
        "Αλφα".to_string(),
        "123".to_string(),
        "Øystein".to_string(),
        "".to_string(),
    ];
    let initials: String = names
        .iter()
        .map(|name| return name.chars().next().unwrap_or('\0'))
        .collect();
    assert_eq!(
        rail_indices_for_initials(initials),
        rail_indices_for(names.clone()),
    );
}

/// What:
///     `#[test]` marks the next function as a test case.
/// Why:
///     Android's loose-track letter pages need the same folding as the crate,
///     including composed Vietnamese above U+024F while Ø has no plain base.
#[test]
fn folded_latin_initial_wrapper_matches_the_crate_rule() {
    for (name, expected) in [
        ("Ếmilie", Some("E")),
        ("e\u{0323}\u{0302}milie", Some("e")),
        ("Ộm", Some("O")),
        ("Émilie Simon", Some("E")),
        ("Øystein", None),
        ("", None),
    ] {
        assert_eq!(
            folded_latin_initial(name.to_string()),
            expected.map(String::from),
            "folded initial of {name:?}"
        );
    }
}

/// What:
///     `#[test]` marks the next function as a test case.
/// Why:
///     Android's rail follow call must get the crate rule's answer for the shared table's places and offsets.
#[test]
fn rail_offset_wrapper_matches_the_crate_rule() {
    let places: Vec<RailLetterPlace> = (0..4)
        .map(|at| {
            return RailLetterPlace {
                top_px: at * 48,
                bottom_px: (at + 1) * 48,
            };
        })
        .collect();
    assert_eq!(rail_offset_showing_letters(0, 0, places.clone(), 0, 144), 0);
    assert_eq!(
        rail_offset_showing_letters(2, 3, places.clone(), 0, 144),
        48
    );
    assert_eq!(rail_offset_showing_letters(1, 2, places, 144, 144), 48);
}
