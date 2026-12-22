//! Controls for converting Windows path text between ordinary and verbatim forms.

/// Everything in the file under test,
/// its private names included.
use super::*;

/// A drive-letter path gains and loses the verbatim prefix.
#[test]
fn drive_path_round_trips_through_verbatim_form() {
    let plain: &str = r"C:\Program Files\App\app.exe";
    let verbatim: String = verbatim_path_text(plain);
    assert_eq!(verbatim, format!("{VERBATIM_PREFIX}{plain}"));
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
    assert!(is_absolute_windows_path(r"C:\a.exe"));
    assert!(is_absolute_windows_path("c:/a.exe"));
    assert!(is_absolute_windows_path(r"\\server\share\a.exe"));
    assert!(!is_absolute_windows_path(r"a.exe"));
    assert!(!is_absolute_windows_path(r"C:a.exe"));
    assert!(!is_absolute_windows_path(""));
}
