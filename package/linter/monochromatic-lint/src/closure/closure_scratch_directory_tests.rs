//! What:
//!  Controls of the folder in which the Dylint driver scratch crate is written on each system.
//! Why:
//!  The Windows folder and the XDG rule are checked as inputs,
//!  so these controls run on Linux and show the Windows location without changing process variables.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! test('windows scratch folder', () =>
//!   expect(scratchDirectoryFrom('windows', ...)).toBe('C:\\...\\monochromatic-dev\\monochromatic-lint'));
//! ```

use super::{
    CachePlatform,
    scratch_directory_from,
};
use std::ffi::OsStr;
use std::path::PathBuf;

/// On Windows the scratch folder lies under `%LOCALAPPDATA%` in the publisher's folder,
/// and the home directory is ignored.
#[test]
fn windows_scratch_directory_lies_under_the_publisher_folder() {
    assert_eq!(
        scratch_directory_from(
            CachePlatform::Windows,
            None,
            Some(OsStr::new("C:\\Users\\alice")),
            Some(OsStr::new("C:\\Users\\alice\\AppData\\Local")),
        ),
        Some(PathBuf::from(
            "C:\\Users\\alice\\AppData\\Local\\monochromatic-dev\\monochromatic-lint"
        )),
    );
}

/// On Windows an absolute `XDG_CACHE_HOME` wins over `LOCALAPPDATA`,
/// while a relative,
/// drive-relative,
/// empty or Unix-rooted value is passed over.
#[test]
fn windows_takes_only_an_absolute_xdg_cache_home() {
    let local = "C:\\Users\\alice\\AppData\\Local";
    let fallback =
        "C:\\Users\\alice\\AppData\\Local\\monochromatic-dev\\monochromatic-lint";
    for (xdg, expected) in [
        (
            "D:\\caches",
            "D:\\caches\\monochromatic-dev\\monochromatic-lint",
        ),
        (
            "\\\\server\\share\\caches",
            "\\\\server\\share\\caches\\monochromatic-dev\\monochromatic-lint",
        ),
        ("relative\\caches", fallback),
        ("C:relative\\caches", fallback),
        ("/c/caches", fallback),
        ("", fallback),
    ] {
        assert_eq!(
            scratch_directory_from(
                CachePlatform::Windows,
                Some(OsStr::new(xdg)),
                None,
                Some(OsStr::new(local)),
            ),
            Some(PathBuf::from(expected)),
            "XDG_CACHE_HOME was {xdg:?}",
        );
    }
    assert_eq!(
        scratch_directory_from(
            CachePlatform::Windows,
            Some(OsStr::new("D:\\caches")),
            None,
            None,
        ),
        Some(PathBuf::from(
            "D:\\caches\\monochromatic-dev\\monochromatic-lint"
        )),
    );
}

/// On Windows no absolute `XDG_CACHE_HOME` or `LOCALAPPDATA` means no scratch folder,
/// even when the home directory is set.
#[test]
fn windows_scratch_directory_is_absent_without_an_absolute_root() {
    let home = OsStr::new("C:\\Users\\alice");
    assert_eq!(
        scratch_directory_from(CachePlatform::Windows, None, Some(home), None),
        None,
    );
    assert_eq!(
        scratch_directory_from(
            CachePlatform::Windows,
            None,
            Some(home),
            Some(OsStr::new("relative\\local")),
        ),
        None,
    );
    assert_eq!(
        scratch_directory_from(
            CachePlatform::Windows,
            Some(OsStr::new("relative\\caches")),
            Some(home),
            None,
        ),
        None,
    );
}

/// On Linux and macOS an absolute `XDG_CACHE_HOME` and the home `.cache` folder are unchanged,
/// and a relative XDG value is passed over for the home folder.
#[cfg(unix)]
#[test]
fn unix_systems_keep_absolute_xdg_and_home_cache_folders() {
    let home = OsStr::new("/home/alice");
    for platform in [CachePlatform::XdgUnix, CachePlatform::Macos] {
        assert_eq!(
            scratch_directory_from(
                platform,
                Some(OsStr::new("/xdg/cache")),
                Some(home),
                Some(OsStr::new("C:\\Users\\alice\\AppData\\Local")),
            ),
            Some(PathBuf::from("/xdg/cache/monochromatic-lint")),
        );
        assert_eq!(
            scratch_directory_from(platform, None, Some(home), None),
            Some(PathBuf::from("/home/alice/.cache/monochromatic-lint")),
        );
        assert_eq!(
            scratch_directory_from(
                platform,
                Some(OsStr::new("relative/cache")),
                Some(home),
                None,
            ),
            Some(PathBuf::from("/home/alice/.cache/monochromatic-lint")),
        );
        assert_eq!(
            scratch_directory_from(platform, Some(OsStr::new("")), Some(home), None),
            Some(PathBuf::from("/home/alice/.cache/monochromatic-lint")),
        );
    }
    assert_eq!(
        scratch_directory_from(CachePlatform::XdgUnix, None, None, None),
        None,
    );
}
