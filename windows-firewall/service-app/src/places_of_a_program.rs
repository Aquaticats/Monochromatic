//! What:
//!     Where a program somebody decided on can be now:
//!     at its own path,
//!     or in the folder of another version beside it.
//! Why:
//!     To find a program again it is enough to look at these few places.
//!     Searching everything below its folder took seconds for one in `C:\Windows`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function placesOfAProgram(stored: WindowsPath, signer: string | undefined,
//!   foldersIn: (folder: WindowsPath) => string[]): WindowsPath[]
//! ```

/// What:
///     `crate::paths::is_version_folder` says whether a folder is named after a version.
/// Why:
///     Only beside such a folder another version can appear.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isVersionFolder } from './paths.ts';
/// ```
use crate::paths::is_version_folder;
/// What:
///     `wfwc_rule_core::{ WindowsPath, folder_follows_update }` are a path
///     and the question whether two folder names differ only in their version.
/// Why:
///     The same question decides later whether the decision goes along with the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath, folderFollowsUpdate } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    WindowsPath,
    folder_follows_update,
};

/// What:
///     `places_of_a_program` lists the paths where the program of a decision can be,
///     its own first.
///     Whether a file is there is not looked at.
///     `folders_in` lists the names of the folders in a folder,
///     and `FnMut` allows it to remember something between two calls.
/// Why:
///     A decision goes along to a new version only when the maker is known,
///     so without a `signer` there is only the one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placesOfAProgram(stored: WindowsPath, signer: string | undefined,
///   foldersIn: (folder: WindowsPath) => string[]): WindowsPath[]
/// ```
pub fn places_of_a_program(
    stored: &WindowsPath,
    signer: Option<&str>,
    mut folders_in: impl FnMut(&WindowsPath) -> Result<Vec<String>, String>,
) -> Result<Vec<WindowsPath>, String> {
    let mut places: Vec<WindowsPath> = vec![stored.clone()];
    // A path on another PC starts with two backslashes, which the parts do not keep.
    if signer.is_none() || stored.as_str().starts_with('\\') {
        return Ok(places);
    }
    let parts: Vec<&str> = stored
        .as_str()
        .split(['\\', '/'])
        .filter(|part| return !part.is_empty())
        .collect();
    // `split_first` gives the drive and the rest, or `None` for an empty path.
    let Some((drive, rest)) = parts.split_first() else {
        return Ok(places);
    };
    // The folders reached so far; a version in the path turns one into several.
    let mut reached: Vec<String> = vec![(*drive).to_string()];
    let mut part_before: &str = drive;
    for (index, part) in rest.iter().enumerate() {
        let is_the_file: bool = index + 1 == rest.len();
        let under_windows_apps: bool = part_before.eq_ignore_ascii_case("windowsapps");
        part_before = part;
        if is_the_file || !is_version_folder(part, under_windows_apps) {
            for folder in &mut reached {
                folder.push('\\');
                folder.push_str(part);
            }
            continue;
        }
        let mut next: Vec<String> = Vec::new();
        for folder in &reached {
            // `?` hands a failed listing to the caller.
            for name in folders_in(&WindowsPath::new(folder))? {
                if folder_follows_update(part, name.as_str(), under_windows_apps) {
                    next.push(format!("{folder}\\{name}"));
                }
            }
        }
        reached = next;
    }
    for text in reached {
        let place: WindowsPath = WindowsPath::new(text.as_str());
        if place != *stored {
            places.push(place);
        }
    }
    return Ok(places);
}

/// What:
///     `mod tests` declares the tests of this file.
/// Why:
///     The folders of a PC are a plain list there,
///     so the tests run without Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `places_of_a_program.test.ts` beside this file.
/// ```
#[cfg(test)]
#[path = "places_of_a_program_tests.rs"]
mod tests;
