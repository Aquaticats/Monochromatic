//! Tests of `file:` addresses and the paths behind them.

use super::*;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;

/// A folder and song name with a space,
/// a quote and a letter outside ASCII.
const SPACED_NAME: &str = "it's ü.flac";

/// The address with three slashes that a proper URI has.
const THREE_SLASHES: &str = "file:///run/user/1000/Music/it's%20%C3%BC.flac";

/// The address a Flatpak's portal was seen to send:
/// one slash and nothing escaped.
const PORTAL_ADDRESS: &str = "file:/run/user/1000/doc/abc123/it's ü.flac";

/// The path both addresses name.
const PORTAL_PATH: &str = "/run/user/1000/doc/abc123/it's ü.flac";

/// A path whose bytes are not UTF-8.
fn non_utf8_path() -> PathBuf {
    let name = std::ffi::OsStr::from_bytes(b"caf\xe9.flac");
    return PathBuf::from("/music").join(name);
}

#[test]
fn a_path_round_trips_through_its_address_whole() {
    let path = Path::new("/music/Artist/Album").join(SPACED_NAME);
    let address = file_uri_of(&path);
    assert_eq!(path_of_file_uri(&address), Some(path));
    assert!(address.starts_with("file:///"), "{address}");
}

#[test]
fn both_address_forms_sent_by_callers_are_read() {
    let proper = "/run/user/1000/Music/it's ü.flac";
    assert_eq!(path_of_file_uri(THREE_SLASHES), Some(PathBuf::from(proper)));
    assert_eq!(
        path_of_file_uri(PORTAL_ADDRESS),
        Some(PathBuf::from(PORTAL_PATH))
    );
    // The same song in the two forms of the same folder.
    let one_slash = "file:/run/user/1000/Music/it's%20%C3%BC.flac";
    assert_eq!(path_of_file_uri(one_slash), Some(PathBuf::from(proper)));
}

#[test]
fn a_name_that_is_not_utf8_comes_back_as_its_own_bytes() {
    let path = non_utf8_path();
    let address = file_uri_of(&path);
    assert_eq!(path_of_file_uri(&address), Some(path));
}

#[test]
fn a_percent_sign_that_does_not_start_an_escape_stays_itself() {
    assert_eq!(
        path_of_file_uri("file:///music/100%done.flac"),
        Some(PathBuf::from("/music/100%done.flac"))
    );
    assert_eq!(
        path_of_file_uri("file:///music/a%2"),
        Some(PathBuf::from("/music/a%2"))
    );
}

#[test]
fn another_scheme_and_another_host_name_no_local_path() {
    assert_eq!(path_of_file_uri("https://example.invalid/a.flac"), None);
    assert_eq!(path_of_file_uri("file://otherhost/music/a.flac"), None);
    assert_eq!(path_of_file_uri("file:relative.flac"), None);
    assert_eq!(
        path_of_file_uri("file://localhost/music/a.flac"),
        Some(PathBuf::from("/music/a.flac"))
    );
}

#[test]
fn uris_keep_the_order_of_the_named_paths() {
    let paths = vec![
        PathBuf::from("/music/b.flac"),
        PathBuf::from("/music/a.flac"),
        PathBuf::from("/music/c.flac"),
    ];
    let uris = uris_of(&paths);
    let back: Vec<Option<PathBuf>> = uris
        .iter()
        .map(|uri| return path_of_file_uri(uri))
        .collect();
    assert_eq!(
        back,
        paths
            .iter()
            .map(|path| return Some(path.clone()))
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_relative_path_is_made_absolute_from_the_working_folder() {
    let relative = PathBuf::from("song.flac");
    let uris = uris_of(&[relative]);
    let decoded = path_of_file_uri(&uris[0]).expect("a decoded address");
    assert!(decoded.is_absolute(), "{}", decoded.display());
    let cwd = std::env::current_dir().expect("a working folder");
    assert_eq!(decoded, cwd.join(OsStr::new("song.flac")));
}
