//! What:
//! Writes one segment result into the prompt's results folder
//! and keeps the same text as the folder's last value in its state file,
//! removing the kept value when the fresh result is empty.
//! Why:
//! The shell reads results from the results folder as they arrive,
//! and the next prompt in the same folder shows the last shown value of a slow segment
//! until its fresh result arrives.
//! An empty fresh result means the check ran and had nothing to show,
//! so it replaces the kept value instead of leaving an old mark behind.
//!

/// Import the borrowed path type.
/// What:
/// `Path` is a borrowed file path whose bytes may be any the operating system allows.
/// Its sibling `PathBuf` owns its text and can grow.
/// Why:
/// The results folder, working folder and optional state folder are all lent to this write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the data one folder keeps between prompts.
/// What:
/// `KeptForFolder` holds the row counts by width and the last shown text of each slow segment.
/// Why:
/// Each result updates the folder's `last_values` map while keeping its row counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeptForFolder } from '../keeping_what_a_folder_needed/kept_for_a_folder.ts';
/// ```
use crate::keeping_what_a_folder_needed::kept_for_a_folder::KeptForFolder;

/// Import the state reading and writing functions.
/// What:
/// `read_kept_state` reads a folder's state or gives the empty state when none is usable,
/// and `write_kept_state` replaces the state file whole by rename.
/// Why:
/// The worker updates one segment's last value without leaving a torn state file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readKeptState, writeKeptState } from '../keeping_what_a_folder_needed/reading_and_writing_a_folders_state.ts';
/// ```
use crate::keeping_what_a_folder_needed::reading_and_writing_a_folders_state::{
    read_kept_state,
    write_kept_state,
};

/// Import the function that writes one result whole.
/// What:
/// `write_result` writes one segment's text into the results folder by rename
/// with owner-only permissions.
/// Why:
/// A shell reading the folder sees no result or the whole new result, never half of one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeResult } from '../keeping_results_for_a_prompt/reading_writing_and_removing_results.ts';
/// ```
use crate::keeping_results_for_a_prompt::reading_writing_and_removing_results::write_result;

/// What:
/// Writes one segment's result text and records it as the folder's last value,
/// or removes that kept value when the text is empty.
/// `Option<&Path>` is the borrowed state folder or nothing when no state folder can be named;
/// its sibling `Option<PathBuf>` would own the path and `Path` alone could not say the state is unavailable.
/// Why:
/// A result must reach the results folder even when the state file cannot be written,
/// and the next prompt needs the text shown in the state file,
/// with nothing kept for a segment whose fresh result had nothing to show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAResult(resultsFolder: string, workingFolder: string, stateFolder: string | undefined, segmentName: string, text: string): void;
/// ```
pub fn write_a_result(
    results_folder: &Path,
    working_folder: &Path,
    state_folder: Option<&Path>,
    segment_name: &str,
    text: &str,
) {
    // What:
    // `write_result` returns a `Result`; `if let Err(_error)` discards a failure that must not stop the worker.
    // Why:
    // The worker keeps writing the other segments' results when one write fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { writeResult(resultsFolder, segmentName, text); } catch {}
    // ```
    if let Err(_error) = write_result(results_folder, segment_name, text) {
        // A failed result write leaves no file for this segment; the other segments still run.
    }
    // What:
    // `if let Some(state_folder_path) = state_folder` runs only when a state folder can be named.
    // Why:
    // Without `XDG_STATE_HOME` or `HOME` there is no state file to keep, but the result still belongs in the folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stateFolder !== undefined) { ... }
    // ```
    if let Some(state_folder_path) = state_folder {
        // What:
        // `read_kept_state(working_folder, state_folder_path)` reads the folder's state
        // or gives an empty one when the file is missing or damaged.
        // Why:
        // The worker keeps the existing row counts and the other slow segments' last values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kept = readKeptState(workingFolder, stateFolder);
        // ```
        let mut kept: KeptForFolder = read_kept_state(working_folder, state_folder_path);
        // What:
        // `if text.is_empty()` checks whether the segment's fresh result shows nothing.
        // Why:
        // A completed check with nothing to show must clear the folder's kept value,
        // so the mark does not stay on later prompts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (text.length === 0) kept.lastValues.delete(segmentName);
        // else kept.lastValues.set(segmentName, text);
        // ```
        if text.is_empty() {
            // What:
            // `kept.last_values.remove(segment_name)` removes the segment's entry and gives back any old text.
            // `Option<String>` is that removed owned text or `None` when the map had no entry;
            // its sibling `String` could not say the entry was absent.
            // Why:
            // The old value must not survive into the next prompt after the fresh result replaced it with nothing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // kept.lastValues.delete(segmentName);
            // ```
            let _removed_value: Option<String> = kept.last_values.remove(segment_name);
        } else {
            // What:
            // `.insert(segment_name.to_string(), text.to_string())` stores owned copies under the segment name.
            // `.to_string()` copies borrowed text into an owned `String`.
            // Why:
            // The map outlives both borrowed arguments while the state file is written.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // kept.lastValues.set(segmentName, text);
            // ```
            kept.last_values
                .insert(segment_name.to_string(), text.to_string());
        }
        // What:
        // `write_kept_state` replaces the state file whole; `&kept` lends the state to it.
        // `if let Err(_error)` discards a failure so the worker still ends normally.
        // Why:
        // The next prompt can use the state later, and a failed state write must not lose the result just written.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { writeKeptState(workingFolder, stateFolder, kept); } catch {}
        // ```
        if let Err(_error) = write_kept_state(working_folder, state_folder_path, &kept) {
            // A failed state write leaves the previous state file in place.
        }
    }
}
