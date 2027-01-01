//! Controls for converting Windows path text between ordinary and verbatim forms.

/// What:
///     `use super::*;` pulls every name of `path_text.rs` into this test module,
///     including the functions `verbatim_path_text`,
///     `plain_path_text` and `is_absolute_windows_path`,
///     and any private helper.
/// Why:
///     The controls below round-trip path text through verbatim form and check the absolute-path test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pathText from './path_text.ts';
/// ```
use super::*;

/// A drive-letter path gains and loses the verbatim prefix.
#[test]
fn drive_path_round_trips_through_verbatim_form() {
    // What:     `let plain: &str = r"..."` borrows the raw literal, which lives for the whole program;
    //           `verbatim_path_text(plain)` takes it by value (a copy of the pointer and length)
    //           and returns an owned `String`.
    // Why:      The raw literal keeps the backslashes exactly as Windows sees them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plain = 'C:\\Program Files\\App\\app.exe';
    // const verbatim = verbatimPathText(plain);
    // ```
    let plain: &str = r"C:\Program Files\App\app.exe";
    let verbatim: String = verbatim_path_text(plain);
    // `format!("{VERBATIM_PREFIX}{plain}")` builds text from the constant prefix and `plain`.
    assert_eq!(verbatim, format!("{VERBATIM_PREFIX}{plain}"));
    // `&verbatim` lends the owned `String` as a string slice to the reverse conversion.
    assert_eq!(plain_path_text(&verbatim), plain);
}

/// A network path uses the UNC verbatim spelling and comes back with two backslashes.
#[test]
fn network_path_round_trips_through_unc_verbatim_form() {
    let plain: &str = r"\\server\share\app.exe";
    let verbatim: String = verbatim_path_text(plain);
    assert_eq!(verbatim, r"\\?\UNC\server\share\app.exe");
    assert_eq!(plain_path_text(&verbatim), plain);
}

/// A path written with forward slashes gets backslashes in the verbatim form.
#[test]
fn forward_slashes_become_backslashes_in_verbatim_form() {
    // Windows takes `/` for a separator in an ordinary path only, so `\\?\C:/Tools` names nothing.
    assert_eq!(
        verbatim_path_text(r"C:/Tools\new/app.exe"),
        r"\\?\C:\Tools\new\app.exe"
    );
    assert_eq!(
        verbatim_path_text(r"\\server\share/app.exe"),
        r"\\?\UNC\server\share\app.exe"
    );
}

/// Relative paths and already-verbatim paths are left as they are.
#[test]
fn relative_and_already_verbatim_paths_stay_unchanged() {
    assert_eq!(verbatim_path_text(r"folder\app.exe"), r"folder\app.exe");
    let verbatim: &str = r"\\?\C:\deep\app.exe";
    assert_eq!(verbatim_path_text(verbatim), verbatim);
    assert_eq!(plain_path_text(r"C:\plain.exe"), r"C:\plain.exe");
}

/// The absolute-path test accepts both slash styles after a drive letter.
#[test]
fn absolute_path_check_accepts_drives_and_network_paths() {
    // `assert!(...)` checks the value is true, `assert!(!...)` checks it is false;
    // each `r"..."` literal is a borrowed string passed straight to the check.
    assert!(is_absolute_windows_path(r"C:\a.exe"));
    assert!(is_absolute_windows_path("c:/a.exe"));
    assert!(is_absolute_windows_path(r"\\server\share\a.exe"));
    assert!(!is_absolute_windows_path(r"a.exe"));
    assert!(!is_absolute_windows_path(r"C:a.exe"));
    assert!(!is_absolute_windows_path(""));
}
