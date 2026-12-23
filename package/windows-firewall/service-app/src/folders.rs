//! What:
//!     Putting the programs that were found in a folder into the state,
//!     and keeping the rules for a folder whose drive is not there.
//! Why:
//!     The Windows rules are made from the programs known here.
//!     When a folder is looked at is decided in `folder_checks.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function applyFolderScan(core: ServiceCore, folder: WindowsPath, files: PresentFile[], now: number): void
//! export function applyProgramScan(core: ServiceCore, root: WindowsPath, files: PresentFile[], now: number): void
//! export function noteFolderUnavailable(core: ServiceCore, folder: WindowsPath, now: number): void
//! ```

/// What:
///     `std::collections::HashSet` is a set without an order.
/// Why:
///     The places a look replaces are asked for once per known program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set()`.
/// ```
use std::collections::HashSet;

/// What:
///     `crate::core::ServiceCore` holds the present files,
///     watched folders and check times.
/// Why:
///     Folder scans update the core's known files and last check time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from './core.ts';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::data::FolderCheckTime` records when a folder was last checked and how long that took.
/// Why:
///     Each full check leaves its time here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderCheckTime } from './data.ts';
/// ```
use crate::data::FolderCheckTime;
/// What:
///     `crate::paths::{ lies_at_or_below, watch_roots_for_rule }` say whether a path lies in one of some places
///     and which folders a rule watches.
/// Why:
///     A look replaces what is known at its places,
///     and what was found for a program goes to the rules that watch its folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { liesAtOrBelow, watchRootsForRule } from './paths.ts';
/// ```
use crate::paths::{
    lies_at_or_below,
    watch_roots_for_rule,
};
/// What:
///     `wfwc_rule_core::{ PresentFile, Target, WindowsPath, follows_update }` are the present file and path values.
/// Why:
///     Folder merges replace present files and program roots keep files that follow updates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PresentFile, Target, WindowsPath, followsUpdate } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    PresentFile,
    Signature,
    Target,
    WindowsPath,
    follows_update,
};

/// What:
///     `present_file_at` keeps the old signer when a new scan did not read a signature.
/// Why:
///     Folder scans do not pay for signatures,
///     while a signer already known for the same path stays usable for update following.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function presentFileAt(signing: PresentFile[], incoming: PresentFile): PresentFile
/// ```
fn present_file_with_old_signer(
    old: &[PresentFile],
    incoming: PresentFile,
) -> PresentFile {
    if incoming.signer != Signature::Unchecked {
        return incoming;
    }
    for entry in old {
        if entry.path == incoming.path {
            return PresentFile {
                path: incoming.path,
                real_path: incoming.real_path,
                signer: entry.signer.clone(),
            };
        }
    }
    return incoming;
}

/// What:
///     `path_under_any` says whether a path lies inside any unreadable subfolder.
/// Why:
///     A subfolder that could not be read keeps its known rules and present rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathUnderAny(path: WindowsPath, unreadable: WindowsPath[]): boolean
/// ```
fn path_under_any(
    path: &WindowsPath,
    unreadable: &[WindowsPath],
) -> bool {
    for folder in unreadable {
        if *path == *folder || path.is_in_folder(folder) {
            return true;
        }
    }
    return false;
}

/// What:
///     `lowercase_name` returns the lowercase last part of one path text,
/// or `None`.
/// Why:
///     Update matching compares file names without regard to letter case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lowercaseName(path: string): string | undefined
/// ```
pub(crate) fn lowercase_name(path: &str) -> Option<String> {
    let wrapped: WindowsPath = WindowsPath::new(path);
    let name: &str = wrapped.file_name()?;
    return Some(name.to_lowercase());
}

/// What:
///     `present_has_path` says whether a present-file list already holds a row at one path.
/// Why:
///     Folder scans keep one row per path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function presentHasPath(present: PresentFile[], path: string): boolean
/// ```
fn present_has_path(
    present: &[PresentFile],
    path: &str,
) -> bool {
    for entry in present {
        if entry.path.as_str() == path {
            return true;
        }
    }
    return false;
}

