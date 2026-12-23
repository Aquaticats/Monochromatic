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
///     `crate::folder_checks::{ FolderCheck, FolderFindings, is_program }` are the order,
///     the result and the question whether a name is that of a program.
/// Why:
///     The order comes from there and the result goes back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderCheck, FolderFindings, isProgram } from '../folder_checks.ts';
/// ```
use crate::folder_checks::{
    FolderCheck,
    FolderFindings,
    is_program,
};
/// What:
///     `crate::paths::{ lies_at_or_below, openable_folder, parent_folder, watch_roots_for_rule }` answer
///     where a path lies,
///     how a folder is opened and which folders a decision watches.
/// Why:
///     A place inside another one is looked at once,
///     and a program is looked for when its folder's turn has come.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { liesAtOrBelow, openableFolder, parentFolder, watchRootsForRule } from '../paths.ts';
/// ```
use crate::paths::{
    lies_at_or_below,
    openable_folder,
    parent_folder,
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
    if !findings.searched {
        look_for_decided_programs(core, &check.root, &mut findings)?;
    } else if check.is_full() {
        search(core, &check.root, &mut findings)?;
    } else {
        for place in &check.places {
            let is_in_another_place: bool = parent_folder(place)
                .is_some_and(|folder| return lies_at_or_below(&folder, &check.places));
            if !is_in_another_place {
                look_at_place(core, place, &mut findings);
            }
        }
    }
    findings.took_milliseconds = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    return Ok(findings);
}

/// What:
///     `search` adds every program in `folder` and below it to the findings.
/// Why:
///     A decided folder covers all of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function search(core: ServiceCore, folder: WindowsPath, findings: FolderFindings): void
/// ```
fn search(
    core: &mut ServiceCore,
    folder: &WindowsPath,
    findings: &mut FolderFindings,
) -> Result<(), String> {
    let (files, unreadable): (Vec<PresentFile>, Vec<WindowsPath>) =
        runtime_files::present_files_for_folder_with_progress(
            core,
            folder,
            |_found| {},
            &AtomicBool::new(false),
        )?;
    findings.files.extend(files);
    findings.unreadable.extend(unreadable);
    return Ok(());
}

/// What:
///     `look_at_place` adds what is at one path to the findings:
///     a program,
///     every program in a folder,
///     or nothing when it is gone.
/// Why:
///     Windows named this place in a notice,
///     and by now anything can be there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lookAtPlace(core: ServiceCore, place: WindowsPath, findings: FolderFindings): void
/// ```
fn look_at_place(
    core: &mut ServiceCore,
    place: &WindowsPath,
    findings: &mut FolderFindings,
) {
    let is_folder: bool = match std::fs::metadata(place.as_str()) {
        Ok(metadata) => metadata.is_dir(),
        Err(error) if error.kind() == ErrorKind::NotFound => return,
        Err(_) => {
            findings.unreadable.push(place.clone());
            return;
        }
    };
    if is_folder {
        if search(core, place, findings).is_err() {
            findings.unreadable.push(place.clone());
        }
        return;
    }
    if !is_program(place.as_str()) {
        return;
    }
    let Ok(real_path) = runtime_files::real_path_text(place.as_str()) else {
        findings.unreadable.push(place.clone());
        return;
    };
    let signer: Signature = if core.signature_might_be_needed(place) {
        runtime_files::signer_with_cache(core, place).unwrap_or(Signature::Unsigned)
    } else {
        Signature::Unchecked
    };
    findings.files.push(PresentFile {
        path: place.clone(),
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
        look_at_place(core, place, findings);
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
