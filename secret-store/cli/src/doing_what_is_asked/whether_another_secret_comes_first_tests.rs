//! What:
//! Which orders of folders in PATH are good.
//! Why:
//! A warning about a good order would soon be ignored.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('the order of the folders in PATH', () => {});
//! ```

/// What:
/// Text of the system.
/// Why:
/// PATH comes in this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::{
    OsStr,
    OsString,
};

/// What:
/// Files.
/// Why:
/// The right command and a false one are made for each test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// What:
/// The type for a borrowed path.
/// Why:
/// Folders are told apart by their names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// What:
/// A function that makes a folder for one test,
/// which is deleted when the test ends.
/// Why:
/// The commands of this computer stay as they are.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The functions under test.
/// Why:
/// One finds the folder,
/// one decides whether it can be changed,
/// and one puts it into words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { programsCanChange, whatComesFirst, wrongOrder } from './whether_another_secret_comes_first.ts';
/// ```
use super::{
    programs_can_change,
    what_comes_first,
    wrong_order,
};

/// In these tests a folder can be changed when its name says so.
fn by_its_name(folder: &Path) -> bool {
    return folder.ends_with("mine");
}

/// Only a folder before the right command counts,
/// and only one that others can change.
#[test]
fn only_what_comes_before_the_command_counts() {
    let place = fixture("order-of-folders");
    for name in ["mine", "right", "others"] {
        fs::create_dir(place.join(name)).expect("makes a folder");
    }
    let command = place.join("right").join("secret");
    fs::write(&command, "").expect("writes");
    fs::write(place.join("mine").join("secret"), "").expect("writes");
    for (order, expected) in [
        (vec!["right", "mine"], None),
        (vec!["others", "right", "mine"], None),
        (vec!["mine", "right"], Some("mine")),
        (vec!["others", "mine", "right"], Some("mine")),
        (vec!["others"], None),
    ] {
        let path: OsString =
            std::env::join_paths(order.iter().map(|name| return place.join(name))).expect("joins");
        assert_eq!(
            what_comes_first(&path, &command, by_its_name),
            expected.map(|name| return place.join(name)),
            "{order:?}"
        );
    }
}

/// The folder of the test can be changed,
/// also one in it that is not there yet.
/// A name that does not start at the top always can.
#[test]
fn a_missing_folder_can_be_made() {
    let place = fixture("folders-that-can-be-changed");
    for folder in [
        place.to_path_buf(),
        place.join("missing").join("deeper"),
        Path::new("bin").to_path_buf(),
        Path::new("").to_path_buf(),
    ] {
        assert!(programs_can_change(&folder), "{}", folder.display());
    }
}

/// Each shell gets a line that it understands.
#[test]
fn the_line_fits_the_shell() {
    let place = fixture("a-line-for-each-shell");
    for (shell, expected) in [
        (
            "/usr/bin/fish",
            "fish_add_path --path --prepend --move /usr/local/bin",
        ),
        ("/bin/bash", "~/.bashrc: PATH=\"/usr/local/bin:$PATH\""),
        ("/usr/bin/zsh", "~/.zshrc: PATH=\"/usr/local/bin:$PATH\""),
        (
            "/opt/microsoft/powershell/7/pwsh",
            "$PROFILE: $env:PATH = \"/usr/local/bin:$env:PATH\"",
        ),
        ("", "PATH=\"/usr/local/bin:$PATH\""),
    ] {
        let words: String =
            wrong_order(place.as_os_str(), OsStr::new(shell)).expect("the order is wrong");
        assert!(words.ends_with(expected), "{words}");
        assert!(words.contains(&place.display().to_string()), "{words}");
    }
}
