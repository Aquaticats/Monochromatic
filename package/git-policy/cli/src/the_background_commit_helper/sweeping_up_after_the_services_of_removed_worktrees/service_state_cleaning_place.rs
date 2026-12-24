//! What:
//!  Where the walk over the journal folders stands,
//!  kept in a file beside them:
//!  reading it,
//!  writing it,
//!  and listing the folders that come after it.
//! Why:
//!  Each pass goes on where the one before ended,
//!  whichever service ran it,
//!  and no lock is taken for that.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const place = readPlace(file);
//! const next = foldersAfter(journals, place.after).slice(0, limit);
//! ```

/// What:
///  Import the length of an instance's name.
/// Why:
///   Only folders named that way are journals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { INSTANCE_LENGTH } from '../naming/the_name_a_worktrees_service_instance_answers_to';
/// ```
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::naming_the_commit_service_of_each_worktree_from_its_git_folder::the_name_a_worktrees_service_instance_answers_to::INSTANCE_LENGTH;
/// What:
///  Import the reading of a small file that is certainly a plain file.
/// Why:
///   A named pipe put where a note belongs cannot hold the pass for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readPlainText } from '../opening_only_a_plain_file/plain_file';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_text;
/// What:
///  Import the writer of the warnings in the service's log.
/// Why:
///   A place that cannot be written is said there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { warn } from '../log_lines/service_timing_log_entry';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;
/// What:
///  Import Rust's borrowed and owned path types.
/// Why:
///   Folders are lent in and paths are built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The file beside the journals that holds where the last pass ended.
pub(crate) const PLACE_FILE: &str = "service-cleaning";

/// What:
///  Where the walk over the folders stands:
///  the last folder judged,
///  and the seconds since 1970 of the last pass and of the last finished walk.
/// Why:
///   Each pass goes on where the one before ended,
///  whichever service ran it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Place = { after: string; passed: number; rounded: number };
/// ```
#[derive(Default)]
pub(crate) struct Place {
    /// The name of the last folder judged,
    /// empty between walks.
    pub(crate) after: String,
    /// When the last pass began.
    pub(crate) passed: u64,
    /// When the last walk over every folder ended.
    pub(crate) rounded: u64,
}

/// What:
///  Reads the place file,
///  and answers an empty place when there is none or it cannot be read.
/// Why:
///   A lost place costs one walk from the start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPlace(file: string): Place // lines of "key value"
/// ```
pub(crate) fn read_place(file: &Path) -> Place {
    // `let mut` with `::default()`: an empty value that the lines below fill.
    let mut place: Place = Place::default();
    // `let ... else` takes the text when the read worked, and leaves at once when it did not.
    let Ok(text) = read_plain_text(file) else {
        return place;
    };
    for line in text.lines() {
        // `split_once(' ')` cuts at the first space into two borrowed pieces.
        let Some((key, value)) = line.split_once(' ') else {
            continue;
        };
        if key == "after" {
            // `to_owned()` copies the borrowed piece into a string the place keeps.
            place.after = value.to_owned();
        } else if key == "passed" {
            // `parse().unwrap_or(0)`: the number, or 0 for text that is none.
            place.passed = value.parse().unwrap_or(0);
        } else if key == "rounded" {
            place.rounded = value.parse().unwrap_or(0);
        }
    }
    return place;
}

/// What:
///  Writes the place beside its name and renames it over the file,
///  and answers whether that worked.
/// Why:
///   A reader never sees half a place,
///  and a pass that cannot keep its place does not run,
///  because every pass would then judge the same folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writePlace(file: string, place: Place): boolean // writeFileSync + renameSync
/// ```
pub(crate) fn write_place(
    file: &Path,
    place: &Place,
) -> bool {
    // `std::process::id()` is this process's number, so two services never write one staging file.
    let staging: PathBuf = file.with_extension(format!("new-{}", std::process::id()));
    let text: String = format!(
        "after {}\npassed {}\nrounded {}\n",
        place.after, place.passed, place.rounded
    );
    // The rename happens only when the write worked; `match` keeps whichever error came first.
    let written: std::io::Result<()> = match std::fs::write(staging.as_path(), text) {
        Ok(()) => std::fs::rename(staging.as_path(), file),
        Err(error) => Err(error),
    };
    if let Err(error) = written {
        warn(format!("the state folders are not cleaned, because the place of the cleaning cannot be written to {} ({error})", file.display()).as_str());
        return false;
    }
    return true;
}

/// What:
///  The names of the journal folders after one name,
///  in the order of their names.
/// Why:
///   An order that does not change between passes is what lets a pass go on where the last ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const foldersAfter = (journals: string, after: string): string[] => readdirSync(journals).filter((n) => isInstance(n) && n > after).sort();
/// ```
pub(crate) fn folders_after(
    journals: &Path,
    after: &str,
) -> Vec<String> {
    let Ok(listing) = std::fs::read_dir(journals) else {
        return Vec::new();
    };
    let mut names: Vec<String> = Vec::new();
    // `flatten()` skips the entries that could not be read.
    for entry in listing.flatten() {
        // `into_string()` answers the name only when it is text, which an instance's name always is.
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if name.len() == INSTANCE_LENGTH && name.as_str() > after {
            names.push(name);
        }
    }
    names.sort();
    return names;
}
