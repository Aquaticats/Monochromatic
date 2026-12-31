//! What:
//! Checks which paths each operating system calls absolute,
//! and how a folder path is joined under a base on each system.
//! Why:
//! The folder rules rely on these helpers to give the same answers on Linux and Windows,
//! and tests here run on Linux where `Path::is_absolute` knows only Unix rules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/knowing_the_operating_system.test.ts
//! ```

use monochromatic_empty_home as _;

/// Import the operating system's borrowed text.
/// What:
/// `OsStr` is a borrowed text slice in the operating system's own encoding,
/// which need not be valid UTF-8.
/// Its sibling `OsString` owns its bytes;
/// its sibling `str` is always valid UTF-8 and would refuse some path names.
/// Why:
/// The path helpers borrow their base path in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: paths are plain strings in TS.
/// ```
use std::ffi::OsStr;

/// Import the owned path type.
/// What:
/// `PathBuf` is a file path that owns its text.
/// Its sibling `Path` borrows a path.
/// Why:
/// Tests compare the joined folder paths the helper returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the operating system choice.
/// What:
/// `OperatingSystem` names the Unix and Windows path rules.
/// Why:
/// Each assertion states which system's rule it checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OperatingSystem } from '@monochromatic-dev/async-prompt/knowing_the_operating_system/operating_system.ts';
/// ```
use async_prompt::knowing_the_operating_system::operating_system::OperatingSystem;

/// Import the path check and folder joiner under test.
/// What:
/// `path_is_absolute_on` answers for one system whether text is absolute;
/// `folder_under` joins folder names under a base the way that system writes it.
/// Why:
/// Every branch of both helpers is checked with made-up path inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   folderUnder,
///   pathIsAbsoluteOn,
/// } from '@monochromatic-dev/async-prompt/knowing_the_operating_system/paths_on_the_operating_system.ts';
/// ```
use async_prompt::knowing_the_operating_system::paths_on_the_operating_system::{
    folder_under,
    path_is_absolute_on,
};

/// What:
/// Checks Unix absolute paths and paths that are not absolute.
/// Why:
/// Unix accepts only a path starting at `/`,
/// and keeps that rule for the folder readers.
#[test]
fn unix_paths_are_absolute_only_when_they_start_at_the_root() {
    assert!(path_is_absolute_on(
        OperatingSystem::Unix,
        OsStr::new("/home/person/.config")
    ));
    assert!(!path_is_absolute_on(
        OperatingSystem::Unix,
        OsStr::new("relative/config")
    ));
    assert!(!path_is_absolute_on(
        OperatingSystem::Unix,
        OsStr::new("C:\\config")
    ));
    assert!(!path_is_absolute_on(OperatingSystem::Unix, OsStr::new("")));
}

/// What:
/// Checks Windows drive-rooted paths with either separator are absolute.
/// Why:
/// `C:\config` and `C:/config` both start at a drive root,
/// while a drive-relative or root-relative path does not.
#[test]
fn windows_drive_rooted_paths_are_absolute() {
    assert!(path_is_absolute_on(
        OperatingSystem::Windows,
        OsStr::new("C:\\config")
    ));
    assert!(path_is_absolute_on(
        OperatingSystem::Windows,
        OsStr::new("C:/config")
    ));
    assert!(!path_is_absolute_on(
        OperatingSystem::Windows,
        OsStr::new("C:config")
    ));
    assert!(!path_is_absolute_on(
        OperatingSystem::Windows,
        OsStr::new("\\config")
    ));
    assert!(!path_is_absolute_on(
        OperatingSystem::Windows,
        OsStr::new("relative\\config")
    ));
    assert!(!path_is_absolute_on(
        OperatingSystem::Windows,
        OsStr::new("/home/person")
    ));
    assert!(!path_is_absolute_on(
        OperatingSystem::Windows,
        OsStr::new("")
    ));
}

/// What:
/// Checks Windows UNC paths and verbatim paths are absolute.
/// Why:
/// A shared folder on another machine and a `\\?\` path both start at a named root,
/// while a UNC prefix without a share does not.
#[test]
fn windows_unc_and_verbatim_paths_are_absolute() {
    assert!(path_is_absolute_on(
        OperatingSystem::Windows,
        OsStr::new("\\\\server\\share")
    ));
    assert!(path_is_absolute_on(
        OperatingSystem::Windows,
        OsStr::new("\\\\server\\share\\folder")
    ));
    assert!(path_is_absolute_on(
        OperatingSystem::Windows,
        OsStr::new("//server/share")
    ));
    assert!(path_is_absolute_on(
        OperatingSystem::Windows,
        OsStr::new("\\\\?\\C:\\config")
    ));
    assert!(path_is_absolute_on(
        OperatingSystem::Windows,
        OsStr::new("\\\\?\\UNC\\server\\share")
    ));
    assert!(!path_is_absolute_on(
        OperatingSystem::Windows,
        OsStr::new("\\\\server")
    ));
    assert!(!path_is_absolute_on(
        OperatingSystem::Windows,
        OsStr::new("\\\\server\\")
    ));
    assert!(!path_is_absolute_on(
        OperatingSystem::Windows,
        OsStr::new("\\\\?\\C:config")
    ));
    assert!(!path_is_absolute_on(
        OperatingSystem::Windows,
        OsStr::new("\\\\?\\UNC\\server")
    ));
}

/// What:
/// Checks that joining under a Unix base adds one slash per folder name.
/// Why:
/// The Unix folder rules must keep the same spelling they had before.
#[test]
fn unix_folder_under_joins_with_slashes() {
    assert_eq!(
        folder_under(
            OperatingSystem::Unix,
            OsStr::new("/home/person/"),
            &[".config", "monochromatic-dev", "async-prompt"]
        ),
        PathBuf::from("/home/person/.config/monochromatic-dev/async-prompt")
    );
}

/// What:
/// Checks that joining under a Windows base adds backslashes and trims trailing separators.
/// Why:
/// A Windows folder path must read as one backslash-separated path on every machine.
#[test]
fn windows_folder_under_joins_with_backslashes() {
    assert_eq!(
        folder_under(
            OperatingSystem::Windows,
            OsStr::new("C:\\Users\\example\\AppData\\Roaming"),
            &["monochromatic-dev", "async-prompt"]
        ),
        PathBuf::from("C:\\Users\\example\\AppData\\Roaming\\monochromatic-dev\\async-prompt")
    );
    assert_eq!(
        folder_under(
            OperatingSystem::Windows,
            OsStr::new("C:\\Users\\example\\AppData\\Roaming\\"),
            &["monochromatic-dev", "async-prompt"]
        ),
        PathBuf::from("C:\\Users\\example\\AppData\\Roaming\\monochromatic-dev\\async-prompt")
    );
}
