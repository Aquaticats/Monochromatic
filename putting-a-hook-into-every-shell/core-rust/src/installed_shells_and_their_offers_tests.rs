//! What:
//! Finding a program on `PATH` on each system.
//! Why:
//! Windows looks for `pwsh.exe` and follows `PATHEXT`,
//! while Unix asks whether the file may be started.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('installed shells and their offers', () => {});
//! ```

/// What:
/// Text of the system that can hold bytes that are no text.
/// Why:
/// `PATH` and `PATHEXT` arrive in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;

/// What:
/// Files.
/// Why:
/// The tests write fake programs into a folder of their own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// Who may start a file on Unix.
/// Why:
/// The Unix rule asks whether the program may be started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// What:
/// The type for an owned path.
/// Its sibling `Path` only borrows one.
/// Why:
/// The fake programs live in folders of a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// What:
/// A folder for one test,
/// which is deleted when the test ends.
/// Why:
/// Nothing of this computer is touched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use crate::a_folder_for_one_test::fixture;

/// What:
/// The system choice and the search under test.
/// Why:
/// A test on Linux checks the Windows rule as a plain value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OperatingSystem, programIsThereOn } from './installed_shells_and_their_offers.ts';
/// ```
use super::{
    OperatingSystem,
    program_is_there_on,
};

/// What:
/// A folder of fake programs.
/// Why:
/// Each test puts the files it asks about into one folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const binFolder = (home: string): string => join(home, 'bin');
/// ```
fn bin_folder(home: &std::path::Path) -> PathBuf {
    let bin: PathBuf = home.join("bin");
    fs::create_dir_all(&bin).expect("makes the bin folder");
    return bin;
}

/// What:
/// Windows finds `pwsh.exe` by its ending,
/// also when the file has no Unix mark that lets it be started.
/// Why:
/// The ending decides in Windows,
/// and `PATHEXT` names the endings to try.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(programIsThereOn('windows', 'pwsh', bin, undefined)).toBe(true);
/// ```
#[test]
fn windows_finds_a_program_by_its_ending() {
    let home = fixture("windows-program-ending");
    let bin: PathBuf = bin_folder(&home);
    fs::write(bin.join("pwsh.exe"), "not a real program").expect("writes");
    assert!(program_is_there_on(
        OperatingSystem::Windows,
        "pwsh",
        Some(bin.clone().into_os_string()),
        None,
    ));
    fs::write(bin.join("tool.cmd"), "not a real program").expect("writes");
    assert!(!program_is_there_on(
        OperatingSystem::Windows,
        "tool",
        Some(bin.clone().into_os_string()),
        None,
    ));
    assert!(program_is_there_on(
        OperatingSystem::Windows,
        "tool",
        Some(bin.clone().into_os_string()),
        Some(OsString::from(".CMD;.EXE")),
    ));
    assert!(program_is_there_on(
        OperatingSystem::Windows,
        "pwsh",
        Some(bin.into_os_string()),
        Some(OsString::from(".EXE")),
    ));
}

/// What:
/// Windows reads a list of folders separated the way Windows writes it,
/// and looks for the program in each folder.
/// Why:
/// Unix separates folders with `:` and Windows with `;`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(programIsThereOn('windows', 'pwsh', `${empty};${bin}`, undefined)).toBe(true);
/// ```
#[test]
fn windows_reads_the_folder_list_of_windows() {
    let home = fixture("windows-path-list");
    let empty: PathBuf = home.join("empty");
    fs::create_dir_all(&empty).expect("makes the empty folder");
    let bin: PathBuf = bin_folder(&home);
    fs::write(bin.join("pwsh.exe"), "not a real program").expect("writes");
    let folders: OsString = OsString::from(format!("{};{}", empty.display(), bin.display()));
    assert!(program_is_there_on(
        OperatingSystem::Windows,
        "pwsh",
        Some(folders),
        None,
    ));
}

/// What:
/// Unix finds only a program that may be started,
/// and does not look for an ending such as `.exe`.
/// Why:
/// A text with the same name is no program on Unix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(programIsThereOn('unix', 'fish', bin, undefined)).toBe(false);
/// ```
#[cfg(unix)]
#[test]
fn unix_finds_only_a_program_that_may_be_started() {
    let home = fixture("unix-program-mode");
    let bin: PathBuf = bin_folder(&home);
    let fish: PathBuf = bin.join("fish");
    fs::write(&fish, "#!/bin/sh\nexit 1\n").expect("writes");
    let folders: Option<OsString> = Some(bin.clone().into_os_string());
    assert!(!program_is_there_on(
        OperatingSystem::Unix,
        "fish",
        folders.clone(),
        None,
    ));
    fs::set_permissions(&fish, fs::Permissions::from_mode(0o755)).expect("makes it runnable");
    assert!(program_is_there_on(
        OperatingSystem::Unix,
        "fish",
        folders.clone(),
        None,
    ));
    fs::write(bin.join("pwsh.exe"), "not a real program").expect("writes");
    assert!(!program_is_there_on(
        OperatingSystem::Unix,
        "pwsh",
        folders,
        None,
    ));
}
