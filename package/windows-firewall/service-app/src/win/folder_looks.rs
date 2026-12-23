//! What:
//!     Looking at a watched folder on the disk:
//!     at all of it,
//!     at some places in it,
//!     or only for the single programs somebody decided on.
//! Why:
//!     It runs on a thread of its own,
//!     and its findings go back to the service,
//!     which decides in `folder_checks.rs` what they change.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function lookAtFolder(core: ServiceCore, check: FolderCheck): FolderFindings
//! ```

/// What:
///     `std::io::ErrorKind` names what went wrong with a file.
/// Why:
///     A file that is gone loses its rule,
///     and one that cannot be read keeps it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The `code` of an error from `node:fs`, such as 'ENOENT'.
/// ```
use std::io::ErrorKind;
/// What:
///     `std::sync::atomic::AtomicBool` is a yes or no that several threads can share.
/// Why:
///     A search can be cancelled through one,
///     and nobody cancels these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `AbortSignal`.
/// ```
use std::sync::atomic::AtomicBool;
/// What:
///     `std::time::Instant` is a moment on a clock that never jumps.
/// Why:
///     How long a look took decides how long the full checks rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `performance.now()`.
/// ```
use std::time::Instant;

/// What:
///     `crate::core::ServiceCore` is a copy of the state of the service.
/// Why:
///     The decisions say what to look for,
///     and known signatures are not read again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from '../core.ts';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::folder_checks::{ FolderCheck, FolderFindings }` are the order and the result.
/// Why:
///     The order comes from there and the result goes back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderCheck, FolderFindings } from '../folder_checks.ts';
/// ```
use crate::folder_checks::{
    FolderCheck,
    FolderFindings,
};
/// What:
///     `crate::paths::{ openable_folder, watch_roots_for_rule }` say how a folder is opened
///     and which folders a decision watches.
/// Why:
///     A program is looked for when its folder's turn has come.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openableFolder, watchRootsForRule } from '../paths.ts';
/// ```
use crate::paths::{
    openable_folder,
    watch_roots_for_rule,
};
/// What:
///     `crate::places_of_a_program::places_of_a_program` lists where a program can be after an update.
/// Why:
///     These places are looked at instead of everything below its folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { placesOfAProgram } from '../places_of_a_program.ts';
/// ```
use crate::places_of_a_program::places_of_a_program;
/// What:
///     `crate::win::runtime_files` reads files,
///     folders and signatures.
/// Why:
///     A single file is described there in the same way as one found by a search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as runtimeFiles from './runtime_files.ts';
/// ```
use crate::win::runtime_files;
/// What:
///     `wfwc_rule_core::{ PresentFile, Signature, Target, WindowsPath }` are a program that is there,
///     what is known about its maker,
///     what a decision is about and a path.
/// Why:
///     The findings are made of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PresentFile, Signature, Target, WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    PresentFile,
    Signature,
    Target,
    WindowsPath,
};

/// What:
///     `look_at_folder` does one look and says what is there.
///     An error means that the folder itself cannot be read,
///     such as one on a missing drive.
/// Why:
///     All three kinds of looks end in the same findings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookAtFolder(core: ServiceCore, check: FolderCheck): FolderFindings
/// ```
pub(crate) fn look_at_folder(
    core: &mut ServiceCore,
    check: &FolderCheck,
) -> Result<FolderFindings, String> {
    let started: Instant = Instant::now();
    let mut findings: FolderFindings = FolderFindings {
        files: Vec::new(),
        unreadable: Vec::new(),
        searched: core.is_decided_folder(&check.root),
        took_milliseconds: 0,
    };
    if findings.searched {
        let (files, unreadable): (Vec<PresentFile>, Vec<WindowsPath>) = if check.is_full() {
            runtime_files::present_files_for_folder_with_progress(
                core,
                &check.root,
                |_found| {},
                &AtomicBool::new(false),
            )?
        } else {
            runtime_files::present_files_at_places(core, &check.root, check.places.iter())?
        };
        findings.files = files;
        findings.unreadable = unreadable;
    } else {
        look_for_decided_programs(core, &check.root, &mut findings)?;
    }
    findings.took_milliseconds = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    return Ok(findings);
}

