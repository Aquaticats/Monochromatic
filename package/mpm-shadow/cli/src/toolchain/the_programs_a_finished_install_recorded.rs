//! What:
//! The record an archive install writes of the declared programs it actually placed,
//! and the question a finished copy answers with it.
//! Why:
//! A version directory a release archive was unpacked into says nothing about which of the plan's programs the
//! archive held:
//! a third-party archive may hold none of them,
//! and a repository-published one must hold its first.
//! So `list` could not tell a program the install placed and a later change removed from a program no install of
//! that tool ever adds,
//! and a lost program read `ok` with nothing repairing it
//! (issue 6682's second ask,
//! and the second-pass read of `0.2.7-alpha.23`,
//! M3).
//! The install records the programs it found in the copy before it writes the completion marker,
//! and a copy that no longer holds one of them is not finished:
//! the next install replaces it,
//! which is what the archive route already does for a copy that lost the program that finishes its install.
//! A copy an earlier release left carries no record,
//! and is read as it was before this file existed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-programs-a-finished-install-recorded.ts
//! export const PROGRAMS_RECORD = '.mpm-shadow-programs';
//! export function writeTheProgramsTheInstallPlaced(directory: string, programs: string[]): void;
//! export function theProgramsItRecorded(directory: string): string[] | undefined;
//! export function aRecordedProgramIsMissing(directory: string): string | undefined;
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports `Path` from `std::path`.
use std::path::Path;

/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports the bounded search for one executable below a directory.
use super::layout::find_bin_under;

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The file whose lines are the declared programs the copy in that directory was found to hold at install time;
/// one program per line,
/// written before the completion marker.
pub const PROGRAMS_RECORD: &str = ".mpm-shadow-programs";

/// What:
/// Writes the programs `programs` into `directory`'s record,
/// one per line,
/// so a later `list` can ask which of them the copy still holds.
/// Why:
/// The record is the install's own account of what the archive held,
/// and it is written before the marker for the same reason the marker is written last:
/// a copy that carries the record and the marker is one an install finished judging.
/// A name that is empty or holds a line end cannot be written on a line of its own and is left out,
/// so the record never asks for a program it cannot name;
/// a program left out that way reads as one no install adds,
/// which is the safe direction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function writeTheProgramsTheInstallPlaced(directory: string, programs: string[]): void  // throws
/// ```
pub fn write_the_programs_the_install_placed(
    directory: &Path,
    programs: &[String],
) -> Result<(), ToolchainError> {
    let mut recorded: String = String::new();
    for program in programs {
        if program.is_empty() || program.contains('\n') {
            continue;
        }
        recorded.push_str(program);
        recorded.push('\n');
    }
    let path = directory.join(PROGRAMS_RECORD);
    if let Err(error) = fs::write(&path, recorded) {
        return Err(ToolchainError::failure(format!(
            "cannot write {}: {error}",
            shown_in_a_sentence(&path)
        )));
    }
    return Ok(());
}

/// What:
/// The programs a finished copy's record names,
/// or `None` when the copy carries no record (one an earlier release left).
/// Why:
/// `None` and an empty list mean different things:
/// `None` is a copy nothing recorded,
/// so the question this module asks cannot be asked of it,
/// while an empty list is an install that found none of the declared programs in the archive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theProgramsItRecorded(directory: string): string[] | undefined
/// ```
pub fn the_programs_it_recorded(directory: &Path) -> Option<Vec<String>> {
    let text: String = fs::read_to_string(directory.join(PROGRAMS_RECORD)).ok()?;
    let mut programs: Vec<String> = Vec::new();
    for line in text.lines() {
        if line.is_empty() {
            continue;
        }
        programs.push(line.to_string());
    }
    return Some(programs);
}

/// What:
/// The first program the copy's own record names that the copy no longer holds,
/// or `None` when it holds every one of them or carries no record.
/// Why:
/// The answer is what turns a lost program into drift:
/// the record is the install's account,
/// so a name it holds is a program that install placed,
/// and a copy that lost one is not finished and is replaced by the next install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function aRecordedProgramIsMissing(directory: string): string | undefined
/// ```
pub fn a_recorded_program_is_missing(directory: &Path) -> Option<String> {
    let programs: Vec<String> = the_programs_it_recorded(directory)?;
    for program in programs {
        if find_bin_under(directory, &program).is_none() {
            return Some(program);
        }
    }
    return None;
}

/// What:
/// The programs a copy an install is about to publish holds now,
/// which are the ones the record of its staging directory names.
/// Why:
/// The publish asks the copy at the version's name for exactly what the fresh copy holds,
/// so a copy that lost a program is replaced and a program the archive never held is not asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theProgramsTheFreshCopyHolds(staging: string, firstBin: string): string[]
/// ```
pub fn the_programs_the_fresh_copy_holds(
    staging: &Path,
    first_bin: &str,
) -> Vec<String> {
    if let Some(programs) = the_programs_it_recorded(staging) {
        return programs;
    }
    // A copy with no record is one an earlier release made, and the one program that route asked about is the
    // question its publish still asks.
    if first_bin.is_empty() {
        return Vec::new();
    }
    return vec![first_bin.to_string()];
}