/// What:
///     `folder_check_time` returns the stored check time of one root,
/// or `None`.
/// Why:
///     Full checks count their gap from the stored completion time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderCheckTime(checks: FolderCheckTime[], folder: WindowsPath): number | undefined
/// ```
pub(crate) fn check_time_for(
    checks: &[FolderCheckTime],
    folder: &WindowsPath,
) -> Option<i64> {
    for entry in checks {
        if entry.folder == *folder {
            return Some(entry.checked_at_unix_seconds);
        }
    }
    return None;
}

/// The folder scan and check-scheduling methods of `ServiceCore`.
impl ServiceCore {
    /// What:
    ///     `replace_present_under` replaces every present file under `folder` with `files`.
    /// Why:
    ///     One full scan is the truth for everything under that folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// replacePresentUnder(folder: WindowsPath, files: PresentFile[]): void
    /// ```
    fn replace_present_under(
        &mut self,
        folder: &WindowsPath,
        files: &[PresentFile],
    ) {
        self.replace_present_at(&HashSet::from([folder.clone()]), files, &[]);
    }

    /// What:
    ///     `replace_present_at` replaces the known files at these places,
    ///     each a folder with everything below it or a single file.
    /// Why:
    ///     After a notice only the named places were looked at,
    ///     and what is known about the rest of the folder stays.
    ///     Programs below an unreadable subfolder keep the rules they already had.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// replacePresentAt(places: Set<WindowsPath>, files: PresentFile[], unreadable: WindowsPath[]): void
    /// ```
    pub(crate) fn replace_present_at(
        &mut self,
        places: &HashSet<WindowsPath>,
        files: &[PresentFile],
        unreadable: &[WindowsPath],
    ) {
        let old: Vec<PresentFile> = self.data.present.clone();
        let mut kept: Vec<PresentFile> = Vec::new();
        for entry in old {
            let outside: bool = !lies_at_or_below(&entry.path, places);
            let kept_below_unreadable: bool = path_under_any(&entry.path, unreadable);
            if outside || kept_below_unreadable {
                kept.push(entry);
            }
        }
        for incoming in files {
            if !present_has_path(kept.as_slice(), incoming.path.as_str()) {
                kept.push(present_file_with_old_signer(
                    self.data.present.as_slice(),
                    incoming.clone(),
                ));
            }
        }
        self.data.present = kept;
    }

    /// What:
    ///     `apply_folder_scan` replaces the known files under a folder answer and records the check time.
    /// Why:
    ///     A folder answer covers every program found there now and after each later scan.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyFolderScan(folder: WindowsPath, files: PresentFile[], now: number): void
    /// ```
    pub fn apply_folder_scan(
        &mut self,
        folder: &WindowsPath,
        files: &[PresentFile],
        now_unix_seconds: i64,
    ) {
        self.replace_present_under(folder, files);
        self.record_folder_checked(folder, now_unix_seconds);
    }

    /// What:
    ///     `apply_folder_scan_parts` applies one scan result keeping rows below unreadable parts.
    /// Why:
    ///     A part that cannot be read keeps the rules it had while the rest updates.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyFolderScanParts(folder: WindowsPath, files: PresentFile[], unreadable: WindowsPath[], now: number): void
    /// ```
    pub fn apply_folder_scan_parts(
        &mut self,
        folder: &WindowsPath,
        files: &[PresentFile],
        unreadable: &[WindowsPath],
        now_unix_seconds: i64,
    ) {
        self.replace_present_at(&HashSet::from([folder.clone()]), files, unreadable);
        self.record_folder_checked(folder, now_unix_seconds);
    }

    /// What:
    ///     `apply_program_watch_scan` updates known files for program answers watched under `root`.
    /// Why:
    ///     A program that moved to a new version folder keeps its answer when a scan finds the new file and its same signer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyProgramWatchScan(root: WindowsPath, files: PresentFile[], now: number): void
    /// ```
    pub fn apply_program_watch_scan(
        &mut self,
        root: &WindowsPath,
        files: &[PresentFile],
        now_unix_seconds: i64,
    ) {
        self.apply_program_watch_scan_keeping(root, files, &[]);
        self.record_folder_checked(root, now_unix_seconds);
    }

