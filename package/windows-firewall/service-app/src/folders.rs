//! What:
//!     Applying folder scan results,
//!     keeping rules for a folder whose drive is not there,
//!     and choosing which watched folder to check next.
//! Why:
//!     Folders and the place where program versions appear are looked at on notices and now and then,
//!     one at a time and gently.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function applyFolderScan(core: ServiceCore, folder: WindowsPath, files: PresentFile[], now: number): void
//! export function applyProgramScan(core: ServiceCore, root: WindowsPath, files: PresentFile[], now: number): void
//! export function noteFolderUnavailable(core: ServiceCore, folder: WindowsPath, now: number): void
//! ```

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
///     `crate::data::{ FolderCheckTime, FULL_FOLDER_CHECK_SECONDS }` record when each folder was last checked.
/// Why:
///     Full folder checks wait for the five-minute gap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderCheckTime, FULL_FOLDER_CHECK_SECONDS } from './data.ts';
/// ```
use crate::data::{
    FULL_FOLDER_CHECK_SECONDS,
    FolderCheckTime,
};
/// What:
///     `crate::paths::{ all_watch_roots, root_covering_path, version_roots, watch_roots_for_rule }`
///     find the folders a rule watches and the root a notice names.
/// Why:
///     Notices and scans both work on the same watch roots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { allWatchRoots, rootCoveringPath, versionRoots, watchRootsForRule } from './paths.ts';
/// ```
use crate::paths::{
    all_watch_roots,
    root_covering_path,
    version_roots,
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
    if incoming.signer.is_some() {
        return incoming;
    }
    for entry in old {
        if entry.path == incoming.path
            && let Some(signer) = &entry.signer
        {
            return PresentFile {
                path: incoming.path,
                real_path: incoming.real_path,
                signer: Some(signer.clone()),
            };
        }
    }
    return incoming;
}

/// The folder scan,
/// notice and scheduling operations of the core.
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
fn lowercase_name(path: &str) -> Option<String> {
    let wrapped: WindowsPath = WindowsPath::new(path);
    let name: &str = wrapped.file_name()?;
    return Some(name.to_lowercase());
}