/// What:
///     `look_at_program` adds the program at this very path to the findings,
///     when it is there.
/// Why:
///     Somebody decided on this path,
///     so a link there is followed wherever it leads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookAtProgram(core: ServiceCore, path: WindowsPath, findings: FolderFindings): void
/// ```
fn look_at_program(
    core: &mut ServiceCore,
    path: &WindowsPath,
    findings: &mut FolderFindings,
) {
    match std::fs::metadata(path.as_str()) {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => return,
        Err(error) if error.kind() == ErrorKind::NotFound => return,
        Err(_) => {
            findings.unreadable.push(path.clone());
            return;
        }
    }
    let Ok(real_path) = runtime_files::real_path_text(path.as_str()) else {
        findings.unreadable.push(path.clone());
        return;
    };
    let signer: Signature = if core.signature_might_be_needed(path) {
        runtime_files::signer_with_cache(core, path).unwrap_or(Signature::Unsigned)
    } else {
        Signature::Unchecked
    };
    findings.files.push(PresentFile {
        path: path.clone(),
        real_path: WindowsPath::new(real_path.as_str()),
        signer,
    });
}

/// What:
///     `look_for_decided_programs` adds the programs that somebody decided on one by one
///     and that `root` is watched for.
/// Why:
///     Nobody decided about the other programs there,
///     so the folder is not searched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookForDecidedPrograms(core: ServiceCore, root: WindowsPath, findings: FolderFindings): void
/// ```
fn look_for_decided_programs(
    core: &mut ServiceCore,
    root: &WindowsPath,
    findings: &mut FolderFindings,
) -> Result<(), String> {
    // On a missing drive nothing is gone for good, so this ends with an error.
    names_of_folders_in(root)?;
    let mut places: Vec<WindowsPath> = Vec::new();
    for rule in &core.data.rules {
        let Target::Program {
            path,
            signer,
            ..
        } = &rule.target
        else {
            continue;
        };
        if watch_roots_for_rule(rule).contains(root) {
            places.extend(places_of_a_program(path, signer.as_deref(), |folder| {
                return match std::fs::metadata(openable_folder(folder)) {
                    // Not every version has the same folders in it.
                    Err(error) if error.kind() == ErrorKind::NotFound => Ok(Vec::new()),
                    _ => names_of_folders_in(folder),
                };
            })?);
        }
    }
    for place in &places {
        look_at_program(core, place, findings);
    }
    return Ok(());
}

/// What:
///     `names_of_folders_in` lists the folders that lie directly in `folder`.
/// Why:
///     Among them are the other versions of a program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function namesOfFoldersIn(folder: WindowsPath): string[]
/// ```
fn names_of_folders_in(folder: &WindowsPath) -> Result<Vec<String>, String> {
    let entries: std::fs::ReadDir =
        std::fs::read_dir(openable_folder(folder)).map_err(|error| return error.to_string())?;
    let mut names: Vec<String> = Vec::new();
    for entry in entries {
        let known_entry: std::fs::DirEntry = entry.map_err(|error| return error.to_string())?;
        // `is_dir` of the path follows a link, and some programs keep their newest version behind one.
        if known_entry.path().is_dir() {
            names.push(known_entry.file_name().to_string_lossy().into_owned());
        }
    }
    return Ok(names);
}

/// What:
///     `mod tests` declares the tests of this file,
///     which run on Windows.
/// Why:
///     They look at real folders with Windows paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `folder_looks.test.ts` beside this file.
/// ```
#[cfg(all(test, windows))]
#[path = "folder_looks_tests.rs"]
mod tests;
