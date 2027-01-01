//! What:
//! Reads a named file from the working folder the way Starship's `read_file_from_pwd` does:
//! first checking the folder scan for the file name,
//! then reading the file with the read precautions.
//! Why:
//! Starship refuses a name that its scan did not see as a non-folder entry,
//! and a manifest that cannot be read must give no version instead of an error.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function readACurrentFolderFile(folder: string, fileName: string): string | undefined;
//! ```

/// Import the borrowed path type.
/// What:
/// `Path` is a file path that belongs to someone else.
/// Its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The working folder is lent in and each manifest is joined to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the folder scan.
/// What:
/// `WhatTheWorkingFolderHolds` and `read_what_the_working_folder_holds` list what one folder directly holds.
/// Why:
/// Starship checks the file name in this scan before reading.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readWhatTheWorkingFolderHolds } from './what_the_working_folder_holds.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::what_the_working_folder_holds::{
    WhatTheWorkingFolderHolds,
    read_what_the_working_folder_holds,
};

/// Import the bounded file reader.
/// What:
/// `read_a_file_with_starships_bounds` reads one file with the open and size precautions.
/// Why:
/// The manifest is read with the same precautions as every other file this piece opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readAFileWithStarshipsBounds } from './reading_a_file_with_starships_bounds.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::reading_a_file_with_starships_bounds::read_a_file_with_starships_bounds;

/// What:
/// Reads one named file directly in the working folder,
/// after confirming the folder scan lists it as a file.
/// `Option<String>` is either the file's owned text or nothing;
/// its siblings are `Result<String, Error>` for a failure with a reason,
/// and a plain `String` that cannot say "no text".
/// Why:
/// Every package manifest except the hatchling path is read through Starship's `read_file_from_pwd`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readACurrentFolderFile(folder: string, fileName: string): string | undefined
/// ```
pub fn read_a_current_folder_file(
    folder: &Path,
    file_name: &str,
) -> Option<String> {
    // What:
    // `read_what_the_working_folder_holds` returns `Option<WhatTheWorkingFolderHolds>`;
    // `?` returns `None` when the folder cannot be listed.
    // Why:
    // Starship's `try_begin_scan()?` gives no match for an unreadable folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const contents = readWhatTheWorkingFolderHolds(folder);
    // if (contents === undefined) return undefined;
    // ```
    let contents: WhatTheWorkingFolderHolds = read_what_the_working_folder_holds(folder)?;
    if !contents.has_file_named(file_name) {
        return None;
    }
    // What:
    // `.join(file_name)` puts the direct child path together,
    // and `.ok()` turns the read's `Result` into an `Option`, dropping its error.
    // Why:
    // A file the scan saw but cannot be read gives no text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return readFileSync(join(folder, fileName), 'utf8'); } catch { return undefined; }
    // ```
    return read_a_file_with_starships_bounds(&folder.join(file_name)).ok();
}