/// What:
///     `file_name_matches` says whether one path's lowercase file name equals `wanted`.
/// Why:
///     An update keeps the same file name while version folders may change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fileNameMatches(path: string, wanted: string): boolean
/// ```
fn file_name_matches(
    path: &str,
    wanted: &str,
) -> bool {
    return match lowercase_name(path) {
        Some(name) => name == wanted,
        None => false,
    };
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
///     or `None`.
/// Why:
///     Full checks count their gap from the stored completion time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderCheckTime(checks: FolderCheckTime[], folder: WindowsPath): number | undefined
/// ```
fn folder_check_time(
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
        let old: Vec<PresentFile> = self.data.present.clone();
        let mut kept: Vec<PresentFile> = Vec::new();
        for entry in old {
            if !entry.path.is_in_folder(folder) {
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
        self.apply_program_watch_scan_checked(root, files, &[], now_unix_seconds);
    }

    /// What:
    ///     `apply_program_watch_scan_checked` is the scan method with paths whose signature was read.
    /// Why:
    ///     A checked unsigned file must not keep an old company name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // stub before fix
    /// ```
    pub fn apply_program_watch_scan_checked(
        &mut self,
        root: &WindowsPath,
        files: &[PresentFile],
        checked_unsigned: &[WindowsPath],
        now_unix_seconds: i64,
    ) {
        let rules = self.data.rules.clone();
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
            let file_name: String = match stored_path.file_name() {
                Some(name) => name.to_lowercase(),
                None => continue,
            };
            let mut kept: Vec<PresentFile> = Vec::new();
            for entry in self.data.present.drain(..) {
                let same_family: bool = file_name_matches(entry.path.as_str(), file_name.as_str())
                    && (root == &entry.path || entry.path.is_in_folder(root));
                if !same_family {
                    kept.push(entry);
                }
            }
            self.data.present = kept;
            for candidate in files {
                let candidate_name: String = match candidate.path.file_name() {
                    Some(name) => name.to_lowercase(),
                    None => continue,
                };
                if candidate_name != file_name {
                    continue;
                }
                let exact: bool = candidate.path == *stored_path;
                let followed: bool = follows_update(
                    stored_path,
                    stored_signer.as_deref(),
                    &candidate.path,
                    candidate.signer.as_deref(),
                );
                if !exact && !followed {
                    continue;
                }
                let mut chosen: PresentFile = candidate.clone();
                let looked_unsigned: bool = checked_unsigned.contains(&chosen.path);
                if chosen.signer.is_none() && exact && !looked_unsigned {
                    chosen.signer = stored_signer.clone();
                }
                if !present_has_path(self.data.present.as_slice(), chosen.path.as_str()) {
                    self.data.present.push(chosen);
                }
            }
        }
        self.record_folder_checked(root, now_unix_seconds);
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
        });
    }

    /// What:
    ///     `note_folder_notice` queues the deepest watch root covering a Windows notice's path.
    /// Why:
    ///     Windows drops notices when many arrive at once,
    ///     so the notice is only a hint to look at that place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// noteFolderNotice(hint: WindowsPath): void
    /// ```
    pub fn note_folder_notice(
        &mut self,
        hint: &WindowsPath,
    ) {
        let roots: Vec<WindowsPath> = all_watch_roots(self.data.rules.as_slice());
        let Some(root) = root_covering_path(roots.as_slice(), hint) else {
            return;
        };
        if self.notice_checks.contains(&root) {
            return;
        }
        self.notice_checks.push(root);
    }

    /// What:
    ///     `next_folder_to_check` returns one folder to scan now:
    ///     a queued notice first,
    ///     then the least recently checked root past its five-minute gap.
    /// Why:
    ///     Checks run one at a time and gently,
    ///     while a notice is looked at shortly after it arrives.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextFolderToCheck(now: number): WindowsPath | undefined
    /// ```
    pub fn next_folder_to_check(
        &mut self,
        now_unix_seconds: i64,
    ) -> Option<WindowsPath> {
        if !self.notice_checks.is_empty() {
            return Some(self.notice_checks.remove(0));
        }
        let roots: Vec<WindowsPath> = all_watch_roots(self.data.rules.as_slice());
        let mut chosen: Option<WindowsPath> = None;
        let mut chosen_time: Option<i64> = None;
        for root in roots {
            let checked_at: Option<i64> =
                folder_check_time(self.data.last_folder_checks.as_slice(), &root);
            let due: bool = match checked_at {
                None => true,
                Some(at) => now_unix_seconds.saturating_sub(at) >= FULL_FOLDER_CHECK_SECONDS,
            };
            if !due {
                continue;
            }
            let better: bool = match chosen_time {
                None => true,
                Some(time) => checked_at.unwrap_or(i64::MIN) < time,
            };
            if better {
                chosen = Some(root);
                chosen_time = Some(checked_at.unwrap_or(i64::MIN));
            }
        }
        return chosen;
    }

    /// What:
    ///     `signature_might_be_needed` says whether one scanned file could match a stored program answer by update.
    /// Why:
    ///     Signatures cost reading the whole file,
    ///     so only files that could depend on one are read.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// signatureMightBeNeeded(path: WindowsPath): boolean
    /// ```
    pub fn signature_might_be_needed(
        &self,
        candidate: &WindowsPath,
    ) -> bool {
        let file_name: Option<String> = lowercase_name(candidate.as_str());
        for rule in &self.data.rules {
            let Target::Program {
                path: stored_path,
                signer: Some(company),
                ..
            } = &rule.target
            else {
                continue;
            };
            if candidate == stored_path {
                return true;
            }
            let stored_name: String = match stored_path.file_name() {
                Some(name) => name.to_lowercase(),
                None => continue,
            };
            if file_name.as_deref() != Some(stored_name.as_str()) {
                continue;
            }
            if follows_update(
                stored_path,
                Some(company.as_str()),
                candidate,
                Some(company.as_str()),
            ) {
                return true;
            }
        }
        return false;
    }

    /// What:
    ///     `version_paths_under_root` lists the version roots a program rule watches.
    /// Why:
    ///     The driver arms a watcher for the place where a program's version folders appear.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// versionPathsUnderRoot(root: WindowsPath): WindowsPath[]
    /// ```
    pub fn version_roots_for_path(path: &WindowsPath) -> Vec<WindowsPath> {
        return version_roots(path);
    }
}

/// What:
///     `mod tests` declares the sidecar test module for this file.
/// Why:
///     It keeps the folder scan and scheduling controls in a separate file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `folders_tests.rs` beside `folders.rs`.
/// ```
#[cfg(test)]
#[path = "folders_tests.rs"]
mod tests;