    /// What:
    ///     `apply_program_watch_scan_keeping` updates watched program files and keeps old rows below unreadable parts.
    /// Why:
    ///     An unreadable subfolder cannot prove a program gone.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyProgramWatchScanKeeping(root: WindowsPath, files: PresentFile[], unreadable: WindowsPath[]): void
    /// ```
    pub fn apply_program_watch_scan_keeping(
        &mut self,
        root: &WindowsPath,
        files: &[PresentFile],
        unreadable: &[WindowsPath],
    ) {
        let rules = self.data.rules.clone();
        let old_present: Vec<PresentFile> = self.data.present.clone();
        for rule in &rules {
            let Target::Program {
                path: stored_path,
                signer: stored_signer,
                ..
            } = &rule.target
            else {
                continue;
            };
            let roots: Vec<WindowsPath> = watch_roots_for_rule(rule);
            if !roots.contains(root) {
                continue;
            }
            // What belongs to this answer: the file itself and the same file in another version's folder.
            let belongs = |path: &WindowsPath| {
                return path == stored_path
                    || follows_update(
                        stored_path,
                        stored_signer.as_deref(),
                        path,
                        stored_signer.as_deref(),
                    );
            };
            let mut kept: Vec<PresentFile> = Vec::new();
            for entry in self.data.present.drain(..) {
                let same_family: bool = entry.path.is_in_folder(root) && belongs(&entry.path);
                if !same_family || path_under_any(&entry.path, unreadable) {
                    kept.push(entry);
                }
            }
            self.data.present = kept;
            for candidate in files {
                if !belongs(&candidate.path) {
                    continue;
                }
                let exact: bool = candidate.path == *stored_path;
                let followed: bool = follows_update(
                    stored_path,
                    stored_signer.as_deref(),
                    &candidate.path,
                    candidate.signer.company(),
                );
                // The same path from another maker is no update,
                // but a decision on a folder around it can still need it.
                let in_a_decided_folder: bool = rules.iter().any(|other| {
                    return matches!(&other.target, Target::Folder { path } if candidate.path.is_in_folder(path));
                });
                if !exact && !followed && !in_a_decided_folder {
                    continue;
                }
                if !present_has_path(self.data.present.as_slice(), candidate.path.as_str()) {
                    self.data.present.push(present_file_with_old_signer(
                        old_present.as_slice(),
                        candidate.clone(),
                    ));
                }
            }
        }
    }

    /// What:
    ///     `note_folder_unavailable` records a check time but keeps every rule and file of an absent folder.
    /// Why:
    ///     A folder on a drive that is not there keeps its rules until the drive returns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noteFolderUnavailable(folder: WindowsPath, now: number): void
    /// ```
    pub fn note_folder_unavailable(
        &mut self,
        folder: &WindowsPath,
        now_unix_seconds: i64,
    ) {
        self.record_folder_checked(folder, now_unix_seconds);
    }

    /// What:
    ///     `record_folder_checked` stores the completion time of one scanned root.
    /// Why:
    ///     The full check gap is counted from the last completed scan.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordFolderChecked(folder: WindowsPath, now: number): void
    /// ```
    pub fn record_folder_checked(
        &mut self,
        folder: &WindowsPath,
        now_unix_seconds: i64,
    ) {
        for entry in &mut self.data.last_folder_checks {
            if entry.folder == *folder {
                entry.checked_at_unix_seconds = now_unix_seconds;
                return;
            }
        }
        self.data.last_folder_checks.push(FolderCheckTime {
            folder: folder.clone(),
            checked_at_unix_seconds: now_unix_seconds,
            took_milliseconds: 0,
        });
    }
}

/// What:
///     `mod tests` declares the sidecar test file `folders_tests.rs` beside `folders.rs`,
///     where the folder scan and scheduling controls live.
/// Why:
///     The folder scan and scheduling checks run on Linux against plain values without Windows,
///     and repository rule `rust/tests-in-sidecars` keeps each file's tests in a sidecar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `folders_tests.rs` beside `folders.rs`.
/// ```
#[cfg(test)]
#[path = "folders_tests.rs"]
mod tests;
