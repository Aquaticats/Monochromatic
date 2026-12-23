//! Controls for which links a folder search goes through.

/// What:
///     `super::*` brings the decision under test and the path types it uses.
/// Why:
///     The tests ask it about targets without making any link.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as links from './links_a_folder_search_follows';
/// ```
use super::*;

/// The folders in these tests are written as Linux paths,
/// because `Path` takes a Windows path apart on Windows only.
/// `/` stands for a whole drive.
fn links(searched_folder: &str) -> FollowedLinks {
    return FollowedLinks {
        searched_folder: PathBuf::from(searched_folder),
        windows_folder: Some(PathBuf::from("/Windows")),
    };
}

/// A link to an ordinary folder elsewhere is followed,
/// since that is where `mise` and `scoop` keep the programs themselves.
#[test]
fn a_link_to_an_ordinary_folder_elsewhere_is_followed() {
    assert!(links("/Games").goes_through(Path::new("/Users/me/store/tool")));
    assert!(links("/Games").goes_through(Path::new("/Games/other")));
}

/// A folder whose name only begins like the folder of Windows is an ordinary one.
#[test]
fn a_folder_with_a_similar_name_is_not_the_folder_of_windows() {
    assert!(links("/Games").goes_through(Path::new("/Windows.old/app")));
}

/// A link out of the folder into the folder of Windows or to a whole drive is not followed.
#[test]
fn a_link_to_windows_or_to_a_whole_drive_is_not_followed() {
    for target in ["/Windows", "/Windows/System32", "/"] {
        assert!(!links("/Games").goes_through(Path::new(target)), "{target}");
    }
}

/// Somebody who decided on the folder of Windows,
/// or on the whole drive it is on,
/// named it,
/// so links inside it are followed.
#[test]
fn inside_the_folder_that_was_named_every_link_is_followed() {
    assert!(links("/Windows").goes_through(Path::new("/Windows/System32")));
    assert!(links("/").goes_through(Path::new("/Windows/System32")));
}

/// Without a known folder of Windows only whole drives stay out.
#[test]
fn without_a_folder_of_windows_only_whole_drives_stay_out() {
    let unknown: FollowedLinks = FollowedLinks {
        windows_folder: None,
        ..links("/Games")
    };
    assert!(unknown.goes_through(Path::new("/Windows/System32")));
    assert!(!unknown.goes_through(Path::new("/")));
}
