//! Controls for what is said about a folder before deciding on it.

/// What:
///     `super::what_a_folder_is` is the function under test.
/// Why:
///     Its answer alone decides whether a warning is shown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { whatAFolderIs } from './what_a_folder_is.ts';
/// ```
use super::what_a_folder_is;
/// What:
///     `crate::windows_path::WindowsPath` is a path compared without regard to the size of letters.
/// Why:
///     Every input of the tests is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from '../windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;

/// Whether Windows is found in `typed`,
/// which really is at `real`.
fn holds_windows(
    typed: &str,
    real: &str,
) -> bool {
    return what_a_folder_is(
        &WindowsPath::new(typed),
        Some(WindowsPath::new(real)),
        Some(&WindowsPath::new(r"C:\Windows")),
    )
    .holds_windows;
}

/// The folder of Windows,
/// the one with its services and the whole drive have Windows in them,
/// also through a link,
/// and others do not.
#[test]
fn windows_is_found_in_every_folder_that_has_its_services() {
    assert!(holds_windows(r"C:\Windows", r"C:\Windows"));
    assert!(holds_windows(
        r"c:\windows\system32\",
        r"C:\Windows\System32"
    ));
    assert!(holds_windows(r"C:\", r"C:\"));
    assert!(holds_windows(r"D:\tools\win", r"C:\Windows\System32"));
    assert!(!holds_windows(r"C:\Windows\Help", r"C:\Windows\Help"));
    assert!(!holds_windows(r"C:\Windows.old", r"C:\Windows.old"));
    assert!(!holds_windows(r"C:\Games", r"C:\Games"));
}

/// Only a folder that is somewhere else is called a link.
#[test]
fn a_link_is_a_folder_whose_real_place_is_another() {
    let leads_to = |typed: &str, real: Option<&str>| {
        return what_a_folder_is(
            &WindowsPath::new(typed),
            real.map(|place| return WindowsPath::new(place)),
            None,
        )
        .leads_to;
    };
    assert_eq!(leads_to(r"C:\Games", Some(r"C:\Games")), None);
    assert_eq!(leads_to(r"c:\games\", Some(r"C:\Games")), None);
    assert_eq!(leads_to(r"C:\Games", None), None);
    assert_eq!(
        leads_to(r"C:\Games", Some(r"D:\Library\Games")),
        Some(WindowsPath::new(r"D:\Library\Games"))
    );
}
