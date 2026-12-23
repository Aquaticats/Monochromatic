//! Controls for Windows path text,
//! its case-insensitive comparison and its folder containment.

/// What:
///     `HashSet` is a set that stores each distinct value once.
///     Its sibling `Vec` keeps order and duplicates,
///     which would not show equal keys colliding.
/// Why:
///     Equal paths in either letter case must land in the same set entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `new Set()`.
/// ```
use std::collections::HashSet;

/// What:
///     `super::*` is the `windows_path` module under test:
///     `WindowsPath` and its comparison,
///     display and hashing operations.
/// Why:
///     The controls compare paths and read their file name and text through the module's own names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as windowsPath from './windows_path.ts';
/// ```
use super::*;

/// Paths compare equal without regard to letter case,
/// including non-ASCII letters,
/// and either separator spelling counts.
#[test]
fn paths_compare_without_letter_case() {
    let upper: WindowsPath = WindowsPath::new(r"C:\Users\Élodie\Café.exe");
    let lower: WindowsPath = WindowsPath::new(r"c:\users\élodie\café.exe");
    assert_eq!(upper, lower);
    let slashes: WindowsPath = WindowsPath::new("c:/Program Files (x86)/Lenovo/VantageService.exe");
    let backslashes: WindowsPath =
        WindowsPath::new(r"C:\Program Files (x86)\Lenovo\VantageService.exe");
    assert_eq!(slashes, backslashes);
}

/// A trailing separator names the same folder as the path without it.
#[test]
fn trailing_separator_does_not_change_a_folder_path() {
    let with_end: WindowsPath = WindowsPath::new(r"C:\Games\");
    let without_end: WindowsPath = WindowsPath::new(r"c:\games");
    assert_eq!(with_end, without_end);
}

/// Folder containment uses whole path parts,
/// so a folder whose name starts the same way does not contain the other folder's files.
#[test]
fn folder_containment_respects_whole_parts() {
    let folder: WindowsPath = WindowsPath::new(r"C:\Games");
    let inside: WindowsPath = WindowsPath::new(r"c:\games\a.exe");
    let nested: WindowsPath = WindowsPath::new(r"C:\GAMES\Sub\a.exe");
    let similar_name: WindowsPath = WindowsPath::new(r"C:\Games2\a.exe");
    let itself: WindowsPath = WindowsPath::new(r"C:\Games");
    assert!(inside.is_in_folder(&folder));
    assert!(nested.is_in_folder(&folder));
    assert!(!similar_name.is_in_folder(&folder));
    assert!(!itself.is_in_folder(&folder));
}

/// The file name is the last non-empty part,
/// and an empty path has none.
#[test]
fn file_name_reads_last_part() {
    let spaced: WindowsPath = WindowsPath::new(r"C:\Program Files (x86)\Lenovo\VantageService.exe");
    assert_eq!(spaced.file_name(), Some("VantageService.exe"));
    let trailing: WindowsPath = WindowsPath::new(r"C:\Games\");
    assert_eq!(trailing.file_name(), Some("Games"));
    let empty: WindowsPath = WindowsPath::new("");
    assert_eq!(empty.file_name(), None);
}

/// A path prints the spelling the caller gave,
/// while its stored text stays unchanged.
#[test]
fn display_and_text_keep_original_spelling() {
    let original: &str = r"C:\Program Files (x86)\Übung.exe";
    let path: WindowsPath = WindowsPath::new(original);
    assert_eq!(path.as_str(), original);
    assert_eq!(path.to_string(), original);
}

/// Equal paths without regard to case hash to one set entry,
/// and ordering follows the lowercase key.
#[test]
fn hash_and_order_follow_case_insensitive_key() {
    // `HashSet::new()` starts an empty set.
    let mut paths: HashSet<WindowsPath> = HashSet::new();
    paths.insert(WindowsPath::new(r"C:\Games"));
    paths.insert(WindowsPath::new(r"c:\games"));
    assert_eq!(paths.len(), 1);
    let first: WindowsPath = WindowsPath::new(r"c:\games");
    let second: WindowsPath = WindowsPath::new(r"C:\Zoo");
    assert!(first < second);
    assert_eq!(first.part_count(), 2);
}

/// Greek has two small letters for one capital,
/// and Windows takes all three for the same.
/// The German `ß` is a letter of its own there.
#[test]
fn letters_with_more_than_one_small_form_are_compared_as_windows_does() {
    let capital: WindowsPath = WindowsPath::new(r"C:\ΟΔΟΣ\a.exe");
    let end_of_word: WindowsPath = WindowsPath::new(r"C:\οδος\a.exe");
    let inside_word: WindowsPath = WindowsPath::new(r"C:\οδοσ\a.exe");
    assert_eq!(capital, end_of_word);
    assert_eq!(capital, inside_word);
    assert_eq!(end_of_word.comparison_key(), inside_word.comparison_key());
    assert!(capital.is_in_folder(&WindowsPath::new(r"c:\οδος")));
    assert_ne!(
        WindowsPath::new(r"C:\Straße\a.exe"),
        WindowsPath::new(r"C:\Strasse\a.exe")
    );
}

/// Equality looks at the names one by one and the key joins them.
/// Both must say the same,
/// or a path could be found in a list and missing from a set.
#[test]
fn equality_and_key_agree() {
    let texts: [&str; 10] = [
        "",
        r"\",
        r"C:\",
        r"C:\Games\a.exe",
        "c:/games//A.EXE",
        r"C:\Games\a.exe\",
        r"C:\Games\b.exe",
        r"C:\Games2\a.exe",
        r"C:\Café\a.exe",
        r"c:\CAFÉ\A.exe",
    ];
    for first in texts {
        for second in texts {
            let one: WindowsPath = WindowsPath::new(first);
            let other: WindowsPath = WindowsPath::new(second);
            assert_eq!(
                one == other,
                one.comparison_key() == other.comparison_key(),
                "{first} and {second}"
            );
        }
    }
}
