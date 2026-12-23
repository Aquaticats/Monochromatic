//! What:
//!     Taking the wfwc install folder out of the machine PATH.
//! Why:
//!     The word wfwc must stop working after removal while every other PATH entry stays.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function removeInstallFolderFromPath(): Result<boolean, string>
//! ```

/// What:
///     `crate::win::setup_registry::{ read_machine_path, write_machine_path }` read and write machine PATH.
/// Why:
///     Removal keeps the same registry value type and broadcast as setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMachinePath, writeMachinePath } from './setup_registry.ts';
/// ```
use crate::win::setup_registry::{
    read_machine_path,
    write_machine_path,
};

/// What:
///     `remove_folder_from_path_value` removes every matching folder from one PATH text and keeps the rest.
/// Why:
///     Only the wfwc folder goes while every other folder and its order stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeFolderFromPathValue(value: string, folder: string): string
/// ```
pub fn remove_folder_from_path_value(
    value: &str,
    folder: &str,
) -> String {
    let wanted: &str = folder.trim().trim_end_matches('\\');
    let mut kept: Vec<&str> = Vec::new();
    for part in value.split(';') {
        let trimmed: &str = part.trim();
        let clean: &str = trimmed.trim_matches('"').trim_end_matches('\\');
        if clean.eq_ignore_ascii_case(wanted) {
            continue;
        }
        kept.push(part);
    }
    return kept.join(";");
}

/// What:
///     `remove_install_folder_from_path` takes the install folder out of machine PATH and broadcast it.
/// Why:
///     Removal leaves no dead folder in the word wfwc's old search path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeInstallFolderFromPath(): Result<boolean, string>
/// ```
pub fn remove_install_folder_from_path() -> Result<bool, String> {
    let (value, kind) = read_machine_path()?;
    let updated: String = remove_folder_from_path_value(value.as_str(), crate::win::INSTALL_FOLDER);
    if updated == value {
        return Ok(false);
    }
    write_machine_path(updated.as_str(), kind)?;
    return Ok(true);
}
