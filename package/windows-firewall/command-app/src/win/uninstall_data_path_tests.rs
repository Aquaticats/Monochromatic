//! What:
//!     Windows control that removal's data folder path comes from Windows and not the ProgramData variable.
//! Why:
//!     A person can set ProgramData in their own user environment,
//!     and removal runs with an administrator's rights.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A test that changes the process variable and checks the path stays the real one.
//! ```

/// What:
///     `PathBuf` owns the expected real data folder path.
/// Why:
///     The check compares the derived path with the folder Windows names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
///     `super::data_folder_path` derives the data folder removal reads and deletes.
/// Why:
///     This is the exact function a raised removal calls for that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dataFolderPath } from './uninstall';
/// ```
use super::data_folder_path;

/// What:
///     `data_folder_path_ignores_program_data_variable` proves a user-set variable cannot move removal's folder.
/// Why:
///     On the unfixed code a user-set ProgramData points raised removal at a folder they own.
#[test]
fn data_folder_path_ignores_program_data_variable() {
    let original: Option<std::ffi::OsString> = std::env::var_os("ProgramData");
    let bogus: PathBuf = PathBuf::from(r"C:\wfwc-review-tests\planted-program-data");
    // SAFETY: this settings test runs alone and restores ProgramData before it returns.
    unsafe {
        std::env::set_var("ProgramData", bogus.as_os_str());
    }
    let derived: PathBuf = data_folder_path();
    // SAFETY: this settings test restores the original ProgramData value before returning.
    unsafe {
        match original {
            Some(value) => std::env::set_var("ProgramData", value),
            None => std::env::remove_var("ProgramData"),
        }
    }
    assert_eq!(
        derived,
        PathBuf::from(r"C:\ProgramData\wfwc"),
        "removal must ask Windows for ProgramData, never take the process variable"
    );
}
